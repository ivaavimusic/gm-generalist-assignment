"use client";

import { useTheme } from "next-themes";
import { useEffect, useState } from "react";
import type { Look, MeshStyle } from "./types";

/** Scene colours, read from the `--scene-*` tokens in globals.css so the look is set in one place. */
export type ScenePalette = { dark: boolean; ink: string; solid: string; accent: string };

const FALLBACK: ScenePalette = { dark: false, ink: "#0a0a0a", solid: "#fafafa", accent: "#2f6bff" };

function readPalette(): ScenePalette {
  const root = document.documentElement;
  const css = getComputedStyle(root);
  const v = (name: string, d: string) => css.getPropertyValue(name).trim() || d;
  return {
    dark: root.classList.contains("dark"),
    ink: v("--scene-ink", FALLBACK.ink),
    solid: v("--scene-solid", FALLBACK.solid),
    accent: v("--scene-accent", FALLBACK.accent),
  };
}

/** Follows light and dark mode. */
export function useScenePalette(): ScenePalette {
  const { resolvedTheme } = useTheme();
  const [palette, setPalette] = useState<ScenePalette>(FALLBACK);
  useEffect(() => {
    // next-themes sets the class in its own effect; read after it has landed
    const raf = requestAnimationFrame(() => setPalette(readPalette()));
    return () => cancelAnimationFrame(raf);
  }, [resolvedTheme]);
  return palette;
}

/** Default style for a look in the current palette. */
export function styleFor(look: Look, p: ScenePalette): MeshStyle {
  if (look === "solid") {
    return {
      look,
      color: p.solid,
      accent: p.accent,
      edgeColor: p.ink,
      roofOpacity: 1,
      wallOpacity: 1,
      highlightOpacity: 1,
      edgeOpacity: p.dark ? 0.35 : 0.45,
      contrast: 0.3,
      order: 0,
    };
  }
  return {
    look,
    color: p.ink,
    accent: p.accent,
    edgeColor: p.ink,
    roofOpacity: p.dark ? 0.22 : 0.2,
    wallOpacity: p.dark ? 0.13 : 0.11,
    highlightOpacity: 0.4,
    edgeOpacity: p.dark ? 0.75 : 0.85,
    contrast: 0.55,
    order: 1,
  };
}
