"use client";

import { useSyncExternalStore } from "react";
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from "@/components/ui/dialog";
import { Kbd } from "@/components/ui/kbd";

const noop = () => () => {};
const isMac = () => /Mac|iPhone|iPad/.test(navigator.platform || navigator.userAgent);

let open = false;
const listeners = new Set<() => void>();
const subscribe = (cb: () => void) => {
  listeners.add(cb);
  return () => {
    listeners.delete(cb);
  };
};
const set = (v: boolean) => {
  open = v;
  listeners.forEach((cb) => cb());
};
/** Open the controls dialog (the ? in the tool rail). */
export const openControls = () => set(true);

type Row = { what: string; how: React.ReactNode };

function Section({ title, rows }: { title: string; rows: Row[] }) {
  return (
    <section className="controls-section">
      <h3>{title}</h3>
      <dl className="controls-list">
        {rows.map((r) => (
          <div key={r.what} className="controls-row">
            <dt>{r.what}</dt>
            <dd>{r.how}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}

/** Every control in one place: moving the map, the plot tools and the keys. */
export function ControlsDialog() {
  const isOpen = useSyncExternalStore(subscribe, () => open, () => false);
  const mac = useSyncExternalStore(noop, isMac, () => true);
  const mod = mac ? "⌘" : "Ctrl";
  return (
    <Dialog open={isOpen} onOpenChange={set}>
      <DialogContent className="controls-dialog">
        <DialogHeader>
          <DialogTitle>Controls</DialogTitle>
          <DialogDescription>How to move around the map and shape a plot</DialogDescription>
        </DialogHeader>
        <Section
          title="Map"
          rows={[
            { what: "Move", how: "Drag the map" },
            { what: "Tilt and turn", how: (<><Kbd>{mod}</Kbd> drag, or right drag</>) },
            { what: "Zoom", how: (<><Kbd>Scroll</Kbd> or pinch</>) },
            { what: "Touch", how: "Two fingers to tilt, turn and zoom" },
            { what: "North up, 3D or top view", how: "Compass and the buttons on the right" },
            { what: "Shade zones by floor area", how: "Layers button on the right, again to hide" },
          ]}
        />
        <Section
          title="Plot"
          rows={[
            { what: "Draw", how: "Pen, click each corner, click the first to finish" },
            { what: "Quick start", how: "Rectangle, L shape or trapezoid in the tool rail" },
            { what: "Select", how: "Click the plot or its building" },
            { what: "Move, resize, turn", how: "Drag inside, the side handles, or just outside a corner" },
            { what: "Exact size", how: (<>Type W, D and Angle, or drag their <Kbd>↔</Kbd></>) },
            { what: "Road details", how: "Click a road name beside the plot" },
          ]}
        />
        <Section
          title="Keys"
          rows={[
            { what: "Undo", how: <Kbd>{mod} Z</Kbd> },
            { what: "Redo", how: (<><Kbd>{mod} Shift Z</Kbd></>) },
            { what: "Delete plot or corner", how: <Kbd>Delete</Kbd> },
            { what: "Let go of the plot", how: <Kbd>Esc</Kbd> },
          ]}
        />
      </DialogContent>
    </Dialog>
  );
}
