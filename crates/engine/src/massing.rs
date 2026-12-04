//! Largest clean rectangle inside a region, for tower plates. Ported from the geometry spike and
//! improved: the raster is exact (a cell is free only if no boundary edge touches it), the
//! histogram scan is the O(n) stack version, orientations are taken modulo 90 degrees, and the
//! winner is grown to the exact boundary and verified with a boolean difference.
use crate::geom::*;
use serde::Serialize;

/// A rectangle centred at `c`, `w` along the direction `theta`, `d` across it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rect {
    pub c: Pt,
    pub w: f64,
    pub d: f64,
    pub theta: f64,
}

fn rot(p: Pt, c: f64, s: f64) -> Pt {
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c]
}

impl Rect {
    /// Corners, counter-clockwise.
    pub fn ring(&self) -> Ring {
        let (c, s) = (self.theta.cos(), self.theta.sin());
        [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]]
            .iter()
            .map(|q| {
                let p = rot([q[0] * self.w, q[1] * self.d], c, s);
                [p[0] + self.c[0], p[1] + self.c[1]]
            })
            .collect()
    }
    pub fn multi(&self) -> Multi {
        vec![vec![self.ring()]]
    }
    pub fn area(&self) -> f64 {
        self.w * self.d
    }
    /// The same rectangle moved in by `m` on every side (every point of it is at least `m` from
    /// the outside of this one).
    pub fn inset(&self, m: f64) -> Option<Rect> {
        let (w, d) = (self.w - 2.0 * m, self.d - 2.0 * m);
        (w > 0.0 && d > 0.0).then_some(Rect { w, d, ..*self })
    }
    /// Shrink about the centre to at most `max_area`, keeping both sides at least `min_side`
    /// where possible (the long side gives way first). Stays inside the original rectangle.
    pub fn shrink_to(&self, max_area: f64, min_side: f64) -> Rect {
        if self.area() <= max_area {
            return *self;
        }
        let (long, short) = if self.w >= self.d { (self.w, self.d) } else { (self.d, self.w) };
        let f = (max_area / self.area()).sqrt();
        let (mut nl, mut ns) = (long * f, short * f);
        if ns < min_side {
            ns = short.min(min_side);
            nl = (max_area / ns).min(long);
        }
        if self.w >= self.d { Rect { w: nl, d: ns, ..*self } } else { Rect { w: ns, d: nl, ..*self } }
    }
}

/// Size limits for a rectangle search.
#[derive(Clone, Copy, Debug)]
pub struct RectLimits {
    pub max_side: f64,
    pub min_side: f64,
}

/// x-intervals where a vertical segment across the band `y0..y1` lies fully inside `rings`.
fn band_free(rings: &[&Ring], y0: f64, y1: f64) -> Vec<(f64, f64)> {
    let eps = 1e-7;
    let (ya, yb) = (y0 + eps, y1 - eps);
    let mut xs = vec![];
    let mut blocked = vec![];
    for r in rings {
        let n = r.len();
        for i in 0..n {
            let (a, b) = (r[i], r[(i + 1) % n]);
            if (a[1] > ya) != (b[1] > ya) {
                xs.push(a[0] + (ya - a[1]) * (b[0] - a[0]) / (b[1] - a[1]));
            }
            // the part of the edge inside the band blocks its x range
            let (lo, hi) = (a[1].min(b[1]), a[1].max(b[1]));
            if hi < ya || lo > yb {
                continue;
            }
            if (b[1] - a[1]).abs() < 1e-15 {
                blocked.push((a[0].min(b[0]), a[0].max(b[0])));
                continue;
            }
            let t0 = ((ya - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0);
            let t1 = ((yb - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0);
            let (x0, x1) = (a[0] + t0 * (b[0] - a[0]), a[0] + t1 * (b[0] - a[0]));
            blocked.push((x0.min(x1), x0.max(x1)));
        }
    }
    xs.sort_by(|p, q| p.partial_cmp(q).unwrap());
    blocked.sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap());
    let mut out = vec![];
    for pair in xs.chunks(2) {
        if pair.len() < 2 {
            break;
        }
        let (mut a, b) = (pair[0], pair[1]);
        for &(c, d) in &blocked {
            if d < a || c > b {
                continue;
            }
            if c > a {
                out.push((a, c));
            }
            a = a.max(d);
        }
        if b > a {
            out.push((a, b));
        }
    }
    out
}

/// Largest rectangle (by capped area) on a raster of `cell` metres, axis-aligned in the given
/// rings' frame. Returns (lo corner, w, d) of the capped rectangle, centred in its free block.
fn max_rect_axis(rings: &[&Ring], cell: f64, lim: RectLimits) -> Option<(Pt, f64, f64)> {
    let mut lo = [f64::MAX; 2];
    let mut hi = [f64::MIN; 2];
    for r in rings {
        for p in r.iter() {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
    }
    let nx = ((hi[0] - lo[0]) / cell).ceil() as usize;
    let ny = ((hi[1] - lo[1]) / cell).ceil() as usize;
    if nx == 0 || ny == 0 || nx > 4000 || ny > 4000 {
        return None;
    }
    let mut h = vec![0usize; nx];
    let mut row = vec![false; nx];
    let mut best: Option<(f64, Pt, f64, f64)> = None;
    let mut stack: Vec<usize> = Vec::with_capacity(nx + 1);
    for j in 0..ny {
        let y0 = lo[1] + j as f64 * cell;
        row.iter_mut().for_each(|c| *c = false);
        for (a, b) in band_free(rings, y0, y0 + cell) {
            let i0 = (((a - lo[0]) / cell) - 1e-9).ceil().max(0.0) as usize;
            let i1 = ((((b - lo[0]) / cell) + 1e-9).floor().max(0.0) as usize).min(nx);
            for c in row.iter_mut().take(i1).skip(i0) {
                *c = true;
            }
        }
        for i in 0..nx {
            h[i] = if row[i] { h[i] + 1 } else { 0 };
        }
        // largest rectangle in a histogram: every maximal rectangle is (bar height, widest span)
        stack.clear();
        for i in 0..=nx {
            let cur = if i < nx { h[i] } else { 0 };
            while let Some(&top) = stack.last() {
                if h[top] < cur {
                    break;
                }
                stack.pop();
                let hh = h[top];
                if hh == 0 {
                    continue;
                }
                let left = stack.last().map_or(0, |&l| l + 1);
                let (bw, bd) = ((i - left) as f64 * cell, hh as f64 * cell);
                let (w, d) = (bw.min(lim.max_side), bd.min(lim.max_side));
                if w + 1e-9 < lim.min_side || d + 1e-9 < lim.min_side {
                    continue;
                }
                if best.is_none_or(|b| w * d > b.0 + 1e-9) {
                    let x0 = lo[0] + left as f64 * cell + (bw - w) / 2.0;
                    let y0b = lo[1] + (j + 1 - hh) as f64 * cell + (bd - d) / 2.0;
                    best = Some((w * d, [x0, y0b], w, d));
                    // nothing can beat a full max_side square: stop scanning (large plots)
                    if w * d >= lim.max_side * lim.max_side - 1e-9 {
                        return best.map(|b| (b.1, b.2, b.3));
                    }
                }
            }
            stack.push(i);
        }
    }
    best.map(|b| (b.1, b.2, b.3))
}

/// Does `r` lie inside `region` (boolean difference under a square millimetre)?
pub fn fits(r: &Rect, region: &Multi) -> bool {
    multi_area(&difference(&r.multi(), region)) < 1e-6
}

/// Largest rectangle at angle `theta` (radians), in world coordinates.
/// Each part of the region gets its own raster, anchored at its own corner, so a part is never
/// cut down by a grid laid out from another part. If no rectangle reaches `min_side` on the
/// raster, the search is run again one cell short of it: the winner is grown to the exact
/// boundary afterwards and checked against `min_side` then (a part 8.1 m wide off the grid holds
/// only 7 whole cells).
pub fn max_rect_at(region: &Multi, theta: f64, cell: f64, lim: RectLimits) -> Option<Rect> {
    let (c, s) = ((-theta).cos(), (-theta).sin());
    let parts: Vec<Vec<Ring>> = region.iter().map(|sh| sh.iter().map(|r| r.iter().map(|p| rot(*p, c, s)).collect()).collect()).collect();
    let search = |lim: RectLimits| {
        let mut best: Option<(Pt, f64, f64)> = None;
        for part in &parts {
            let refs: Vec<&Ring> = part.iter().collect();
            if let Some(r) = max_rect_axis(&refs, cell, lim)
                && best.is_none_or(|b| r.1 * r.2 > b.1 * b.2 + 1e-9)
            {
                best = Some(r);
                if r.1 * r.2 >= lim.max_side * lim.max_side - 1e-9 {
                    break;
                }
            }
        }
        best
    };
    let (lo, w, d) = search(lim).or_else(|| search(RectLimits { min_side: (lim.min_side - cell).max(cell), ..lim }))?;
    let centre = rot([lo[0] + w / 2.0, lo[1] + d / 2.0], theta.cos(), theta.sin());
    Some(Rect { c: centre, w, d, theta })
}

/// Most raster cells across a region; a larger region gets a coarser raster (the winner is
/// then grown to the exact boundary by up to one cell), so a huge plot cannot stall the search.
pub const MAX_CELLS_ACROSS: f64 = 400.0;

/// Grow each side of `r` outward as far as it still fits (up to `step` and `max_side`).
fn grow(mut r: Rect, region: &Multi, step: f64, max_side: f64) -> Rect {
    let (c, s) = (r.theta.cos(), r.theta.sin());
    let ux = [c, s];
    let uy = [-s, c];
    for (dir, sign) in [(ux, 1.0), (ux, -1.0), (uy, 1.0), (uy, -1.0)] {
        let along_w = dir == ux;
        let room = if along_w { max_side - r.w } else { max_side - r.d };
        let (mut lo, mut hi) = (0.0, step.min(room.max(0.0)));
        if hi <= 1e-6 {
            continue;
        }
        let moved = |e: f64| {
            let shift = sign * e / 2.0;
            let c2 = [r.c[0] + dir[0] * shift, r.c[1] + dir[1] * shift];
            if along_w { Rect { c: c2, w: r.w + e, ..r } } else { Rect { c: c2, d: r.d + e, ..r } }
        };
        if fits(&moved(hi), region) {
            lo = hi;
        } else {
            for _ in 0..8 {
                let mid = (lo + hi) / 2.0;
                if fits(&moved(mid), region) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
        }
        if lo > 0.0 {
            r = moved(lo);
        }
    }
    r
}

/// Candidate orientations in [0, 90) degrees: long edges of the region, the preferred angle,
/// and a sweep every `step_deg`.
pub fn candidate_angles(region: &Multi, step_deg: f64, prefer: Option<f64>) -> Vec<f64> {
    let quarter = std::f64::consts::FRAC_PI_2;
    let mut edges: Vec<(f64, f64)> = vec![];
    for sh in region {
        let r = &sh[0];
        let n = r.len();
        for i in 0..n {
            let (p, q) = (r[i], r[(i + 1) % n]);
            let l = len(sub(q, p));
            if l >= 2.0 {
                edges.push((l, (q[1] - p[1]).atan2(q[0] - p[0]).rem_euclid(quarter)));
            }
        }
    }
    edges.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
    let mut out: Vec<f64> = vec![];
    let mut add = |t: f64| {
        let t = t.rem_euclid(quarter);
        let close = |a: f64, b: f64| {
            let d = (a - b).abs();
            d.min(quarter - d) < 0.25f64.to_radians()
        };
        if !out.iter().any(|&o| close(o, t)) {
            out.push(t);
        }
    };
    if let Some(p) = prefer {
        add(p);
    }
    for (_, t) in edges.iter().take(16) {
        add(*t);
    }
    let mut t: f64 = 0.0;
    while t < 90.0 {
        add(t.to_radians());
        t += step_deg;
    }
    out
}

/// Best rectangle over the candidate angles, grown to the exact boundary and verified inside.
/// When `prefer` is given (an angle in `angles`), it wins unless another angle is 3% larger.
pub fn best_rect(region: &Multi, angles: &[f64], cell: f64, lim: RectLimits, prefer: Option<f64>) -> Option<Rect> {
    if region.is_empty() {
        return None;
    }
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for p in region.iter().flatten().flatten() {
        lo = [lo[0].min(p[0]), lo[1].min(p[1])];
        hi = [hi[0].max(p[0]), hi[1].max(p[1])];
    }
    let cell = cell.max(len(sub(hi, lo)) / MAX_CELLS_ACROSS);
    let full = lim.max_side * lim.max_side - 1e-9;
    let mut best: Option<Rect> = None;
    let mut preferred: Option<Rect> = None;
    let quarter = std::f64::consts::FRAC_PI_2;
    let is_preferred = |th: f64| prefer.is_some_and(|p| (p.rem_euclid(quarter) - th).abs() < 1e-9);
    for &th in angles {
        let Some(r) = max_rect_at(region, th, cell, lim) else { continue };
        if is_preferred(th) {
            preferred = Some(r);
        }
        if best.as_ref().is_none_or(|b| r.area() > b.area() + 1e-9) {
            best = Some(r);
        }
        // a full max_side square at the preferred angle cannot be beaten by 3%
        if preferred.is_some_and(|p| p.area() >= full) || (prefer.is_none() && best.is_some_and(|b| b.area() >= full)) {
            break;
        }
    }
    let mut r = match (best, preferred) {
        (Some(b), Some(p)) if p.area() >= 0.97 * b.area() => p,
        (b, _) => b?,
    };
    // the raster is exact up to a hair at grid lines: make sure, then grow to the true boundary
    let mut tries = 0;
    while !fits(&r, region) {
        tries += 1;
        if tries > 40 {
            return None;
        }
        r = if tries == 1 { Rect { w: r.w - 2e-3, d: r.d - 2e-3, ..r } } else { Rect { w: r.w * 0.99, d: r.d * 0.99, ..r } };
    }
    let r = grow(r, region, cell, lim.max_side);
    (r.w + 1e-9 >= lim.min_side && r.d + 1e-9 >= lim.min_side).then_some(r)
}
