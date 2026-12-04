"use client";

import { ChevronDownIcon } from "lucide-react";
import { Button } from "@/components/ui/button";
import { CollapsibleTrigger } from "@/components/ui/collapsible";

/** Fold or unfold button for a floating panel header. */
export function PanelToggle({ open, label }: { open: boolean; label: string }) {
  return (
    <CollapsibleTrigger
      render={
        <Button variant="ghost" size="icon-sm" className="panel-toggle" aria-label={open ? `Fold ${label}` : `Open ${label}`} data-open={open || undefined} />
      }
    >
      <ChevronDownIcon />
    </CollapsibleTrigger>
  );
}
