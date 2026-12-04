//! Break-it list (docs/TECHNICAL_FRAMEWORK.md section 7), run through the same calls the browser
//! makes: `live_json` (real BMA roads and zones, rules) then `designs_json`. Every shape either
//! gives a clear error or a result whose numbers hold: floor areas add up to the GFA, the GFA
//! stays under its cap, nothing is taller than the allowed space.
use engine_wasm::{designs_json, live_json, site_init};
use serde_json::Value;

/// The wasm bridge keeps the site data per thread (one worker in the browser), so each test
/// thread loads its own copy.
fn load() {
    if engine_wasm::site_loaded() {
        return;
    }
    {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/public/data/thonglor/");
        let roads = std::fs::read_to_string(format!("{dir}roads.geojson")).unwrap();
        let zones = std::fs::read_to_string(format!("{dir}zones.geojson")).unwrap();
        let r: Value = serde_json::from_str(&site_init(&roads, &zones)).unwrap();
        assert_eq!(r["ok"], true, "{r}");
    }
}

/// On Thong Lo (24 m road along the west edge) and on Ekkamai.
const THONGLOR: (f64, f64) = (100.581207, 13.728924);
const EKKAMAI: (f64, f64) = (100.5860, 13.72855);
const Y9: &str = r#"{"code":"ย.9","far":7,"osr":0.045}"#;

fn to_ll(c: (f64, f64), pts: &[(f64, f64)]) -> String {
    let kx = 111_320.0 * c.1.to_radians().cos();
    let ky = 110_574.0;
    let v: Vec<String> = pts.iter().map(|(x, y)| format!("[{:.8},{:.8}]", c.0 + x / kx, c.1 + y / ky)).collect();
    format!("[{}]", v.join(","))
}

fn ring(n: usize, r_out: f64, r_in: f64) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let t = std::f64::consts::TAU * k as f64 / n as f64;
            let r = if k % 2 == 0 { r_out } else { r_in };
            (r * t.cos(), r * t.sin())
        })
        .collect()
}

struct Run {
    live: Value,
    designs: Option<Value>,
}

fn run(c: (f64, f64), pts: &[(f64, f64)]) -> Run {
    load();
    let live: Value = serde_json::from_str(&live_json(&format!(r#"{{"plot":{},"fallback_zone":{Y9}}}"#, to_ll(c, pts)))).unwrap();
    assert_eq!(live["ok"], true, "{live}");
    let designs = (live["analysis"]["ok"] == true).then(|| {
        let i = &live["input"];
        let inp = serde_json::json!({ "plot": i["plot"], "edges": i["edges"], "zone": i["zone"], "entry_edge": i["entry_edge"] });
        serde_json::from_str::<Value>(&designs_json(&inp.to_string())).unwrap()
    });
    Run { live, designs }
}

fn error_code(r: &Run) -> Option<String> {
    (r.live["analysis"]["ok"] == false).then(|| r.live["analysis"]["error"]["code"].as_str().unwrap_or("").to_string())
}

/// The numbers hold for every design that fits.
fn check_numbers(name: &str, r: &Run) -> usize {
    let a = &r.live["analysis"];
    let max_h = a["envelopes"].as_array().unwrap().iter().map(|e| e["max_height"].as_f64().unwrap()).fold(0.0, f64::max);
    let d = r.designs.as_ref().unwrap();
    assert_eq!(d["ok"], true, "{name}: {d}");
    let mut fit = 0;
    for x in d["designs"].as_array().unwrap() {
        if x["status"] != "fit" {
            assert!(x["reason"]["message"].as_str().is_some_and(|m| !m.is_empty()), "{name}: unfit design needs a reason");
            continue;
        }
        fit += 1;
        let floors = x["floors"].as_array().unwrap();
        let sum: f64 = floors.iter().map(|f| f["area"].as_f64().unwrap()).sum();
        let gfa = x["gfa"].as_f64().unwrap();
        assert!((sum - gfa).abs() < 0.01 * floors.len() as f64 + 1e-6, "{name} {}: floors sum {sum} vs gfa {gfa}", x["strategy"]);
        let cap = x["gfa_cap"].as_f64().unwrap();
        assert!(gfa <= cap + 1e-6, "{name} {}: gfa {gfa} over cap {cap}", x["strategy"]);
        let h = x["height"].as_f64().unwrap();
        assert!(h <= max_h + 1e-6, "{name} {}: height {h} over allowed {max_h}", x["strategy"]);
        let top = floors.iter().map(|f| f["z1"].as_f64().unwrap()).fold(0.0, f64::max);
        assert!((top - h).abs() < 1e-6, "{name} {}: top floor {top} vs height {h}", x["strategy"]);
    }
    fit
}

#[test]
fn shapes_that_must_work() {
    let rect = vec![(-20.0, -15.0), (20.0, -15.0), (20.0, 15.0), (-20.0, 15.0)];
    let l = vec![(-20.0, -20.0), (20.0, -20.0), (20.0, 0.0), (0.0, 0.0), (0.0, 20.0), (-20.0, 20.0)];
    let trap = vec![(-25.0, -15.0), (25.0, -15.0), (15.0, 15.0), (-15.0, 15.0)];
    let tri = vec![(-25.0, -20.0), (25.0, -20.0), (0.0, 25.0)];
    let star = ring(10, 30.0, 14.0);
    let dumbbell = vec![
        (-35.0, -15.0), (-15.0, -15.0), (-15.0, -3.0), (15.0, -3.0), (15.0, -15.0), (35.0, -15.0),
        (35.0, 15.0), (15.0, 15.0), (15.0, 3.0), (-15.0, 3.0), (-15.0, 15.0), (-35.0, 15.0),
    ];
    let corners24 = ring(24, 25.0, 25.0);
    let big = vec![(-60.0, -50.0), (60.0, -50.0), (60.0, 50.0), (-60.0, 50.0)];
    for (name, c, pts) in [
        ("rectangle thonglor", THONGLOR, &rect),
        ("rectangle ekkamai", EKKAMAI, &rect),
        ("L", THONGLOR, &l),
        ("trapezoid", EKKAMAI, &trap),
        ("triangle", THONGLOR, &tri),
        ("star", EKKAMAI, &star),
        ("dumbbell", THONGLOR, &dumbbell),
        ("24 corners", EKKAMAI, &corners24),
        ("large", THONGLOR, &big),
    ] {
        let r = run(c, pts);
        assert_eq!(error_code(&r), None, "{name}: {}", r.live["analysis"]);
        assert_eq!(r.live["input"]["zone_detected"], true, "{name}: zone not found");
        let fit = check_numbers(name, &r);
        println!("{name}: {fit} of 3 fit, zone {} detected {} roads {}", r.live["input"]["zone"]["code"], r.live["input"]["zone_detected"], r.live["input"]["edges"].as_array().unwrap().iter().filter(|e| e["kind"] == "road").count());
    }
}

#[test]
fn shapes_that_must_be_refused_clearly() {
    let bowtie = vec![(-20.0, -20.0), (20.0, 20.0), (20.0, -20.0), (-20.0, 20.0)];
    let tiny = vec![(0.0, 0.0), (8.0, 0.0), (8.0, 8.0), (0.0, 8.0)];
    let corners25 = ring(25, 25.0, 25.0);
    for (name, pts, code) in [("self crossing", &bowtie, "self_intersecting"), ("tiny", &tiny, "too_small"), ("25 corners", &corners25, "too_many_corners")] {
        let r = run(THONGLOR, pts);
        assert_eq!(error_code(&r).as_deref(), Some(code), "{name}: {}", r.live["analysis"]);
    }
    // far outside the demo area
    let r = run((100.50, 13.75), &[(-20.0, -15.0), (20.0, -15.0), (20.0, 15.0), (-20.0, 15.0)]);
    assert!(error_code(&r).is_some() || r.live["input"]["zone_detected"] == false, "outside: {}", r.live["analysis"]);
}

#[test]
fn thin_sliver_says_no_buildable_area_not_a_crash() {
    let sliver = vec![(-50.0, -1.5), (50.0, -1.5), (50.0, 1.5), (-50.0, 1.5)];
    let r = run(EKKAMAI, &sliver);
    if error_code(&r).is_none() {
        let a = &r.live["analysis"];
        assert!(a["envelopes"].as_array().unwrap().iter().all(|e| e["footprint_area"].as_f64().unwrap() <= 0.0), "a 3 m sliver keeps buildable area: {a}");
        let d = r.designs.as_ref().unwrap();
        assert!(d["designs"].as_array().unwrap().iter().all(|x| x["status"] != "fit"), "sliver: {d}");
    }
}

/// Plots that straddle a zone boundary use the stricter zone (lowest FAR) and say so. Scans a grid
/// over the demo area for real crossings.
#[test]
fn zone_boundary_uses_the_stricter_zone() {
    let rect = vec![(-30.0, -25.0), (30.0, -25.0), (30.0, 25.0), (-30.0, 25.0)];
    let mut found = 0;
    for i in 0..24 {
        for j in 0..22 {
            let c = (100.573 + i as f64 * 0.001, 13.727 + j as f64 * 0.001);
            let r = run(c, &rect);
            let Some(site) = r.live["site"]["site"].as_object() else { continue };
            for w in site["warnings"].as_array().unwrap() {
                if w["code"] != "crosses_zone_boundary" {
                    continue;
                }
                found += 1;
                let used = w["used"].as_str().unwrap();
                assert_eq!(r.live["input"]["zone"]["code"].as_str().unwrap().split('-').next(), used.split('-').next(), "at {c:?}");
                if error_code(&r).is_none() {
                    check_numbers("zone boundary", &r);
                }
            }
        }
    }
    println!("{found} boundary crossings checked");
    assert!(found > 0, "no zone boundary crossing found in the scan");
}

/// Helper, run by hand: lots near the middle of the demo area where the default rectangle faces a
/// road without covering it (`cargo test --release -p engine-wasm --test break_it find_lots -- --ignored --nocapture`).
#[test]
#[ignore]
fn find_lots() {
    let rect = vec![(-20.0, -15.0), (20.0, -15.0), (20.0, 15.0), (-20.0, 15.0)];
    for i in 0..40 {
        for j in 0..40 {
            let c = (100.578 + i as f64 * 0.0003, 13.731 + j as f64 * 0.0003);
            let r = run(c, &rect);
            if error_code(&r).is_some() {
                continue;
            }
            let ws = r.live["site"]["site"]["warnings"].as_array().cloned().unwrap_or_default();
            if !ws.is_empty() {
                continue;
            }
            let roads = r.live["input"]["edges"].as_array().unwrap().iter().filter(|e| e["kind"] == "road").map(|e| e["width"].as_f64().unwrap()).collect::<Vec<_>>();
            let high = r.live["analysis"]["envelopes"].as_array().unwrap().iter().any(|e| e["class"] == "high");
            if roads.len() == 1 && roads[0] >= 10.0 && high {
                println!("{:.6},{:.6} road {:?} zone {}", c.0, c.1, roads, r.live["input"]["zone"]["code"]);
            }
        }
    }
}
