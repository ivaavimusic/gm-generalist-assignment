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
  const { result, input, site } = useLiveAnalysisContext();
  const { heightClass, setHeightClass } = useView();
  if (!result?.ok) return null;
  const available = result.envelopes.map((e) => e.class);
  const current = heightClass && available.includes(heightClass) ? heightClass : defaultClass(result);
  const env = result.envelopes.find((e) => e.class === current);
  if (!env) return null;
  const rows = ruleRows(result, env, input, site);

  return (
    <Card size="sm">
      <CardHeader>
        <CardTitle>
          <span className="mono">Rules</span>
        </CardTitle>
        <CardDescription>What this plot allows</CardDescription>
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
        <dl className="rules-list">
          {rows.map((r) => (
            <div key={r.label} className="rules-row">
              <dt>{r.label}</dt>
              <dd className="rules-value">
                {r.estimated && <Badge variant="outline">Estimated</Badge>}
                {r.value}
              </dd>
              <dd className="rules-note">{r.note}</dd>
              <dd className="rules-source mono">{r.source}</dd>
            </div>
          ))}
        </dl>
      </CardContent>
    </Card>
  );
}
