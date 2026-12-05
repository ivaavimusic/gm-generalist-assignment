"use client";

import { CircleHelpIcon, MousePointer2Icon, PenLineIcon, Redo2Icon, SquareIcon, Trash2Icon, Undo2Icon } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { ThemeToggle } from "@/components/theme";
import { showMapHints } from "@/components/map";
import { LShapeIcon, TrapezoidIcon } from "./shape-icons";
import type { usePlotDrawing } from "./use-plot-drawing";

type Drawing = ReturnType<typeof usePlotDrawing>;

function Tool({ label, icon, active, disabled, onClick, className }: { label: string; icon: ReactNode; active?: boolean; disabled?: boolean; onClick: () => void; className?: string }) {
  return (
    <Button
      variant={active ? "default" : "ghost"}
      className={className ? `rail-tool ${className}` : "rail-tool"}
      aria-label={label}
      aria-pressed={active}
      disabled={disabled}
      onClick={onClick}
    >
      {icon}
      <span className="rail-label">{label}</span>
    </Button>
  );
}

/** Left tool rail: icons only, labels slide out on hover or keyboard focus. */
export function ToolRail({ d }: { d: Drawing }) {
  return (
    <nav className="tool-rail" aria-label="Plot tools">
      <Tool label="Select and edit" icon={<MousePointer2Icon />} active={d.mode === "edit"} disabled={!d.hasPlot} onClick={d.edit} />
      <Tool label="Draw a plot" icon={<PenLineIcon />} active={d.mode === "draw"} disabled={!d.ready} onClick={d.startPen} />
      <div className="rail-sep" />
      <Tool label="Rectangle" icon={<SquareIcon />} disabled={!d.ready} onClick={() => d.placePreset("rectangle")} />
      <Tool label="L shape" icon={<LShapeIcon />} disabled={!d.ready} onClick={() => d.placePreset("l-shape")} />
      <Tool label="Trapezoid" icon={<TrapezoidIcon />} disabled={!d.ready} onClick={() => d.placePreset("trapezoid")} />
      <div className="rail-sep" />
      <Tool label="Clear plot" icon={<Trash2Icon />} disabled={!d.hasPlot} onClick={d.clear} />
      <Tool label="Undo" icon={<Undo2Icon />} disabled={!d.history.canUndo} onClick={d.history.undo} />
      <Tool label="Redo" icon={<Redo2Icon />} disabled={!d.history.canRedo} onClick={d.history.redo} />
      <div className="rail-sep" />
      <Tool label="Map controls" icon={<CircleHelpIcon />} onClick={showMapHints} className="rail-hints" />
      <ThemeToggle />
    </nav>
  );
}
