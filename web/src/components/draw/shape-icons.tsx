import type { SVGProps } from "react";

/** Outline icons for the plot presets, drawn to match lucide (24 grid, 2 stroke). */
const base = { viewBox: "0 0 24 24", fill: "none", stroke: "currentColor", strokeWidth: 2, strokeLinejoin: "round" as const };

export function LShapeIcon(p: SVGProps<SVGSVGElement>) {
  return (
    <svg {...base} {...p} aria-hidden>
      <path d="M4 4h8v8h8v8H4z" />
    </svg>
  );
}

export function TrapezoidIcon(p: SVGProps<SVGSVGElement>) {
  return (
    <svg {...base} {...p} aria-hidden>
      <path d="M8 5h8l5 14H3z" />
    </svg>
  );
}
