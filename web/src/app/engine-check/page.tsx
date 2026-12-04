"use client";

import { useEffect, useState } from "react";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { analyse, engineReady, type EngineResult } from "@/lib/engine";

// A 40 by 30 m plot in Thonglor with a 24 m road on its first edge. Proves the wasm engine runs.
const SAMPLE = {
  plot: [
    [100.585, 13.73],
    [100.58537, 13.73],
    [100.58537, 13.73027],
    [100.585, 13.73027],
  ] as [number, number][],
  edges: [
    { kind: "road" as const, road: 1, width: 24 },
    { kind: "neighbour" as const },
    { kind: "neighbour" as const },
    { kind: "neighbour" as const },
  ],
  zone: { code: "ย.9", far: 7, osr: 0.045 },
};

export default function EngineCheck() {
  const [version, setVersion] = useState<string | null>(null);
  const [result, setResult] = useState<EngineResult | null>(null);
  const [ms, setMs] = useState<number | null>(null);
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    engineReady()
      .then(async (v) => {
        setVersion(v);
        const r = await analyse(SAMPLE);
        setResult(r.result);
        setMs(r.ms);
      })
      .catch(() => setFailed(true));
  }, []);

  return (
    <div className="frame">
      <main className="panel flex flex-1 flex-col gap-6">
        <span className="mono text-muted-foreground">Engine check</span>
        <h1 className="serif text-4xl">Rust engine in a Web Worker</h1>
        <Card>
          <CardHeader>
            <CardTitle>
              {failed ? "Engine failed to load" : version ? `Engine ${version} loaded` : "Loading engine"}
            </CardTitle>
            <CardDescription>Sample plot of 40 by 30 m on a 24 m road in zone ย.9</CardDescription>
          </CardHeader>
          <CardContent className="mono flex flex-col gap-2 text-sm" data-testid="engine-result">
            {result?.ok === true && (
              <>
                <span>Plot area {result.plot.area.toFixed(1)} m²</span>
                {result.envelopes.map((e) => (
                  <span key={e.class} className="flex flex-wrap items-center gap-2">
                    <Badge variant="outline">{e.class}</Badge>
                    footprint {e.footprint_area.toFixed(1)} m², height up to {e.max_height.toFixed(1)} m, floor area {e.max_gfa_exclusive ? "under" : "up to"}{" "}
                    {e.max_gfa.toFixed(0)} m²
                  </span>
                ))}
                <span>Computed in {ms?.toFixed(2)} ms</span>
              </>
            )}
            {result?.ok === false && <span>Engine error {result.error.code}</span>}
          </CardContent>
        </Card>
      </main>
    </div>
  );
}
