"use client";

import { Badge } from "@/components/ui/badge";
import { Card, CardAction, CardContent, CardDescription, CardTitle } from "@/components/ui/card";
import { Collapsible, CollapsibleContent } from "@/components/ui/collapsible";
import { PanelChevron, PanelHeader, usePanelOpen } from "@/components/panels";
import { zoneCodeEn } from "@/lib/road-names";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useLiveAnalysisContext } from "@/components/draw";
import { useDesigns } from "@/components/designs";
import type { HeightClass } from "@/lib/engine";
import { CLASS_LABEL, defaultClass, ruleRows } from "./rules-data";
import { RuleToggles } from "./rule-toggles";
import { useView } from "./view-context";

/** The rules that apply to the current plot, for one building size, each with its source. */
export function RulesPanel() {
  const { result, input, site } = useLiveAnalysisContext();
  const { heightClass, setHeightClass } = useView();
  const { design, select } = useDesigns();
  const [open, setOpen] = usePanelOpen("rules");
  if (!result?.ok) return null;
  const available = result.envelopes.map((e) => e.class);
  const current = heightClass && available.includes(heightClass) ? heightClass : defaultClass(result);
  const env = result.envelopes.find((e) => e.class === current);
  if (!env) return null;
  const rows = ruleRows(result, env, input, site);

  return (
    <Collapsible open={open} onOpenChange={setOpen} render={<Card size="sm" className="floating-panel" />}>
      <PanelHeader open={open} label="rules" onOpenChange={setOpen}>
        <CardTitle>
          <span className="mono">Rules</span>
        </CardTitle>
        <CardDescription>
          {open
            ? "What this plot allows"
            : `${zoneCodeEn((site?.ok && site.site.zone && input?.zone_detected ? site.site.zone.subzone : null) ?? input?.zone.code ?? result.zone.code)} · ${CLASS_LABEL[current]} · up to ${env.max_height.toLocaleString(undefined, { maximumFractionDigits: 1 })} m`}
        </CardDescription>
        <CardAction>
          <PanelChevron open={open} />
        </CardAction>
      </PanelHeader>
      <CollapsibleContent render={<CardContent className="flex flex-col gap-3" />}>
        <Tabs value={current} onValueChange={(v) => {
            setHeightClass(v as HeightClass);
            // a design is built for one size: picking another lets go of it, so the map never shows a tower in a 9 m space
            if (design?.status === "fit" && design.class !== v) select(null);
          }}>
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
        <RuleToggles analysis={result} env={env} />
      </CollapsibleContent>
    </Collapsible>
  );
}
