//! Property tests on synthetic data: a rotated rectangle with a road along one side.
use engine::{LocalFrame, Pt};
use proptest::prelude::*;
use site::*;

const O: [f64; 2] = [100.585, 13.737];

fn road(id: u32, width: f64, line: &[Pt]) -> RoadFeature {
    let f = LocalFrame::new(O[0], O[1]);
    let lines: Vec<Vec<LonLat>> = vec![line.iter().map(|p| f.to_lonlat(*p)).collect()];
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in &lines[0] {
        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    }
    RoadFeature {
        id,
        road: id,
        name: None,
        width,
        width_source: WidthSource::Official,
        surface_width: None,
        lanes: None,
        lines,
        bbox: b,
        keys: vec![],
    }
}

/// Rectangle `w x h` rotated by `rot` around `c`, CCW, plus a road along side `k` (0 to 3) at
/// `offset` beyond it, running past both ends by 30 m.
fn case(c: Pt, rot: f64, w: f64, h: f64, k: usize, offset: f64) -> (Vec<Pt>, Vec<Pt>) {
    let (s, co) = rot.sin_cos();
    let r = |p: Pt| [c[0] + p[0] * co - p[1] * s, c[1] + p[0] * s + p[1] * co];
    let rect: Vec<Pt> = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]].iter().map(|p| r(*p)).collect();
    let (a, b) = (rect[k], rect[(k + 1) % 4]);
    let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
    let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
    let out = [u[1], -u[0]]; // right of a CCW edge is outside
    let p = |t: f64| [a[0] + u[0] * t + out[0] * offset, a[1] + u[1] * t + out[1] * offset];
    (rect, vec![p(-30.0), p(l / 2.0), p(l + 30.0)])
}

fn to_ll(pts: &[Pt]) -> Vec<LonLat> {
    let f = LocalFrame::new(O[0], O[1]);
    pts.iter().map(|p| f.to_lonlat(*p)).collect()
}

fn road_widths(s: &Site) -> Vec<Option<f64>> {
    s.edges.iter().map(|e| e.road.as_ref().map(|r| r.width)).collect()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// The road side is found with its width wherever the centreline is within the tolerance;
    /// no other side is marked.
    #[test]
    fn road_side_found(
        cx in -200.0f64..200.0, cy in -200.0f64..200.0, rot in 0.0f64..std::f64::consts::TAU,
        w in 15.0f64..60.0, h in 15.0f64..60.0, k in 0usize..4, width in 4.0f64..40.0, err in -1.0f64..5.0,
    ) {
        let (rect, line) = case([cx, cy], rot, w, h, k, width / 2.0 + err);
        let d = SiteData::new(vec![road(7, width, &line)], vec![]);
        let s = d.analyse(&to_ll(&rect)).unwrap();
        for (i, e) in s.edges.iter().enumerate() {
            if i == k {
                let m = e.road.as_ref().unwrap();
                prop_assert_eq!(m.width, width);
                prop_assert!((m.centreline_offset - (width / 2.0 + err)).abs() < 0.05);
                prop_assert!(m.coverage > 0.999);
            } else {
                prop_assert!(e.road.is_none(), "edge {} marked", i);
            }
        }
    }

    /// Too far away: nothing is marked.
    #[test]
    fn far_road_not_found(
        rot in 0.0f64..std::f64::consts::TAU, k in 0usize..4, width in 4.0f64..40.0, extra in 5.1f64..40.0,
    ) {
        let (rect, line) = case([0.0, 0.0], rot, 30.0, 25.0, k, width / 2.0 + extra);
        let d = SiteData::new(vec![road(7, width, &line)], vec![]);
        prop_assert!(d.analyse(&to_ll(&rect)).unwrap().road_edges().is_empty());
    }

    /// Starting corner and winding do not change which sides face the road.
    #[test]
    fn order_and_winding_invariant(
        rot in 0.0f64..std::f64::consts::TAU, k in 0usize..4, width in 4.0f64..40.0, start in 0usize..4,
    ) {
        let (rect, line) = case([10.0, -20.0], rot, 35.0, 22.0, k, width / 2.0 + 1.0);
        let d = SiteData::new(vec![road(7, width, &line)], vec![]);
        let base = road_widths(&d.analyse(&to_ll(&rect)).unwrap());
        // rotate the start corner: edge i becomes edge (i - start) mod 4
        let mut rotated = rect.clone();
        rotated.rotate_left(start);
        let r = road_widths(&d.analyse(&to_ll(&rotated)).unwrap());
        for i in 0..4 {
            prop_assert_eq!(r[i], base[(i + start) % 4]);
        }
        // reverse: new edge i runs from old corner 3 - i to 2 - i, i.e. old edge (2 - i) mod 4
        let mut rev = rect.clone();
        rev.reverse();
        let r = road_widths(&d.analyse(&to_ll(&rev)).unwrap());
        for i in 0..4 {
            prop_assert_eq!(r[i], base[(6 - i) % 4]);
        }
    }
}
