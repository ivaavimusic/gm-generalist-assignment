"use client";

import { BoxIcon, SquareIcon } from "lucide-react";
import { useEffect, useState } from "react";
import { Button } from "@/components/ui/button";
import { ISO_VIEW, TOP_VIEW } from "./base-map";
import { useMap } from "./map-context";

/** 3D (isometric) and top view switch, under the zoom buttons on the right. */
export function ViewToggle() {
  const map = useMap();
  const [flat, setFlat] = useState(false);
  useEffect(() => {
    if (!map) return;
    const on = () => setFlat(map.getPitch() < 5);
    map.on("pitchend", on);
    return () => {
      map.off("pitchend", on);
    };
  }, [map]);
  if (!map) return null;
  const go = () => {
    const v = flat ? ISO_VIEW : TOP_VIEW;
    map.setVerticalFieldOfView(v.fov);
    map.easeTo({ pitch: v.pitch, bearing: v.bearing, duration: 700 });
  };
  return (
    <div className="map-view-toggle">
      <Button variant="outline" size="icon" aria-label={flat ? "3D view" : "Top view"} onClick={go}>
        {flat ? <BoxIcon /> : <SquareIcon />}
      </Button>
    </div>
  );
}
