//! Real plots on the BMA extract (web/public/data/thonglor).
use engine::{LocalFrame, Pt};
use site::*;
use std::sync::OnceLock;

fn data() -> &'static SiteData {
    static D: OnceLock<SiteData> = OnceLock::new();
    D.get_or_init(|| {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/public/data/thonglor/");
        let roads = std::fs::read_to_string(format!("{dir}roads.geojson")).unwrap();
        let zones = std::fs::read_to_string(format!("{dir}zones.geojson")).unwrap();
        SiteData::from_geojson(&roads, &zones).unwrap()
    })
}

fn feature(id: u32) -> &'static RoadFeature {
    data().roads.iter().find(|r| r.id == id).unwrap()
}

fn norm(v: Pt) -> Pt {
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
    [v[0] / l, v[1] / l]
}

/// Rectangle beside a centreline segment `p -> q` (local metres in `f`): front edge parallel to
/// the segment at `offset` metres from it on the `side` (+1 right, -1 left), starting `start`
/// metres along, `along` long and `depth` deep. Corners in the order front-start, front-end,
/// back-end, back-start.
#[allow(clippy::too_many_arguments)]
fn beside(f: &LocalFrame, p: Pt, q: Pt, side: f64, offset: f64, start: f64, along: f64, depth: f64) -> Vec<LonLat> {
    let u = norm([q[0] - p[0], q[1] - p[1]]);
    let n = [u[1] * side, -u[0] * side];
    let at = |s: f64, d: f64| f.to_lonlat([p[0] + u[0] * s + n[0] * d, p[1] + u[1] * s + n[1] * d]);
    vec![at(start, offset), at(start + along, offset), at(start + along, offset + depth), at(start, offset + depth)]
}

#[test]
fn loads_the_whole_extract() {
    let d = data();
    assert_eq!(d.roads.len(), 141);
    assert_eq!(d.zones.len(), 9);
    assert_eq!(d.roads.iter().filter(|r| r.width_source.estimated()).count(), 16);
    let codes: Vec<&str> = d.zones.iter().map(|z| z.code.as_str()).collect();
    assert!(codes.contains(&"ย.10") && codes.contains(&"ย.9") && codes.contains(&"ย.7"));
    // the two Thonglor records (22.5 m and 24 m) are one road
    assert_eq!(feature(277).road, feature(643).road);
    // Thonglor is not joined with its own numbered sois
    assert_ne!(feature(643).road, feature(7185).road);
}

/// A 30 x 35 m plot on the east side of Thonglor (Sukhumvit 55), front edge on the road edge.
/// Given clockwise.
fn thonglor_plot() -> Vec<LonLat> {
    vec![[100.58397155, 13.73769488], [100.58405891, 13.73795239], [100.58436611, 13.73785271], [100.58427875, 13.7375952]]
}

#[test]
fn thonglor_plot_front_edge_is_the_24m_road_and_zone_is_found() {
    let s = data().analyse(&thonglor_plot()).unwrap();
    let front = s.edges[0].road.as_ref().expect("front edge faces Thonglor");
    assert_eq!(front.feature, 643);
    assert_eq!(front.width, 24.0);
    assert!(!front.estimated);
    assert_eq!(front.name.as_deref(), Some("ถนนสุขุมวิท 55 (ซอยทองหล่อ)"));
    assert!(front.confidence > 0.9, "{front:?}");
    assert_eq!(s.road_edges(), vec![0]);
    assert!(!s.needs_entry_choice);
    let z = s.zone.as_ref().expect("zone found");
    assert!(["ย.7", "ย.9", "ย.10"].contains(&z.code.as_str()), "{z:?}");
    assert!(z.osr > 0.0 && z.osr < 0.1);
    let input = s.engine_input().unwrap();
    assert_eq!(input.edges[0], engine::Edge::road(front.road, 24.0));
    let a = engine::analyse(&input, None).unwrap();
    assert!(a.highrise.allowed, "30 m on a 24 m road allows high-rise");
    println!("thonglor plot: zone {} {} far {} osr {}, warnings {:?}", z.code, z.subzone, z.far, z.osr, s.warnings);
}

#[test]
fn back_lot_off_thonglor_has_no_road() {
    let d = data();
    let t = feature(643);
    let f = LocalFrame::new(t.lines[0][143][0], t.lines[0][143][1]);
    let (p, q) = (f.to_local(t.lines[0][143]), f.to_local(t.lines[0][148]));
    // same stretch as the Thonglor plot, but starting 50 m back from the centreline
    let s = d.analyse(&beside(&f, p, q, 1.0, 50.0, 10.0, 30.0, 30.0)).unwrap();
    println!("back lot: {:?}", s.roads);
    assert!(s.road_edges().is_empty());
    assert!(s.warnings.contains(&SiteWarning::NoRoadEdge));
}

#[test]
fn corner_of_thonglor_and_soi_23_needs_entry_choice() {
    let d = data();
    let t = feature(643);
    let soi = feature(7185);
    let j = soi.lines[0][0];
    let f = LocalFrame::new(j[0], j[1]);
    let tl = &t.lines[0];
    let (a, b) = (f.to_local(tl[143]), f.to_local(tl[148]));
    let along = norm([b[0] - a[0], b[1] - a[1]]); // north along Thonglor
    // soi direction from its junction, over its first 30 m or so
    let sl: Vec<Pt> = soi.lines[0].iter().map(|p| f.to_local(*p)).collect();
    let far = sl.iter().find(|p| (p[0] * p[0] + p[1] * p[1]).sqrt() > 30.0).copied().unwrap_or(sl[1]);
    let into = norm(far);
    // which way along Thonglor is the quadrant? put the plot on the side the soi does not run
    // along: try both and keep the one with two roads
    let mut best = None;
    for dir in [1.0, -1.0] {
        let t_dir = [along[0] * dir, along[1] * dir];
        // corner 12 m off Thonglor (half of 24) and 3 m off the soi (half of 6)
        let c = [into[0] * 12.5 + t_dir[0] * 3.5, into[1] * 12.5 + t_dir[1] * 3.5];
        let pts = [
            c,
            [c[0] + t_dir[0] * 25.0, c[1] + t_dir[1] * 25.0],
            [c[0] + t_dir[0] * 25.0 + into[0] * 30.0, c[1] + t_dir[1] * 25.0 + into[1] * 30.0],
            [c[0] + into[0] * 30.0, c[1] + into[1] * 30.0],
        ];
        let ll: Vec<LonLat> = pts.iter().map(|p| f.to_lonlat(*p)).collect();
        let s = d.analyse(&ll).unwrap();
        println!("corner dir {dir}: {:?}", s.roads.iter().map(|r| (r.road, &r.name, r.width, &r.edges)).collect::<Vec<_>>());
        if s.roads.len() >= 2 {
            best = Some(s);
        }
    }
    let s = best.expect("a corner plot at Thonglor and soi 23");
    assert!(s.needs_entry_choice);
    assert_eq!(s.roads[0].width, 24.0, "Thonglor first (widest)");
    assert!(s.roads.iter().any(|r| r.road == feature(7185).road && r.width == 6.0));
}

/// Detection rate along every straight stretch of every road: a 20 x 25 m plot on each side of
/// each centreline segment of 40 m or more, front edge at half the road width, and also 1.5 m
/// nearer and 3 m farther (map mismatch). The front edge should match that road.
#[test]
fn detection_rate_along_all_roads() {
    let d = data();
    for shift in [0.0, -1.5, 3.0, 9.0] {
        let (mut tried, mut found, mut other_width, mut extra) = (0, 0, 0, 0);
        let mut misses = vec![];
        let mut widths = vec![];
        for r in &d.roads {
            for line in &r.lines {
                let f = LocalFrame::new(line[0][0], line[0][1]);
                let pts: Vec<Pt> = line.iter().map(|p| f.to_local(*p)).collect();
                for w in pts.windows(2) {
                    let l = ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2)).sqrt();
                    if l < 40.0 {
                        continue;
                    }
                    for side in [1.0, -1.0] {
                        let plot = beside(&f, w[0], w[1], side, r.width / 2.0 + shift, (l - 20.0) / 2.0, 20.0, 25.0);
                        let s = d.analyse(&plot).unwrap();
                        tried += 1;
                        extra += s.edges[1..].iter().filter(|e| e.road.is_some()).count();
                        match &s.edges[0].road {
                            Some(m) if m.road == r.road => {
                                found += 1;
                                if m.width != r.width {
                                    other_width += 1;
                                    widths.push((r.id, r.width, m.feature, m.width));
                                }
                            }
                            other => misses.push((r.id, r.name.clone(), other.as_ref().map(|m| m.road))),
                        }
                    }
                }
            }
        }
        widths.sort_by(|a, b| a.partial_cmp(b).unwrap());
        widths.dedup();
        let rate = found as f64 / tried as f64;
        println!(
            "shift {shift} m: found {found}/{tried} = {:.1}%, width taken from another record of the same road {other_width} {widths:?}, other edges also on a road {extra}",
            rate * 100.0
        );
        if shift < 5.0 {
            println!("  misses: {misses:?}");
        }
        assert!(tried > 100);
        if shift < 5.0 {
            assert!(rate > 0.9, "{rate}");
        } else {
            // a plot set well back from the road (another lot in between) should mostly not match
            assert!(rate < 0.1, "{rate}");
        }
    }
}

#[test]
fn every_road_side_plot_is_fast() {
    let d = data();
    let plot = thonglor_plot();
    let n = 2000;
    let t = std::time::Instant::now();
    for _ in 0..n {
        std::hint::black_box(d.analyse(std::hint::black_box(&plot)).unwrap());
    }
    let per = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
    println!("analyse: {per:.4} ms per plot");
    assert!(per < 2.0, "{per} ms");
}

/// 25 x 25 m plots on a 50 m grid over the demo area: every plot gets a zone or a clear warning;
/// a plot across zones with different rules uses the lowest FAR.
#[test]
fn zone_sweep_over_demo_area() {
    let d = data();
    let f = LocalFrame::new(100.572, 13.726);
    let (w, h) = (f.to_local([100.596, 13.748])[0], f.to_local([100.596, 13.748])[1]);
    let (mut n, mut none, mut cross, mut near, mut partly, mut conflict) = (0, 0, 0, 0, 0, 0);
    let mut by_code = std::collections::BTreeMap::new();
    let mut y = 0.0;
    while y < h - 25.0 {
        let mut x = 0.0;
        while x < w - 25.0 {
            let sq: Vec<LonLat> =
                [[x, y], [x + 25.0, y], [x + 25.0, y + 25.0], [x, y + 25.0]].iter().map(|p| f.to_lonlat(*p)).collect();
            let s = d.analyse(&sq).unwrap();
            n += 1;
            match &s.zone {
                None => none += 1,
                Some(z) => {
                    *by_code.entry(z.code.clone()).or_insert(0) += 1;
                    // any crossing over a 1 mm sliver along the outline (100 m here) counts (audit 2026-12-04 finding 6)
                    let min_share = 1e-3 * 100.0 / 625.0;
                    let min_far = s.zones.iter().filter(|z| z.share > min_share).map(|z| z.zone.far).fold(f64::MAX, f64::min);
                    assert_eq!(z.far, min_far);
                }
            }
            for wn in &s.warnings {
                match wn {
                    SiteWarning::CrossesZoneBoundary { .. } => cross += 1,
                    SiteWarning::NearZoneBoundary { .. } => near += 1,
                    SiteWarning::PartlyOutsideZoneData { .. } => partly += 1,
                    SiteWarning::ZoneSourceConflict { .. } => conflict += 1,
                    _ => {}
                }
            }
            x += 50.0;
        }
        y += 50.0;
    }
    println!("zone sweep: {n} plots, by zone {by_code:?}, outside {none}, partly outside {partly}, crossing {cross}, near {near}, source conflict {conflict}");
    assert!(none + by_code.values().sum::<i32>() == n);
    assert!(by_code.len() >= 3);
    assert!(cross > 0 && near > 0);
}
