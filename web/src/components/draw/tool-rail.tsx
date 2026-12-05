"use client";

import { CircleHelpIcon, MousePointer2Icon, PenLineIcon, Redo2Icon, ShapesIcon, SquareIcon, Trash2Icon, Undo2Icon } from "lucide-react";
import type { ReactNode } from "react";
import { Button } from "@/components/ui/button";
import { DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger } from "@/components/ui/dropdown-menu";
import { PHONE_QUERY, useMedia } from "@/lib/use-media";
import { ThemeToggle } from "@/components/theme";
import { openControls } from "@/components/map";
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

const SHAPES = [
  { id: "rectangle", label: "Rectangle", icon: <SquareIcon /> },
  { id: "l-shape", label: "L shape", icon: <LShapeIcon /> },
  { id: "trapezoid", label: "Trapezoid", icon: <TrapezoidIcon /> },
] as const;

/**
 * Left tool rail: icons only, labels slide out on hover or keyboard focus. On phones it is a short
 * column (like TradingView): the three shapes fold into one menu, and undo, redo and delete live in
 * the bar under the selected plot.
 */
export function ToolRail({ d }: { d: Drawing }) {
  const phone = useMedia(PHONE_QUERY);
  const select = <Tool label="Select and edit" icon={<MousePointer2Icon />} active={d.mode === "edit"} disabled={!d.hasPlot} onClick={d.edit} />;
  const pen = <Tool label="Draw a plot" icon={<PenLineIcon />} active={d.mode === "draw"} disabled={!d.ready} onClick={d.startPen} />;
  const help = <Tool label="Controls" icon={<CircleHelpIcon />} onClick={openControls} />;
  if (phone) {
    return (
      <nav className="tool-rail" aria-label="Plot tools">
        {select}
        {pen}
        <DropdownMenu>
          <DropdownMenuTrigger render={<Button variant="ghost" className="rail-tool" aria-label="Shapes" disabled={!d.ready} />}>
            <ShapesIcon />
          </DropdownMenuTrigger>
          <DropdownMenuContent side="right" align="start" sideOffset={10}>
            {SHAPES.map((s) => (
              <DropdownMenuItem key={s.id} onClick={() => d.placePreset(s.id)}>
                {s.icon}
                {s.label}
              </DropdownMenuItem>
            ))}
          </DropdownMenuContent>
        </DropdownMenu>
        <div className="rail-sep" />
        {help}
        <ThemeToggle />
      </nav>
    );
  }
  return (
    <nav className="tool-rail" aria-label="Plot tools">
      {select}
      {pen}
      <div className="rail-sep" />
      <Tool label="Rectangle" icon={<SquareIcon />} disabled={!d.ready} onClick={() => d.placePreset("rectangle")} />
      <Tool label="L shape" icon={<LShapeIcon />} disabled={!d.ready} onClick={() => d.placePreset("l-shape")} />
      <Tool label="Trapezoid" icon={<TrapezoidIcon />} disabled={!d.ready} onClick={() => d.placePreset("trapezoid")} />
      <div className="rail-sep" />
      <Tool label="Clear plot" icon={<Trash2Icon />} disabled={!d.hasPlot} onClick={d.clear} />
      <Tool label="Undo" icon={<Undo2Icon />} disabled={!d.history.canUndo} onClick={d.history.undo} />
      <Tool label="Redo" icon={<Redo2Icon />} disabled={!d.history.canRedo} onClick={d.history.redo} />
      <div className="rail-sep" />
      {help}
      <ThemeToggle />
    </nav>
  );
}
