//! Generated designs (PRD section 5). Three strategies, each built from the plot and the rules,
//! never from a pre-made shape:
//! - A full block: the allowed outline itself, floor by floor, trimmed by a line parallel to the
//!   entry road so the ground footprint leaves the open space the rules need.
//! - B slender tower: the largest clean rectangle that fits (sides 8 to 40 m, plate at most
//!   1,200 m² and 40% of the plot), stacked tall.
//! - C podium and tower: a wide base (lobby plus parking levels at 4.5 m) and a rectangular tower
//!   above it, at least 3 m in from the podium edge.
//!
//! Every floor is the strategy's plate clipped to the allowed space at the floor's own top height
//! (`Envelope::slice`), so each floor area is exact and the total floor area is their sum.
//! Floors are added until the floor area cap or the height limit stops them; the top floor is
//! trimmed to land on the floor area cap. Each strategy is tried in every height class and the
//! one with the most floor area that passes every check wins (see `designs`).
use crate::checks::{self, Check, Facts, class_for};
use crate::envelope::Envelope;
use crate::geom::*;
use crate::massing::*;
use crate::mesh::Mesh;
use crate::rules::*;
use crate::{Analysis, Edge};
use serde::{Deserialize, Serialize, Serializer};
use std::cell::RefCell;
use std::collections::HashMap;

/// Floor-to-floor heights (stated assumption, TECHNICAL_FRAMEWORK section 3).
pub const FLOOR_HEIGHT: f64 = 3.0;
/// Office floor-to-floor (stated assumption): 3.00 m clear for offices (Reg 55 cl.22, D-03) plus
/// about 1 m of slab, beams and ceiling services.
pub const OFFICE_FLOOR_HEIGHT: f64 = 4.0;
pub const PODIUM_FLOOR_HEIGHT: f64 = 4.5;
pub const PODIUM_MAX_FLOORS: usize = 4;
/// Tower walls stand at least this far in from the podium edge.
pub const TOWER_INSET: f64 = 3.0;
/// Estimates (stated assumptions): net-to-gross 75%, average unit 35 m².
pub const NET_TO_GROSS: f64 = 0.75;
pub const AVG_UNIT: f64 = 35.0;
/// Parking (BMA 2544 cl.83 to 85): 1 car per unit of 60 m² or more; large buildings 1 per 120 m².
pub const PARKING_UNIT_MIN: f64 = 60.0;
pub const PARKING_AREA_PER_CAR: f64 = 120.0;
/// Gross parking floor per car (2.4 x 5.0 m stall, half of a 6 m aisle, ramps): sizes the podium.
pub const PARKING_GROSS_PER_CAR: f64 = 30.0;
/// EIA for condos (T-06): 80 units or 4,000 m².
pub const EIA_UNITS: usize = 80;
pub const EIA_AREA: f64 = 4_000.0;
/// EIA for offices (stated assumption, no threshold found in research): 10,000 m² of floor area,
/// the extra-large line.
pub const OFFICE_EIA_AREA: f64 = 10_000.0;
/// Office parking (BMA 2544 cl.83(6), 84(6)): offices of 300 m² or more, 1 car per 60 m².
pub const OFFICE_PARKING_MIN_GFA: f64 = 300.0;
pub const OFFICE_PARKING_AREA_PER_CAR: f64 = 60.0;
/// Large building (T-01): over 2,000 m², or 15 m tall and over 1,000 m².
pub const LARGE_GFA: f64 = 2_000.0;
pub const LARGE_HEIGHT: f64 = 15.0;
pub const LARGE_GFA_TALL: f64 = 1_000.0;
/// Smallest ground plate or tower plate worth offering.
pub const MIN_PLATE: f64 = 100.0;
/// An upper floor smaller than this ends the stack.
pub const MIN_FLOOR: f64 = 30.0;
pub const MIN_SIDE: f64 = 8.0;
pub const TOWER_MAX_SIDE: f64 = 40.0;
pub const TOWER_MAX_PLATE: f64 = 1_200.0;
pub const SLENDER_MAX_COVERAGE: f64 = 0.40;
/// Tower plate at most this share of the podium, so the tower reads as narrower.
pub const TOWER_MAX_SHARE: f64 = 0.60;
const MAX_FLOORS: usize = 300;
const RASTER: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MassingStrategy {
    FullBlock,
    SlenderTower,
    PodiumTower,
}

impl MassingStrategy {
    pub const ALL: [MassingStrategy; 3] = [MassingStrategy::FullBlock, MassingStrategy::SlenderTower, MassingStrategy::PodiumTower];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FloorUse {
    Lobby,
    Parking,
    Residential,
    Office,
}

/// Typical floor of a building type: floor-to-floor height and use.
pub fn typical_floor(t: BuildingType) -> (f64, FloorUse) {
    match t {
        BuildingType::Condo => (FLOOR_HEIGHT, FloorUse::Residential),
        BuildingType::Office => (OFFICE_FLOOR_HEIGHT, FloorUse::Office),
    }
}

/// Floor area per required car that sizes the podium parking (condo: the large-building rule,
/// office: its own rule).
fn parking_area_per_car(t: BuildingType) -> f64 {
    match t {
        BuildingType::Condo => PARKING_AREA_PER_CAR,
        BuildingType::Office => OFFICE_PARKING_AREA_PER_CAR,
    }
}

fn ser_mm<S: Serializer>(m: &Multi, s: S) -> Result<S::Ok, S::Error> {
    let r = |v: f64| (v * 1000.0).round() / 1000.0;
    let rounded: Multi = m.iter().map(|sh| sh.iter().map(|ring| ring.iter().map(|p| [r(p[0]), r(p[1])]).collect()).collect()).collect();
    rounded.serialize(s)
}

#[derive(Clone, Debug, Serialize)]
pub struct Floor {
    pub z0: f64,
    pub z1: f64,
    #[serde(rename = "use")]
    pub use_: FloorUse,
    /// m², cut down to the 0.01 m² below (reported value); the design's reported floor area is
    /// the sum of these
    pub area: f64,
    /// m², the plate's exact area: every limit, class and check is decided on this
    #[serde(skip)]
    pub exact: f64,
    /// floor plate, local metres (rounded to the millimetre in JSON)
    #[serde(serialize_with = "ser_mm")]
    pub outline: Multi,
}

/// Why the stack of floors ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stop {
    /// floor area cap reached (FAR, class cap or zone size gate)
    FloorAreaCap,
    /// the next floor does not fit under the road height plane
    HeightLimit,
    /// the next floor would pass the height class limit (9 m or under 23 m)
    ClassHeight,
    FloorLimit,
}

#[derive(Clone, Debug, Serialize)]
pub struct Estimates {
    /// residential floors x net-to-gross / average unit (0 for an office)
    pub units: usize,
    pub residential_area: f64,
    /// office floors (0 for a condo)
    pub office_area: f64,
    /// higher of the use rule and the large-building rule (P-03)
    pub parking: usize,
    /// the use's own rule: condo P-01 (units of 60 m² or more, none at the 35 m² average);
    /// office 1 per 60 m² of non-parking floor area from 300 m² (BMA 2544 cl.84(6))
    pub parking_by_use: usize,
    /// P-01: units of 60 m² or more (condo only)
    pub parking_by_units: usize,
    /// P-02: large buildings, 1 per 120 m² of non-parking floor area
    pub parking_by_area: usize,
    /// cars the parking floors hold at 30 m² each (podium designs)
    pub parking_capacity: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct Design {
    pub strategy: MassingStrategy,
    pub building_type: BuildingType,
    /// the class whose rules the finished design falls under (by its height and floor area)
    pub class: HeightClass,
    /// the class whose allowed space it was generated in
    pub generated_in: HeightClass,
    /// CCW edge the front faces
    pub entry_edge: usize,
    pub floors: Vec<Floor>,
    pub height: f64,
    /// reported floor area: the sum of the floors' reported areas, so the column adds up. Class,
    /// caps and checks use the exact area, which is at most a hundredth per floor above this
    pub gfa: f64,
    /// exact floor area / plot area
    pub far: f64,
    /// most floor area this design could have had (FAR, class cap, zone gate)
    pub gfa_cap: f64,
    pub gfa_cap_exclusive: bool,
    /// area covered by the building seen from above
    pub ground_footprint: f64,
    /// plot minus ground footprint (stated assumption)
    pub open_space: f64,
    pub open_space_share: f64,
    pub min_open_space: f64,
    pub permeable_needed: f64,
    pub estimates: Estimates,
    pub large_building: bool,
    pub extra_large: bool,
    pub eia_required: bool,
    /// the EIA threshold used is a stated assumption (offices)
    pub eia_estimated: bool,
    /// what the zone allows for this type on this plot
    pub use_limit: checks::UseLimit,
    pub stopped_by: Stop,
    pub checks: Vec<Check>,
    pub passed: usize,
    pub failed: usize,
    pub mesh: Mesh,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Unfit {
    pub code: &'static str,
    pub message: String,
}

fn unfit(code: &'static str, message: impl Into<String>) -> Unfit {
    Unfit { code, message: message.into() }
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum DesignResult {
    Fit(Box<Design>),
    Unfit { strategy: MassingStrategy, reason: Unfit },
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct DesignOptions {
    /// CCW edge the entry is on (corner plots); default the widest road edge
    #[serde(default)]
    pub entry_edge: Option<usize>,
    /// within 500 m of a mass-transit station (opens the ย.5 to ย.7 size gate)
    #[serde(default)]
    pub near_station: bool,
}

#[derive(Clone, Copy, PartialEq)]
enum Keep {
    /// keep the part nearer the entry edge
    Front,
    /// keep the part further from it
    Back,
}

struct Ctx<'a> {
    a: &'a Analysis,
    opts: &'a DesignOptions,
    entry: usize,
    /// unit normal of the entry edge, into the plot
    inward: Pt,
    /// direction of the entry edge, for rectangle alignment
    entry_angle: f64,
    /// floor-to-floor height and use of a typical floor for the building type
    ftf: f64,
    upper: FloorUse,
    use_limit: checks::UseLimit,
    cache: RefCell<HashMap<(HeightClass, i64), Multi>>,
}

impl Ctx<'_> {
    fn slice(&self, env: &Envelope, z: f64) -> Multi {
        let key = (env.class, (z * 1e4).round() as i64);
        if let Some(m) = self.cache.borrow().get(&key) {
            return m.clone();
        }
        let m = env.slice(z);
        self.cache.borrow_mut().insert(key, m.clone());
        m
    }

    /// Most floor area for this class: its cap, and at most what the zone allows the building
    /// type (condo 10,000 m² where the ย.5 to ย.7 gate is shut, office limits by zone).
    fn gfa_cap(&self, env: &Envelope) -> (f64, bool) {
        let (mut cap, mut ex) = (env.caps.max_gfa, env.caps.max_gfa_exclusive);
        if let Some(m) = self.use_limit.max_gfa
            && cap > m
        {
            cap = m;
            ex = false;
        }
        (cap, ex)
    }

    /// The part of `m` on one side of a line parallel to the entry edge, with area at most `target`
    /// (as close to it as bisection gets).
    fn trim(&self, m: &Multi, target: f64, keep: Keep) -> Multi {
        let full = multi_area(m);
        if full <= target {
            return m.clone();
        }
        if target <= 0.0 {
            return vec![];
        }
        let n = self.inward;
        let s: Vec<f64> = m.iter().flatten().flatten().map(|p| dot(n, *p)).collect();
        let (smin, smax) = s.iter().fold((f64::MAX, f64::MIN), |(a, b), &v| (a.min(v), b.max(v)));
        let bb = bbox_ring(m, 1.0);
        let cut = |c: f64| {
            let poly = match keep {
                Keep::Front => clip_halfplane(&bb, n, c),
                Keep::Back => clip_halfplane(&bb, [-n[0], -n[1]], -c),
            };
            if poly.len() < 3 { vec![] } else { intersect(m, &vec![vec![ccw(poly)]]) }
        };
        // Front: area grows with c. Back: area shrinks with c.
        let (mut lo, mut hi) = (smin, smax);
        let mut best = vec![];
        for _ in 0..34 {
            let mid = 0.5 * (lo + hi);
            let piece = cut(mid);
            let a = multi_area(&piece);
            let small_enough = a <= target;
            if small_enough {
                best = piece;
            }
            match (keep, small_enough) {
                (Keep::Front, true) | (Keep::Back, false) => lo = mid,
                _ => hi = mid,
            }
        }
        best
    }
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// Cut down to the 0.01 below, so a reported floor area never overstates the exact one (the
/// 1e-7 absorbs float noise on values that are exactly on a hundredth).
fn cut2(v: f64) -> f64 {
    ((v * 100.0 + 1e-7).floor() / 100.0).max(0.0)
}

fn floor_of(z0: f64, z1: f64, use_: FloorUse, outline: Multi) -> Floor {
    let exact = multi_area(&outline);
    Floor { z0, z1, use_, area: cut2(exact), exact, outline }
}

/// One floor in a stack plan: floor-to-floor height, use, and the plate before clipping.
type Plan<'b> = dyn Fn(usize) -> (f64, FloorUse, &'b Multi) + 'b;

/// Stack floors from the ground up. Each floor is the plan's plate clipped to the allowed space at
/// the floor's top. Stops at the floor area cap (trimming the last floor onto it), the height
/// class limit, or when the next floor is too small (road plane).
fn stack(ctx: &Ctx, env: &Envelope, plan: &Plan) -> (Vec<Floor>, Stop) {
    let (cap, exclusive) = ctx.gfa_cap(env);
    // decided on exact areas; an exclusive cap (under 10,000 m²) keeps a hundredth clear of it
    let target = if exclusive { cap - 0.01 } else { cap };
    let mut floors: Vec<Floor> = vec![];
    let mut gfa = 0.0;
    let mut z0 = 0.0;
    for j in 0..MAX_FLOORS {
        let (ftf, use_, base) = plan(j);
        let z1 = z0 + ftf;
        if z1 > env.class.max_height() + 1e-9 {
            return (floors, Stop::ClassHeight);
        }
        let plate = intersect(base, &ctx.slice(env, z1));
        let a = multi_area(&plate);
        if a < MIN_FLOOR {
            return (floors, Stop::HeightLimit);
        }
        if gfa + a > target + 1e-9 {
            let remaining = target - gfa;
            if remaining >= MIN_FLOOR {
                let part = ctx.trim(&plate, remaining - 0.01, Keep::Back);
                let pa = multi_area(&part);
                if pa >= MIN_FLOOR && gfa + pa <= target {
                    floors.push(floor_of(z0, z1, use_, part));
                }
            }
            return (floors, Stop::FloorAreaCap);
        }
        gfa += a;
        floors.push(floor_of(z0, z1, use_, plate));
        z0 = z1;
    }
    (floors, Stop::FloorLimit)
}

/// Exact total floor area (what limits and checks use).
fn gfa_of(floors: &[Floor]) -> f64 {
    floors.iter().map(|f| f.exact).sum()
}

/// Area seen from above. Floors are nested by construction (each plate sits inside the one
/// below), so this is the ground floor; any part of an upper floor outside it is added on top
/// (an upper bound, so the open space is never overstated).
fn coverage(floors: &[Floor]) -> f64 {
    let Some(first) = floors.first() else { return 0.0 };
    let ground = &first.outline;
    let mut area = multi_area(ground);
    let mut last: Option<&Multi> = None;
    for f in &floors[1..] {
        if last.is_some_and(|l| *l == f.outline) {
            continue;
        }
        last = Some(&f.outline);
        area += multi_area(&difference(&f.outline, ground));
    }
    area
}

struct Candidate {
    floors: Vec<Floor>,
    stop: Stop,
    class_gen: HeightClass,
}

impl Candidate {
    fn gfa(&self) -> f64 {
        gfa_of(&self.floors)
    }
}

fn better(a: &Option<Candidate>, b: &Candidate) -> bool {
    a.as_ref().is_none_or(|x| b.gfa() > x.gfa() + 1e-6)
}

fn no_area() -> Unfit {
    unfit("no_buildable_area", "No buildable area after setbacks")
}

fn lobby_then(j: usize, rest: FloorUse) -> FloorUse {
    if j == 0 { FloorUse::Lobby } else { rest }
}

/// A. The allowed outline, trimmed so the ground footprint leaves the open space needed.
fn full_block(ctx: &Ctx, env: &Envelope) -> Result<Candidate, Unfit> {
    let fp = &env.footprint;
    if fp.is_empty() {
        return Err(no_area());
    }
    let (cap, _) = ctx.gfa_cap(env);
    let caps = &env.caps;
    let mut best: Option<Candidate> = None;
    // open space depends on the floor area: start from the cap, then once more from the result
    let mut est = cap;
    for _ in 0..2 {
        let m = caps.max_footprint(est) - 0.01;
        if m < MIN_PLATE {
            break;
        }
        let keeps: &[Keep] = if env.footprint_area <= m { &[Keep::Front] } else { &[Keep::Front, Keep::Back] };
        for &keep in keeps {
            let plate = ctx.trim(fp, m, keep);
            if multi_area(&plate) < MIN_PLATE {
                continue;
            }
            let (floors, stop) = stack(ctx, env, &|j| (ctx.ftf, lobby_then(j, ctx.upper), &plate));
            let c = Candidate { floors, stop, class_gen: env.class };
            if c.floors.is_empty() || coverage(&c.floors) > caps.max_footprint(c.gfa()) + 1e-6 {
                continue;
            }
            if better(&best, &c) {
                best = Some(c);
            }
        }
        match &best {
            Some(b) if b.gfa() < est - 1.0 => est = b.gfa(),
            _ => break,
        }
    }
    best.ok_or_else(|| unfit("plate_too_small", format!("Ground floor under {MIN_PLATE} m² once the open space is kept")))
}

/// Heights at which to look for a tower plate: from `z_from` up to where the tower would reach
/// the floor area cap. A plate found higher up sits deeper in the plot and rises further.
fn levels(z_from: f64, h_top: f64, need: f64) -> Vec<f64> {
    let top = h_top.min(z_from + need);
    if !top.is_finite() || top <= z_from {
        return vec![z_from];
    }
    (0..4).map(|k| z_from + (top - z_from) * k as f64 / 4.0).collect()
}

/// B. Largest clean rectangle, stacked tall.
fn slender_tower(ctx: &Ctx, env: &Envelope) -> Result<Candidate, Unfit> {
    let fp = &env.footprint;
    if fp.is_empty() {
        return Err(no_area());
    }
    let (cap, _) = ctx.gfa_cap(env);
    let plot = ctx.a.plot.area;
    let m = env.caps.max_footprint(cap).min(SLENDER_MAX_COVERAGE * plot).min(TOWER_MAX_PLATE) - 0.01;
    if m < MIN_PLATE {
        return Err(unfit("plate_too_small", format!("Tower plate under {MIN_PLATE} m² once the open space is kept")));
    }
    let lim = RectLimits { max_side: TOWER_MAX_SIDE, min_side: MIN_SIDE };
    let h_top = env.max_height();
    let mut best: Option<Candidate> = None;
    let mut found = false;
    for z in levels(0.0, h_top, ctx.ftf * (cap / m).ceil()) {
        let region = if z <= 0.0 { fp.clone() } else { ctx.slice(env, z) };
        let angles = candidate_angles(&region, 5.0, Some(ctx.entry_angle));
        let Some(r) = best_rect(&region, &angles, RASTER, lim, Some(ctx.entry_angle)) else { continue };
        let r = r.shrink_to(m, MIN_SIDE);
        if r.area() < MIN_PLATE {
            continue;
        }
        found = true;
        let plate = r.multi();
        let (floors, stop) = stack(ctx, env, &|j| (ctx.ftf, lobby_then(j, ctx.upper), &plate));
        let c = Candidate { floors, stop, class_gen: env.class };
        if !c.floors.is_empty() && better(&best, &c) {
            best = Some(c);
        }
    }
    match best {
        Some(b) => Ok(b),
        None if found => Err(unfit("height_limit", "The height limit leaves no room for a tower floor")),
        None => Err(unfit("no_rectangle", format!("No clean rectangle of at least {MIN_SIDE} by {MIN_SIDE} m and {MIN_PLATE} m² fits"))),
    }
}

/// C. Podium (lobby and parking at 4.5 m) with a tower set in from its edge.
fn podium_tower(ctx: &Ctx, env: &Envelope) -> Result<Candidate, Unfit> {
    let fp = &env.footprint;
    if fp.is_empty() {
        return Err(no_area());
    }
    let (cap, _) = ctx.gfa_cap(env);
    let podium = ctx.trim(fp, env.caps.max_footprint(cap) - 0.01, Keep::Front);
    let pa = multi_area(&podium);
    if pa < MIN_PLATE {
        return Err(unfit("plate_too_small", format!("Podium under {MIN_PLATE} m² once the open space is kept")));
    }
    // parking levels for about 1 car per 120 m² (office 60 m²) of the cap, at 30 m² of parking
    // floor per car
    let cars = (cap / parking_area_per_car(ctx.a.building_type)).ceil();
    let parking_floors = ((cars * PARKING_GROSS_PER_CAR / pa).ceil() as usize).clamp(1, PODIUM_MAX_FLOORS - 1);
    let mut p = 1 + parking_floors;
    while p > 1 && p as f64 * PODIUM_FLOOR_HEIGHT + ctx.ftf > env.class.max_height() + 1e-9 {
        p -= 1;
    }
    let z_p = p as f64 * PODIUM_FLOOR_HEIGHT;
    if z_p + ctx.ftf > env.class.max_height() + 1e-9 {
        return Err(unfit("no_room_for_tower", "The height class leaves no room for a tower above the podium"));
    }
    let raw = RectLimits { max_side: TOWER_MAX_SIDE + 2.0 * TOWER_INSET, min_side: MIN_SIDE + 2.0 * TOWER_INSET };
    let tower_cap = TOWER_MAX_PLATE.min(TOWER_MAX_SHARE * pa);
    let h_top = env.max_height();
    let mut best: Option<Candidate> = None;
    let mut found = false;
    // the podium alone used up the floor area cap
    let mut capped = false;
    for z in levels(z_p + ctx.ftf, h_top, ctx.ftf * (cap / tower_cap.max(MIN_PLATE)).ceil()) {
        let region = intersect(&podium, &ctx.slice(env, z));
        let angles = candidate_angles(&region, 5.0, Some(ctx.entry_angle));
        let Some(r) = best_rect(&region, &angles, RASTER, raw, Some(ctx.entry_angle)) else { continue };
        let Some(t) = r.inset(TOWER_INSET) else { continue };
        let t = t.shrink_to(tower_cap, MIN_SIDE);
        if t.area() < MIN_PLATE {
            continue;
        }
        found = true;
        let tower = t.multi();
        let (floors, stop) = stack(ctx, env, &|j| {
            if j < p {
                (PODIUM_FLOOR_HEIGHT, lobby_then(j, FloorUse::Parking), &podium)
            } else {
                (ctx.ftf, ctx.upper, &tower)
            }
        });
        if floors.len() <= p {
            capped |= stop == Stop::FloorAreaCap;
            continue;
        }
        let c = Candidate { floors, stop, class_gen: env.class };
        if better(&best, &c) {
            best = Some(c);
        }
    }
    match best {
        Some(b) => Ok(b),
        None if found && capped => Err(unfit("no_room_for_tower", "The podium uses all the floor area allowed, so no tower fits above it")),
        None if found => Err(unfit("no_room_for_tower", "The height limit leaves no room for a tower above the podium")),
        None => Err(unfit(
            "tower_too_small",
            format!("Tower plate under {MIN_PLATE} m² after a {TOWER_INSET} m inset from the podium"),
        )),
    }
}

/// Slabs as extruded prisms; consecutive floors with the same outline share one prism.
/// Roofs first (`top_indices`), then walls.
pub fn design_mesh(floors: &[Floor]) -> Mesh {
    let mut runs: Vec<(f64, f64, &Multi)> = vec![];
    for f in floors {
        match runs.last_mut() {
            Some(r) if *r.2 == f.outline && (r.1 - f.z0).abs() < 1e-9 => r.1 = f.z1,
            _ => runs.push((f.z0, f.z1, &f.outline)),
        }
    }
    let mm = |v: f64| ((v * 1000.0).round() / 1000.0) as f32;
    let mut pos: Vec<f32> = vec![];
    let push = |pos: &mut Vec<f32>, p: Pt, z: f64| {
        pos.extend([mm(p[0]), mm(p[1]), mm(z)]);
        (pos.len() / 3 - 1) as u32
    };
    let mut idx: Vec<u32> = vec![];
    for (_, z1, m) in &runs {
        for shape in m.iter() {
            let (vs, tri) = triangulate(shape);
            let base = pos.len() / 3;
            for p in &vs {
                push(&mut pos, *p, *z1);
            }
            idx.extend(tri.iter().map(|&i| (base + i) as u32));
        }
    }
    let top = idx.len();
    for (z0, z1, m) in &runs {
        for ring in m.iter().flatten() {
            let n = ring.len();
            for i in 0..n {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                let i0 = push(&mut pos, a, *z0);
                let i1 = push(&mut pos, b, *z0);
                let i2 = push(&mut pos, b, *z1);
                let i3 = push(&mut pos, a, *z1);
                idx.extend([i0, i1, i2, i0, i2, i3]);
            }
        }
    }
    Mesh { positions: pos, indices: idx, top_indices: top }
}

fn finish(ctx: &Ctx, strategy: MassingStrategy, c: Candidate) -> Design {
    let a = ctx.a;
    let gfa = c.gfa();
    let height = c.floors.last().map_or(0.0, |f| f.z1);
    let class = class_for(height, gfa);
    let ground = coverage(&c.floors);
    let open_space = (a.plot.area - ground).max(0.0);
    let min_open = (a.zone.osr * gfa).max(a.building_type.open_space_floor() * a.plot.area);
    let slice = |env: &Envelope, z: f64| ctx.slice(env, z);
    let checks = checks::checklist(
        a,
        &Facts { floors: &c.floors, height, gfa, open_space, class, near_station: ctx.opts.near_station },
        &slice,
    );
    let passed = checks.iter().filter(|k| k.pass).count();
    let gen_env = a.envelope(c.class_gen).expect("generated in an existing envelope");
    let (gfa_cap, gfa_cap_exclusive) = ctx.gfa_cap(gen_env);

    let area_of = |u: FloorUse| -> f64 { c.floors.iter().filter(|f| f.use_ == u).map(|f| f.exact).sum() };
    let residential_area = area_of(FloorUse::Residential);
    let office_area = area_of(FloorUse::Office);
    let parking_area = area_of(FloorUse::Parking);
    let units = (residential_area * NET_TO_GROSS / AVG_UNIT).floor() as usize;
    let large_building = gfa > LARGE_GFA || c.floors.iter().any(|f| f.exact > LARGE_GFA) || (height >= LARGE_HEIGHT && gfa > LARGE_GFA_TALL);
    // every unit is at the 35 m² average, so none reaches 60 m² (P-01 gives no cars)
    let parking_by_units = if AVG_UNIT >= PARKING_UNIT_MIN { units } else { 0 };
    let parking_by_area = if large_building { ((gfa - parking_area) / PARKING_AREA_PER_CAR).ceil().max(0.0) as usize } else { 0 };
    let parking_by_use = match a.building_type {
        BuildingType::Condo => parking_by_units,
        BuildingType::Office if gfa >= OFFICE_PARKING_MIN_GFA => ((gfa - parking_area) / OFFICE_PARKING_AREA_PER_CAR).ceil().max(0.0) as usize,
        BuildingType::Office => 0,
    };
    let (eia_required, eia_estimated) = match a.building_type {
        BuildingType::Condo => (units >= EIA_UNITS || gfa >= EIA_AREA, false),
        BuildingType::Office => (gfa >= OFFICE_EIA_AREA, true),
    };
    let estimates = Estimates {
        units,
        residential_area: r2(residential_area),
        office_area: r2(office_area),
        parking: parking_by_use.max(parking_by_area),
        parking_by_use,
        parking_by_units,
        parking_by_area,
        parking_capacity: (parking_area / PARKING_GROSS_PER_CAR).floor() as usize,
    };
    let mesh = design_mesh(&c.floors);
    Design {
        strategy,
        building_type: a.building_type,
        class,
        generated_in: c.class_gen,
        entry_edge: ctx.entry,
        height,
        // reported: the sum of the reported floors (r2 only clears float noise from the sum)
        gfa: r2(c.floors.iter().map(|f| f.area).sum()),
        far: gfa / a.plot.area,
        gfa_cap,
        gfa_cap_exclusive,
        ground_footprint: ground,
        open_space,
        open_space_share: open_space / a.plot.area,
        min_open_space: min_open,
        permeable_needed: PERMEABLE_SHARE * min_open,
        estimates,
        large_building,
        extra_large: gfa >= EXTRA_LARGE_GFA,
        eia_required,
        eia_estimated,
        use_limit: ctx.use_limit.clone(),
        stopped_by: c.stop,
        failed: checks.len() - passed,
        passed,
        checks,
        mesh,
        floors: c.floors,
    }
}

/// Default entry: the widest road edge (longest on ties), else the longest edge.
pub fn default_entry(a: &Analysis) -> usize {
    let n = a.plot.ring.len();
    let elen = |i: usize| len(sub(a.plot.ring[(i + 1) % n], a.plot.ring[i]));
    let key = |i: usize| match a.edges[i] {
        Edge::Road { width, .. } => (1, width, elen(i)),
        Edge::Neighbour => (0, 0.0, elen(i)),
    };
    (0..n).max_by(|&i, &j| key(i).partial_cmp(&key(j)).unwrap()).unwrap_or(0)
}

/// All three strategies. For each, every height class's allowed space is tried; the design with
/// the most floor area that passes every check is kept (ties go to the less strict class).
/// A design is checked against the rules of the class it actually falls under: one built in the
/// high-rise space that ends under 23 m and under 10,000 m² is held to the Mid or Low rules.
pub fn designs(a: &Analysis, opts: &DesignOptions) -> Vec<DesignResult> {
    let n = a.plot.ring.len();
    let entry = opts.entry_edge.filter(|&e| e < n).unwrap_or_else(|| default_entry(a));
    let (p, q) = (a.plot.ring[entry], a.plot.ring[(entry + 1) % n]);
    let l = len(sub(q, p));
    let inward = [-(q[1] - p[1]) / l, (q[0] - p[0]) / l];
    let (ftf, upper) = typical_floor(a.building_type);
    let use_limit = checks::use_limit(a, opts.near_station);
    if !a.all_rules {
        // rules switched off are for looking only: a design must follow every rule
        let reason = unfit("rules_off", "Designs need every rule switched on");
        return MassingStrategy::ALL.iter().map(|&s| DesignResult::Unfit { strategy: s, reason: reason.clone() }).collect();
    }
    if !use_limit.modelled {
        // the zone's rule for this type was not read: say so rather than pass
        let reason = unfit("use_not_modelled", "Office rules for this zone are not in the tool yet");
        return MassingStrategy::ALL.iter().map(|&s| DesignResult::Unfit { strategy: s, reason: reason.clone() }).collect();
    }
    let ctx = Ctx { a, opts, entry, inward, entry_angle: (q[1] - p[1]).atan2(q[0] - p[0]), ftf, upper, use_limit, cache: RefCell::new(HashMap::new()) };
    MassingStrategy::ALL
        .iter()
        .map(|&s| {
            let mut best: Option<Design> = None;
            let mut reasons: Vec<Unfit> = vec![];
            for env in &a.envelopes {
                let made = match s {
                    MassingStrategy::FullBlock => full_block(&ctx, env),
                    MassingStrategy::SlenderTower => slender_tower(&ctx, env),
                    MassingStrategy::PodiumTower => podium_tower(&ctx, env),
                };
                // a one-storey building is all its main use, its entrance inside; past that, a building
                // with no floor of its use (only a lobby or parking) is not a condo or an office
                let made = made.and_then(|mut c| {
                    if c.floors.len() == 1 && c.floors[0].use_ == FloorUse::Lobby {
                        c.floors[0].use_ = ctx.upper;
                    }
                    if c.floors.iter().any(|f| f.use_ == ctx.upper) {
                        Ok(c)
                    } else {
                        Err(unfit("no_use_floor", "Only a lobby fits under the zone's limit for this use"))
                    }
                });
                match made {
                    Ok(c) => {
                        let d = finish(&ctx, s, c);
                        // passing beats failing, then more floor area; envelopes run Low, Mid,
                        // High, so a tie keeps the less strict class
                        let wins = match &best {
                            None => true,
                            Some(b) if (d.failed == 0) != (b.failed == 0) => d.failed == 0,
                            Some(b) => d.gfa > b.gfa + 1e-6,
                        };
                        if wins {
                            best = Some(d);
                        }
                    }
                    Err(r) => reasons.push(r),
                }
            }
            match best {
                Some(d) => DesignResult::Fit(Box::new(d)),
                None => {
                    let reason = reasons.iter().rev().find(|r| r.code != "no_buildable_area").cloned().unwrap_or_else(no_area);
                    DesignResult::Unfit { strategy: s, reason }
                }
            }
        })
        .collect()
}
