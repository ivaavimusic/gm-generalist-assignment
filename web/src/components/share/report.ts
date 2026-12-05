import { imageSize } from "./capture";

export type ReportRow = { label: string; value: string; note?: string; source?: string; estimated?: boolean };
export type ReportCheck = { pass: boolean; label: string; value: string; limit: string; source: string };

export type ReportData = {
  date: Date;
  view3d: string;
  topView: string;
  site: ReportRow[];
  sizeClass: string;
  rules: ReportRow[];
  design: { title: string; rows: ReportRow[]; checks: ReportCheck[]; summary: string } | null;
  noDesign?: string;
  warnings: string[];
};

// the built-in PDF fonts cover Latin-1 only; anything else (Thai) is dropped rather than printed as garbage
const latin = (s: string) =>
  s
    .replace(/[–—]/g, "-")
    .replace(/[‘’]/g, "'")
    .replace(/[“”]/g, '"')
    .replace(/[^\u0000-ÿ]/g, "")
    .replace(/\s+/g, " ")
    .trim();

const INK: [number, number, number] = [20, 20, 20];
const MUTED: [number, number, number] = [110, 110, 110];
const LINE: [number, number, number] = [225, 225, 225];
const BRAND: [number, number, number] = [34, 79, 44];
const FAIL: [number, number, number] = [190, 40, 40];

/** The plot report as a PDF: views, site, rules with sources, the chosen design and its checklist. */
export async function buildReport(r: ReportData): Promise<Blob> {
  const { jsPDF } = await import("jspdf");
  const doc = new jsPDF({ unit: "mm", format: "a4" });
  const W = 210;
  const H = 297;
  const M = 16;
  const CW = W - M * 2;
  let y = M;

  const text = (s: string, x: number, yy: number, o: { size?: number; bold?: boolean; color?: [number, number, number]; align?: "left" | "right" | "center"; maxW?: number } = {}) => {
    doc.setFont("helvetica", o.bold ? "bold" : "normal");
    doc.setFontSize(o.size ?? 9);
    doc.setTextColor(...(o.color ?? INK));
    const lines = o.maxW ? (doc.splitTextToSize(latin(s), o.maxW) as string[]) : [latin(s)];
    doc.text(lines, x, yy, { align: o.align ?? "left", baseline: "top" });
    return lines.length * (o.size ?? 9) * 0.3528 * 1.25;
  };
  const rule = (yy: number) => {
    doc.setDrawColor(...LINE);
    doc.setLineWidth(0.2);
    doc.line(M, yy, W - M, yy);
  };
  const room = (need: number) => {
    if (y + need > H - 20) {
      doc.addPage();
      y = M;
    }
  };
  // a heading never sits alone at the foot of a page: keep room for it and the first rows under it
  const heading = (s: string, keep = 16) => {
    room(keep);
    y += 4;
    text(s.toUpperCase(), M, y, { size: 8, bold: true, color: MUTED });
    y += 5;
    rule(y);
    y += 2;
  };
  const table = (rows: ReportRow[]) => {
    for (const row of rows) {
      room(14);
      // each column may wrap; the row is as tall as its tallest column
      let left = text(row.label, M, y + 1.4, { size: 9.5, maxW: CW * 0.5 });
      if (row.note) left += 0.6 + text(row.note, M, y + 1.4 + left + 0.6, { size: 7.5, color: MUTED, maxW: CW * 0.5 });
      const val = row.estimated ? `${row.value}  (estimated)` : row.value;
      const mid = text(val, M + CW * 0.52, y + 1.4, { size: 9.5, bold: true, maxW: CW * 0.28 });
      const right = row.source ? text(row.source, W - M, y + 1.4, { size: 7.5, color: MUTED, align: "right", maxW: CW * 0.18 }) : 0;
      y += Math.max(left, mid, right) + 3.6;
      rule(y);
    }
  };

  // header: the mark, the title, the date
  doc.setFillColor(...BRAND);
  const mark = (x: number, yy: number, s: number) => {
    // the General Machines mark as three blocks (corners square at this size)
    doc.rect(x, yy, 338 * s, 483 * s, "F");
    doc.setFillColor(255, 255, 255);
    doc.rect(x + 128 * s, yy + 150 * s, 210 * s, 155 * s, "F");
    doc.setFillColor(...BRAND);
    doc.rect(x + 338 * s, yy + 150 * s, 142 * s, 155 * s, "F");
    doc.rect(x + 480 * s, yy + 305 * s, 290 * s, 178 * s, "F");
    doc.rect(x + 625 * s, yy + 150 * s, 145 * s, 155 * s, "F");
  };
  mark(M, y + 0.5, 0.0135);
  text("Plot feasibility report", M + 14, y, { size: 15, bold: true });
  text(`Thonglor and Ekkamai, Bangkok · ${r.date.toLocaleString("en-GB", { dateStyle: "long", timeStyle: "short" })}`, M + 14, y + 7, { size: 8.5, color: MUTED });
  text("Indicative only", W - M, y + 1, { size: 8.5, bold: true, color: MUTED, align: "right" });
  y += 16;

  // the two views side by side
  const gap = 4;
  const iw = (CW - gap) / 2;
  const [a, b] = await Promise.all([imageSize(r.view3d), imageSize(r.topView)]);
  const ih = Math.min(iw * (a.h / a.w), iw * (b.h / b.w), 70);
  const place = (src: string, x: number, label: string) => {
    doc.addImage(src, "PNG", x, y, iw, ih, undefined, "FAST");
    doc.setDrawColor(...LINE);
    doc.rect(x, y, iw, ih);
    text(label, x, y + ih + 1.5, { size: 7.5, color: MUTED });
  };
  place(r.view3d, M, "3D view");
  place(r.topView, M + iw + gap, "From above, north up");
  y += ih + 7;

  heading("Site");
  table(r.site);

  if (r.warnings.length) {
    room(6 + r.warnings.length * 5);
    y += 2;
    for (const w of r.warnings) y += text(`· ${w}`, M, y, { size: 8, color: MUTED, maxW: CW }) + 0.6;
  }

  heading(`Rules · ${r.sizeClass}`);
  table(r.rules);

  if (r.design) {
    heading(`Design · ${r.design.title}`, 40);
    room(8);
    y += text(r.design.summary, M, y + 1, { size: 9, color: MUTED, maxW: CW }) + 2;
    table(r.design.rows);

    heading("Checklist", 30);
    for (const c of r.design.checks) {
      room(14);
      doc.setFillColor(...(c.pass ? BRAND : FAIL));
      doc.roundedRect(M, y + 1.2, 11, 4.4, 1, 1, "F");
      text(c.pass ? "PASS" : "FAIL", M + 5.5, y + 1.75, { size: 6.5, bold: true, color: [255, 255, 255], align: "center" });
      const hl = text(c.label, M + 14, y + 1.4, { size: 9, maxW: CW * 0.45 });
      const hv = text(`${c.value}, ${c.limit}`, M + CW * 0.6, y + 1.4, { size: 8.5, bold: true, maxW: CW * 0.24 });
      const hs = text(c.source, W - M, y + 1.4, { size: 7.5, color: MUTED, align: "right", maxW: CW * 0.14 });
      y += Math.max(hl, hv, hs, 4.4) + 3.6;
      rule(y);
    }
  } else if (r.noDesign) {
    heading("Design");
    y += text(r.noDesign, M, y + 1, { size: 9, color: MUTED, maxW: CW });
  }

  // footer on every page
  const pages = doc.getNumberOfPages();
  for (let i = 1; i <= pages; i++) {
    doc.setPage(i);
    rule(H - 14);
    text(
      "Indicative only, not legal, planning or professional advice. Check with the BMA and a licensed architect before buying or building. Data: BMA city plan, road centrelines and building survey 2569. Base map: OpenFreeMap, OpenStreetMap contributors.",
      M,
      H - 12.5,
      { size: 6.5, color: MUTED, maxW: CW - 18 },
    );
    text(`${i} of ${pages}`, W - M, H - 12.5, { size: 6.5, color: MUTED, align: "right" });
  }
  return doc.output("blob");
}
