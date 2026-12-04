import type { EngineResult } from "@/lib/engine";

/** Plain-language status for the current plot. No colons, no em dashes. */
export function plotMessage(result: EngineResult | null): { tone: "ok" | "warn" | "error"; text: string } | null {
  if (!result) return null;
  if (result.ok) {
    const empty = result.warnings.some((w) => w.code === "empty_envelope");
    if (result.envelopes.every((e) => e.footprint_area <= 0)) {
      return { tone: "warn", text: "Setbacks leave no buildable area on this plot" };
    }
    if (empty) return { tone: "warn", text: "Some building sizes do not fit after setbacks" };
    return { tone: "ok", text: `${Math.round(result.plot.area).toLocaleString()} m² plot` };
  }
  const e = result.error;
  switch (e.code) {
    case "too_few_corners":
      return { tone: "error", text: "A plot needs at least three corners" };
    case "too_many_corners":
      return { tone: "error", text: `Use at most ${e.max} corners` };
    case "self_intersecting":
      return { tone: "error", text: "The outline crosses itself" };
    case "too_small":
      return { tone: "error", text: `Plot is ${Math.round(e.area)} m², the minimum is ${e.min} m²` };
    case "short_edge":
      return { tone: "error", text: "Two corners are almost on top of each other" };
    case "outside_area":
      return { tone: "error", text: "Keep the plot inside Thonglor and Ekkamai" };
    default:
      return { tone: "error", text: "This plot could not be checked" };
  }
}
