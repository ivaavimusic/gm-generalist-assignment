//! Regressions for the Codex audit of designs and site data (docs/audits/2026-12-04-designs-site-codex.md).
//! Each test uses the auditor's concrete input, or the closest faithful version of it.
use engine::*;
use std::time::Instant;

fn rect(w: f64, d: f64) -> Vec<Pt> {
    vec![[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]]
}
fn y9() -> Zone {
    Zone::new("ย.9", 7.0, 0.045)
}
fn fits(out: &[DesignResult]) -> Vec<&Design> {
    out.iter()
        .filter_map(|r| match r {
            DesignResult::Fit(d) => Some(d.as_ref()),
            DesignResult::Unfit { .. } => None,
        })
        .collect()
}

/// Finding 1: floors were rounded before the 10,000 m² gate, so a Low design whose floor outlines
/// add up to 10,000.002 m² passed as 9,999.99 m².
#[test]
fn f1_unrounded_area_decides_the_extra_large_gate() {
    let ll = [[100.58, 13.73], [100.58011296296296, 13.73], [100.58011296296296, 13.7337114283026], [100.58, 13.7337114283026]];
    let (lon0, lat0) = (ll.iter().map(|p| p[0]).sum::<f64>() / 4.0, ll.iter().map(|p| p[1]).sum::<f64>() / 4.0);
    let frame = LocalFrame::new(lon0, lat0);
    let plot: Vec<Pt> = ll.iter().map(|p| frame.to_local(*p)).collect();
    let edges = vec![Edge::road(1, 6.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let a = analyse(&SiteInput { plot, edges, zone: y9() }, None).unwrap();
    let out = designs(&a, &DesignOptions::default());
    let ds = fits(&out);
    assert!(!ds.is_empty());
    for d in ds {
        let exact: f64 = d.floors.iter().map(|f| multi_area(&f.outline)).sum();
        let reported: f64 = d.floors.iter().map(|f| f.area).sum();
        // the reported total is the sum of the reported floors
        assert!((reported - d.gfa).abs() < 1e-6, "{:?}: {reported} vs {}", d.strategy, d.gfa);
        // reported values never overstate (each floor is cut down to the 0.01 m²)
        assert!(d.gfa <= exact + 1e-9, "{:?}: reported {} over exact {exact}", d.strategy, d.gfa);
        if d.class != HeightClass::High {
            assert!(exact < 10_000.0, "{:?} passes as {:?} with {exact} m² of floor outlines", d.strategy, d.class);
        }
        if d.failed == 0 && exact >= 10_000.0 {
            assert_eq!(d.class, HeightClass::High);
        }
    }
}

/// Finding 2 (engine side): a road along only 10 m of a 30 m edge is 10 m of frontage, not 30 m.
#[test]
fn f2_partial_frontage_counts_only_the_matched_part() {
    let edges = vec![Edge::road_part(1, 12.0, 10.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let a = analyse(&SiteInput { plot: rect(30.0, 20.0), edges, zone: y9() }, None).unwrap();
    assert!(!a.highrise.allowed, "{:?}", a.highrise);
    assert!((a.highrise.frontage - 10.0).abs() < 1e-9);
    assert!(a.envelope(HeightClass::High).is_none());
    // the same edge fully on the road keeps access
    let edges = vec![Edge::road_part(1, 12.0, 30.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let a = analyse(&SiteInput { plot: rect(30.0, 20.0), edges, zone: y9() }, None).unwrap();
    assert!(a.highrise.allowed);
    // two partial edges on one road do not join into one continuous stretch
    let l = vec![[0.0, 0.0], [10.0, 0.0], [20.0, 0.0], [20.0, 20.0], [0.0, 20.0]];
    let edges = vec![Edge::road_part(1, 12.0, 8.0), Edge::road_part(1, 12.0, 8.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let a = analyse(&SiteInput { plot: l.clone(), edges, zone: y9() }, None).unwrap();
    assert!(!a.highrise.allowed);
    assert!((a.highrise.frontage - 8.0).abs() < 1e-9);
    // whole edges still join
    let edges = vec![Edge::road(1, 12.0), Edge::road(1, 12.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    let a = analyse(&SiteInput { plot: l, edges, zone: y9() }, None).unwrap();
    assert!(a.highrise.allowed);
    assert!((a.highrise.frontage - 20.0).abs() < 1e-9);
}

/// Finding 2 (bridge): JSON without `frontage` still parses (the browser sends none), and the
/// field is written only when set.
#[test]
fn f2_frontage_json_is_backward_compatible() {
    let e: Edge = serde_json::from_str(r#"{"kind":"road","road":3,"width":12}"#).unwrap();
    assert_eq!(e, Edge::road(3, 12.0));
    let e: Edge = serde_json::from_str(r#"{"kind":"road","road":3,"width":12,"frontage":9.5}"#).unwrap();
    assert_eq!(e, Edge::road_part(3, 12.0, 9.5));
    assert_eq!(serde_json::to_string(&Edge::road(3, 12.0)).unwrap(), r#"{"kind":"road","road":3,"width":12.0}"#);
    assert_eq!(serde_json::to_string(&Edge::road_part(3, 12.0, 9.5)).unwrap(), r#"{"kind":"road","road":3,"width":12.0,"frontage":9.5}"#);
}

/// Finding 3: at a 45 degree corner the wider road reaches 60 m along the narrow road (H-04),
/// not 60 m square to the wide road (85 m along the narrow road).
#[test]
fn f3_wider_road_reach_is_measured_along_the_narrow_road() {
    let (c, s) = (std::f64::consts::FRAC_1_SQRT_2, std::f64::consts::FRAC_1_SQRT_2);
    // parallelogram: wide 24 m road on the bottom edge, narrow 6 m road on the 45 degree left edge
    let plot = vec![[0.0, 0.0], [40.0, 0.0], [40.0 + 100.0 * c, 100.0 * s], [100.0 * c, 100.0 * s]];
    let edges = vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::road(2, 6.0)];
    let a = analyse(&SiteInput { plot, edges, zone: y9() }, None).unwrap();
    let hi = a.envelope(HeightClass::High).expect("40 m on a 24 m road");
    // a point `along` metres up the narrow frontage and `inset` metres into the plot
    let at = |along: f64, inset: f64| [along * c + inset * s, along * s - inset * c];
    let narrow_plane = |inset: f64| 2.0 * (6.0 + inset);
    // 70 m along: past the 60 m reach, the narrow road's plane governs again (the old rule kept
    // the wide plane up to 85 m along, about 2 x (24 + 45) = 138 m here)
    let p = at(70.0, 7.0);
    assert!(hi.height_at(p) <= narrow_plane(7.0) + 1e-6, "{} at 70 m along", hi.height_at(p));
    // the auditor's point, about 91 m along the narrow frontage
    let p = at(91.0, 7.0);
    assert!(hi.height_at(p) <= narrow_plane(7.0) + 1e-6);
    // 40 m along: within reach, the wider road is used
    let p = at(40.0, 7.0);
    assert!(hi.height_at(p) > narrow_plane(7.0) + 10.0, "{} at 40 m along", hi.height_at(p));
    // every design stays under the narrow plane past 60 m and passes its checklist
    let out = designs(&a, &DesignOptions::default());
    for d in fits(&out) {
        let env = a.envelope(d.class).unwrap();
        for f in &d.floors {
            for q in f.outline.iter().flatten().flatten() {
                assert!(checks::road_limit(env, *q) >= f.z1 - 1e-3, "{:?} floor at {} pokes through at {q:?}", d.strategy, f.z1);
            }
        }
    }
}

/// Finding 8: an 8.1 m wide part of the region, off the raster grid, still takes an 8 m tower side.
#[test]
fn f8_raster_alignment_does_not_reject_a_fitting_rectangle() {
    let big = vec![[0.25, 0.0], [8.35, 0.0], [8.35, 20.0], [0.25, 20.0]];
    let small = vec![[0.0, 30.0], [0.2, 30.0], [0.2, 30.2], [0.0, 30.2]];
    let region: Multi = vec![vec![big], vec![small]];
    let lim = massing::RectLimits { max_side: 40.0, min_side: 8.0 };
    let r = massing::best_rect(&region, &[0.0], 1.0, lim, Some(0.0)).expect("8.1 x 20 holds an 8 x 20 rectangle");
    assert!(r.w.min(r.d) >= 8.0 - 1e-9 && r.w.max(r.d) >= 19.9, "{r:?}");
    assert!(massing::fits(&r, &region));
}

/// Finding 9: a 1,500 m square plot must not hang the tower search.
#[test]
fn f9_huge_plot_designs_finish_quickly() {
    let edges = vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    for side in [500.0, 1_500.0] {
        let a = analyse(&SiteInput { plot: rect(side, side), edges: edges.clone(), zone: y9() }, None).unwrap();
        let t = Instant::now();
        let out = designs(&a, &DesignOptions::default());
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        // 200 ms in a release build; debug builds are about 20 times slower
        let bound = if cfg!(debug_assertions) { 4_000.0 } else { 200.0 };
        assert!(ms < bound, "{side} m square plot took {ms:.0} ms");
        let ds = fits(&out);
        assert_eq!(ds.len(), 3, "{out:?}");
        for d in ds {
            assert_eq!(d.failed, 0, "{:?}", d.strategy);
        }
    }
}
