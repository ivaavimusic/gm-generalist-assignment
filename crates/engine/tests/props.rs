//! Property tests: random star-shaped (often concave) plots with random roads.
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

fn plot_strategy() -> impl Strategy<Value = (Vec<Pt>, Vec<f64>)> {
    (5usize..12).prop_flat_map(|n| {
        (
            proptest::collection::vec(0.0f64..1.0, n),
            proptest::collection::vec(18.0f64..45.0, n),
            proptest::collection::vec(0.5f64..6.0, n),
        )
            .prop_map(move |(j, r, d)| (star(n, &j, &r), d))
    })
}

fn site_strategy() -> impl Strategy<Value = (Vec<Pt>, Vec<Edge>)> {
    (5usize..12).prop_flat_map(|n| {
        (
            proptest::collection::vec(0.0f64..1.0, n),
            proptest::collection::vec(18.0f64..45.0, n),
            proptest::collection::vec((0u8..4, 3.0f64..30.0), n),
        )
            .prop_map(move |(j, r, e)| {
                let edges = e
                    .into_iter()
                    .map(|(k, w)| match k {
                        0 => Edge::road(1, w),
                        1 => Edge::road(2, w * 0.7),
                        _ => Edge::Neighbour,
                    })
                    .collect();
                (star(n, &j, &r), edges)
            })
    })
}

/// `p` moved off every step line it sits on (to the side where those limits are off).
fn off_all(env: &Envelope, p: Pt) -> Pt {
    env.domain_lines().iter().filter(|b| (dot(b.n, p) - b.c).abs() < 1e-3).fold(p, |q, b| [q[0] - 2e-3 * b.n[0], q[1] - 2e-3 * b.n[1]])
}

/// Height limit at `p`, taking the high side where `p` sits on a step line (H-04): the limit
/// jumps there, and overlay rounding can put a boundary vertex a hair onto the low side.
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

    /// Setback region is inside the plot, every vertex respects every edge distance,
    /// and every comfortably legal point is kept (the region is not over-cut).
    #[test]
    fn setback_is_sound_and_complete((plot, d) in plot_strategy()) {
        let p = validate_plot(&plot, None);
        prop_assume!(p.is_ok());
        let p = p.unwrap();
        let d: Vec<f64> = p.edge_src.iter().map(|&s| d[s]).collect();
        let reg = setback(&p.ring, &d, &[]);
        let pm: Multi = vec![vec![p.ring.clone()]];
        prop_assert!(multi_area(&difference(&reg, &pm)) < 1e-4);
        let n = p.ring.len();
        for s in &reg { for r in s { for q in r { for (i, di) in d.iter().enumerate() {
            prop_assert!(seg_dist(*q, p.ring[i], p.ring[(i + 1) % n]) >= di - 1e-4, "vertex {:?} edge {}", q, i);
        } } } }
        for gx in 0..45 { for gy in 0..45 {
            let q = [5.0 + gx as f64 * 2.0, 5.0 + gy as f64 * 2.0];
            if !point_in_ring(q, &p.ring) { continue; }
            if (0..n).all(|i| seg_dist(q, p.ring[i], p.ring[(i + 1) % n]) >= d[i] + 0.05) {
                prop_assert!(reg.iter().any(|s| point_in_shape(q, s)), "legal point {:?} missing", q);
            }
        } }
    }

    /// Envelope slices shrink with height, stay inside the footprint, and every slice vertex
    /// is under the height limit at that point.
    #[test]
    fn envelope_slices_are_sound(
        (plot, edges) in site_strategy(),
        zs in proptest::collection::vec(0.0f64..120.0, 6),
    ) {
        let a = analyse(&SiteInput { plot: plot.clone(), edges, zone: Zone::new("ย.9", 7.0, 0.045) }, None);
        prop_assume!(a.is_ok());
        let a = a.unwrap();
        let mut zs = zs; zs.sort_by(|x, y| x.partial_cmp(y).unwrap());
        for env in &a.envelopes {
            let mut last = f64::MAX;
            for &z in &zs {
                let s = env.slice(z);
                let area = multi_area(&s);
                prop_assert!(area <= last + 1e-3, "{:?} z={} area grew {} -> {}", env.class, z, last, area);
                last = area;
                prop_assert!(multi_area(&difference(&s, &env.footprint)) < 1e-3);
                for sh in &s { for r in sh { for q in r {
                    prop_assert!(limit_hi(env, *q) >= z - 1e-3, "{:?} vertex {:?} h={} z={}", env.class, q, limit_hi(env, *q), z);
                } } }
            }
            let m = envelope_mesh(env);
            prop_assert!((m.top_area() - multi_area(&env.footprint)).abs() < 1e-2 * (1.0 + multi_area(&env.footprint) * 1e-4));
            for v in m.positions.chunks(3) {
                let p = [v[0] as f64, v[1] as f64];
                // on a step line (H-04, 60 m along the narrow road) the limit jumps: accept the high side
                let lim = limit_hi(env, p);
                prop_assert!((v[2] as f64) <= lim + 1e-2, "{:?} vertex {:?} z {} limit {}", env.class, p, v[2], lim);
            }
            prop_assert!(env.max_height() <= env.class.max_height() + 1e-9);
        }
    }
}
