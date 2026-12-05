"use client";

import { CheckIcon, ChevronDownIcon, XIcon } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Card, CardAction, CardContent, CardDescription, CardTitle } from "@/components/ui/card";
import { WheelGesturesPlugin } from "embla-carousel-wheel-gestures";
import { PanelChevron, PanelHeader, usePanelOpen } from "@/components/panels";
import { Carousel, CarouselContent, CarouselItem, type CarouselApi } from "@/components/ui/carousel";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/components/ui/collapsible";
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs";
import { useLiveAnalysisContext, usePlot } from "@/components/draw";
import type { BuildingType, Design, DesignResult } from "@/lib/engine";
import {
  BUILDING_TYPES,
  checksText,
  checkValues,
  designRows,
  far,
  floorsText,
  m,
  m2,
  officeCapped,
  sortedChecks,
  STRATEGIES,
  STRATEGY_LETTER,
  STRATEGY_NAME,
  TYPE_NAME,
} from "./design-data";
import { DesignFigure, figureBox, type FigureBox } from "./design-figure";
import { useDesigns } from "./designs-context";
import { activeSize, CLASS_LABEL } from "@/components/rules/rules-data";
import { useView } from "@/components/rules/view-context";
import type { HeightClass } from "@/lib/engine";

// sideways trackpad swipes scroll the cards (up and down still scrolls the panel)
const WHEEL = [WheelGesturesPlugin()];

type Fig = { plot: [number, number][]; box: FigureBox } | null;

/** Why a card cannot be picked: it does not fit, or it is built for another size than the one picked in Rules. */
function offSize(d: DesignResult, size: HeightClass | null) {
  return d.status === "fit" && size !== null && d.class !== size;
}

function DesignCard({ d, selected, onPick, fig, size }: { d: DesignResult; selected: boolean; onPick: () => void; fig: Fig; size: HeightClass | null }) {
  const other = offSize(d, size);
  return (
    <button type="button" className="design-card" aria-pressed={selected} onClick={onPick} disabled={d.status === "unfit" || other}>
      <span className="design-card-name">
        <span className="mono">{STRATEGY_LETTER[d.strategy]}</span>
        {STRATEGY_NAME[d.strategy]}
      </span>
      {d.status === "fit" && other && size ? (
        <>
          <span className="design-card-status">Not for {CLASS_LABEL[size]}</span>
          <span className="design-card-line">
            Built as {CLASS_LABEL[d.class]}, {m(d.height)}. Pick that size in Rules to see it
          </span>
        </>
      ) : d.status === "fit" ? (
        <>
          {fig && <DesignFigure d={d} plot={fig.plot} box={fig.box} />}
          <span className="design-card-line">
            {m(d.height)}, {floorsText(d.floors.length)}
          </span>
          <span className="design-card-line">
            {m2(d.gfa)}, FAR {far(d.far)}
          </span>
          {officeCapped(d) && <span className="design-card-line">Office limit for this zone</span>}
          <span className="design-card-checks" data-fail={d.failed > 0 || undefined}>
            {checksText(d)}
          </span>
        </>
      ) : (
        <>
          <span className="design-card-status">Does not fit</span>
          <span className="design-card-line">{d.reason.message}</span>
        </>
      )}
    </button>
  );
}

function Checklist({ d }: { d: Design }) {
  const [open, setOpen] = useState(d.failed > 0);
  return (
    <Collapsible open={open} onOpenChange={setOpen}>
      <CollapsibleTrigger render={<Button variant="ghost" size="sm" className="design-checklist-trigger" />}>
        <span>Checklist</span>
        <span className="design-checklist-count" data-fail={d.failed > 0 || undefined}>
          {d.failed > 0 ? `${d.failed} failing, ` : ""}
          {d.passed} of {d.passed + d.failed} pass
        </span>
        <ChevronDownIcon data-open={open || undefined} className="design-chevron" />
      </CollapsibleTrigger>
      <CollapsibleContent>
        <dl className="rules-list design-checks">
          {sortedChecks(d).map((c, i) => {
            const v = checkValues(c);
            return (
              <div key={`${c.id}-${c.edge ?? i}`} className="rules-row" data-fail={!c.pass || undefined}>
                <dt>{c.label}</dt>
                <dd className="rules-value design-check-value">
                  {c.pass ? <CheckIcon aria-label="Pass" /> : <XIcon aria-label="Fail" />}
                  {v.value}
                </dd>
                <dd className="rules-note">{c.pass ? "Pass" : "Fail"}, {v.limit}</dd>
                <dd className="rules-source mono">{c.source}</dd>
              </div>
            );
          })}
        </dl>
      </CollapsibleContent>
    </Collapsible>
  );
}

/** The three generated designs as a carousel; the picked one shows its numbers and checklist. */
export function DesignsPanel() {
  const { ring, buildingType, setBuildingType } = usePlot();
  const { input: liveInput, result: live } = useLiveAnalysisContext();
  const { result, busy, failed, selected, select, design, forInput } = useDesigns();
  const { sizePick: picked } = useView();
  const sizePick = activeSize(picked, live?.ok ? live : null);
  // a picked design that stops fitting, or is for another size than the one picked, is let go
  const stale = !!design && (design.status === "unfit" || offSize(design, sizePick));
  useEffect(() => {
    if (stale) select(null);
  }, [stale, select]);
  // numbers, plot and type of the input the shown designs were made from (a newer one may be running)
  const input = useMemo(() => (forInput ? { plot: forInput.plot, zone: forInput.zone } : liveInput), [forInput, liveInput]);
  const far = input?.zone.far ?? 0;
  const shownType = forInput?.building_type ?? buildingType;
  const [api, setApi] = useState<CarouselApi>();
  const [open, setOpen] = usePanelOpen("designs");

  // fade a side of the carousel only when there are more cards that way
  const [edges, setEdges] = useState({ prev: false, next: false });
  useEffect(() => {
    if (!api) return;
    const on = () => setEdges({ prev: api.canScrollPrev(), next: api.canScrollNext() });
    on();
    api.on("scroll", on).on("reInit", on).on("select", on);
    return () => {
      api.off("scroll", on).off("reInit", on).off("select", on);
    };
  }, [api]);

  // bring the picked card into view (phones show about two at a time)
  useEffect(() => {
    if (!api || !selected) return;
    api.scrollTo(STRATEGIES.indexOf(selected));
  }, [api, selected]);

  // the plot in the designs' local metres, and one scale for all the figures
  const fig = useMemo<Fig>(() => {
    if (!result?.ok || !input) return null;
    const { lon0, lat0, kx, ky } = result.frame;
    const plot = input.plot.map(([lon, lat]) => [(lon - lon0) * kx, (lat - lat0) * ky] as [number, number]);
    const box = figureBox(result.designs.filter((d): d is Design => d.status === "fit"), plot);
    return box ? { plot, box } : null;
  }, [result, input]);

  if (!ring) return null;
  if (result && !result.ok) return null; // the plot itself is not valid; the status line says why
  const list = result?.ok ? STRATEGIES.map((s) => result.designs.find((d) => d.strategy === s)).filter((d): d is DesignResult => !!d) : [];

  return (
    <Collapsible
      open={open}
      onOpenChange={setOpen}
      render={<Card size="sm" className="designs-panel floating-panel" data-busy={busy || undefined} />}
    >
      <PanelHeader open={open} label="designs" onOpenChange={setOpen}>
        <CardTitle>
          <span className="mono">Designs</span>
        </CardTitle>
        <CardDescription>
          {open
            ? "Three ways to build on this plot"
            : design?.status === "fit"
              ? `${TYPE_NAME[shownType]} · ${STRATEGY_LETTER[design.strategy]} ${STRATEGY_NAME[design.strategy]} · ${m(design.height)}`
              : `${TYPE_NAME[buildingType]} · ${list.length} designs, open to pick one`}
        </CardDescription>
        <CardAction className="flex items-center gap-1">
          <span className="designs-busy mono" aria-live="polite">
            {busy ? "Updating" : ""}
          </span>
          <PanelChevron open={open} />
        </CardAction>
      </PanelHeader>
      <CollapsibleContent render={<CardContent className="flex flex-col gap-3" />}>
        <Tabs value={buildingType} onValueChange={(v) => setBuildingType(v as BuildingType)}>
          <TabsList aria-label="Building type">
            {BUILDING_TYPES.map((t) => (
              <TabsTrigger key={t} value={t}>
                {TYPE_NAME[t]}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
        {failed && !result && <p className="text-sm text-destructive">Designs could not be worked out</p>}
        {!result && !failed && <p className="text-sm text-muted-foreground">Working out designs</p>}
        {list.length > 0 && (
          <Carousel setApi={setApi} opts={{ align: "start", containScroll: "trimSnaps" }} plugins={WHEEL} aria-label="Designs" data-fade-prev={edges.prev || undefined} data-fade-next={edges.next || undefined}>
            <CarouselContent className="-ml-2">
              {list.map((d) => (
                <CarouselItem key={d.strategy} className="basis-[46%] pl-2">
                  <DesignCard d={d} fig={fig} size={sizePick} selected={selected === d.strategy} onPick={() => select(selected === d.strategy ? null : d.strategy)} />
                </CarouselItem>
              ))}
            </CarouselContent>
          </Carousel>
        )}
        {list.length > 0 && !design && (
          <p className="text-xs text-muted-foreground">
            {list.some((d) => d.status === "fit" && !offSize(d, sizePick))
              ? "Pick a design to place it on the plot"
              : sizePick && list.some((d) => d.status === "fit")
                ? `No design is built for ${CLASS_LABEL[sizePick]} here. Pick another size in Rules`
                : "No design fits this plot"}
          </p>
        )}
        {design?.status === "fit" && (
          <>
            <dl className="rules-list">
              {designRows(design, far).map((r) => (
                <div key={r.label} className="rules-row">
                  <dt>{r.label}</dt>
                  <dd className="rules-value">
                    {r.estimated && <Badge variant="outline">Estimated</Badge>}
                    {r.value}
                  </dd>
                  {r.note && <dd className="rules-note">{r.note}</dd>}
                </div>
              ))}
            </dl>
            <Checklist key={design.strategy} d={design} />
          </>
        )}
      </CollapsibleContent>
    </Collapsible>
  );
}
