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
import { ruleRows } from "@/components/rules/rules-data";
import { roadLabel } from "@/components/site/site-overlay";
import { fmtWidth } from "@/components/site/site-data";
import { zoneCodeEn } from "@/lib/road-names";
import type { LonLat } from "@/lib/engine";
import { captureMap, captureTopView, download, stamp } from "./capture";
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

/** Top right: save the current view as an image, or download a PDF report of the plot and the chosen design. */
export function ShareMenu() {
  const map = useMap();
  const { ring, buildingType } = usePlot();
  const { result, input, site } = useLiveAnalysisContext();
  const { result: designs, design } = useDesigns();
  const { heightClass } = useView();
  const [busy, setBusy] = useState(false);
  const canReport = !!ring && !!result?.ok && !!input;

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
    if (!map || !ring || !result?.ok || !input) return;
    setBusy(true);
    const id = toast.loading("Preparing the report");
    try {
      const view3d = await captureMap(map);
      const topView = await captureTopView(map, ring as LonLat[]);

      const available = result.envelopes.map((e) => e.class);
      const cls = heightClass && available.includes(heightClass) ? heightClass : defaultClass(result);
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

      const fit = designs?.ok ? designs.designs.filter((d) => d.status === "fit") : [];
      const pick = design?.status === "fit" ? design : fit[0];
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
        noDesign: "No design fits this plot under every rule.",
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
        <DropdownMenuTrigger render={<Button variant="outline" size="sm" aria-label="Share" />}>
          <Share2Icon />
          <span className="map-share-label">Share</span>
        </DropdownMenuTrigger>
        <DropdownMenuContent align="end" className="min-w-52">
          <DropdownMenuItem onClick={saveImage} disabled={!map}>
            <CameraIcon />
            Save image
          </DropdownMenuItem>
          <DropdownMenuItem onClick={report} disabled={!canReport || busy}>
            <FileDownIcon />
            {canReport ? "Download report" : "Download report, draw a plot first"}
          </DropdownMenuItem>
        </DropdownMenuContent>
      </DropdownMenu>
    </div>
  );
}
