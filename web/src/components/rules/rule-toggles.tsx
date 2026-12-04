"use client";

import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import type { Analysis, EnvelopeResult, EnvelopeRule } from "@/lib/engine";
import { useView } from "./view-context";

type Toggle = { rule: EnvelopeRule; label: string; note: string };

/** The rules that shape this plot's allowed space for one class, in the order they read best. */
function togglesFor(a: Analysis, e: EnvelopeResult): Toggle[] {
  const n = a.edges.length;
  const isRoad = (i: number) => a.edges[i].kind === "road";
  const anyRoad = a.edges.some((x) => x.kind === "road");
  const anyNeighbour = a.edges.some((x) => x.kind === "neighbour");
  // S-05 needs two road edges meeting at a corner (the engine also checks the angle and widths)
  const roadCorner = a.edges.some((_, i) => isRoad(i) && isRoad((i + 1) % n));
  const out: Toggle[] = [];
  if (anyRoad) out.push({ rule: "road_plane", label: "Road height limit", note: "Twice the distance across the road" });
  if (e.class !== "high") out.push({ rule: "height_cap", label: "Size class height", note: e.class === "low" ? "Up to 9 m" : "Under 23 m" });
  if (anyRoad) out.push({ rule: "road_setback", label: "Road setback", note: "Back from the road edge" });
  if (anyNeighbour) out.push({ rule: "neighbour_setback", label: "Neighbour setback", note: "Back from the neighbours" });
  if (roadCorner) out.push({ rule: "corner_cut", label: "Corner cut", note: "Where two roads meet" });
  return out;
}

const m = (v: number) => `${v.toLocaleString(undefined, { maximumFractionDigits: 1 })} m`;
const m2 = (v: number) => `${Math.round(v).toLocaleString()} m²`;

/** Switch rules off to see in 3D what each one takes away. Looking only, designs ignore it. */
export function RuleToggles({ analysis, env }: { analysis: Analysis; env: EnvelopeResult }) {
  const { off, setRule, explore } = useView();
  const rows = togglesFor(analysis, env);
  if (!rows.length) return null;
  const without = explore?.envelopes.find((x) => x.class === env.class) ?? null;
  const open = !!without?.limits.some((l) => l.source.kind === "no_limit");
  return (
    <section className="rule-toggles" aria-label="Rules in the allowed space">
      <p className="rule-toggles-head">Switch a rule off to see what it takes away</p>
      {rows.map((t) => (
        <div key={t.rule} className="site-row">
          <Label htmlFor={`rule-${t.rule}`} className="rule-toggle-label">
            {t.label}
            <span className="rules-note">{t.note}</span>
          </Label>
          <Switch id={`rule-${t.rule}`} size="sm" checked={!off.includes(t.rule)} onCheckedChange={(on) => setRule(t.rule, on)} />
        </div>
      ))}
      {without && (
        <p className="rules-note">
          {open ? `No height limit left, shown cut off at ${m(without.max_height)}` : `Without them up to ${m(without.max_height)}`}, {m2(without.footprint_area)} of ground
        </p>
      )}
      <p className="rules-note">Designs always follow every rule</p>
    </section>
  );
}
