//! Property tests for generated designs: random star-shaped (often concave) plots, random roads,
//! zones and entry sides. Every assertion is checked from the geometry here, not taken from the
//! design's own checklist (which must also pass).
use engine::*;
use proptest::prelude::*;

fn star(n: usize, jit: &[f64], rad: &[f64]) -> Vec<Pt> {
    (0..n)
        .map(|i| {
            let a = std::f64::consts::TAU * (i as f64 + jit[i] * 0.8) / n as f64;
            [50.0 + rad[i] * a.cos(), 50.0 + rad[i] * a.sin()]
        })
        .collect()
}

fn site_strategy() -> impl Strategy<Value = (Vec<Pt>, Vec<Edge>, Zone, Option<usize>, bool, BuildingType)> {
    (4usize..11).prop_flat_map(|n| {
        (
            proptest::collection::vec(0.0f64..1.0, n),
            proptest::collection::vec(15.0f64..60.0, n),
            proptest::collection::vec((0u8..5, 3.0f64..36.0), n),
            0u8..3,
            proptest::option::of(0usize..n),
            any::<bool>(),
            any::<bool>(),
        )
            .prop_map(move |(j, r, e, z, entry, station, office)| {
                let edges = e
                    .into_iter()
                    .map(|(k, w)| match k {
                        0 => Edge::road(1, w),
                        1 => Edge::road(2, w * 0.6),
                        // a road along only part of the edge (map matching)
                        2 => Edge::road_part(1, w, w * 0.5),
                        _ => Edge::Neighbour,
                    })
                    .collect();
                let zone = match z {
                    0 => Zone::new("ย.7", 5.0, 0.06),
                    1 => Zone::new("ย.9", 7.0, 0.045),
                    _ => Zone::new("ย.10", 8.0, 0.04),
                };
                let t = if office { BuildingType::Office } else { BuildingType::Condo };
                (star(n, &j, &r), edges, zone, entry, station, t)
            })
    })
}

/// `p` moved off every step line it sits on (to the side where those limits are off).
fn off_all(env: &Envelope, p: Pt) -> Pt {
    env.domain_lines().iter().filter(|b| (dot(b.n, p) - b.c).abs() < 1e-3).fold(p, |q, b| [q[0] - 2e-3 * b.n[0], q[1] - 2e-3 * b.n[1]])
}

/// Height limit at `p`, high side on a step line (see props.rs).
fn limit_hi(env: &Envelope, p: Pt) -> f64 {
    env.domain_lines()
        .iter()
        .filter(|b| (dot(b.n, p) - b.c).abs() < 1e-3)
        .fold(env.height_at(p), |h, b| h.max(env.height_with(p, [p[0] - 2e-3 * b.n[0], p[1] - 2e-3 * b.n[1]])))
        // where two step lines cross, the high side is off both of them
        .max(env.height_with(p, off_all(env, p)))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn designs_follow_every_rule((plot, edges, zone, entry, station, t) in site_strategy()) {
        let a = analyse_as(&SiteInput { plot, edges, zone: zone.clone() }, None, t);
        prop_assume!(a.is_ok());
        let a = a.unwrap();
        let out = designs(&a, &DesignOptions { entry_edge: entry, near_station: station });
        prop_assert_eq!(out.len(), 3);
        let n = a.plot.ring.len();
        for r in &out {
            let d = match r {
                DesignResult::Fit(d) => d,
                DesignResult::Unfit { reason, .. } => {
                    prop_assert!(!reason.message.is_empty());
                    continue;
                }
            };
            let failed: Vec<_> = d.checks.iter().filter(|c| !c.pass).collect();
            prop_assert!(failed.is_empty(), "{:?} failed {:?}", d.strategy, failed);
            prop_assert!(!d.floors.is_empty());

            // reported floor areas add up; each is its outline's exact area cut down to the 0.01
            let sum: f64 = d.floors.iter().map(|f| f.area).sum();
            prop_assert!((sum - d.gfa).abs() < 1e-6, "sum {} gfa {}", sum, d.gfa);
            for f in &d.floors {
                let exact = multi_area(&f.outline);
                prop_assert!((f.exact - exact).abs() < 1e-9);
                prop_assert!(f.area <= exact + 1e-9 && exact - f.area < 0.0101, "reported {} exact {}", f.area, exact);
            }
            // limits and the class are decided on the exact area (audit 2026-12-04 finding 1)
            let gfa: f64 = d.floors.iter().map(|f| f.exact).sum();

            // the class is the one the finished design falls under, and its caps hold
            let want = if d.height >= 23.0 || gfa >= 10_000.0 { HeightClass::High } else { HeightClass::for_height(d.height) };
            prop_assert_eq!(d.class, want);
            let env = a.envelope(d.class);
            prop_assert!(env.is_some(), "{:?} has no envelope", d.class);
            let env = env.unwrap();
            if env.caps.max_gfa_exclusive {
                prop_assert!(gfa < env.caps.max_gfa);
            } else {
                prop_assert!(gfa <= env.caps.max_gfa + 1e-6);
            }
            prop_assert!(gfa <= zone.far * a.plot.area + 1e-6);
            let wide = |w: f64| a.edges.iter().any(|e| matches!(e, Edge::Road { width, .. } if *width >= w));
            prop_assert_eq!(d.building_type, t);
            if t == BuildingType::Condo && (zone.code == "ย.7") && !station {
                // the size gate opens only with 30 m of frontage on a 30 m road
                if !wide(30.0) { prop_assert!(gfa <= 10_000.0 + 1e-6); }
            }
            if t == BuildingType::Office {
                // office limits by zone (Comprehensive Plan 2556 cl.14(13), 16(10), 17(10))
                let road = if zone.code == "ย.10" { 12.0 } else { 16.0 };
                let free = if zone.code == "ย.7" { 1_000.0 } else { 10_000.0 };
                if zone.code == "ย.7" { prop_assert!(gfa <= 10_000.0 + 1e-6); }
                if !station && !wide(road) { prop_assert!(gfa <= free + 1e-6, "office {} in {}", gfa, zone.code); }
                prop_assert_eq!(d.estimates.units, 0);
            }
            let share = if t == BuildingType::Office { 0.1 } else { 0.3 };
            prop_assert!(d.open_space + 1e-6 >= (zone.osr * gfa).max(share * a.plot.area));

            // floors stack without gaps at 3.0 (office 4.0) or 4.5 m
            let typical = if t == BuildingType::Office { 4.0 } else { 3.0 };
            let mut z = 0.0;
            for f in &d.floors {
                prop_assert!((f.z0 - z).abs() < 1e-9);
                let h = f.z1 - f.z0;
                prop_assert!((h - typical).abs() < 1e-9 || (h - 4.5).abs() < 1e-9);
                z = f.z1;
            }
            prop_assert!((d.height - z).abs() < 1e-9);
            prop_assert!(d.height <= env.class.max_height() + 1e-9);

            // every floor inside its slice, every vertex under the limit and outside every setback
            for f in &d.floors {
                let s = env.slice(f.z1);
                prop_assert!(multi_area(&difference(&f.outline, &s)) < 1e-2, "{:?} floor {} outside", d.strategy, f.z1);
                for q in f.outline.iter().flatten().flatten() {
                    prop_assert!(f.z1 <= limit_hi(env, *q) + 1e-3, "{:?} vertex {:?} top {} limit {}", d.strategy, q, f.z1, limit_hi(env, *q));
                    for i in 0..n {
                        let dist = seg_dist(*q, a.plot.ring[i], a.plot.ring[(i + 1) % n]);
                        prop_assert!(dist >= env.setbacks[i] - 1e-3, "{:?} vertex {:?} edge {} dist {} setback {}", d.strategy, q, i, dist, env.setbacks[i]);
                    }
                }
            }

            // upper floors never overhang the ground floor (open space is measured at ground)
            let ground = &d.floors[0].outline;
            for f in &d.floors[1..] {
                prop_assert!(multi_area(&difference(&f.outline, ground)) < 1e-2);
            }

            // podium tower: the tower is set 3 m in from the podium. Every point 2.99 m around the
            // tower's outline is inside the podium (the podium can come as touching pieces split
            // along a step line, so distances to its rings would see the seam)
            if d.strategy == MassingStrategy::PodiumTower {
                let podium = &d.floors[0].outline;
                let inside = |p: Pt| podium.iter().any(|s| point_in_shape(p, s));
                for f in d.floors.iter().filter(|f| f.use_ == FloorUse::Residential) {
                    for r in f.outline.iter().flatten() {
                        let k = r.len();
                        for j in 0..k {
                            let (p0, p1) = (r[j], r[(j + 1) % k]);
                            let steps = (len(sub(p1, p0)) / 0.5).ceil().max(1.0) as usize;
                            for s in 0..steps {
                                let t = s as f64 / steps as f64;
                                let c = [p0[0] + t * (p1[0] - p0[0]), p0[1] + t * (p1[1] - p0[1])];
                                for a in 0..24 {
                                    let th = std::f64::consts::TAU * a as f64 / 24.0;
                                    let q = [c[0] + 2.99 * th.cos(), c[1] + 2.99 * th.sin()];
                                    prop_assert!(inside(q), "tower point {:?} within 3 m of the podium edge", c);
                                }
                            }
                        }
                    }
                }
            }

            let m = &d.mesh;
            prop_assert!(m.indices.iter().all(|&i| (i as usize) < m.positions.len() / 3));
            prop_assert!(m.positions.chunks(3).all(|v| v[2] as f64 <= d.height + 1e-3));
        }
    }
}
