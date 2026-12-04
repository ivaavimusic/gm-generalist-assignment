//! Plot validation: simple polygon, corner and area limits, inside the demo area.
use crate::geom::*;
use serde::Serialize;

pub const MAX_CORNERS: usize = 24;
pub const MIN_AREA: f64 = 100.0;
/// Edges shorter than this are treated as duplicate points.
pub const MIN_EDGE: f64 = 0.05;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum PlotError {
    TooFewCorners { n: usize },
    TooManyCorners { n: usize, max: usize },
    NotFinite,
    ShortEdge { edge: usize, length: f64 },
    SelfIntersecting { a: usize, b: usize },
    TooSmall { area: f64, min: f64 },
    OutsideArea,
    EdgeCountMismatch { corners: usize, edges: usize },
}

/// A valid plot, counter-clockwise. `edge_src[k]` is the input edge index of CCW edge `k`,
/// so per-edge attributes given in input order can follow the reorientation.
#[derive(Clone, Debug, Serialize)]
pub struct Plot {
    pub ring: Ring,
    pub edge_src: Vec<usize>,
    pub area: f64,
}

pub fn validate_plot(input: &[Pt], bounds: Option<&[Pt]>) -> Result<Plot, PlotError> {
    let mut r: Ring = input.to_vec();
    if r.len() >= 2 && r[0] == r[r.len() - 1] {
        r.pop();
    }
    let n = r.len();
    if n < 3 {
        return Err(PlotError::TooFewCorners { n });
    }
    if n > MAX_CORNERS {
        return Err(PlotError::TooManyCorners { n, max: MAX_CORNERS });
    }
    if r.iter().any(|p| !p[0].is_finite() || !p[1].is_finite()) {
        return Err(PlotError::NotFinite);
    }
    for i in 0..n {
        let l = len(sub(r[(i + 1) % n], r[i]));
        if l < MIN_EDGE {
            return Err(PlotError::ShortEdge { edge: i, length: l });
        }
    }
    // adjacent edges folding back onto each other
    for i in 0..n {
        let (a, b, c) = (r[i], r[(i + 1) % n], r[(i + 2) % n]);
        let (u, v) = (sub(b, a), sub(c, b));
        if orient(a, b, c).abs() <= 1e-10 * len(u) * len(v) && dot(u, v) < 0.0 {
            return Err(PlotError::SelfIntersecting { a: i, b: (i + 1) % n });
        }
    }
    // non-adjacent edges must not touch
    for i in 0..n {
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            if segments_touch(r[i], r[(i + 1) % n], r[j], r[(j + 1) % n]) {
                return Err(PlotError::SelfIntersecting { a: i, b: j });
            }
        }
    }
    let sa = signed_area(&r);
    if sa.abs() < MIN_AREA {
        return Err(PlotError::TooSmall { area: sa.abs(), min: MIN_AREA });
    }
    if let Some(b) = bounds {
        let m = b.len();
        let inside = r.iter().all(|p| point_in_ring(*p, b));
        let crosses = (0..n).any(|i| (0..m).any(|j| segments_touch(r[i], r[(i + 1) % n], b[j], b[(j + 1) % m])));
        if !inside || crosses {
            return Err(PlotError::OutsideArea);
        }
    }
    let edge_src: Vec<usize> = if sa > 0.0 {
        (0..n).collect()
    } else {
        r.reverse();
        (0..n).map(|k| (2 * n - 2 - k) % n).collect()
    };
    Ok(Plot { ring: r, edge_src, area: sa.abs() })
}
