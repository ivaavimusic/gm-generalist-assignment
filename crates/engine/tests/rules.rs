//! Example-based tests for every rule the engine models. Numbers are worked by hand from
//! research/02-building-rules.md and research/01-zoning.md.
use engine::*;

fn rect(w: f64, d: f64) -> Vec<Pt> {
    vec![[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]]
}
fn close(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}
fn y9() -> Zone {
    Zone::new("ย.9", 7.0, 0.045)
}

// ---------------- plot validation ----------------

#[test]
fn accepts_ccw_rectangle() {
    let p = validate_plot(&rect(40.0, 30.0), None).unwrap();
    assert!(close(p.area, 1200.0, 1e-9));
    assert_eq!(p.edge_src, vec![0, 1, 2, 3]);
}

#[test]
fn reorients_cw_and_maps_edges() {
    let mut r = rect(40.0, 30.0);
    r.reverse(); // CW: (0,30) (40,30) (40,0) (0,0) after reverse -> [0,d],[w,d],[w,0],[0,0]
    let p = validate_plot(&r, None).unwrap();
    assert!(signed_area(&p.ring) > 0.0);
    // every CCW edge must be the same segment as the input edge it maps to
    let n = r.len();
    for (k, &src) in p.edge_src.iter().enumerate() {
        let (a, b) = (p.ring[k], p.ring[(k + 1) % n]);
        let (c, d) = (r[src], r[(src + 1) % n]);
        assert!((a == d && b == c) || (a == c && b == d), "edge {k} -> {src}");
    }
}

#[test]
fn strips_closing_duplicate() {
    let mut r = rect(20.0, 20.0);
    r.push(r[0]);
    let p = validate_plot(&r, None).unwrap();
    assert_eq!(p.ring.len(), 4);
}

#[test]
fn rejects_bad_plots() {
    use PlotError::*;
    assert!(matches!(validate_plot(&[[0.0, 0.0], [10.0, 0.0]], None), Err(TooFewCorners { .. })));
    let many: Vec<Pt> = (0..25).map(|i| {
        let t = std::f64::consts::TAU * i as f64 / 25.0;
        [100.0 * t.cos(), 100.0 * t.sin()]
    }).collect();
    assert!(matches!(validate_plot(&many, None), Err(TooManyCorners { .. })));
    let bowtie = vec![[0.0, 0.0], [30.0, 30.0], [30.0, 0.0], [0.0, 30.0]];
    assert!(matches!(validate_plot(&bowtie, None), Err(SelfIntersecting { .. })));
    assert!(matches!(validate_plot(&rect(9.0, 9.0), None), Err(TooSmall { .. })));
    assert!(matches!(validate_plot(&[[0.0, 0.0], [f64::NAN, 0.0], [10.0, 10.0]], None), Err(NotFinite)));
    let dup = vec![[0.0, 0.0], [40.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]];
    assert!(matches!(validate_plot(&dup, None), Err(ShortEdge { .. })));
    // a spike folding back on itself (adjacent edges overlap)
    let spike = vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [20.0, 30.0], [50.0, 30.0], [0.0, 30.0]];
    assert!(matches!(validate_plot(&spike, None), Err(SelfIntersecting { .. })));
    // a vertex touching a non-adjacent edge
    let touch = vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [20.0, 0.0], [0.0, 30.0]];
    assert!(matches!(validate_plot(&touch, None), Err(SelfIntersecting { .. })));
}

#[test]
fn accepts_concave_and_star() {
    let l = vec![[0.0, 0.0], [40.0, 0.0], [40.0, 15.0], [15.0, 15.0], [15.0, 40.0], [0.0, 40.0]];
    assert!(validate_plot(&l, None).is_ok());
    let star: Vec<Pt> = (0..10).map(|i| {
        let t = std::f64::consts::TAU * i as f64 / 10.0;
        let r = if i % 2 == 0 { 40.0 } else { 18.0 };
        [r * t.cos(), r * t.sin()]
    }).collect();
    assert!(validate_plot(&star, None).is_ok());
}

#[test]
fn bounds_are_enforced() {
    let bounds = rect(100.0, 100.0);
    let inside: Vec<Pt> = rect(40.0, 30.0).iter().map(|p| [p[0] + 10.0, p[1] + 10.0]).collect();
    assert!(validate_plot(&inside, Some(&bounds)).is_ok());
    let outside: Vec<Pt> = rect(40.0, 30.0).iter().map(|p| [p[0] + 80.0, p[1] + 10.0]).collect();
    assert!(matches!(validate_plot(&outside, Some(&bounds)), Err(PlotError::OutsideArea)));
}

// ---------------- setback distances ----------------

#[test]
fn road_setback_table() {
    use HeightClass::*;
    // < 10 m: 6 m from centreline, so 6 - w/2 from our boundary
    assert!(close(road_setback(4.0, Mid), 4.0, 1e-12));
    assert!(close(road_setback(6.0, Mid), 3.0, 1e-12));
    assert!(close(road_setback(8.0, Mid), 2.0, 1e-12));
    // 10 to 20 m: w / 10 from the road edge
    assert!(close(road_setback(10.0, Low), 1.0, 1e-12));
    assert!(close(road_setback(12.0, Low), 1.2, 1e-12));
    assert!(close(road_setback(19.5, Low), 1.95, 1e-12));
    // > 20 m: 2 m
    assert!(close(road_setback(24.0, Low), 2.0, 1e-12));
    // BMA 2544 cl.55: at least 2 m all round above 15 m (Mid can reach 23 m)
    assert!(close(road_setback(12.0, Mid), 2.0, 1e-12));
    // high-rise: 6 m from public road (Reg 33 cl.4)
    assert!(close(road_setback(24.0, High), 6.0, 1e-12));
    assert!(close(road_setback(4.0, High), 6.0, 1e-12));
}

#[test]
fn neighbour_setback_table() {
    assert_eq!(neighbour_setback(HeightClass::Low), 2.0);
    assert_eq!(neighbour_setback(HeightClass::Mid), 3.0);
    assert_eq!(neighbour_setback(HeightClass::High), 6.0);
}

#[test]
fn class_heights() {
    assert_eq!(HeightClass::Low.max_height(), 9.0);
    // Mid is "under 23 m": its cap sits just below, so nothing it allows is high-rise
    assert!(HeightClass::Mid.max_height() < 23.0 && HeightClass::Mid.max_height() >= 22.99);
    assert!(HeightClass::High.max_height().is_infinite());
    assert_eq!(HeightClass::for_height(9.0), HeightClass::Low);
    assert_eq!(HeightClass::for_height(9.01), HeightClass::Mid);
    assert_eq!(HeightClass::for_height(22.99), HeightClass::Mid);
    assert_eq!(HeightClass::for_height(23.0), HeightClass::High);
}

// ---------------- setback footprint ----------------

#[test]
fn rectangle_footprint_is_exact() {
    // road of 24 m on the bottom edge (2 m setback at Low), 2 m from neighbours on the rest
    let plot = validate_plot(&rect(40.0, 30.0), None).unwrap();
    let fp = setback(&plot.ring, &[2.0, 2.0, 2.0, 2.0], &[]);
    assert!(close(multi_area(&fp), 36.0 * 26.0, 1e-3), "{}", multi_area(&fp));
    let fp = setback(&plot.ring, &[2.0, 3.0, 3.0, 3.0], &[]);
    assert!(close(multi_area(&fp), 34.0 * 25.0, 1e-3), "{}", multi_area(&fp));
}

#[test]
fn setbacks_can_remove_everything() {
    let plot = validate_plot(&rect(11.0, 11.0), None).unwrap();
    assert!(setback(&plot.ring, &[6.0; 4], &[]).is_empty());
}

#[test]
fn thin_neck_splits_into_pieces() {
    // dumbbell: two 30 x 30 squares joined by a 4 m wide neck
    let d = vec![
        [0.0, 0.0], [30.0, 0.0], [30.0, 13.0], [50.0, 13.0], [50.0, 0.0], [80.0, 0.0],
        [80.0, 30.0], [50.0, 30.0], [50.0, 17.0], [30.0, 17.0], [30.0, 30.0], [0.0, 30.0],
    ];
    let plot = validate_plot(&d, None).unwrap();
    let fp = setback(&plot.ring, &vec![3.0; 12], &[]);
    assert_eq!(fp.len(), 2, "neck narrower than 2 x 3 m must split the footprint");
}

#[test]
fn corner_chamfer_cuts_sharp_road_corner() {
    // two roads meeting at 45 degrees with no setback: the 4 m chamfer must remove a corner triangle
    let tri = vec![[0.0, 0.0], [60.0, 0.0], [60.0, 60.0]];
    let plot = validate_plot(&tri, None).unwrap();
    let ch = chamfers(&plot.ring, &[true, false, true], &[10.0, 0.0, 10.0]);
    assert_eq!(ch.len(), 1, "only the corner where both edges are roads");
    let fp = setback(&plot.ring, &[0.0, 0.0, 0.0], &ch);
    let lost = plot.area - multi_area(&fp);
    // isosceles triangle with 4 m base and apex 45 degrees: height = 2 / tan(22.5 deg)
    let h = 2.0 / (22.5f64).to_radians().tan();
    assert!(close(lost, 0.5 * 4.0 * h, 1e-2), "lost {lost}");
}

#[test]
fn no_chamfer_on_obtuse_or_narrow_roads() {
    let plot = validate_plot(&rect(40.0, 30.0), None).unwrap();
    // 90 degrees but one road under 3 m wide
    assert!(chamfers(&plot.ring, &[true, true, false, false], &[10.0, 2.5, 0.0, 0.0]).is_empty());
    // a 150 degree corner between two roads
    let obtuse = vec![[0.0, 0.0], [40.0, 0.0], [40.0 + 30.0 * (30f64).to_radians().cos(), 30.0 * (30f64).to_radians().sin()], [0.0, 40.0]];
    let plot = validate_plot(&obtuse, None).unwrap();
    assert!(chamfers(&plot.ring, &[true, true, false, false], &[10.0, 10.0, 0.0, 0.0]).is_empty());
}

// ---------------- analysis and envelope ----------------

fn site(plot: Vec<Pt>, edges: Vec<Edge>) -> SiteInput {
    SiteInput { plot, edges, zone: y9() }
}

#[test]
fn single_road_envelope_and_plane() {
    // 40 x 60 plot, 10 m road on the bottom edge
    let a = analyse(&site(rect(40.0, 60.0), vec![Edge::road(1, 10.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour]), None).unwrap();
    let hi = a.envelope(HeightClass::High).expect("high-rise allowed on a 10 m road with 40 m frontage");
    // high-rise footprint: 6 m all round
    assert!(close(multi_area(&hi.footprint), 28.0 * 48.0, 1e-2));
    // the plane: h = 2 * (10 + y). At the front of the footprint (y = 6) h = 32 m.
    assert!(close(hi.height_at([20.0, 6.0]), 32.0, 1e-9));
    assert!(close(hi.height_at([20.0, 54.0]), 128.0, 1e-9));
    // up to 32 m the whole footprint is allowed; at z = 60 only y >= 20 remains
    assert!(close(multi_area(&hi.slice(32.0)), 28.0 * 48.0, 1e-2));
    assert!(close(multi_area(&hi.slice(60.0)), 28.0 * 34.0, 1e-2));
    assert!(hi.slice(128.5).is_empty());
    assert!(close(hi.max_height(), 128.0, 1e-6));
    // low class is capped at 9 m and uses 2 m setbacks (road 10 m -> 1 m, BMA 55 -> 1 m)
    let lo = a.envelope(HeightClass::Low).unwrap();
    assert!(close(lo.max_height(), 9.0, 1e-9));
    assert!(close(multi_area(&lo.footprint), 36.0 * 57.0, 1e-2));
    assert!(lo.slice(9.5).is_empty());
}

#[test]
fn corner_of_unequal_roads_uses_the_wider_road() {
    // 6 m soi on the left edge (edge 3), 24 m main road on the bottom (edge 0)
    let a = analyse(&site(rect(50.0, 50.0), vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::road(2, 6.0)]), None).unwrap();
    let hi = a.envelope(HeightClass::High).unwrap();
    // the soi's plane exists but is switched off within 60 m of the main road (all of this plot)
    let applying = |p: Pt| hi.limits.iter().filter(|l| matches!(l.source, LimitSource::Road { .. }) && l.applies(p)).count();
    assert_eq!(applying([7.0, 30.0]), 1);
    assert_eq!(applying([45.0, 45.0]), 1);
    // a point close to the soi still gets the main road's plane: 2 * (24 + y)
    assert!(close(hi.height_at([7.0, 30.0]), 2.0 * (24.0 + 30.0), 1e-9));
}

#[test]
fn far_apart_roads_take_the_lower_plane() {
    // 30 x 140 plot, 12 m roads on both short ends, 140 m apart (more than 60 m)
    let a = analyse(&site(rect(30.0, 140.0), vec![Edge::road(1, 12.0), Edge::Neighbour, Edge::road(2, 8.0), Edge::Neighbour]), None).unwrap();
    let hi = a.envelope(HeightClass::High).unwrap();
    // near the 8 m road at the top: 2 * (8 + (140 - y))
    assert!(close(hi.height_at([15.0, 130.0]), 2.0 * (8.0 + 10.0), 1e-9));
    // near the 12 m road at the bottom: 2 * (12 + y)
    assert!(close(hi.height_at([15.0, 10.0]), 2.0 * (12.0 + 10.0), 1e-9));
}

#[test]
fn narrow_soi_blocks_high_rise() {
    let a = analyse(&site(rect(40.0, 40.0), vec![Edge::road(1, 6.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour]), None).unwrap();
    assert!(a.envelope(HeightClass::High).is_none());
    assert!(!a.highrise.allowed);
    assert!(a.envelope(HeightClass::Mid).is_some());
}

#[test]
fn short_frontage_blocks_high_rise() {
    // 10 m frontage on a 24 m road is under the 12 m minimum
    let a = analyse(&site(rect(10.0, 60.0), vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour]), None).unwrap();
    assert!(!a.highrise.allowed);
}

#[test]
fn no_road_edge_is_a_warning() {
    let a = analyse(&site(rect(40.0, 40.0), vec![Edge::Neighbour; 4]), None).unwrap();
    assert!(a.warnings.contains(&Warning::NoRoadEdge));
    assert!(a.envelope(HeightClass::High).is_none());
}

#[test]
fn edge_attributes_follow_cw_input() {
    // CW input with the road on input edge 0; after reorientation the plane must still face that edge
    let cw = vec![[0.0, 0.0], [0.0, 60.0], [40.0, 60.0], [40.0, 0.0]]; // edge 0 is the left side x = 0
    let a = analyse(&site(cw, vec![Edge::road(1, 10.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour]), None).unwrap();
    let hi = a.envelope(HeightClass::High).unwrap();
    assert!(close(hi.height_at([10.0, 30.0]), 2.0 * (10.0 + 10.0), 1e-9));
}

#[test]
fn edge_count_must_match() {
    assert!(matches!(analyse(&site(rect(40.0, 40.0), vec![Edge::Neighbour; 3]), None), Err(PlotError::EdgeCountMismatch { .. })));
}

// ---------------- caps ----------------

#[test]
fn far_and_open_space_caps() {
    let c = Caps::new(1000.0, &y9(), HeightClass::Mid, false);
    assert!(close(c.max_gfa, 7000.0, 1e-9));
    // OSR is a share of floor area: 4.5% of 7,000 = 315, more than the 30% of plot (300) building-law floor
    assert!(close(c.min_open_space(7000.0), 315.0, 1e-9));
    // small GFA: the 30% of plot building-law minimum governs
    assert!(close(c.min_open_space(2000.0), 300.0, 1e-9));
    assert!(close(c.max_footprint(7000.0), 685.0, 1e-9));
    assert!(close(c.min_permeable(7000.0), 157.5, 1e-9));
}

#[test]
fn high_rise_far_ceiling() {
    // Reg 33 cl.5: high-rise FAR at most 10, even if a zone allowed more
    let c = Caps::new(1000.0, &Zone::new("test", 12.0, 0.03), HeightClass::High, true);
    assert!(close(c.max_gfa, 10_000.0, 1e-9));
}

// ---------------- local frame ----------------

#[test]
fn local_frame_scale_and_round_trip() {
    let f = LocalFrame::new(100.585, 13.728);
    let north = f.to_local([100.585, 13.738]);
    let east = f.to_local([100.595, 13.728]);
    // one hundredth of a degree: about 1106.3 m north, about 1081.6 m east at 13.73 N
    assert!(north[1] > 1105.5 && north[1] < 1107.0, "{:?}", north);
    assert!(east[0] > 1080.5 && east[0] < 1082.5, "{:?}", east);
    let p = [100.5873, 13.7311];
    let q = f.to_lonlat(f.to_local(p));
    assert!(close(p[0], q[0], 1e-12) && close(p[1], q[1], 1e-12));
}

// ---------------- mesh ----------------

#[test]
fn envelope_mesh_top_covers_footprint() {
    let a = analyse(&site(rect(40.0, 60.0), vec![Edge::road(1, 10.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour]), None).unwrap();
    for env in &a.envelopes {
        let m = envelope_mesh(env);
        assert!(close(m.top_area(), multi_area(&env.footprint), 1e-2), "{:?}", env.class);
        for v in m.positions.chunks(3) {
            let h = env.height_at([v[0] as f64, v[1] as f64]);
            assert!((v[2] as f64) <= h + 1e-3 && v[2] >= 0.0);
        }
        assert_eq!(m.indices.len() % 3, 0);
        assert!(m.indices.iter().all(|&i| (i as usize) < m.positions.len() / 3));
    }
}

// ---------------- audit 2026-12-04 (Codex) regressions ----------------

#[test]
fn low_and_mid_stay_under_extra_large() {
    // 50 x 50 m in ย.9 on a 6 m soi: FAR allows 17,500 m2, but without high-rise access a
    // building must stay under 10,000 m2 (Reg 33 extra-large)
    let a = analyse(&site(rect(50.0, 50.0), vec![Edge::road(1, 6.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour]), None).unwrap();
    for c in [HeightClass::Low, HeightClass::Mid] {
        let e = a.envelope(c).unwrap();
        assert!(close(e.caps.max_gfa, EXTRA_LARGE_GFA, 1e-9), "{c:?} {}", e.caps.max_gfa);
        assert!(e.caps.max_gfa_exclusive);
    }
}

#[test]
fn over_30000_needs_an_18_m_road() {
    let edges = |w| vec![Edge::road(1, w), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let a = analyse(&site(rect(80.0, 80.0), edges(10.0)), None).unwrap();
    let hi = a.envelope(HeightClass::High).unwrap();
    assert!(close(hi.caps.max_gfa, 30_000.0, 1e-9));
    assert!(!hi.caps.max_gfa_exclusive);
    let a = analyse(&site(rect(80.0, 80.0), edges(18.0)), None).unwrap();
    assert!(close(a.envelope(HeightClass::High).unwrap().caps.max_gfa, 7.0 * 6400.0, 1e-9));
}

#[test]
fn wider_road_reaches_only_60_m_along_the_narrow_road() {
    // 30 x 100 m corner plot: 24 m road on the bottom (30 m long), 6 m soi on the left (100 m long)
    let a = analyse(&site(rect(30.0, 100.0), vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::road(2, 6.0)]), None).unwrap();
    let hi = a.envelope(HeightClass::High).unwrap();
    // within 60 m of the main road: the main road's plane
    assert!(close(hi.height_at([6.0, 50.0]), 2.0 * (24.0 + 50.0), 1e-9));
    // beyond 60 m: the soi is nearer and its plane governs again
    assert!(close(hi.height_at([6.0, 90.0]), 2.0 * (6.0 + 6.0), 1e-9));
    // the slice above the soi plane must not reach past 60 m
    let s = hi.slice(100.0);
    for sh in &s { for r in sh { for p in r { assert!(p[1] <= 60.0 + 1e-6, "{p:?}"); } } }
    let m = envelope_mesh(hi);
    assert!(close(m.top_area(), multi_area(&hi.footprint), 1e-2));
}

#[test]
fn frontage_counts_only_qualifying_contiguous_edges() {
    // one road id, but 15 m of it is 6 m wide and only 5 m is 24 m wide: no 12 m of frontage on a 10 m road
    let plot = vec![[0.0, 0.0], [15.0, 0.0], [20.0, 0.0], [20.0, 40.0], [0.0, 40.0]];
    let a = analyse(&site(plot.clone(), vec![Edge::road(1, 6.0), Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour]), None).unwrap();
    assert!(!a.highrise.allowed);
    // two adjacent 12 m wide pieces of 15 m and 5 m: 20 m continuous, allowed
    let a = analyse(&site(plot, vec![Edge::road(1, 12.0), Edge::road(1, 12.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour]), None).unwrap();
    assert!(a.highrise.allowed);
    assert!(close(a.highrise.frontage, 20.0, 1e-9));
}
