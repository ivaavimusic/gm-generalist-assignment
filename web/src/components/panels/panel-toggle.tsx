"use client";

import { ChevronDownIcon } from "lucide-react";
import { CardHeader } from "@/components/ui/card";
import { CollapsibleTrigger } from "@/components/ui/collapsible";

/** The whole panel header folds or opens the panel. */
export function PanelHeader({ open, label, children }: { open: boolean; label: string; children: React.ReactNode }) {
  return (
    <CollapsibleTrigger nativeButton={false} render={<CardHeader />} aria-label={open ? `Fold ${label}` : `Open ${label}`}>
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
