"use client";

import { useEffect, useMemo, useRef, useState } from "react";
import { BaseMap, MapProvider, useMap } from "@/components/map";
import { EnvelopeLayer, MeshLayer, type Highlight, type MeshData } from "@/components/scene";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { analyse, createLiveAnalyser, type Analysis, type HeightClass, type LonLat, type SiteInput } from "@/lib/engine";

// A 40 by 50 m plot on the east side of Thonglor (Sukhumvit 55, 24 m wide), its first edge on
// the road. Corners are laid out along the road centreline from the BMA roads file.
const KX = 111320 * Math.cos((13.73 * Math.PI) / 180);
const KY = 110574;
const BASE: LonLat = [100.581205, 13.729908]; // a point on the road centreline
const ALONG: [number, number] = [0.31713, 0.94838]; // road direction, north north east
const ACROSS: [number, number] = [0.94838, -0.31713]; // away from the road, east

function at(along: number, across: number): LonLat {
  const x = along * ALONG[0] + across * ACROSS[0];
  const y = along * ALONG[1] + across * ACROSS[1];
  return [BASE[0] + x / KX, BASE[1] + y / KY];
}

/** "corner" adds a 6 m soi along the north side; past 60 m from Thonglor its lower limit takes over, so the height steps down. */
type Sample = "front" | "corner";
const SAMPLES: Record<Sample, { depth: number; label: string; text: string }> = {
  front: { depth: 50, label: "One road", text: "40 by 50 m on Thonglor, a 24 m road" },
  corner: { depth: 110, label: "Corner", text: "40 by 110 m on the corner of Thonglor and a 6 m soi" },
};

function site(depth: number, sample: Sample = "front", width = 40): SiteInput {
  const near = 12; // half the road width: the plot starts at the road edge
  return {
    plot: [at(width, near), at(0, near), at(0, near + depth), at(width, near + depth)],
    edges: [
      { kind: "road", road: 11, width: 24 },
      { kind: "neighbour" },
      { kind: "neighbour" },
      sample === "corner" ? { kind: "road", road: 900, width: 6 } : { kind: "neighbour" },
    ],
    zone: { code: "ย.10", far: 8, osr: 0.04 },
  };
}

const CLASSES: { value: HeightClass; label: string }[] = [
  { value: "low", label: "Low" },
  { value: "mid", label: "Mid" },
  { value: "high", label: "High" },
];

function Camera() {
  const map = useMap();
  useEffect(() => {
    if (!map) return;
    map.jumpTo({ center: at(20, 37), zoom: 17.5, pitch: 55, bearing: 75 });
  }, [map]);
  return null;
}

/** The plot ring as a 0.4 m kerb in local metres, drawn by the 3D layer to check it sits on the map outline. */
function kerb(a: Analysis | null): MeshData | null {
  if (!a) return null;
  const r = a.plot.ring;
  const positions: number[] = [];
  const indices: number[] = [];
  r.forEach(([x, y], i) => {
    const [nx, ny] = r[(i + 1) % r.length];
    const b = positions.length / 3;
    positions.push(x, y, 0, nx, ny, 0, nx, ny, 0.4, x, y, 0.4);
    indices.push(b, b + 1, b + 2, b, b + 2, b + 3);
  });
  return { positions, indices, top_indices: 0 };
}

type Stats = { fps: number; worst: number; updates: number };

export default function SceneCheck() {
  const [analysis, setAnalysis] = useState<Analysis | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [cls, setCls] = useState<HeightClass>("high");
  const [sample, setSample] = useState<Sample>("front");
  const [steps, setSteps] = useState(false);
  const [live, setLive] = useState(false);
  const [check, setCheck] = useState(false);
  const [stats, setStats] = useState<Stats | null>(null);
  const updates = useRef(0);

  useEffect(() => {
    analyse(site(SAMPLES[sample].depth, sample))
      .then(({ result }) => (result.ok ? setAnalysis(result) : setError(result.error.code)))
      .catch(() => setError("engine"));
  }, [sample]);

  // Live test: the plot depth swings every frame, like dragging an edge, through the
  // latest-wins analyser. Reports frames per second and the longest frame.
  useEffect(() => {
    if (!live) return;
    const run = createLiveAnalyser(({ result }) => {
      if (result.ok) {
        updates.current++;
        setAnalysis(result);
      }
    });
    let raf = 0;
    let frames = 0;
    let worst = 0;
    let last = performance.now();
    let windowStart = last;
    const t0 = last;
    const tick = (now: number) => {
      worst = Math.max(worst, now - last);
      last = now;
      frames++;
      run(site(SAMPLES[sample].depth + 18 * Math.sin((now - t0) / 700), sample));
      if (now - windowStart >= 1000) {
        setStats({ fps: (frames * 1000) / (now - windowStart), worst, updates: updates.current });
        frames = 0;
        worst = 0;
        updates.current = 0;
        windowStart = now;
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(raf);
  }, [live, sample]);

  const plotKerb = useMemo(() => kerb(analysis), [analysis]);
  const env = analysis?.envelopes.find((e) => e.class === cls);
  const highlight: Highlight | null = steps ? "steps" : null;
  const stepCount = useMemo(() => {
    if (!env) return 0;
    const { positions: p, indices: ix, top_indices: top } = env.mesh;
    let n = 0;
    for (let t = top; t + 2 < ix.length; t += 3) {
      if (Math.min(p[ix[t] * 3 + 2], p[ix[t + 1] * 3 + 2], p[ix[t + 2] * 3 + 2]) > 0.05) n++;
    }
    return n;
  }, [env]);

  return (
    <div className="frame h-svh">
      <main className="panel map-panel">
        <h1 className="sr-only">Allowed space in 3D</h1>
        <MapProvider>
          <BaseMap />
          <Camera />
          <EnvelopeLayer analysis={analysis} visibleClass={cls} highlight={highlight} />
          <MeshLayer frame={analysis?.frame ?? null} mesh={plotKerb} visible={check} look="solid" highlight="walls" />
        </MapProvider>
        <div className="absolute inset-x-3 bottom-3 z-10 sm:inset-x-auto sm:top-3 sm:bottom-auto sm:left-3 sm:w-80">
          <Card size="sm">
            <CardHeader>
              <CardTitle>Allowed space</CardTitle>
              <CardDescription>Sample plot of {SAMPLES[sample].text}, zone ย.10</CardDescription>
            </CardHeader>
            <CardContent className="flex flex-col gap-3">
              <Tabs value={sample} onValueChange={(v) => setSample(v as Sample)}>
                <TabsList className="w-full">
                  {(Object.keys(SAMPLES) as Sample[]).map((k) => (
                    <TabsTrigger key={k} value={k}>
                      {SAMPLES[k].label}
                    </TabsTrigger>
                  ))}
                </TabsList>
              </Tabs>
              <Tabs value={cls} onValueChange={(v) => setCls(v as HeightClass)}>
                <TabsList className="w-full">
                  {CLASSES.map((c) => (
                    <TabsTrigger key={c.value} value={c.value}>
                      {c.label}
                    </TabsTrigger>
                  ))}
                </TabsList>
              </Tabs>
              <div className="mono flex flex-col gap-1 text-muted-foreground" data-testid="scene-stats">
                {error && <span>Engine error {error}</span>}
                {env && (
                  <>
                    <span>Height up to {env.max_height.toFixed(1)} m</span>
                    <span>Footprint {env.footprint_area.toFixed(0)} m²</span>
                  </>
                )}
                {!env && !error && <span>Loading engine</span>}
                {stats && (
                  <span data-testid="scene-fps">
                    {stats.fps.toFixed(0)} fps, worst frame {stats.worst.toFixed(0)} ms, {stats.updates} updates a second
                  </span>
                )}
              </div>
              <div className="flex flex-wrap items-center gap-2">
                <Button size="sm" variant={steps ? "default" : "outline"} onClick={() => setSteps((s) => !s)} disabled={stepCount === 0}>
                  Show height steps
                </Button>
                <Button size="sm" variant={live ? "default" : "outline"} onClick={() => setLive((l) => !l)}>
                  {live ? "Stop live test" : "Live test"}
                </Button>
                <Button size="sm" variant={check ? "default" : "outline"} onClick={() => setCheck((c) => !c)}>
                  Plot check
                </Button>
                {stepCount === 0 && env && <Badge variant="outline">No steps</Badge>}
              </div>
            </CardContent>
          </Card>
        </div>
      </main>
    </div>
  );
}
