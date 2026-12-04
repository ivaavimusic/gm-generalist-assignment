//! Example tests for generated designs, with numbers worked by hand (zone ย.9: FAR 7, OSR 4.5%).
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
fn fit(r: &DesignResult) -> &Design {
    match r {
        DesignResult::Fit(d) => d,
        DesignResult::Unfit { strategy, reason } => panic!("{strategy:?} unfit {reason:?}"),
    }
}
fn run(plot: Vec<Pt>, edges: Vec<Edge>, zone: Zone, opts: DesignOptions) -> (Analysis, Vec<DesignResult>) {
    let a = analyse(&SiteInput { plot, edges, zone }, None).unwrap();
    let d = designs(&a, &opts);
    (a, d)
}
fn all_pass(d: &Design) {
    let failed: Vec<_> = d.checks.iter().filter(|c| !c.pass).collect();
    assert!(failed.is_empty(), "{:?} failed {failed:?}", d.strategy);
}

/// 40 x 30 m (1,200 m²) on a 24 m road. High allowed (40 m frontage on 24 m).
/// FAR cap 7 x 1,200 = 8,400 m². High setbacks 6 m everywhere: footprint 28 x 18 = 504 m².
/// Open space needed max(4.5% x 8,400, 30% x 1,200) = 378 m², so the footprint may be 822 m².
#[test]
fn rectangle_on_main_road() {
    let edges = vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let (_, out) = run(rect(40.0, 30.0), edges, y9(), DesignOptions::default());
    assert_eq!(out.len(), 3);

    // A: 504 m² per floor, 16 floors = 8,064, top floor trimmed to 335.99 -> 8,399.99 m², 51 m
    let a = fit(&out[0]);
    all_pass(a);
    assert_eq!(a.strategy, MassingStrategy::FullBlock);
    assert_eq!(a.class, HeightClass::High);
    assert_eq!(a.floors.len(), 17);
    assert!(a.floors[..16].iter().all(|f| close(f.area, 504.0, 0.01)));
    assert!(close(a.floors[16].area, 335.99, 0.011));
    assert!(close(a.gfa, 8399.99, 0.011));
    assert!(close(a.height, 51.0, 1e-9));
    assert!(close(a.far, 7.0, 1e-4));
    assert!(close(a.open_space, 696.0, 0.01));
    assert_eq!(a.stopped_by, Stop::FloorAreaCap);
    // units: (8,399.99 - 504 lobby) x 0.75 / 35 = 169.2 -> 169; parking 8,399.99 / 120 -> 70
    assert_eq!(a.estimates.units, 169);
    assert_eq!(a.estimates.parking_by_units, 0);
    assert_eq!(a.estimates.parking, 70);
    assert!(a.eia_required && a.large_building && !a.extra_large);
    assert_eq!(a.floors[0].use_, FloorUse::Lobby);

    // B: plate at most 40% of the plot = 480 m² (less 0.01): 17 floors of 479.99 and a top floor
    let b = fit(&out[1]);
    all_pass(b);
    assert_eq!(b.class, HeightClass::High);
    // reported floors are cut down to the 0.01 below their exact area (audit 2026-12-04 finding 1),
    // and the overlay's fixed precision can put a 479.99 m² plate a hair under it
    assert!(b.floors[..17].iter().all(|f| close(f.area, 479.99, 0.011)));
    assert!(close(b.gfa, 8399.99, 0.2) && b.gfa <= 8400.0, "{}", b.gfa);
    assert!(close(b.height, 54.0, 1e-9));
    assert!(b.open_space > a.open_space);

    // C: cars 8,400 / 120 = 70, x 30 m² = 2,100 m² of parking -> 3 levels (the most) + lobby.
    // Tower at most 60% of the 504 m² podium, 3 m in from its edge.
    let c = fit(&out[2]);
    all_pass(c);
    assert_eq!(c.floors[0].use_, FloorUse::Lobby);
    assert!(c.floors[1..4].iter().all(|f| f.use_ == FloorUse::Parking && close(f.z1 - f.z0, 4.5, 1e-9)));
    assert!(c.floors[4..].iter().all(|f| f.use_ == FloorUse::Residential && close(f.z1 - f.z0, 3.0, 1e-9)));
    assert!(close(c.floors[4].z0, 18.0, 1e-9));
    assert!(c.floors[4].area <= 0.6 * 504.0 + 1e-6);
    assert_eq!(c.estimates.parking_capacity, (3.0 * 504.0 / 30.0) as usize);
}

/// L-shape (2,850 m²) on a 6 m soi: no high-rise (road under 10 m), so Mid at most and under
/// 10,000 m². Mid setbacks 3 m (soi: 6 m from the centreline = 3 m from the edge; neighbours 3 m).
/// Open space max(4.5% x 9,999.99, 30% x 2,850) = 855 m², footprint at most 1,995 m².
#[test]
fn l_shape_on_soi() {
    let l = vec![[0.0, 0.0], [60.0, 0.0], [60.0, 25.0], [30.0, 25.0], [30.0, 70.0], [0.0, 70.0]];
    let mut edges = vec![Edge::Neighbour; 6];
    edges[0] = Edge::road(1, 6.0);
    let (an, out) = run(l, edges, y9(), DesignOptions::default());
    assert!(an.envelope(HeightClass::High).is_none());

    // A: setback footprint about 2,108 m², trimmed to 1,994.99; 5 floors = 9,974.95 (a 6th would pass 10,000)
    let a = fit(&out[0]);
    all_pass(a);
    assert_eq!(a.class, HeightClass::Mid);
    assert_eq!(a.floors.len(), 5);
    assert!(close(a.gfa, 5.0 * 1994.99, 0.1), "{}", a.gfa);
    assert!(a.gfa < 10_000.0);
    assert!(a.open_space >= 855.0 - 1e-6);
    assert_eq!(a.stopped_by, Stop::FloorAreaCap);

    // B: largest rectangle with sides up to 40 m: the 24 m wide arm, 24 x 40 = 960 m²; 7 floors to 21 m
    let b = fit(&out[1]);
    all_pass(b);
    assert_eq!(b.class, HeightClass::Mid);
    assert_eq!(b.floors.len(), 7);
    assert!(close(b.floors[0].area, 960.0, 0.5), "{}", b.floors[0].area);
    assert_eq!(b.stopped_by, Stop::ClassHeight);

    // C: podium and a tower, all under 23 m
    let c = fit(&out[2]);
    all_pass(c);
    assert_eq!(c.class, HeightClass::Mid);
    assert!(c.height < 23.0);
}

/// Corner plot 50 x 40 m (2,000 m²): 24 m road on edge 0, 6 m road on edge 3. The wider road's
/// plane covers the plot (it is 40 m deep, under 60 m). High footprint 38 x 28 = 1,064 m².
#[test]
fn corner_plot() {
    let edges = vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::road(2, 6.0)];
    let (_, out) = run(rect(50.0, 40.0), edges.clone(), y9(), DesignOptions::default());
    let a = fit(&out[0]);
    all_pass(a);
    assert_eq!(a.entry_edge, 0, "default entry is the widest road");
    // 13 x 1,064 = 13,832, top floor 167.99 -> 13,999.99 m² = FAR 7
    assert_eq!(a.floors.len(), 14);
    assert!(close(a.gfa, 13999.99, 0.011));
    assert!(a.checks.iter().any(|c| c.id == "T-03" && c.pass));
    // every edge has its own setback check
    assert_eq!(a.checks.iter().filter(|c| c.edge.is_some()).count(), 4);
    for d in &out {
        all_pass(fit(d));
    }

    // entry on the soi side: designs still pass and face edge 3
    let (_, out) = run(rect(50.0, 40.0), edges, y9(), DesignOptions { entry_edge: Some(3), near_station: false });
    for d in &out {
        let d = fit(d);
        all_pass(d);
        assert_eq!(d.entry_edge, 3);
    }
}

/// ย.7 (FAR 5): 50 x 60 m = 3,000 m² allows 15,000 m², but over 10,000 m² needs a 30 m road or a
/// station within 500 m. On a 24 m road the designs stop at 10,000 m²; near a station they go on.
#[test]
fn y7_size_gate() {
    let y7 = Zone::new("ย.7", 5.0, 0.06);
    let edges = vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let (_, out) = run(rect(50.0, 60.0), edges.clone(), y7.clone(), DesignOptions::default());
    for r in &out {
        let d = fit(r);
        all_pass(d);
        assert!(d.gfa <= 10_000.0 + 1e-6, "{:?} {}", d.strategy, d.gfa);
        assert!(d.checks.iter().any(|c| c.id == "Z-GATE"));
    }
    let (_, out) = run(rect(50.0, 60.0), edges, y7, DesignOptions { entry_edge: None, near_station: true });
    let a = fit(&out[0]);
    all_pass(a);
    assert!(a.gfa > 10_000.0);
}

/// Plots that cannot hold a design say why.
#[test]
fn unfit_reasons() {
    // 40 x 4 m: neighbour setbacks of 2 m on both long sides leave nothing
    let edges = vec![Edge::road(1, 6.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let (_, out) = run(rect(40.0, 4.0), edges.clone(), y9(), DesignOptions::default());
    for r in &out {
        match r {
            DesignResult::Unfit { reason, .. } => assert_eq!(reason.code, "no_buildable_area"),
            DesignResult::Fit(d) => panic!("{:?} should not fit", d.strategy),
        }
    }
    // 10.5 x 10 m: a 6.5 x 5 m buildable patch, under the 100 m² smallest plate
    let (_, out) = run(rect(10.5, 10.0), edges, y9(), DesignOptions::default());
    for r in &out {
        match r {
            DesignResult::Unfit { reason, .. } => {
                assert_ne!(reason.code, "no_buildable_area");
                assert!(!reason.message.contains(':') && !reason.message.contains('—'));
            }
            DesignResult::Fit(d) => panic!("{:?} should not fit", d.strategy),
        }
    }
}

/// The mesh merges identical floors into one prism and stays under the design height.
#[test]
fn mesh_is_compact() {
    let edges = vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let (_, out) = run(rect(40.0, 30.0), edges, y9(), DesignOptions::default());
    let a = fit(&out[0]);
    // 16 equal floors + a trimmed top: two prisms of 4 corners -> 2 x (2 roof triangles) + 2 x 4 walls
    assert_eq!(a.mesh.top_indices, 2 * 2 * 3);
    assert_eq!(a.mesh.indices.len(), 2 * 2 * 3 + 2 * 4 * 6);
    assert!(close(a.mesh.top_area(), 504.0 + 335.99, 0.05));
}

/// Rectangle search: an axis-aligned 28 x 18 region gives back exactly 28 x 18.
#[test]
fn rect_fits_exactly() {
    use engine::massing::*;
    let region: Multi = vec![vec![vec![[6.0, 6.0], [34.0, 6.0], [34.0, 24.0], [6.0, 24.0]]]];
    let angles = candidate_angles(&region, 5.0, Some(0.0));
    let r = best_rect(&region, &angles, 1.0, RectLimits { max_side: 40.0, min_side: 8.0 }, Some(0.0)).unwrap();
    assert!(close(r.area(), 504.0, 0.05), "{r:?}");
    assert!(fits(&r, &region));
    // a rotated square is found at its own angle
    let t = 0.4f64;
    let sq: Ring = [[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]]
        .iter()
        .map(|p: &[f64; 2]| [p[0] * t.cos() - p[1] * t.sin(), p[0] * t.sin() + p[1] * t.cos()])
        .collect();
    let region: Multi = vec![vec![sq]];
    let angles = candidate_angles(&region, 5.0, None);
    let r = best_rect(&region, &angles, 1.0, RectLimits { max_side: 40.0, min_side: 8.0 }, None).unwrap();
    assert!(r.area() > 390.0, "{r:?}");
}


