"use client";

import { createContext, useContext, useState, type ReactNode } from "react";
import type { HeightClass } from "@/lib/engine";

/** What the user is looking at: which building size class (shared by the rules panel and the 3D view). */
type View = { heightClass: HeightClass | null; setHeightClass: (c: HeightClass | null) => void };

const ViewContext = createContext<View | null>(null);

export function ViewProvider({ children }: { children: ReactNode }) {
  // null = follow the largest class the plot allows
  const [heightClass, setHeightClass] = useState<HeightClass | null>(null);
  return <ViewContext.Provider value={{ heightClass, setHeightClass }}>{children}</ViewContext.Provider>;
}

export function useView() {
  const ctx = useContext(ViewContext);
  if (!ctx) throw new Error("useView must be used inside <ViewProvider>");
  return ctx;
}
