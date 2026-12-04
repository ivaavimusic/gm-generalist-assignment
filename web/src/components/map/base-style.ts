import type { StyleSpecification } from "maplibre-gl";
import { BASE_STYLE_URL } from "./config";

/**
 * The OpenFreeMap Positron base map, recoloured to pure greys so it sits under the
 * black and white house style. Dark mode inverts the greys instead of loading a
 * second style, so layers added by other features survive a theme change.
 */

export type MapTheme = "light" | "dark";

type Rgba = [number, number, number, number];

function parseColor(s: string): Rgba | null {
  const t = s.trim().toLowerCase();
  let m = /^#([0-9a-f]{3,8})$/.exec(t);
  if (m) {
    let h = m[1];
    if (h.length === 3 || h.length === 4) h = [...h].map((c) => c + c).join("");
    if (h.length !== 6 && h.length !== 8) return null;
    const n = (i: number) => parseInt(h.slice(i, i + 2), 16);
    return [n(0), n(2), n(4), h.length === 8 ? n(6) / 255 : 1];
  }
  m = /^(rgba?|hsla?)\(([^)]*)\)$/.exec(t);
  if (!m) return null;
  const parts = m[2].split(/[\s,/]+/).filter(Boolean).map((p) => parseFloat(p));
  if (parts.length < 3 || parts.some(Number.isNaN)) return null;
  const a = parts[3] ?? 1;
  if (m[1].startsWith("rgb")) return [parts[0], parts[1], parts[2], a];
  const [hue, sat, light] = [parts[0], parts[1] / 100, parts[2] / 100];
  const k = (n: number) => (n + hue / 30) % 12;
  const f = (n: number) =>
    255 * (light - sat * Math.min(light, 1 - light) * Math.max(-1, Math.min(k(n) - 3, 9 - k(n), 1)));
  return [f(0), f(8), f(4), a];
}

function grey([r, g, b, a]: Rgba, theme: MapTheme): string {
  const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
  // Dark: invert, then squeeze into the dark token range (#0c0c0c to #ececec).
  const out = theme === "light" ? lum : 0.05 + (1 - lum) * 0.88;
  const v = Math.round(Math.min(1, Math.max(0, out)) * 255);
  return `rgba(${v},${v},${v},${+a.toFixed(3)})`;
}

/** Recolour every colour literal inside a paint value (plain or expression). */
export function recolour(value: unknown, theme: MapTheme): unknown {
  if (typeof value === "string") {
    const c = parseColor(value);
    return c ? grey(c, theme) : value;
  }
  if (Array.isArray(value)) return value.map((v) => recolour(v, theme));
  return value;
}

const HIDDEN_LAYERS = new Set(["building"]); // the BMA footprints replace it

/** Fetch the base style once. Returns null when it cannot be reached; the map then shows BMA data only. */
export async function loadBaseStyle(signal: AbortSignal): Promise<StyleSpecification | null> {
  try {
    const res = await fetch(BASE_STYLE_URL, { signal });
    if (!res.ok) return null;
    const style = (await res.json()) as StyleSpecification;
    style.layers = style.layers.filter((l) => !HIDDEN_LAYERS.has(l.id));
    return style;
  } catch {
    return null;
  }
}

/** Minimal style used when the base map is unreachable: a plain background. */
export function emptyStyle(): StyleSpecification {
  return {
    version: 8,
    sources: {},
    layers: [{ id: "background", type: "background", paint: { "background-color": "#f2f2f2" } }],
  };
}

/** A copy of the style with every paint colour turned to grey for the theme. */
/** Base map labels in English only (the tiles carry Thai and Latin names; the default shows both). */
const ENGLISH_LABEL = ["coalesce", ["get", "name:en"], ["get", "name_en"], ["get", "name:latin"], ["get", "name"]];

function englishLabels(l: StyleSpecification["layers"][number]) {
  if (l.type !== "symbol" || !l.layout || !("text-field" in l.layout)) return l;
  return { ...l, layout: { ...l.layout, "text-field": ENGLISH_LABEL } } as typeof l;
}

export function themedStyle(style: StyleSpecification, theme: MapTheme): StyleSpecification {
  return {
    ...style,
    layers: style.layers.map(englishLabels).map((l) =>
      "paint" in l && l.paint
        ? ({
            ...l,
            paint: Object.fromEntries(
              Object.entries(l.paint).map(([k, v]) => [k, k.endsWith("-color") ? recolour(v, theme) : v]),
            ),
          } as typeof l)
        : l,
    ),
  };
}

/** Paint keys holding colours, per base layer, so a theme change can restyle in place. */
export function colourPaints(style: StyleSpecification) {
  const out: { layer: string; prop: string; value: unknown }[] = [];
  for (const l of style.layers) {
    if (!("paint" in l) || !l.paint) continue;
    for (const [prop, value] of Object.entries(l.paint)) {
      if (prop.endsWith("-color")) out.push({ layer: l.id, prop, value });
    }
  }
  return out;
}
