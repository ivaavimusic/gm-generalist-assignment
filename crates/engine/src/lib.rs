//! Plot feasibility engine for Bangkok (Thonglor and Ekkamai demo area).
//!
//! Pipeline, each step a pure function: validate the plot, classify edges, per-edge setbacks for
//! each height class, height limit from the road planes and the class cap, FAR and open space caps.
//! Coordinates are local metres (see [`LocalFrame`]). Rule ids refer to research/02 and research/01.

pub mod caps;
pub mod envelope;
pub mod frame;
pub mod geom;
pub mod mesh;
pub mod rules;
pub mod setback;
pub mod validate;

pub use caps::{Caps, Zone};
pub use envelope::{Envelope, Limit, LimitSource};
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
    /// edge to the far edge of the road (right of way), in metres.
    Road { road: u32, width: f64 },
}

impl Edge {
    pub fn road(road: u32, width: f64) -> Self {
        Edge::Road { road, width }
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
    pub highrise: HighriseAccess,
    /// one per allowed height class, in order Low, Mid, High
    pub envelopes: Vec<Envelope>,
    pub warnings: Vec<Warning>,
}

impl Analysis {
    pub fn envelope(&self, class: HeightClass) -> Option<&Envelope> {
        self.envelopes.iter().find(|e| e.class == class)
    }
}

struct RoadGroup {
    road: u32,
    width: f64,
    edges: Vec<usize>,
    frontage: f64,
}

fn road_groups(ring: &[Pt], edges: &[Edge]) -> Vec<RoadGroup> {
    let n = ring.len();
    let mut groups: Vec<RoadGroup> = vec![];
    for (i, e) in edges.iter().enumerate() {
        if let Edge::Road { road, width } = *e {
            let l = len(sub(ring[(i + 1) % n], ring[i]));
            match groups.iter_mut().find(|g| g.road == road) {
                Some(g) => {
                    g.width = g.width.max(width);
                    g.edges.push(i);
                    g.frontage += l;
                }
                None => groups.push(RoadGroup { road, width, edges: vec![i], frontage: l }),
            }
        }
    }
    groups
}

fn seg_seg_dist(a: Pt, b: Pt, c: Pt, d: Pt) -> f64 {
    if segments_touch(a, b, c, d) {
        return 0.0;
    }
    seg_dist(a, c, d).min(seg_dist(b, c, d)).min(seg_dist(c, a, b)).min(seg_dist(d, a, b))
}

/// Road height planes (H-02). Where roads of unequal width meet at a corner or lie within 60 m of
/// each other, the wider road may be used (H-03, H-04); that plane is higher everywhere the
/// narrower road would have been the nearest, so the narrower road's planes are dropped. Roads
/// that are not superseded all apply and the lowest governs (conservative, see DECISIONS.md).
fn road_limits(ring: &[Pt], groups: &[RoadGroup]) -> Vec<Limit> {
    let n = ring.len();
    let edge = |i: usize| (ring[i], ring[(i + 1) % n]);
    let near = |g: &RoadGroup, h: &RoadGroup| {
        g.edges.iter().any(|&i| {
            h.edges.iter().any(|&j| {
                let ((a, b), (c, d)) = (edge(i), edge(j));
                seg_seg_dist(a, b, c, d) <= WIDER_ROAD_RANGE
            })
        })
    };
    let mut out = vec![];
    for g in groups {
        let superseded = groups.iter().any(|h| h.width > g.width + 1e-9 && near(g, h));
        if superseded {
            continue;
        }
        for &i in &g.edges {
            let (a, b) = edge(i);
            let l = len(sub(b, a));
            let nrm = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
            let k = HEIGHT_PLANE_RATIO;
            out.push(Limit {
                c0: k * (g.width - dot(a, nrm)),
                g: [k * nrm[0], k * nrm[1]],
                floor: k * g.width,
                source: LimitSource::Road { road: g.road, width: g.width },
            });
        }
    }
    out
}

/// Full analysis of a site: validation, then the allowed space and caps for each height class.
pub fn analyse(input: &SiteInput, bounds: Option<&[Pt]>) -> Result<Analysis, PlotError> {
    let plot = validate_plot(&input.plot, bounds)?;
    let n = plot.ring.len();
    if input.edges.len() != n {
        return Err(PlotError::EdgeCountMismatch { corners: n, edges: input.edges.len() });
    }
    let edges: Vec<Edge> = plot.edge_src.iter().map(|&s| input.edges[s]).collect();
    let groups = road_groups(&plot.ring, &edges);
    let mut warnings = vec![];
    if groups.is_empty() {
        warnings.push(Warning::NoRoadEdge);
    }

    let best = groups
        .iter()
        .filter(|g| g.frontage >= HIGHRISE_FRONTAGE)
        .max_by(|a, b| a.width.partial_cmp(&b.width).unwrap())
        .or_else(|| groups.iter().max_by(|a, b| a.width.partial_cmp(&b.width).unwrap()));
    let highrise = match best {
        Some(g) => HighriseAccess {
            allowed: g.frontage >= HIGHRISE_FRONTAGE && g.width >= HIGHRISE_ROAD,
            road: Some(g.road),
            frontage: g.frontage,
            width: g.width,
            allows_over_30000: g.frontage >= HIGHRISE_FRONTAGE && g.width >= HIGHRISE_ROAD_LARGE,
        },
        None => HighriseAccess { allowed: false, road: None, frontage: 0.0, width: 0.0, allows_over_30000: false },
    };
    if !highrise.allowed {
        warnings.push(Warning::HighRiseNotAllowed);
    }

    let is_road: Vec<bool> = edges.iter().map(|e| e.road_width().is_some()).collect();
    let widths: Vec<f64> = edges.iter().map(|e| e.road_width().unwrap_or(0.0)).collect();
    let cuts = chamfers(&plot.ring, &is_road, &widths);
    let roads = road_limits(&plot.ring, &groups);

    let mut envelopes = vec![];
    for class in HeightClass::ALL {
        if class == HeightClass::High && !highrise.allowed {
            continue;
        }
        let d: Vec<f64> = edges
            .iter()
            .map(|e| match e {
                Edge::Road { width, .. } => road_setback(*width, class),
                Edge::Neighbour => neighbour_setback(class),
            })
            .collect();
        let footprint = setback(&plot.ring, &d, &cuts);
        let mut limits = roads.clone();
        let cap = class.max_height();
        if cap.is_finite() {
            limits.push(Limit { c0: cap, g: [0.0, 0.0], floor: f64::NEG_INFINITY, source: LimitSource::ClassCap });
        }
        if footprint.is_empty() {
            warnings.push(Warning::EmptyEnvelope { class });
        }
        let caps = Caps::new(plot.area, &input.zone, class);
        envelopes.push(Envelope::new(class, d, footprint, limits, caps));
    }

    Ok(Analysis { plot, edges, zone: input.zone.clone(), highrise, envelopes, warnings })
}
