//! Building type: condo results are unchanged from before the type existed, and an office changes
//! the floor height, parking, open space and zone checks.
use engine::*;
use serde_json::Value;

fn rect(w: f64, d: f64) -> Vec<Pt> {
    vec![[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]]
}
fn y9() -> Zone {
    Zone::new("ย.9", 7.0, 0.045)
}
fn y7() -> Zone {
    Zone::new("ย.7", 5.0, 0.06)
}
fn y10() -> Zone {
    Zone::new("ย.10", 8.0, 0.04)
}
fn main_road() -> Vec<Edge> {
    vec![
        Edge::road(1, 24.0),
        Edge::Neighbour,
        Edge::Neighbour,
        Edge::Neighbour,
    ]
}
fn fit(r: &DesignResult) -> &Design {
    match r {
        DesignResult::Fit(d) => d,
        DesignResult::Unfit { strategy, reason } => panic!("{strategy:?} unfit {reason:?}"),
    }
}
fn run(
    plot: Vec<Pt>,
    edges: Vec<Edge>,
    zone: Zone,
    t: BuildingType,
    opts: DesignOptions,
) -> (Analysis, Vec<DesignResult>) {
    let a = analyse_as(&SiteInput { plot, edges, zone }, None, t).unwrap();
    let d = designs(&a, &opts);
    (a, d)
}
fn check<'a>(d: &'a Design, id: &str) -> Option<&'a Check> {
    d.checks.iter().find(|c| c.id == id)
}

/// The condo fixtures used for the fingerprint: the plots of the design tests and a few more.
fn condo_cases() -> Vec<(Vec<Pt>, Vec<Edge>, Zone, DesignOptions)> {
    let l = vec![
        [0.0, 0.0],
        [60.0, 0.0],
        [60.0, 25.0],
        [30.0, 25.0],
        [30.0, 70.0],
        [0.0, 70.0],
    ];
    let mut l_edges = vec![Edge::Neighbour; 6];
    l_edges[0] = Edge::road(1, 6.0);
    let corner = vec![
        Edge::road(1, 24.0),
        Edge::Neighbour,
        Edge::Neighbour,
        Edge::road(2, 6.0),
    ];
    let trap = vec![[0.0, 0.0], [70.0, 0.0], [55.0, 45.0], [5.0, 40.0]];
    let trap_edges = vec![
        Edge::road(1, 12.0),
        Edge::Neighbour,
        Edge::road(2, 8.0),
        Edge::Neighbour,
    ];
    let opts = |entry: Option<usize>, station: bool| DesignOptions {
        entry_edge: entry,
        near_station: station,
    };
    vec![
        (rect(40.0, 30.0), main_road(), y9(), opts(None, false)),
        (l, l_edges, y9(), opts(None, false)),
        (rect(50.0, 40.0), corner.clone(), y9(), opts(None, false)),
        (rect(50.0, 40.0), corner, y9(), opts(Some(3), false)),
        (rect(50.0, 60.0), main_road(), y7(), opts(None, false)),
        (rect(50.0, 60.0), main_road(), y7(), opts(None, true)),
        (
            rect(30.0, 45.0),
            vec![
                Edge::road(1, 12.0),
                Edge::Neighbour,
                Edge::Neighbour,
                Edge::Neighbour,
            ],
            y10(),
            opts(None, false),
        ),
        (trap, trap_edges, y10(), opts(None, false)),
        (
            rect(18.0, 25.0),
            vec![
                Edge::road(1, 6.0),
                Edge::Neighbour,
                Edge::Neighbour,
                Edge::Neighbour,
            ],
            y9(),
            opts(None, false),
        ),
    ]
}

/// Fields added with the building type; dropped so the rest can be compared with the old output.
const NEW_FIELDS: [&str; 5] = [
    "building_type",
    "eia_estimated",
    "use_limit",
    "office_area",
    "parking_by_use",
];

fn strip(v: &mut Value) {
    match v {
        Value::Object(m) => {
            for k in NEW_FIELDS {
                m.remove(k);
            }
            m.values_mut().for_each(strip);
        }
        Value::Array(a) => a.iter_mut().for_each(strip),
        _ => {}
    }
}

/// FNV-1a over the designs JSON (new fields removed) of every condo case.
fn condo_fingerprint() -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for (plot, edges, zone, opts) in condo_cases() {
        let a = analyse(&SiteInput { plot, edges, zone }, None).unwrap();
        let mut v = serde_json::to_value(designs(&a, &opts)).unwrap();
        strip(&mut v);
        for b in v.to_string().bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
    }
    h
}

/// Output of the same cases from the engine before the building type existed (origin/main at
/// 41496df), so every condo number, floor, outline, check and mesh is unchanged.
const CONDO_FINGERPRINT_BEFORE: u64 = 11717672992155903047;

#[test]
fn condo_results_unchanged() {
    assert_eq!(
        condo_fingerprint(),
        CONDO_FINGERPRINT_BEFORE,
        "condo designs changed"
    );
}

#[test]
fn condo_is_the_default() {
    // old JSON without a type reads as a condo
    let a: Value = serde_json::json!({ "entry_edge": null });
    let o: DesignOptions = serde_json::from_value(a).unwrap();
    assert!(!o.near_station);
    assert_eq!(BuildingType::default(), BuildingType::Condo);
    let t: BuildingType = serde_json::from_str("\"office\"").unwrap();
    assert_eq!(t, BuildingType::Office);
    let (plot, edges, zone, opts) = condo_cases().remove(0);
    let site = SiteInput { plot, edges, zone };
    let a = analyse(&site, None).unwrap();
    let b = analyse_as(&site, None, BuildingType::Condo).unwrap();
    assert_eq!(
        serde_json::to_string(&designs(&a, &opts)).unwrap(),
        serde_json::to_string(&designs(&b, &opts)).unwrap()
    );
    assert_eq!(a.building_type, BuildingType::Condo);
}

/// 40 x 30 m on a 24 m road in ย.9: office floors are 4 m, parking is 1 per 60 m², no units,
/// open space floor 10% of the plot, and the office zone check is there.
#[test]
fn office_changes_floor_height_and_parking() {
    let (_, condo) = run(
        rect(40.0, 30.0),
        main_road(),
        y9(),
        BuildingType::Condo,
        DesignOptions::default(),
    );
    let (an, office) = run(
        rect(40.0, 30.0),
        main_road(),
        y9(),
        BuildingType::Office,
        DesignOptions::default(),
    );
    assert_eq!(an.building_type, BuildingType::Office);
    for (c, o) in condo.iter().zip(&office) {
        let (c, o) = (fit(c), fit(o));
        assert!(
            o.failed == 0,
            "{:?} {:?}",
            o.strategy,
            o.checks.iter().filter(|k| !k.pass).collect::<Vec<_>>()
        );
        assert_eq!(o.building_type, BuildingType::Office);
        assert_eq!(c.building_type, BuildingType::Condo);
        // floor heights: every typical floor 4 m for an office, 3 m for a condo
        // (the podium's lobby and parking stay 4.5 m)
        let typical = |f: &&Floor| {
            f.use_ == FloorUse::Office
                || f.use_ == FloorUse::Residential
                || (f.use_ == FloorUse::Lobby && f.z1 < 4.4)
        };
        for f in o.floors.iter().filter(typical) {
            assert!((f.z1 - f.z0 - 4.0).abs() < 1e-9, "{:?}", f);
        }
        for f in c.floors.iter().filter(typical) {
            assert!((f.z1 - f.z0 - 3.0).abs() < 1e-9);
        }
        assert!(o.floors.iter().any(|f| f.use_ == FloorUse::Office));
        assert!(o.floors.iter().all(|f| f.use_ != FloorUse::Residential));
        // no units, office area, parking 1 per 60 m² of non-parking floor area
        assert_eq!(o.estimates.units, 0);
        assert_eq!(o.estimates.residential_area, 0.0);
        assert!(o.estimates.office_area > 0.0);
        let parking_area: f64 = o
            .floors
            .iter()
            .filter(|f| f.use_ == FloorUse::Parking)
            .map(|f| f.area)
            .sum();
        let by_use = ((o.gfa - parking_area) / 60.0).ceil() as usize;
        assert!(
            o.estimates.parking_by_use.abs_diff(by_use) <= 1,
            "{} {}",
            o.estimates.parking_by_use,
            by_use
        );
        assert_eq!(
            o.estimates.parking,
            o.estimates.parking_by_use.max(o.estimates.parking_by_area)
        );
        assert!(
            o.estimates.parking > c.estimates.parking,
            "{:?} office {} condo {}",
            o.strategy,
            o.estimates.parking,
            c.estimates.parking
        );
        // checks: office zone check present, condo gate absent; open space floor 10%
        assert!(check(o, "Z-USE").is_some());
        assert!(check(o, "Z-GATE").is_none());
        assert!(check(c, "Z-USE").is_none());
        let os = o
            .checks
            .iter()
            .find(|k| k.id == "O-01" || k.id == "O-03")
            .unwrap();
        assert!((os.limit - 0.10 * 1200.0).abs() < 1e-9 && os.label.contains("10%"));
        let os = c
            .checks
            .iter()
            .find(|k| k.id == "O-01" || k.id == "O-03")
            .unwrap();
        assert!((os.limit - 0.30 * 1200.0).abs() < 1e-9 && os.label.contains("30%"));
        assert!(o.eia_estimated && !c.eia_estimated);
    }
    // the open space floor is lower, so the full block covers more ground
    assert!(fit(&office[0]).ground_footprint >= fit(&condo[0]).ground_footprint - 1e-6);
    // office caps: open space 10% of the plot
    let e = an.envelope(HeightClass::High).unwrap();
    assert!((e.caps.open_space_floor - 0.10).abs() < 1e-12);
}

/// ย.9: an office over 10,000 m² needs a 16 m road (and a 16 m plot side) or a station.
/// 50 x 60 m = 3,000 m², FAR 7 allows 21,000 m².
#[test]
fn y9_office_over_10000_needs_16m_road() {
    let narrow = vec![
        Edge::road(1, 12.0),
        Edge::Neighbour,
        Edge::Neighbour,
        Edge::Neighbour,
    ];
    let (_, out) = run(
        rect(50.0, 60.0),
        narrow.clone(),
        y9(),
        BuildingType::Office,
        DesignOptions::default(),
    );
    for r in &out {
        let d = fit(r);
        assert_eq!(
            d.failed,
            0,
            "{:?}",
            d.checks.iter().filter(|k| !k.pass).collect::<Vec<_>>()
        );
        assert!(d.gfa <= 10_000.0 + 1e-6, "{:?} {}", d.strategy, d.gfa);
        let z = check(d, "Z-USE").unwrap();
        assert!(z.label.contains("16 m road") && (z.limit - 10_000.0).abs() < 1e-9);
        assert!(!d.use_limit.open && d.use_limit.max_gfa == Some(10_000.0));
    }
    // near a station the limit goes
    let (_, out) = run(
        rect(50.0, 60.0),
        narrow,
        y9(),
        BuildingType::Office,
        DesignOptions {
            entry_edge: None,
            near_station: true,
        },
    );
    assert!(fit(&out[0]).gfa > 10_000.0);
    // on the 24 m road too
    let (_, out) = run(
        rect(50.0, 60.0),
        main_road(),
        y9(),
        BuildingType::Office,
        DesignOptions::default(),
    );
    let a = fit(&out[0]);
    assert!(a.gfa > 10_000.0 && a.failed == 0 && a.use_limit.open);
}

/// ย.10: the office road is 12 m.
#[test]
fn y10_office_road_is_12m() {
    let edges = vec![
        Edge::road(1, 12.0),
        Edge::Neighbour,
        Edge::Neighbour,
        Edge::Neighbour,
    ];
    let (_, out) = run(
        rect(50.0, 60.0),
        edges,
        y10(),
        BuildingType::Office,
        DesignOptions::default(),
    );
    let a = fit(&out[0]);
    assert!(a.use_limit.open && a.use_limit.road == 12.0);
    assert!(a.gfa > 10_000.0 && a.failed == 0);
}

/// ย.7: offices over 1,000 m² are banned unless on a 16 m road or near a station, and then only
/// up to 10,000 m². On a 6 m soi every design stops at 1,000 m² and says so.
#[test]
fn y7_office_limits() {
    let soi = vec![
        Edge::road(1, 6.0),
        Edge::Neighbour,
        Edge::Neighbour,
        Edge::Neighbour,
    ];
    let (_, out) = run(
        rect(40.0, 40.0),
        soi,
        y7(),
        BuildingType::Office,
        DesignOptions::default(),
    );
    // the podium alone takes the whole 1,000 m², so C says no tower fits
    match &out[2] {
        DesignResult::Unfit { reason, .. } => assert!(
            reason.message.contains("floor area allowed"),
            "{}",
            reason.message
        ),
        DesignResult::Fit(d) => panic!("podium should not fit, {}", d.gfa),
    }
    for r in &out[..2] {
        let d = fit(r);
        assert!(d.gfa <= 1_000.0 + 1e-6, "{:?} {}", d.strategy, d.gfa);
        assert!((d.gfa_cap - 1_000.0).abs() < 1e-9);
        let z = check(d, "Z-USE").unwrap();
        assert!(
            z.pass && z.label.contains("over 1,000 m²") && z.label.contains("16 m road"),
            "{}",
            z.label
        );
    }
    let (_, out) = run(
        rect(50.0, 60.0),
        main_road(),
        y7(),
        BuildingType::Office,
        DesignOptions::default(),
    );
    for r in &out {
        let d = fit(r);
        assert!(d.gfa <= 10_000.0 + 1e-6 && d.failed == 0);
        let z = check(d, "Z-USE").unwrap();
        assert_eq!(z.label, "Office up to 10,000 m² in this zone");
    }
    // near a station the 10,000 m² ceiling still holds
    let (an, _) = run(
        rect(50.0, 60.0),
        main_road(),
        y7(),
        BuildingType::Office,
        DesignOptions::default(),
    );
    let lim = engine::checks::use_limit(&an, true);
    assert!(lim.open && lim.max_gfa == Some(10_000.0));
}

/// A zone whose office rules were not read: the designs say so instead of passing.
#[test]
fn office_in_unmodelled_zone_does_not_fit() {
    let (_, out) = run(
        rect(40.0, 30.0),
        main_road(),
        Zone::new("พ.5", 10.0, 0.03),
        BuildingType::Office,
        DesignOptions::default(),
    );
    for r in &out {
        match r {
            DesignResult::Unfit { reason, .. } => {
                assert_eq!(reason.code, "use_not_modelled");
                assert!(!reason.message.contains(':'));
            }
            DesignResult::Fit(d) => panic!("{:?} should not fit", d.strategy),
        }
    }
    // a condo there still works as before
    let (_, out) = run(
        rect(40.0, 30.0),
        main_road(),
        Zone::new("พ.5", 10.0, 0.03),
        BuildingType::Condo,
        DesignOptions::default(),
    );
    assert!(out.iter().all(|r| matches!(r, DesignResult::Fit(_))));
}

// ---------------- final audit 2026-12-05 regressions ----------------

/// Audit H2: an analysis made with rules switched off never yields designs.
#[test]
fn audit_rules_off_analysis_gives_no_designs() {
    let input = SiteInput { plot: rect(40.0, 30.0), edges: main_road(), zone: y9() };
    let a = analyse_with(&input, None, &RuleSet::without(&[EnvelopeRule::RoadPlane])).unwrap();
    for r in designs(&a, &DesignOptions::default()) {
        match r {
            DesignResult::Unfit { reason, .. } => assert_eq!(reason.code, "rules_off"),
            DesignResult::Fit(d) => panic!("{:?} fit with a rule off, {} m", d.strategy, d.height),
        }
    }
    // and with every rule on, the same input designs normally
    let a = analyse_with(&input, None, &RuleSet::default()).unwrap();
    assert!(designs(&a, &DesignOptions::default()).iter().any(|r| matches!(r, DesignResult::Fit(_))));
}

/// Audit M5: a large office on a qualifying road shows the road condition, not a floor area
/// limit it is over.
#[test]
fn audit_open_office_check_shows_the_road_not_a_false_limit() {
    let (_, out) = run(rect(50.0, 60.0), main_road(), y9(), BuildingType::Office, DesignOptions::default());
    let d = fit(&out[0]);
    assert!(d.gfa > 10_000.0);
    let z = check(d, "Z-USE").unwrap();
    assert!(z.pass && z.unit == "m" && z.value >= z.limit && (z.limit - 16.0).abs() < 1e-9, "{z:?}");
}

/// Audit M6: every fit office has office floor area, never just a lobby.
#[test]
fn audit_fit_office_has_office_floors() {
    let soi = vec![Edge::road(1, 6.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour];
    for (w, h) in [(20.0, 20.0), (30.0, 30.0), (40.0, 40.0), (60.0, 50.0), (80.0, 80.0)] {
        let (_, out) = run(rect(w, h), soi.clone(), y7(), BuildingType::Office, DesignOptions::default());
        for r in &out {
            if let DesignResult::Fit(d) = r {
                assert!(d.floors.iter().any(|f| f.use_ == FloorUse::Office), "{w}x{h} {:?} has no office floor", d.strategy);
            }
        }
    }
}
