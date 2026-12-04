//! Plot feasibility engine for Bangkok (Thonglor and Ekkamai demo area).
//!
//! Pipeline, each step a pure function: validate the plot, classify edges, per-edge setbacks for
//! each height class, height limit from the road planes and the class cap, FAR and open space caps.
//! Coordinates are local metres (see [`LocalFrame`]). Rule ids refer to research/02 and research/01.

pub mod caps;
pub mod checks;
pub mod designs;
pub mod envelope;
pub mod frame;
pub mod geom;
pub mod massing;
pub mod mesh;
pub mod rules;
pub mod setback;
pub mod validate;

pub use caps::{Caps, Zone};
pub use checks::{Bound, Check};
pub use designs::{Design, DesignOptions, DesignResult, Floor, FloorUse, Stop, MassingStrategy, Unfit, design_mesh, designs};
pub use envelope::{Beyond, Envelope, Limit, LimitSource};
pub use frame::LocalFrame;
pub use geom::*;
pub use mesh::{Mesh, envelope_mesh};
pub use rules::*;
pub use setback::{chamfers, setback};
pub use validate::{Plot, PlotError, validate_plot};

use serde::{Deserialize, Serialize};

/// What lies beyond a plot edge.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Edge {
    Neighbour,
    /// A public road. `road` groups edges on the same road; `width` is the distance from this
    /// edge to the far edge of the road (right of way), in metres. `frontage` is how many metres
    /// of this edge actually run along the road, as one continuous stretch (map matching can find
    /// a road along only part of an edge); `None` means the whole edge.
    Road {
        road: u32,
        width: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        frontage: Option<f64>,
    },
}

impl Edge {
    pub fn road(road: u32, width: f64) -> Self {
        Edge::Road { road, width, frontage: None }
    }
    /// A road along only `frontage` metres of the edge (one continuous stretch).
    pub fn road_part(road: u32, width: f64, frontage: f64) -> Self {
        Edge::Road { road, width, frontage: Some(frontage) }
    }
    fn road_width(&self) -> Option<f64> {
        match self {
            Edge::Road { width, .. } => Some(*width),
            Edge::Neighbour => None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SiteInput {
    /// plot corners in local metres, any winding
    pub plot: Vec<Pt>,
    /// one per input edge (corner i to corner i + 1)
    pub edges: Vec<Edge>,
    pub zone: Zone,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum Warning {
    /// no edge marked as a road: no road height plane, and no high-rise
    NoRoadEdge,
    /// T-03 not met (frontage or road width)
    HighRiseNotAllowed,
    /// setbacks for this class leave nothing to build on
    EmptyEnvelope { class: HeightClass },
}

/// T-03 check: high-rise needs one road with at least 12 m of frontage and at least 10 m width
/// (18 m once total floor area passes 30,000 m2).
#[derive(Clone, Debug, Serialize)]
pub struct HighriseAccess {
    pub allowed: bool,
    /// best road for access, if any road is marked
    pub road: Option<u32>,
    pub frontage: f64,
    pub width: f64,
    /// width also meets the 18 m rule for more than 30,000 m2
    pub allows_over_30000: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Analysis {
    pub plot: Plot,
    /// edges in CCW order (matching `plot.ring`)
    pub edges: Vec<Edge>,
    pub zone: Zone,
    /// what the building is for (condo unless asked otherwise)
    pub building_type: BuildingType,
    pub highrise: HighriseAccess,
    /// one per allowed height class, in order Low, Mid, High
    pub envelopes: Vec<Envelope>,
    pub warnings: Vec<Warning>,
    /// every envelope rule was on; designs and checks refuse an analysis made with rules off
    #[serde(skip)]
    pub all_rules: bool,
}

impl Analysis {
    pub fn envelope(&self, class: HeightClass) -> Option<&Envelope> {
        self.envelopes.iter().find(|e| e.class == class)
    }
}

struct RoadGroup {
    road: u32,
    /// widest edge of the road (used to decide which road is the wider one)
    width: f64,
    edges: Vec<usize>,
}

fn road_groups(edges: &[Edge]) -> Vec<RoadGroup> {
    let mut groups: Vec<RoadGroup> = vec![];
    for (i, e) in edges.iter().enumerate() {
        if let Edge::Road { road, width, .. } = *e {
            match groups.iter_mut().find(|g| g.road == road) {
                Some(g) => {
                    g.width = g.width.max(width);
                    g.edges.push(i);
                }
                None => groups.push(RoadGroup { road, width, edges: vec![i] }),
            }
        }
    }
    groups
}

/// Metres of road an edge carries: its matched frontage, at most its length (T-03).
fn edge_frontage(e: &Edge, length: f64) -> f64 {
    match e {
        Edge::Road { frontage: Some(f), .. } => f.clamp(0.0, length),
        _ => length,
    }
}

/// Longest continuous frontage on one road where every edge is at least `min_width` wide.
/// Returns (road, length, narrowest width in that run). An edge whose road runs along only part
/// of it (`frontage` under its length) counts only that part, and does not join its neighbours:
/// where along the edge the road runs is not known, so the stretch may not reach the corner.
pub(crate) fn best_frontage(ring: &[Pt], edges: &[Edge], min_width: f64) -> Option<(u32, f64, f64)> {
    let n = ring.len();
    let qual = |i: usize| match edges[i] {
        Edge::Road { road, width, .. } if width >= min_width => Some((road, width)),
        _ => None,
    };
    let elen = |i: usize| len(sub(ring[(i + 1) % n], ring[i]));
    let front = |i: usize| edge_frontage(&edges[i], elen(i));
    let partial = |i: usize| front(i) < elen(i) - FRONTAGE_TOL;
    let continues = |i: usize| {
        let j = (i + n - 1) % n;
        match (qual(i), qual(j)) {
            (Some((r, _)), Some((q, _))) => r == q && !partial(i) && !partial(j),
            _ => false,
        }
    };
    let Some(start) = (0..n).find(|&i| !continues(i)) else {
        // the whole boundary is one qualifying road
        let (road, _) = qual(0)?;
        let w = (0..n).filter_map(|i| qual(i).map(|q| q.1)).fold(f64::INFINITY, f64::min);
        return Some((road, (0..n).map(elen).sum(), w));
    };
    let mut best: Option<(u32, f64, f64)> = None;
    let mut cur: Option<(u32, f64, f64)> = None;
    for k in 0..n {
        let i = (start + k) % n;
        match qual(i) {
            Some((road, w)) => {
                cur = match cur {
                    Some((r, l, mw)) if r == road && continues(i) => Some((r, l + front(i), mw.min(w))),
                    _ => Some((road, front(i), w)),
                };
            }
            None => cur = None,
        }
        if let Some(c) = cur
            && best.is_none_or(|b| c.1 > b.1)
        {
            best = Some(c);
        }
    }
    best
}

/// A matched frontage this close to the edge length counts as the whole edge (map rounding).
const FRONTAGE_TOL: f64 = 0.01;

fn seg_seg_dist(a: Pt, b: Pt, c: Pt, d: Pt) -> f64 {
    if segments_touch(a, b, c, d) {
        return 0.0;
    }
    seg_dist(a, c, d).min(seg_dist(b, c, d)).min(seg_dist(c, a, b)).min(seg_dist(d, a, b))
}

fn inward_normal(a: Pt, b: Pt) -> Pt {
    let l = len(sub(b, a));
    [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]
}

/// Where a narrow road edge's plane applies again under the wider-road rule (H-04): beyond
/// 60 m from the wider road, measured along the narrow road. At a corner (the two edge lines
/// cross at more than `CORNER_MIN_ANGLE`) the line is square to the narrow edge, 60 m along it
/// from the point where its line meets the wider road's edge line. Two near-parallel roads
/// (H-03) have no length along each other, so there the line is parallel to the wider road,
/// 60 m in from it.
fn beyond_wider(narrow: (Pt, Pt), wide: (Pt, Pt)) -> Beyond {
    let (a, b) = wide;
    let nh = inward_normal(a, b);
    let (p, q) = narrow;
    let l = len(sub(q, p));
    let mut u = [(q[0] - p[0]) / l, (q[1] - p[1]) / l];
    let w = sub(b, a);
    let lw = len(w);
    let cross = u[0] * w[1] - u[1] * w[0];
    if cross.abs() / lw < CORNER_MIN_ANGLE.to_radians().sin() {
        return Beyond { n: nh, c: WIDER_ROAD_RANGE + dot(nh, a) };
    }
    // corner X: p + t u on the wide edge's line  <=>  nh . (p + t u - a) = 0
    let t = -dot(nh, sub(p, a)) / dot(nh, u);
    let x = [p[0] + t * u[0], p[1] + t * u[1]];
    // measure away from the corner, towards the narrow edge's middle
    let mid = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
    if dot(sub(mid, x), u) < 0.0 {
        u = [-u[0], -u[1]];
    }
    Beyond { n: u, c: WIDER_ROAD_RANGE + dot(u, x) }
}

/// Smallest angle between a narrow and a wider road edge that makes a corner (H-04) rather than
/// two roads side by side (H-03), degrees.
const CORNER_MIN_ANGLE: f64 = 30.0;

/// Road height planes (H-02), one per road edge, using that edge's own width.
/// Where a narrower road meets a wider one at a corner or lies within 60 m of it, the wider road
/// may be used (H-03, H-04), but only for 60 m along the narrower road: the narrower road's
/// planes are switched off within that length and apply again beyond it (see [`beyond_wider`]).
/// The wider plane is the higher one wherever the narrower road is the nearest, so this is exact
/// there. Roads not covered by that rule all apply and the lowest governs (conservative, see
/// DECISIONS.md).
fn road_limits(ring: &[Pt], edges: &[Edge], groups: &[RoadGroup]) -> Vec<Limit> {
    let n = ring.len();
    let edge = |i: usize| (ring[i], ring[(i + 1) % n]);
    let gap = |g: &RoadGroup, h: &RoadGroup| -> (f64, usize) {
        let mut best = (f64::INFINITY, h.edges[0]);
        for &i in &g.edges {
            for &j in &h.edges {
                let ((a, b), (c, d)) = (edge(i), edge(j));
                let dd = seg_seg_dist(a, b, c, d);
                if dd < best.0 {
                    best = (dd, j);
                }
            }
        }
        best
    };
    let mut out = vec![];
    for g in groups {
        // the widest wider road within range, and its edge nearest to this road
        let wider = groups
            .iter()
            .filter(|h| h.width > g.width + 1e-9)
            .filter_map(|h| {
                let (d, j) = gap(g, h);
                (d <= WIDER_ROAD_RANGE).then_some((h.width, j))
            })
            .max_by(|x, y| x.0.partial_cmp(&y.0).unwrap());
        for &i in &g.edges {
            let width = edges[i].road_width().unwrap_or(g.width);
            let (a, b) = edge(i);
            let nrm = inward_normal(a, b);
            let k = HEIGHT_PLANE_RATIO;
            out.push(Limit {
                c0: k * (width - dot(a, nrm)),
                g: [k * nrm[0], k * nrm[1]],
                floor: k * width,
                beyond: wider.map(|(_, j)| beyond_wider((a, b), edge(j))),
                source: LimitSource::Road { road: g.road, width },
            });
        }
    }
    out
}

/// Full analysis of a site for a condo: validation, then the allowed space and caps for each
/// height class.
pub fn analyse(input: &SiteInput, bounds: Option<&[Pt]>) -> Result<Analysis, PlotError> {
    analyse_full(input, bounds, &RuleSet::default(), BuildingType::Condo)
}

/// A rule that shapes the allowed space and can be switched off to explore what it takes away.
/// Only for looking: designs and checklists always use every rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnvelopeRule {
    /// S-02 to S-04, S-09, S-10 on road edges
    RoadSetback,
    /// S-06, S-07, S-10 on neighbour edges
    NeighbourSetback,
    /// S-05 corner cut where two roads meet
    CornerCut,
    /// H-02 to H-04 road height planes
    RoadPlane,
    /// the height cap of the size class (9 m, under 23 m)
    HeightCap,
}

/// Which envelope rules are on. Default: all of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuleSet {
    pub road_setback: bool,
    pub neighbour_setback: bool,
    pub corner_cut: bool,
    pub road_plane: bool,
    pub height_cap: bool,
}

impl Default for RuleSet {
    fn default() -> Self {
        RuleSet { road_setback: true, neighbour_setback: true, corner_cut: true, road_plane: true, height_cap: true }
    }
}

impl RuleSet {
    /// Every rule on except those listed.
    pub fn without(off: &[EnvelopeRule]) -> Self {
        let mut s = RuleSet::default();
        for r in off {
            match r {
                EnvelopeRule::RoadSetback => s.road_setback = false,
                EnvelopeRule::NeighbourSetback => s.neighbour_setback = false,
                EnvelopeRule::CornerCut => s.corner_cut = false,
                EnvelopeRule::RoadPlane => s.road_plane = false,
                EnvelopeRule::HeightCap => s.height_cap = false,
            }
        }
        s
    }
}

/// With no height rule left, the allowed space is drawn cut off at this many times the full-rules
/// top, and at least `OPEN_SKY_MIN` metres above it.
pub const OPEN_SKY_RATIO: f64 = 1.5;
pub const OPEN_SKY_MIN: f64 = 20.0;

/// Highest point drawn for an allowed space: the top of its mesh. Unlike [`Envelope::max_height`]
/// this takes the high side of a step (H-04), where overlay rounding can put a vertex on the line.
pub fn full_top(env: &Envelope) -> f64 {
    let m = envelope_mesh(env);
    m.positions.chunks(3).map(|v| v[2] as f64).filter(|z| z.is_finite()).fold(0.0, f64::max)
}

/// [`analyse`] with only the rules in `rules` shaping the allowed space (to see what a rule takes
/// away). Validation, high-rise access and the floor area and open space caps are unchanged.
pub fn analyse_with(input: &SiteInput, bounds: Option<&[Pt]>, rules: &RuleSet) -> Result<Analysis, PlotError> {
    analyse_full(input, bounds, rules, BuildingType::Condo)
}

/// Full analysis of a site for a building type. The allowed space is the same for every type; the
/// open space floor in the caps depends on it (and the designs and checks read it from here).
pub fn analyse_as(input: &SiteInput, bounds: Option<&[Pt]>, building_type: BuildingType) -> Result<Analysis, PlotError> {
    analyse_full(input, bounds, &RuleSet::default(), building_type)
}

/// [`analyse_with`] and [`analyse_as`] together: the rules shaping the allowed space and the building type.
pub fn analyse_full(input: &SiteInput, bounds: Option<&[Pt]>, rules: &RuleSet, building_type: BuildingType) -> Result<Analysis, PlotError> {
    let plot = validate_plot(&input.plot, bounds)?;
    let n = plot.ring.len();
    if input.edges.len() != n {
        return Err(PlotError::EdgeCountMismatch { corners: n, edges: input.edges.len() });
    }
    let edges: Vec<Edge> = plot.edge_src.iter().map(|&s| input.edges[s]).collect();
    let groups = road_groups(&edges);
    let mut warnings = vec![];
    if groups.is_empty() {
        warnings.push(Warning::NoRoadEdge);
    }

    // T-03: 12 m of continuous frontage on a road at least 10 m wide (18 m above 30,000 m2)
    let ok10 = best_frontage(&plot.ring, &edges, HIGHRISE_ROAD).filter(|f| f.1 >= HIGHRISE_FRONTAGE);
    let ok18 = best_frontage(&plot.ring, &edges, HIGHRISE_ROAD_LARGE).filter(|f| f.1 >= HIGHRISE_FRONTAGE);
    let shown = ok10.or_else(|| best_frontage(&plot.ring, &edges, 0.0));
    let highrise = HighriseAccess {
        allowed: ok10.is_some(),
        road: shown.map(|f| f.0),
        frontage: shown.map_or(0.0, |f| f.1),
        width: shown.map_or(0.0, |f| f.2),
        allows_over_30000: ok18.is_some(),
    };
    if !highrise.allowed {
        warnings.push(Warning::HighRiseNotAllowed);
    }

    let is_road: Vec<bool> = edges.iter().map(|e| e.road_width().is_some()).collect();
    let widths: Vec<f64> = edges.iter().map(|e| e.road_width().unwrap_or(0.0)).collect();
    let cuts = chamfers(&plot.ring, &is_road, &widths);
    let roads = road_limits(&plot.ring, &edges, &groups);
    let all_on = RuleSet::default();
    // one class's allowed space with the rules in `on`
    let build = |class: HeightClass, on: &RuleSet| {
        let d: Vec<f64> = edges
            .iter()
            .map(|e| match e {
                Edge::Road { .. } if !on.road_setback => 0.0,
                Edge::Road { width, .. } => road_setback(*width, class),
                Edge::Neighbour if !on.neighbour_setback => 0.0,
                Edge::Neighbour => neighbour_setback(class),
            })
            .collect();
        let footprint = setback(&plot.ring, &d, if on.corner_cut { &cuts } else { &[] });
        let mut limits = if on.road_plane { roads.clone() } else { vec![] };
        let cap = class.max_height();
        if cap.is_finite() && on.height_cap {
            limits.push(Limit { c0: cap, g: [0.0, 0.0], floor: f64::NEG_INFINITY, beyond: None, source: LimitSource::ClassCap });
        }
        (d, footprint, limits)
    };

    let mut envelopes = vec![];
    for class in HeightClass::ALL {
        if class == HeightClass::High && !highrise.allowed {
            continue;
        }
        let (d, footprint, mut limits) = build(class, rules);
        if limits.is_empty() && *rules != all_on {
            // nothing left limits the height: draw it cut off well above the full-rules top
            let (d0, f0, l0) = build(class, &all_on);
            let full = Envelope::new(class, d0, f0, l0, Caps::new(plot.area, &input.zone, class, highrise.allows_over_30000));
            let top = full_top(&full);
            limits.push(Limit {
                c0: (top * OPEN_SKY_RATIO).max(top + OPEN_SKY_MIN),
                g: [0.0, 0.0],
                floor: f64::NEG_INFINITY,
                beyond: None,
                source: LimitSource::NoLimit,
            });
        }
        if footprint.is_empty() {
            warnings.push(Warning::EmptyEnvelope { class });
        }
        let caps = Caps::for_type(plot.area, &input.zone, class, highrise.allows_over_30000, building_type);
        envelopes.push(Envelope::new(class, d, footprint, limits, caps));
    }

    Ok(Analysis { plot, edges, zone: input.zone.clone(), building_type, highrise, envelopes, warnings, all_rules: *rules == all_on })
}
