"use client";

import { useEffect, useState } from "react";
import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { analyse, designs, engineReady, type DesignsResult, type EngineResult, type Strategy } from "@/lib/engine";

const STRATEGY_NAME: Record<Strategy, string> = {
  full_block: "Full block",
  slender_tower: "Slender tower",
  podium_tower: "Podium and tower",
};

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
  const [designResult, setDesignResult] = useState<DesignsResult | null>(null);
  const [designMs, setDesignMs] = useState<number | null>(null);

  useEffect(() => {
    engineReady()
      .then(async (v) => {
        setVersion(v);
        const r = await analyse(SAMPLE);
        setResult(r.result);
        setMs(r.ms);
        const d = await designs(SAMPLE);
        setDesignResult(d.result);
        setDesignMs(d.ms);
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
                    footprint {e.footprint_area.toFixed(1)} m², height up to {e.max_height.toFixed(2)} m, floor area {e.max_gfa_exclusive ? "under" : "up to"}{" "}
                    {e.max_gfa.toFixed(0)} m²
                  </span>
                ))}
                <span>Computed in {ms?.toFixed(2)} ms</span>
              </>
            )}
            {result?.ok === false && <span>Engine error {result.error.code}</span>}
          </CardContent>
        </Card>
        <Card>
          <CardHeader>
            <CardTitle>Generated designs</CardTitle>
            <CardDescription>Three strategies built from the same plot and rules, each with its checklist</CardDescription>
          </CardHeader>
          <CardContent className="mono flex flex-col gap-3 text-sm" data-testid="engine-designs">
            {designResult === null && !failed && <span className="text-muted-foreground">Generating designs</span>}
            {designResult?.ok === true && (
              <>
                {designResult.designs.map((d) =>
                  d.status === "fit" ? (
                    <div key={d.strategy} className="flex flex-col gap-1">
                      <span className="flex flex-wrap items-center gap-2">
                        <span className="font-medium">{STRATEGY_NAME[d.strategy]}</span>
                        <Badge variant="outline">{d.class}</Badge>
                        <Badge variant={d.failed === 0 ? "secondary" : "destructive"}>
                          {d.passed} of {d.passed + d.failed} checks pass
                        </Badge>
                      </span>
                      <span className="text-muted-foreground">
                        {d.floors.length} floors, {d.height.toFixed(1)} m, floor area {d.gfa.toFixed(0)} m², FAR {d.far.toFixed(2)}, open space{" "}
                        {(d.open_space_share * 100).toFixed(0)}%, about {d.estimates.units} units and {d.estimates.parking} parking spaces (estimated)
                      </span>
                    </div>
                  ) : (
                    <div key={d.strategy} className="flex flex-col gap-1">
                      <span className="font-medium">{STRATEGY_NAME[d.strategy]}</span>
                      <span className="text-muted-foreground">{d.reason.message}</span>
                    </div>
                  ),
                )}
                <span>Computed in {designMs?.toFixed(1)} ms</span>
              </>
            )}
            {designResult?.ok === false && <span>Engine error {designResult.error.code}</span>}
          </CardContent>
        </Card>
      </main>
    </div>
  );
}
