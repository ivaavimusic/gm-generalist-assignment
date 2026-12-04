//! The allowed space: setback footprint, then a height limit that is the lowest of a set of
//! linear functions (road planes and the height class cap). Everything here is exact for
//! planar faces, so floor slices and meshes follow the rules with no sampling.
use crate::caps::Caps;
use crate::geom::*;
use crate::rules::HeightClass;
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LimitSource {
    /// H-02 to H-04: twice the distance to the far edge of this road
    Road { road: u32, width: f64 },
    /// the height class cap (9 m, under 23 m)
    ClassCap,
}

/// Height limit `h(p) = max(c0 + g . p, floor)`.
/// A road plane is floored at its value on the road edge: in a concave plot, points can lie behind
/// the road edge's line, and they are never closer to the far side of the road than its width.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Limit {
    pub c0: f64,
    pub g: Pt,
    pub floor: f64,
    pub source: LimitSource,
}

impl Limit {
    pub fn lin(&self, p: Pt) -> f64 {
        self.c0 + dot(self.g, p)
    }
    pub fn at(&self, p: Pt) -> f64 {
        self.lin(p).max(self.floor)
    }
    fn same(&self, o: &Limit) -> bool {
        (self.c0 - o.c0).abs() < 1e-9
            && (self.g[0] - o.g[0]).abs() < 1e-12
            && (self.g[1] - o.g[1]).abs() < 1e-12
            && (self.floor == o.floor || (self.floor - o.floor).abs() < 1e-9)
    }
    /// The linear piece on one side of the floor crease: `front` is where `lin >= floor`.
    fn piece(&self, front: bool) -> (f64, Pt) {
        if front { (self.c0, self.g) } else { (self.floor, [0.0, 0.0]) }
    }
}

/// Max number of road planes whose floor crease crosses the footprint (cells enumerate 2^m sides).
const MAX_CREASES: usize = 10;

#[derive(Clone, Debug, Serialize)]
pub struct Envelope {
    pub class: HeightClass,
    /// setback per CCW edge
    pub setbacks: Vec<f64>,
    pub footprint: Multi,
    pub footprint_area: f64,
    pub limits: Vec<Limit>,
    pub caps: Caps,
}

impl Envelope {
    pub fn new(class: HeightClass, setbacks: Vec<f64>, footprint: Multi, limits: Vec<Limit>, caps: Caps) -> Self {
        let mut uniq: Vec<Limit> = vec![];
        for l in limits {
            if !uniq.iter().any(|u| u.same(&l)) {
                uniq.push(l);
            }
        }
        let footprint_area = multi_area(&footprint);
        Envelope { class, setbacks, footprint, footprint_area, limits: uniq, caps }
    }

    /// Height limit at a point (ignores whether the point is in the footprint).
    pub fn height_at(&self, p: Pt) -> f64 {
        self.limits.iter().map(|l| l.at(p)).fold(f64::INFINITY, f64::min)
    }

    /// The part of the footprint where the limit is at least `z`: the floor plate allowed for a
    /// floor whose top is at `z`.
    pub fn slice(&self, z: f64) -> Multi {
        if self.footprint.is_empty() {
            return vec![];
        }
        let mut poly = bbox_ring(&self.footprint, 1.0);
        for l in &self.limits {
            if l.floor >= z {
                continue; // the floor alone already allows z everywhere
            }
            if l.g == [0.0, 0.0] {
                if l.c0 < z {
                    return vec![];
                }
                continue;
            }
            // c0 + g.p >= z  <=>  -g.p <= c0 - z
            poly = clip_halfplane(&poly, [-l.g[0], -l.g[1]], l.c0 - z);
            if poly.len() < 3 {
                return vec![];
            }
        }
        intersect(&self.footprint, &vec![vec![ccw(poly)]])
    }

    /// Footprint split into cells; on each cell the limit is one linear function.
    /// Returns (height at a point = c0 + g . p, cell). Exact: every cell edge is a crease of the limit.
    pub fn cells(&self) -> Vec<((f64, Pt), Multi)> {
        if self.footprint.is_empty() {
            return vec![];
        }
        let base = bbox_ring(&self.footprint, 1.0);
        // limits whose floor crease crosses the footprint need both sides
        let creased: Vec<usize> = (0..self.limits.len())
            .filter(|&i| {
                let l = &self.limits[i];
                l.floor.is_finite()
                    && self.footprint.iter().flatten().flatten().any(|p| l.lin(*p) < l.floor)
            })
            .take(MAX_CREASES)
            .collect();
        let mut out = vec![];
        for mask in 0u32..(1 << creased.len()) {
            // side of each creased limit: bit set = behind (floor side)
            let mut region = base.clone();
            let mut pieces: Vec<(f64, Pt)> = vec![];
            for (i, l) in self.limits.iter().enumerate() {
                match creased.iter().position(|&c| c == i) {
                    Some(b) => {
                        let behind = mask & (1 << b) != 0;
                        // front: lin >= floor  <=>  -g.p <= c0 - floor
                        region = if behind {
                            clip_halfplane(&region, l.g, l.floor - l.c0)
                        } else {
                            clip_halfplane(&region, [-l.g[0], -l.g[1]], l.c0 - l.floor)
                        };
                        pieces.push(l.piece(!behind));
                    }
                    None => {
                        let front = !l.floor.is_finite() || self.footprint.iter().flatten().flatten().all(|p| l.lin(*p) >= l.floor);
                        pieces.push(l.piece(front));
                    }
                }
                if region.len() < 3 {
                    break;
                }
            }
            if region.len() < 3 {
                continue;
            }
            for (k, pk) in pieces.iter().enumerate() {
                let mut poly = region.clone();
                for (j, pj) in pieces.iter().enumerate() {
                    if j == k {
                        continue;
                    }
                    // pk <= pj  <=>  (gk - gj).p <= c0j - c0k
                    let g = sub(pk.1, pj.1);
                    let c = pj.0 - pk.0;
                    if g[0].abs() < 1e-15 && g[1].abs() < 1e-15 {
                        if c < 0.0 || (c.abs() < 1e-12 && j < k) {
                            poly.clear();
                            break;
                        }
                        continue;
                    }
                    poly = clip_halfplane(&poly, g, c);
                    if poly.len() < 3 {
                        break;
                    }
                }
                if poly.len() < 3 {
                    continue;
                }
                let cell = intersect(&self.footprint, &vec![vec![ccw(poly)]]);
                if !cell.is_empty() {
                    out.push((*pk, cell));
                }
            }
        }
        out
    }

    /// Highest point of the allowed space (the limit is concave, so the top is at a cell vertex).
    pub fn max_height(&self) -> f64 {
        let mut best: f64 = 0.0;
        for (_, cell) in self.cells() {
            for s in &cell {
                for r in s {
                    for p in r {
                        best = best.max(self.height_at(*p));
                    }
                }
            }
        }
        if self.limits.is_empty() && !self.footprint.is_empty() {
            return f64::INFINITY;
        }
        best
    }
}
