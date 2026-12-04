"use client";

import { Badge } from "@/components/ui/badge";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useLiveAnalysisContext } from "@/components/draw";
import type { HeightClass } from "@/lib/engine";
import { CLASS_LABEL, defaultClass, ruleRows } from "./rules-data";
import { useView } from "./view-context";

/** The rules that apply to the current plot, for one building size, each with its source. */
export function RulesPanel() {
  const { result } = useLiveAnalysisContext();
  const { heightClass, setHeightClass } = useView();
  if (!result?.ok) return null;
  const available = result.envelopes.map((e) => e.class);
  const current = heightClass && available.includes(heightClass) ? heightClass : defaultClass(result);
  const env = result.envelopes.find((e) => e.class === current);
  if (!env) return null;
  const rows = ruleRows(result, env);

  return (
    <Card size="sm">
      <CardHeader>
        <CardTitle>
          <span className="mono">Rules</span>
        </CardTitle>
        <CardDescription>What this plot allows, by building size</CardDescription>
      </CardHeader>
      <CardContent className="flex flex-col gap-3">
        <Tabs value={current} onValueChange={(v) => setHeightClass(v as HeightClass)}>
          <TabsList>
            {(["low", "mid", "high"] as HeightClass[]).map((c) => (
              <TabsTrigger key={c} value={c} disabled={!available.includes(c)}>
                {CLASS_LABEL[c]}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
        {env.footprint_area <= 0 && (
          <p className="text-sm text-destructive">Setbacks for this size leave no buildable area</p>
        )}
        <dl className="flex flex-col gap-2.5">
          {rows.map((r) => (
            <div key={r.label} className="flex flex-col gap-0.5">
              <div className="flex items-baseline justify-between gap-3">
                <dt className="text-sm text-muted-foreground">{r.label}</dt>
                <dd className="text-sm font-medium tabular-nums">{r.value}</dd>
              </div>
              <div className="flex items-start justify-between gap-3">
                {r.note && <p className="text-xs text-muted-foreground">{r.note}</p>}
                <span className="shrink-0">
                  <Badge variant="outline">{r.source}</Badge>
                </span>
              </div>
            </div>
          ))}
        </dl>
      </CardContent>
    </Card>
  );
}
