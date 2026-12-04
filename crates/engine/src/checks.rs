//! The checklist for a design: each rule gives pass or fail with the value, the limit and the
//! rule id from research/02 (catalogue) and research/01 (zoning). Checks are computed from the
//! finished floors, independently of how they were generated: every floor is tested against the
//! allowed space of the class whose rules the design falls under, and every floor outline is
//! measured against every plot edge.
use crate::designs::Floor;
use crate::envelope::{Envelope, LimitSource};
use crate::geom::*;
use crate::rules::*;
use crate::{Analysis, Edge, best_frontage};
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Bound {
    /// value must be at most the limit
    AtMost,
    /// value must be strictly under the limit
    Under,
    /// value must be at least the limit
    AtLeast,
}

#[derive(Clone, Debug, Serialize)]
pub struct Check {
    /// rule id, see research/02 section 8 (and research/01 for zoning)
    pub id: &'static str,
    pub label: String,
    pub value: f64,
    pub limit: f64,
    pub bound: Bound,
    pub unit: &'static str,
    pub pass: bool,
    pub source: &'static str,
    /// plot edge (CCW index) for per-edge checks
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edge: Option<usize>,
}

/// Tolerances: geometry goes through a fixed-precision overlay, so allow a millimetre and
/// a hundredth of a square metre.
const TOL_LEN: f64 = 1e-3;
const TOL_AREA: f64 = 1e-2;

fn check(id: &'static str, label: impl Into<String>, value: f64, limit: f64, bound: Bound, unit: &'static str, source: &'static str) -> Check {
    let pass = match bound {
        Bound::AtMost => value <= limit + 1e-9,
        Bound::Under => value < limit,
        Bound::AtLeast => value >= limit - 1e-9,
    };
    Check { id, label: label.into(), value, limit, bound, unit, pass, source, edge: None }
}

/// The class whose rules a finished design falls under (Reg 33: 23 m or more, or 10,000 m2 or
/// more of floor area, is high-rise or extra-large).
pub fn class_for(height: f64, gfa: f64) -> HeightClass {
    if height >= HIGH_RISE_HEIGHT || gfa >= EXTRA_LARGE_GFA { HeightClass::High } else { HeightClass::for_height(height) }
}

/// Zone number of a residential zone code ("ย.9" or "ย.9-19" gives 9).
fn residential_zone(code: &str) -> Option<u32> {
    code.strip_prefix("ย.").and_then(|rest| rest.split(|c: char| !c.is_ascii_digit()).next()).and_then(|d| d.parse::<u32>().ok())
}

/// Zones ย.5 to ย.7 allow a residential building over 10,000 m2 only on a 30 m road or within
/// 500 m of a station (Comprehensive Plan 2556 cl.12 to 14, frontage per cl.36).
pub fn zone_has_size_gate(code: &str) -> bool {
    residential_zone(code).is_some_and(|n| (5..=7).contains(&n))
}
pub const SIZE_GATE_GFA: f64 = 10_000.0;
pub const SIZE_GATE_ROAD: f64 = 30.0;
pub const SIZE_GATE_FRONTAGE: f64 = 30.0;

/// The size gate is met by the plot: 30 m of frontage on a road of 30 m or more, or a station.
pub fn size_gate_open(a: &Analysis, near_station: bool) -> bool {
    near_station || best_frontage(&a.plot.ring, &a.edges, SIZE_GATE_ROAD).is_some_and(|f| f.1 >= SIZE_GATE_FRONTAGE)
}

/// A zone's limit on offices (Comprehensive Plan 2556, read in the Gazette text): offices over
/// `free` m2 are banned unless the plot is on a road of `road` m or more (with a plot side of that
/// length, cl.36) or within 500 m of a station, and then only up to `gated` m2.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OfficeGate {
    pub free: f64,
    pub gated: f64,
    pub road: f64,
    pub source: &'static str,
}

/// Office limits of the zones in the demo area. `None`: not read for this zone (not modelled).
/// ย.7 cl.14(13): over 1,000 m2 banned, except up to 10,000 m2 on a 16 m road or near a station.
/// ย.9 cl.16(10): over 10,000 m2 needs a 16 m road or a station. ย.10 cl.17(10): 12 m road.
pub fn office_gate(code: &str) -> Option<OfficeGate> {
    match residential_zone(code)? {
        7 => Some(OfficeGate { free: 1_000.0, gated: 10_000.0, road: 16.0, source: "Comprehensive Plan 2556 cl.14(13), cl.36" }),
        9 => Some(OfficeGate { free: 10_000.0, gated: f64::INFINITY, road: 16.0, source: "Comprehensive Plan 2556 cl.16(10), cl.36" }),
        10 => Some(OfficeGate { free: 10_000.0, gated: f64::INFINITY, road: 12.0, source: "Comprehensive Plan 2556 cl.17(10), cl.36" }),
        _ => None,
    }
}

/// What the zone allows for the building type on this plot.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct UseLimit {
    pub building_type: BuildingType,
    /// false when the zone's rule for this type was not read (office outside ย.7, ย.9, ย.10):
    /// the designs then say so instead of passing
    pub modelled: bool,
    /// floor area allowed without the road or station condition (`None`: no limit)
    pub free_up_to: Option<f64>,
    /// floor area allowed once the condition is met (`None`: no limit)
    pub gated_up_to: Option<f64>,
    /// road right of way, and plot side along it, that meets the condition (m)
    pub road: f64,
    /// the plot meets the condition (road, or a station within 500 m)
    pub open: bool,
    /// most floor area the zone allows this type on this plot (`None`: no limit)
    pub max_gfa: Option<f64>,
    pub source: &'static str,
}

fn finite(v: f64) -> Option<f64> {
    v.is_finite().then_some(v)
}

/// The zone's limit for the analysis' building type.
pub fn use_limit(a: &Analysis, near_station: bool) -> UseLimit {
    let t = a.building_type;
    let (free, gated, road, source) = match t {
        BuildingType::Condo if zone_has_size_gate(&a.zone.code) => (SIZE_GATE_GFA, f64::INFINITY, SIZE_GATE_ROAD, "Comprehensive Plan 2556 cl.12 to 14, cl.36"),
        BuildingType::Condo => (f64::INFINITY, f64::INFINITY, 0.0, "Comprehensive Plan 2556"),
        BuildingType::Office => match office_gate(&a.zone.code) {
            Some(g) => (g.free, g.gated, g.road, g.source),
            None => {
                return UseLimit {
                    building_type: t,
                    modelled: false,
                    free_up_to: None,
                    gated_up_to: None,
                    road: 0.0,
                    open: false,
                    max_gfa: None,
                    source: "Comprehensive Plan 2556",
                };
            }
        },
    };
    let open = if t == BuildingType::Condo {
        free.is_finite() && size_gate_open(a, near_station)
    } else {
        near_station || best_frontage(&a.plot.ring, &a.edges, road).is_some_and(|f| f.1 >= road)
    };
    let max = if open { gated } else { free };
    UseLimit { building_type: t, modelled: true, free_up_to: finite(free), gated_up_to: finite(gated), road, open, max_gfa: finite(max), source }
}

/// 10000 as "10,000".
fn thousands(v: f64) -> String {
    let s = (v.round() as i64).to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Setbacks of a class, per CCW edge (from the envelope when it exists, else from the rules).
pub fn class_setbacks(a: &Analysis, class: HeightClass) -> Vec<f64> {
    match a.envelope(class) {
        Some(e) => e.setbacks.clone(),
        None => a
            .edges
            .iter()
            .map(|e| match e {
                Edge::Road { width, .. } => road_setback(*width, class),
                Edge::Neighbour => neighbour_setback(class),
            })
            .collect(),
    }
}

fn setback_rule(edge: &Edge, class: HeightClass) -> (&'static str, &'static str) {
    if class == HeightClass::High {
        return ("S-10", "Reg 33 cl.4");
    }
    match edge {
        Edge::Neighbour if class == HeightClass::Low => ("S-06", "Reg 55 cl.50(1), BMA 2544 cl.54"),
        Edge::Neighbour => ("S-07", "Reg 55 cl.50(2), BMA 2544 cl.54"),
        Edge::Road { width, .. } => {
            let base = if *width < 10.0 { (6.0 - width / 2.0).max(0.0) } else if *width <= 20.0 { width / 10.0 } else { 2.0 };
            let all_round = if class == HeightClass::Low { 1.0 } else { 2.0 };
            if all_round > base {
                ("S-09", "BMA 2544 cl.55")
            } else if *width < 10.0 {
                ("S-02", "Reg 55 cl.41(1), BMA 2544 cl.50")
            } else if *width <= 20.0 {
                ("S-03", "Reg 55 cl.41(2), BMA 2544 cl.50")
            } else {
                ("S-04", "Reg 55 cl.41(3), BMA 2544 cl.50")
            }
        }
    }
}

fn seg_seg_dist(a: Pt, b: Pt, c: Pt, d: Pt) -> f64 {
    if segments_touch(a, b, c, d) {
        return 0.0;
    }
    seg_dist(a, c, d).min(seg_dist(b, c, d)).min(seg_dist(c, a, b)).min(seg_dist(d, a, b))
}

/// Road height plane at `p` (H-02 to H-04), taking the high side where `p` sits on step lines:
/// the limit jumps there, and overlay rounding can put a boundary vertex a hair onto the low side.
pub fn road_limit(env: &Envelope, p: Pt) -> f64 {
    let at = |side: Pt| {
        env.limits
            .iter()
            .filter(|l| matches!(l.source, LimitSource::Road { .. }) && l.applies(side))
            .map(|l| l.at(p))
            .fold(f64::INFINITY, f64::min)
    };
    let near: Vec<_> = env.domain_lines().into_iter().filter(|b| (dot(b.n, p) - b.c).abs() < 1e-3).collect();
    // where two step lines cross (each narrow edge has its own), the high side is off all of them
    let off_all = near.iter().fold(p, |q, b| [q[0] - 2e-3 * b.n[0], q[1] - 2e-3 * b.n[1]]);
    near.iter().fold(at(p).max(at(off_all)), |h, b| h.max(at([p[0] - 2e-3 * b.n[0], p[1] - 2e-3 * b.n[1]])))
}

/// What the checklist needs to know about a finished design.
pub struct Facts<'a> {
    pub floors: &'a [Floor],
    pub height: f64,
    pub gfa: f64,
    pub open_space: f64,
    pub class: HeightClass,
    pub near_station: bool,
}

/// Every rule as a check. `slice(env, z)` is the allowed plate of `env` for a floor topping at `z`.
pub fn checklist(a: &Analysis, f: &Facts, slice: &dyn Fn(&Envelope, f64) -> Multi) -> Vec<Check> {
    let class = f.class;
    let plot_area = a.plot.area;
    let env = a.envelope(class);
    let mut out = vec![];

    // floor area: zoning FAR (and the 10:1 high-rise ceiling, T-05)
    let far_cap = match env {
        Some(e) => e.caps.far,
        None if class == HeightClass::High => a.zone.far.min(HIGHRISE_FAR_MAX),
        None => a.zone.far,
    };
    let far_id = if class == HeightClass::High && a.zone.far > HIGHRISE_FAR_MAX { "T-05" } else { "FAR" };
    out.push(check(far_id, "Floor area ratio", f.gfa / plot_area, far_cap, Bound::AtMost, "", "Comprehensive Plan 2556, Reg 33 cl.5"));

    // floor area by class
    match class {
        HeightClass::Low | HeightClass::Mid => out.push(check(
            "T-02",
            "Floor area under 10,000 m² so not extra-large",
            f.gfa,
            EXTRA_LARGE_GFA,
            Bound::Under,
            "m²",
            "Reg 33 cl.1",
        )),
        HeightClass::High => {
            let need = if f.gfa > HIGHRISE_LARGE_GFA { HIGHRISE_ROAD_LARGE } else { HIGHRISE_ROAD };
            let frontage = best_frontage(&a.plot.ring, &a.edges, need).map_or(0.0, |r| r.1);
            let label = if need > HIGHRISE_ROAD { "High-rise access, 12 m of frontage on a road of 18 m or more" } else { "High-rise access, 12 m of frontage on a road of 10 m or more" };
            out.push(check("T-03", label, frontage, HIGHRISE_FRONTAGE, Bound::AtLeast, "m", "Reg 33 cl.2"));
        }
    }

    // what the zone allows for this use: the condo size gate in ย.5 to ย.7, office limits
    let lim = use_limit(a, f.near_station);
    match a.building_type {
        BuildingType::Condo if lim.free_up_to.is_some() => {
            let mut c = check("Z-GATE", "Over 10,000 m² needs a 30 m road or a station within 500 m", f.gfa, SIZE_GATE_GFA, Bound::AtMost, "m²", lim.source);
            if lim.open {
                c.pass = true;
            }
            out.push(c);
        }
        BuildingType::Condo => {}
        BuildingType::Office => {
            let free = lim.free_up_to.unwrap_or(f64::INFINITY);
            let label = match lim.gated_up_to {
                Some(g) if lim.open => format!("Office up to {} m² in this zone", thousands(g)),
                _ => format!("Office over {} m² needs a {} m road or a station within 500 m", thousands(free), lim.road),
            };
            if lim.open && lim.gated_up_to.is_none() && f.gfa > free {
                // above the free size with no cap once the condition is met: the check is the
                // condition itself, the road width (a station within 500 m also meets it)
                let width = best_frontage(&a.plot.ring, &a.edges, lim.road).filter(|r| r.1 >= lim.road).map_or(0.0, |r| r.2);
                let label = format!("Office over {} m² needs a {} m road or a station within 500 m", thousands(free), lim.road);
                let mut c = check("Z-USE", label, width, lim.road, Bound::AtLeast, "m", lim.source);
                c.pass = true;
                out.push(c);
            } else {
                let limit = if lim.open { lim.gated_up_to.unwrap_or(free) } else { free };
                out.push(check("Z-USE", label, f.gfa, limit, Bound::AtMost, "m²", lim.source));
            }
        }
    }

    // open space: zoning OSR (share of floor area) and the building-law share of the plot (30%
    // residential, 10% other buildings)
    let osr = a.zone.osr;
    out.push(check("OSR", "Open space for the zone", f.open_space, osr * f.gfa, Bound::AtLeast, "m²", "Comprehensive Plan 2556"));
    let (os_id, os_src) = if class == HeightClass::High { ("O-03", "Reg 33 cl.6") } else { ("O-01", "Reg 55 cl.33, BMA 2544 cl.52") };
    let floor_share = a.building_type.open_space_floor();
    let os_label = format!("Open space at least {}% of the plot", (floor_share * 100.0).round());
    out.push(check(os_id, os_label, f.open_space, floor_share * plot_area, Bound::AtLeast, "m²", os_src));
    let need_open = (osr * f.gfa).max(floor_share * plot_area);
    out.push(check("PERM", "Room for the permeable half of the open space", f.open_space, PERMEABLE_SHARE * need_open, Bound::AtLeast, "m²", "Comprehensive Plan 2556"));

    // height: road planes and the class cap
    if let Some(env) = env {
        let roads = env.limits.iter().any(|l| matches!(l.source, LimitSource::Road { .. }));
        if roads {
            let mut clearance = f64::INFINITY;
            for fl in f.floors {
                for p in fl.outline.iter().flatten().flatten() {
                    clearance = clearance.min(road_limit(env, *p) - fl.z1);
                }
            }
            let id = if env.domain_lines().is_empty() { "H-02" } else { "H-04" };
            let mut c = check(id, "Under the road height plane on every floor", clearance, 0.0, Bound::AtLeast, "m", "Reg 55 cl.44 to 46, BMA 2544 cl.49");
            c.pass = clearance >= -TOL_LEN;
            out.push(c);
        }
    }
    if class != HeightClass::High {
        let label = if class == HeightClass::Low { "Height up to 9 m" } else { "Height under 23 m so not high-rise" };
        out.push(check("H-06", label, f.height, class.max_height(), Bound::AtMost, "m", "Reg 33 cl.1"));
    }

    // setbacks, measured from every floor outline to every plot edge
    let d = class_setbacks(a, class);
    let ring = &a.plot.ring;
    let n = ring.len();
    let mut uniq: Vec<&Multi> = vec![];
    for fl in f.floors {
        if !uniq.iter().any(|u| **u == fl.outline) {
            uniq.push(&fl.outline);
        }
    }
    for i in 0..n {
        let (a0, b0) = (ring[i], ring[(i + 1) % n]);
        let mut dist = f64::INFINITY;
        for m in &uniq {
            for r in m.iter().flatten() {
                let k = r.len();
                for j in 0..k {
                    dist = dist.min(seg_seg_dist(r[j], r[(j + 1) % k], a0, b0));
                }
            }
        }
        let (id, src) = setback_rule(&a.edges[i], class);
        let what = match a.edges[i] {
            Edge::Road { width, .. } => format!("Setback from the {width} m road on edge {}", i + 1),
            Edge::Neighbour => format!("Setback from the neighbour on edge {}", i + 1),
        };
        let mut c = check(id, what, dist, d[i], Bound::AtLeast, "m", src);
        c.pass = dist >= d[i] - TOL_LEN;
        c.edge = Some(i);
        out.push(c);
    }

    // inside the allowed space of this class on every floor (setbacks, chamfers, planes, cap)
    let worst = match env {
        Some(env) => f.floors.iter().map(|fl| multi_area(&difference(&fl.outline, &slice(env, fl.z1)))).fold(0.0, f64::max),
        None => f.floors.iter().map(|fl| multi_area(&fl.outline)).fold(0.0, f64::max),
    };
    let mut c = check("ENV", "Inside the allowed space on every floor", worst, 0.0, Bound::AtMost, "m²", "Envelope of all rules above");
    c.pass = worst <= TOL_AREA;
    out.push(c);
    out
}
