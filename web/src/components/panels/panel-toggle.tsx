"use client";

import { ChevronDownIcon } from "lucide-react";
import { useRef } from "react";
import { CardHeader } from "@/components/ui/card";
import { CollapsibleTrigger } from "@/components/ui/collapsible";

const SWIPE = 40;

/** The whole panel header folds or opens the panel. On touch screens a swipe down on it folds the panel
 * and a swipe up opens it, like a bottom sheet. */
export function PanelHeader({
  open,
  label,
  onOpenChange,
  children,
}: {
  open: boolean;
  label: string;
  onOpenChange?: (open: boolean) => void;
  children: React.ReactNode;
}) {
  const startY = useRef<number | null>(null);
  const swiped = useRef(0);
  return (
    <CollapsibleTrigger
      nativeButton={false}
      render={<CardHeader />}
      aria-label={open ? `Fold ${label}` : `Open ${label}`}
      onTouchStart={(e) => {
        startY.current = e.touches.length === 1 ? e.touches[0].clientY : null;
      }}
      onTouchEnd={(e) => {
        const from = startY.current;
        startY.current = null;
        if (from === null || !onOpenChange) return;
        const dy = e.changedTouches[0].clientY - from;
        const fold = dy > SWIPE && open;
        const unfold = dy < -SWIPE && !open;
        if (!fold && !unfold) return;
        swiped.current = Date.now();
        onOpenChange(unfold);
      }}
      onClick={(e) => {
        // a swipe can end in a click on some browsers; it must not toggle the panel back
        if (Date.now() - swiped.current < 500) e.preventBaseUIHandler();
      }}
    >
      {children}
    </CollapsibleTrigger>
  );
}

/** Chevron at the end of a panel header, turned when open. */
export function PanelChevron({ open }: { open: boolean }) {
  return (
    <span className="panel-toggle" data-open={open || undefined} aria-hidden>
      <ChevronDownIcon className="size-4" />
    </span>
  );
}
