//! Rule toggles: switching a rule off never shrinks the allowed space, and all on is `analyse`.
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

fn site_strategy() -> impl Strategy<Value = (Vec<Pt>, Vec<Edge>)> {
    (4usize..10).prop_flat_map(|n| {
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

const ALL: [EnvelopeRule; 5] =
    [EnvelopeRule::RoadSetback, EnvelopeRule::NeighbourSetback, EnvelopeRule::CornerCut, EnvelopeRule::RoadPlane, EnvelopeRule::HeightCap];

fn zone() -> Zone {
    Zone::new("ย.9", 7.0, 0.045)
}

/// Every way of switching rules off that the panel offers one at a time, plus all off together.
fn offs() -> Vec<Vec<EnvelopeRule>> {
    let mut v: Vec<Vec<EnvelopeRule>> = ALL.iter().map(|r| vec![*r]).collect();
    v.push(ALL.to_vec());
    v
}

/// `off` contains `on`: footprint, every slice, and the height at every vertex of `on`.
fn contains(off: &Envelope, on: &Envelope) -> Result<(), TestCaseError> {
    prop_assert_eq!(off.class, on.class);
    prop_assert!(multi_area(&difference(&on.footprint, &off.footprint)) < 1e-3, "{:?} footprint shrank", on.class);
    prop_assert!(off.footprint_area >= on.footprint_area - 1e-3);
    // the drawn top (high side of a step); `max_height` can sit on the low side of an H-04 step line
    prop_assert!(full_top(off) >= full_top(on) - 1e-3, "{:?} top {} < {}", on.class, full_top(off), full_top(on));
    for p in on.footprint.iter().flatten().flatten() {
        prop_assert!(off.height_at(*p) >= on.height_at(*p) - 1e-9, "{:?} lower at {:?}", on.class, p);
    }
    let top = full_top(on).min(200.0);
    for k in 0..6 {
        let z = top * k as f64 / 6.0 + 0.01;
        let lost = multi_area(&difference(&on.slice(z), &off.slice(z)));
        prop_assert!(lost < 1e-3, "{:?} slice at {} lost {} m2", on.class, z, lost);
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(std::env::var("PROPTEST_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(120)))]

    /// Every rule on is exactly `analyse`; each rule off gives an allowed space that contains the
    /// full one, and the caps, access and edges do not change.
    #[test]
    fn switching_a_rule_off_never_shrinks((plot, edges) in site_strategy()) {
        let input = SiteInput { plot, edges, zone: zone() };
        let base = analyse(&input, None);
        prop_assume!(base.is_ok());
        let base = base.unwrap();
        let same = analyse_with(&input, None, &RuleSet::default()).unwrap();
        prop_assert_eq!(serde_json::to_string(&base).unwrap(), serde_json::to_string(&same).unwrap());
        for off in offs() {
            let a = analyse_with(&input, None, &RuleSet::without(&off)).unwrap();
            prop_assert_eq!(a.envelopes.len(), base.envelopes.len());
            prop_assert_eq!(a.highrise.allowed, base.highrise.allowed);
            for (e, b) in a.envelopes.iter().zip(&base.envelopes) {
                contains(e, b).map_err(|x| TestCaseError::fail(format!("off {off:?}: {x}")))?;
                prop_assert!((e.caps.max_gfa - b.caps.max_gfa).abs() < 1e-9);
                prop_assert!(e.max_height().is_finite(), "{:?} off {:?}: no height drawn", e.class, off);
                let m = envelope_mesh(e);
                prop_assert!((m.top_area() - e.footprint_area).abs() < 1e-2 * (1.0 + e.footprint_area * 1e-4));
            }
        }
    }
}

/// A plain 40 x 30 m plot on a 12 m road, neighbours on the other sides.
fn simple(road_width: f64) -> SiteInput {
    SiteInput {
        plot: vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]],
        edges: vec![Edge::road(1, road_width), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour],
        zone: zone(),
    }
}

#[test]
fn each_rule_changes_what_it_should() {
    let input = simple(12.0);
    let on = analyse(&input, None).unwrap();
    let get = |off: &[EnvelopeRule], c: HeightClass| analyse_with(&input, None, &RuleSet::without(off)).unwrap().envelope(c).unwrap().clone();
    let mid = on.envelope(HeightClass::Mid).unwrap();
    // road setback off: the road edge goes to 0, the rest stay
    let e = get(&[EnvelopeRule::RoadSetback], HeightClass::Mid);
    assert_eq!(e.setbacks[0], 0.0);
    assert_eq!(e.setbacks[1..], mid.setbacks[1..]);
    assert!(e.footprint_area > mid.footprint_area + 1.0);
    // neighbour setback off
    let e = get(&[EnvelopeRule::NeighbourSetback], HeightClass::Mid);
    assert_eq!(e.setbacks[0], mid.setbacks[0]);
    assert!(e.setbacks[1..].iter().all(|&d| d == 0.0));
    // height cap off: Mid follows the road plane only (2 x (12 + 2.4) at the setback line)
    let e = get(&[EnvelopeRule::HeightCap], HeightClass::Mid);
    assert!((mid.max_height() - (23.0 - MID_MARGIN)).abs() < 1e-9);
    assert!(e.max_height() > 30.0, "{}", e.max_height());
    assert!(e.limits.iter().all(|l| l.source != LimitSource::ClassCap));
    // road plane off on High: no height rule left, drawn cut off above the full-rules top
    let high = on.envelope(HeightClass::High).unwrap();
    let e = get(&[EnvelopeRule::RoadPlane], HeightClass::High);
    assert_eq!(e.limits.len(), 1);
    assert_eq!(e.limits[0].source, LimitSource::NoLimit);
    let top = full_top(high);
    assert!((e.max_height() - (top * OPEN_SKY_RATIO).max(top + OPEN_SKY_MIN)).abs() < 1e-6);
    assert!(e.max_height() > top + 1.0);
    // road plane off on Low: the 9 m cap is all that is left
    let e = get(&[EnvelopeRule::RoadPlane], HeightClass::Low);
    assert!(e.limits.iter().all(|l| l.source == LimitSource::ClassCap));
}

#[test]
fn corner_cut_off_fills_the_corner() {
    // two 12 m roads meeting at a right angle: S-05 cuts the corner
    let mut input = simple(12.0);
    input.edges[1] = Edge::road(2, 12.0);
    let on = analyse(&input, None).unwrap();
    let off = analyse_with(&input, None, &RuleSet::without(&[EnvelopeRule::CornerCut])).unwrap();
    for (a, b) in off.envelopes.iter().zip(&on.envelopes) {
        assert!(a.footprint_area >= b.footprint_area - 1e-9, "{:?} {} vs {}", a.class, a.footprint_area, b.footprint_area);
    }
    // the cut reaches past the small Low setbacks (deeper setbacks already clear the corner)
    let (a, b) = (off.envelope(HeightClass::Low).unwrap(), on.envelope(HeightClass::Low).unwrap());
    assert!(a.footprint_area > b.footprint_area + 0.01, "{} vs {}", a.footprint_area, b.footprint_area);
}

#[test]
fn rules_parse_from_json() {
    let r: Vec<EnvelopeRule> = serde_json::from_str(r#"["road_setback","neighbour_setback","corner_cut","road_plane","height_cap"]"#).unwrap();
    assert_eq!(r, ALL.to_vec());
    assert_eq!(RuleSet::without(&[]), RuleSet::default());
}
