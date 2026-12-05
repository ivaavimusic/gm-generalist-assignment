"use client";

import { LayersIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { useTheme } from "next-themes";
import { setZoneTint, TINT_OPACITY, tintColour } from "./layers";
import { useMap } from "./map-context";

/** The zones in the demo area, most floor area first (BMA city plan 2556). */
const ZONES = [
  { name: "Yor 10", far: 8 },
  { name: "Yor 9", far: 7 },
  { name: "Yor 7", far: 5 },
];

/** Shade each zone by how much floor area it allows, with a small legend. Off by default. */
export function ZoneTint() {
  const map = useMap();
  const [on, setOn] = useState(false);
  const theme = useTheme().resolvedTheme === "dark" ? "dark" : "light";
  useEffect(() => {
    if (map) setZoneTint(map, on);
  }, [map, on]);
  if (!map) return null;
  return (
    <>
      <div className="map-zones">
        <Button
          variant="outline"
          size="icon"
          aria-label={on ? "Hide zone shading" : "Shade zones by floor area"}
          aria-pressed={on}
          data-on={on || undefined}
          onClick={() => setOn((v) => !v)}
        >
          <LayersIcon />
        </Button>
      </div>
      {on && (
        <Card size="sm" className="zone-legend">
          <CardContent className="flex flex-col gap-1.5">
            <span className="zone-legend-title mono">Floor area limit</span>
            {ZONES.map((z) => (
              <span key={z.name} className="zone-legend-row">
                <span className="zone-legend-swatch" style={{ background: tintColour(z.far, theme), opacity: Math.min(1, TINT_OPACITY[theme] * 2.5) }} />
                {z.name}
                <span className="mono">FAR {z.far}</span>
              </span>
            ))}
          </CardContent>
        </Card>
      )}
    </>
  );
}
