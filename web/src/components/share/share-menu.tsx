"use client";

import { CameraIcon, FileDownIcon, Share2Icon } from "lucide-react";
import { useState } from "react";
import { toast } from "sonner";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { useLiveAnalysisContext, usePlot } from "@/components/draw";
import { siteMessages } from "@/components/draw/messages";
import { useMap } from "@/components/map";
import { useDesigns } from "@/components/designs";
import { checkValues, checksText, designRows, m, sortedChecks, STRATEGY_LETTER, STRATEGY_NAME, TYPE_NAME } from "@/components/designs/design-data";
import { CLASS_LABEL, defaultClass, useView } from "@/components/rules";
import { activeSize, ruleRows } from "@/components/rules/rules-data";
import { ISO_VIEW, TOP_VIEW } from "@/components/map/base-map";
import { roadLabel } from "@/components/site/site-overlay";
import { fmtWidth } from "@/components/site/site-data";
import { zoneCodeEn } from "@/lib/road-names";
import type { LonLat } from "@/lib/engine";
import { captureMap, captureViews, download, stamp } from "./capture";
import { buildReport, type ReportData, type ReportRow } from "./report";

/** A short white flash over the map, like a camera shutter. */
function flash() {
  const el = document.querySelector(".map-panel");
  if (!el) return;
  el.classList.remove("map-flash");
  void (el as HTMLElement).offsetWidth;
  el.classList.add("map-flash");
  setTimeout(() => el.classList.remove("map-flash"), 500);
}

/** Right column, under the 3D or top view switch: save the current view as an image, or download a PDF report of the plot and the chosen design. */
export function ShareMenu() {
  const map = useMap();
  const { ring, buildingType } = usePlot();
  const { result, input, site, fresh } = useLiveAnalysisContext();
  const { result: designs, design, fresh: designsFresh, failed: designsFailed } = useDesigns();
  const { heightClass, sizePick } = useView();
  const [busy, setBusy] = useState(false);
  const ready = !!ring && !!result?.ok && !!input;
  // only once the rules and designs on screen are for this exact plot, so the report never mixes two
  const canReport = ready && fresh && (designsFresh || designsFailed);

  const saveImage = async () => {
    if (!map) return;
    const url = await captureMap(map);
    flash();
    const name = `plot-view-${stamp()}.png`;
    toast("View captured", {
      description: "The map and the 3D shapes, as on screen",
      action: { label: "Save", onClick: () => download(url, name) },
      duration: 10_000,
    });
  };

  const report = async () => {
    if (!map || !ring || !result?.ok || !input || !canReport) return;
    setBusy(true);
    const id = toast.loading("Preparing the report");
    try {
      const { view3d, topView } = await captureViews(map, ring as LonLat[], ISO_VIEW, TOP_VIEW);

      // the design: the picked one, else the first that fits the size picked in Rules (any size if none was picked)
      const size = activeSize(sizePick, result);
      const fit = designsFresh && designs?.ok ? designs.designs.filter((d) => d.status === "fit") : [];
      const pick = design?.status === "fit" ? design : fit.find((d) => d.status === "fit" && (!size || d.class === size));
      const available = result.envelopes.map((e) => e.class);
      const wanted = pick?.status === "fit" ? pick.class : heightClass;
      const cls = wanted && available.includes(wanted) ? wanted : defaultClass(result);
      const env = result.envelopes.find((e) => e.class === cls) ?? result.envelopes[0];
      const [lon, lat] = ring.reduce((a, p) => [a[0] + p[0] / ring.length, a[1] + p[1] / ring.length], [0, 0]);
      const zone = zoneCodeEn(site?.ok && site.site.zone && input.zone_detected ? site.site.zone.subzone : input.zone.code);
      const roads = input.edges
        .map((e, i) => (e.kind === "road" ? `${roadLabel(input, i)} ${fmtWidth(e.width)}` : null))
        .filter((x, i, all): x is string => !!x && all.indexOf(x) === i);
      const siteRows: ReportRow[] = [
        { label: "Plot area", value: `${Math.round(result.plot.area).toLocaleString("en-US")} m²`, note: `${ring.length} corners` },
        { label: "Zone", value: `${zone} · FAR ${input.zone.far}`, source: "City plan 2556" },
        { label: "Roads", value: roads.length ? roads.join(", ") : "None", note: "Name and width" },
        { label: "Building type", value: TYPE_NAME[buildingType] },
        { label: "Location", value: `${lat.toFixed(5)}, ${lon.toFixed(5)}`, note: "Centre of the plot" },
      ];
      const rules: ReportRow[] = env ? ruleRows(result, env, input, site).map((r) => ({ ...r })) : [];

      const data: ReportData = {
        date: new Date(),
        view3d,
        topView,
        site: siteRows,
        sizeClass: env ? `${CLASS_LABEL[env.class]}, up to ${m(env.max_height)}` : "",
        rules,
        warnings: siteMessages(site, input),
        design:
          pick && pick.status === "fit"
            ? {
                title: `${TYPE_NAME[pick.building_type]} ${STRATEGY_LETTER[pick.strategy]}, ${STRATEGY_NAME[pick.strategy]}`,
                summary: `${m(pick.height)} tall, ${pick.floors.length} floors, ${checksText(pick)} passed.${design?.status === "fit" ? "" : " The first design that fits, as none was picked."}`,
                rows: designRows(pick, input.zone.far),
                checks: sortedChecks(pick).map((c) => ({ pass: c.pass, label: c.label, ...checkValues(c), source: c.source })),
              }
            : null,
        noDesign: !designsFresh
          ? "Designs could not be worked out for this plot."
          : size && fit.length
            ? `No design is built for ${CLASS_LABEL[size]} on this plot.`
            : "No design fits this plot under every rule.",
      };
      const blob = await buildReport(data);
      download(blob, `plot-report-${stamp()}.pdf`);
      toast.success("Report downloaded", { id, description: "PDF with the views, rules, design and checklist" });
    } catch {
      toast.error("The report could not be made", { id, description: "Try again in a moment" });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="map-share">
      <DropdownMenu>
        <DropdownMenuTrigger render={<Button variant="outline" size="icon" aria-label="Share" title="Share" />}>
          <Share2Icon />
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="min-w-52">
          <DropdownMenuItem onClick={saveImage} disabled={!map}>
            <CameraIcon />
            Save image
          </DropdownMenuItem>
          <DropdownMenuItem onClick={report} disabled={!canReport || busy}>
            <FileDownIcon />
            {canReport ? "Download report" : ready ? "Download report, updating" : "Download report, draw a plot first"}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}
