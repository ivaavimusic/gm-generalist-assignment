//! The allowed space: setback footprint, then a height limit that is the lowest of a set of
//! linear functions (road planes and the height class cap). Everything here is exact for
//! planar faces, so floor slices and meshes follow the rules with no sampling.
//! A road plane can be limited to one side of a line (`Beyond`): the narrower road at a corner
//! applies again only beyond 60 m from the wider road (H-04).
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
    /// no rule limits the height (rules switched off to explore): drawn cut off here
    NoLimit,
}

/// A vertical face where the height limit steps down along a `Beyond` line.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    pub a: Pt,
    pub b: Pt,
    pub low: [f64; 2],
    pub high: [f64; 2],
}

/// Half-plane `n . p > c` where a limit applies.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Beyond {
    pub n: Pt,
    pub c: f64,
}

impl Beyond {
    pub fn contains(&self, p: Pt) -> bool {
        dot(self.n, p) > self.c
    }
    fn on_line(&self, p: Pt) -> bool {
        (dot(self.n, p) - self.c).abs() < 1e-4
    }
    fn same(&self, o: &Beyond) -> bool {
        (self.c - o.c).abs() < 1e-9 && (self.n[0] - o.n[0]).abs() < 1e-12 && (self.n[1] - o.n[1]).abs() < 1e-12
    }
}

/// Height limit `h(p) = max(c0 + g . p, floor)`, applying only inside `beyond` when set.
/// A road plane is floored at its value on the road edge: in a concave plot, points can lie behind
/// the road edge's line, and they are never closer to the far side of the road than its width.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Limit {
    pub c0: f64,
    pub g: Pt,
    pub floor: f64,
    pub beyond: Option<Beyond>,
    pub source: LimitSource,
}

impl Limit {
    pub fn lin(&self, p: Pt) -> f64 {
        self.c0 + dot(self.g, p)
    }
    pub fn at(&self, p: Pt) -> f64 {
        self.lin(p).max(self.floor)
    }
    pub fn applies(&self, p: Pt) -> bool {
        self.beyond.is_none_or(|b| b.contains(p))
    }
    fn same(&self, o: &Limit) -> bool {
        (self.c0 - o.c0).abs() < 1e-9
            && (self.g[0] - o.g[0]).abs() < 1e-12
            && (self.g[1] - o.g[1]).abs() < 1e-12
            && (self.floor == o.floor || (self.floor - o.floor).abs() < 1e-9)
            && match (self.beyond, o.beyond) {
                (None, None) => true,
                (Some(a), Some(b)) => a.same(&b),
                _ => false,
            }
    }
    /// The linear piece on one side of the floor crease: `front` is where `lin >= floor`.
    fn piece(&self, front: bool) -> (f64, Pt) {
        if front { (self.c0, self.g) } else { (self.floor, [0.0, 0.0]) }
    }
}

/// Max number of road planes whose floor crease crosses the footprint (cells enumerate 2^m sides).
const MAX_CREASES: usize = 10;
/// Max number of distinct `Beyond` lines (regions enumerate 2^m sides).
const MAX_DOMAINS: usize = 6;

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
        self.height_with(p, p)
    }

    /// Height at `p` using the limits that apply at `side` (for faces that sit on a `Beyond` line).
    pub fn height_with(&self, p: Pt, side: Pt) -> f64 {
        self.limits.iter().filter(|l| l.applies(side)).map(|l| l.at(p)).fold(f64::INFINITY, f64::min)
    }

    pub fn domain_lines(&self) -> Vec<Beyond> {
        let mut out: Vec<Beyond> = vec![];
        for b in self.limits.iter().filter_map(|l| l.beyond) {
            if !out.iter().any(|o| o.same(&b)) {
                out.push(b);
            }
        }
        out.truncate(MAX_DOMAINS);
        out
    }

    /// Convex regions split by the `Beyond` lines, each with the limits that apply in it.
    fn regions(&self) -> Vec<(Ring, Vec<Limit>)> {
        let base = bbox_ring(&self.footprint, 1.0);
        let lines = self.domain_lines();
        let mut out = vec![];
        for mask in 0u32..(1 << lines.len()) {
            let mut region = base.clone();
            for (k, b) in lines.iter().enumerate() {
                region = if mask & (1 << k) != 0 {
                    clip_halfplane(&region, [-b.n[0], -b.n[1]], -b.c)
                } else {
                    clip_halfplane(&region, b.n, b.c)
                };
                if region.len() < 3 {
                    break;
                }
            }
            if region.len() < 3 {
                continue;
            }
            let applicable = self
                .limits
                .iter()
                .filter(|l| match l.beyond {
                    None => true,
                    // a line past MAX_DOMAINS is dropped: its limit then applies everywhere (safe side)
                    Some(b) => lines.iter().position(|o| o.same(&b)).is_none_or(|k| mask & (1 << k) != 0),
                })
                .copied()
                .collect();
            out.push((region, applicable));
        }
        out
    }

    /// The part of the footprint where the limit is at least `z`: the floor plate allowed for a
    /// floor whose top is at `z`.
    pub fn slice(&self, z: f64) -> Multi {
        if self.footprint.is_empty() {
            return vec![];
        }
        let mut polys: Multi = vec![];
        'regions: for (region, limits) in self.regions() {
            let mut poly = region;
            for l in &limits {
                if l.floor >= z {
                    continue; // the floor alone already allows z everywhere
                }
                if l.g == [0.0, 0.0] {
                    if l.c0 < z {
                        continue 'regions;
                    }
                    continue;
                }
                // c0 + g.p >= z  <=>  -g.p <= c0 - z
                poly = clip_halfplane(&poly, [-l.g[0], -l.g[1]], l.c0 - z);
                if poly.len() < 3 {
                    continue 'regions;
                }
            }
            polys.push(vec![ccw(poly)]);
        }
        if polys.is_empty() {
            return vec![];
        }
        intersect(&self.footprint, &polys)
    }

    /// Footprint split into cells; on each cell the limit is one linear function.
    /// Returns (height at a point = c0 + g . p, cell). Exact: every cell edge is a crease of the limit.
    pub fn cells(&self) -> Vec<((f64, Pt), Multi)> {
        if self.footprint.is_empty() {
            return vec![];
        }
        let verts: Vec<Pt> = self.footprint.iter().flatten().flatten().copied().collect();
        let mut out = vec![];
        for (region, limits) in self.regions() {
            // limits whose floor crease crosses the footprint need both sides
            let creased: Vec<usize> = (0..limits.len())
                .filter(|&i| limits[i].floor.is_finite() && verts.iter().any(|p| limits[i].lin(*p) < limits[i].floor))
                .take(MAX_CREASES)
                .collect();
            for mask in 0u32..(1 << creased.len()) {
                let mut sub_region = region.clone();
                let mut pieces: Vec<(f64, Pt)> = vec![];
                for (i, l) in limits.iter().enumerate() {
                    match creased.iter().position(|&c| c == i) {
                        Some(b) => {
                            let behind = mask & (1 << b) != 0;
                            // front: lin >= floor  <=>  -g.p <= c0 - floor
                            sub_region = if behind {
                                clip_halfplane(&sub_region, l.g, l.floor - l.c0)
                            } else {
                                clip_halfplane(&sub_region, [-l.g[0], -l.g[1]], l.c0 - l.floor)
                            };
                            pieces.push(l.piece(!behind));
                        }
                        None => {
                            let front = !l.floor.is_finite() || verts.iter().all(|p| l.lin(*p) >= l.floor);
                            pieces.push(l.piece(front));
                        }
                    }
                    if sub_region.len() < 3 {
                        break;
                    }
                }
                if sub_region.len() < 3 {
                    continue;
                }
                for (k, pk) in pieces.iter().enumerate() {
                    let mut poly = sub_region.clone();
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
        }
        out
    }

    /// Highest point of the allowed space (the limit is concave on each region, so the top is at a
    /// cell vertex).
    pub fn max_height(&self) -> f64 {
        if self.limits.is_empty() && !self.footprint.is_empty() {
            return f64::INFINITY;
        }
        let mut best: f64 = 0.0;
        for ((c0, g), cell) in self.cells() {
            for p in cell.iter().flatten().flatten() {
                // a vertex rounded by the overlay can sit a hair outside its cell: never exceed the true limit
                best = best.max((c0 + dot(g, *p)).min(self.height_at(*p)));
            }
        }
        best
    }

    /// Vertical faces inside the footprint where the limit steps down across a `Beyond` line.
    /// Each is (a, b, height low at a and b, height high at a and b).
    pub fn steps(&self) -> Vec<Step> {
        let lines = self.domain_lines();
        if lines.is_empty() {
            return vec![];
        }
        let mut out = vec![];
        for ((c0, g), cell) in self.cells() {
            for ring in cell.iter().flatten() {
                let n = ring.len();
                for i in 0..n {
                    let (a, b) = (ring[i], ring[(i + 1) % n]);
                    if !lines.iter().any(|l| l.on_line(a) && l.on_line(b)) {
                        continue;
                    }
                    let low = [c0 + dot(g, a), c0 + dot(g, b)];
                    let high = [self.height_at(a), self.height_at(b)];
                    if high[0] > low[0] + 1e-6 || high[1] > low[1] + 1e-6 {
                        out.push(Step { a, b, low, high });
                    }
                }
            }
        }
        out
    }
}
