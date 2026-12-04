//! Browser bridge. One call, `analyse`, takes the site as JSON with the plot in longitude and
//! latitude, and returns JSON with everything in local metres around `frame` (east, north, up).
use engine::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
struct Input {
    /// plot corners as [lon, lat]
    plot: Vec<[f64; 2]>,
    edges: Vec<Edge>,
    zone: Zone,
    /// demo area outline as [lon, lat], optional
    #[serde(default)]
    bounds: Option<Vec<[f64; 2]>>,
}

#[derive(Serialize)]
struct EnvelopeOut<'a> {
    class: HeightClass,
    max_height: f64,
    footprint_area: f64,
    max_gfa: f64,
    /// Low and Mid must stay under `max_gfa` (10,000 m2 makes a building extra-large)
    max_gfa_exclusive: bool,
    /// open space and footprint limits at the full FAR
    min_open_space: f64,
    max_footprint: f64,
    min_permeable: f64,
    setbacks: &'a [f64],
    footprint: &'a Multi,
    limits: &'a [Limit],
    mesh: Mesh,
}

#[derive(Serialize)]
struct Output<'a> {
    ok: bool,
    frame: LocalFrame,
    plot: &'a Plot,
    edges: &'a [Edge],
    zone: &'a Zone,
    highrise: &'a HighriseAccess,
    warnings: &'a [Warning],
    envelopes: Vec<EnvelopeOut<'a>>,
}

fn err(code: &str, message: &str) -> String {
    serde_json::json!({ "ok": false, "error": { "code": code, "message": message } }).to_string()
}

fn run(input: &str) -> String {
    let inp: Input = match serde_json::from_str(input) {
        Ok(v) => v,
        Err(e) => return err("bad_input", &e.to_string()),
    };
    if inp.plot.is_empty() {
        return err("too_few_corners", "no corners");
    }
    let n = inp.plot.len() as f64;
    let lon0 = inp.plot.iter().map(|p| p[0]).sum::<f64>() / n;
    let lat0 = inp.plot.iter().map(|p| p[1]).sum::<f64>() / n;
    let frame = LocalFrame::new(lon0, lat0);
    let plot: Vec<Pt> = inp.plot.iter().map(|p| frame.to_local(*p)).collect();
    let bounds: Option<Vec<Pt>> = inp.bounds.as_ref().map(|b| b.iter().map(|p| frame.to_local(*p)).collect());
    let site = SiteInput { plot, edges: inp.edges, zone: inp.zone };
    let a = match analyse(&site, bounds.as_deref()) {
        Ok(a) => a,
        Err(e) => return serde_json::json!({ "ok": false, "error": e }).to_string(),
    };
    let envelopes = a
        .envelopes
        .iter()
        .map(|e| {
            let g = e.caps.max_gfa;
            EnvelopeOut {
                class: e.class,
                max_height: e.max_height(),
                footprint_area: e.footprint_area,
                max_gfa: g,
                max_gfa_exclusive: e.caps.max_gfa_exclusive,
                min_open_space: e.caps.min_open_space(g),
                max_footprint: e.caps.max_footprint(g),
                min_permeable: e.caps.min_permeable(g),
                setbacks: &e.setbacks,
                footprint: &e.footprint,
                limits: &e.limits,
                mesh: envelope_mesh(e),
            }
        })
        .collect();
    let out = Output { ok: true, frame, plot: &a.plot, edges: &a.edges, zone: &a.zone, highrise: &a.highrise, warnings: &a.warnings, envelopes };
    serde_json::to_string(&out).unwrap_or_else(|e| err("internal", &e.to_string()))
}

/// Analyse a site. Input and output are JSON strings; see `web/src/lib/engine.ts` for the types.
#[wasm_bindgen]
pub fn analyse_json(input: &str) -> String {
    run(input)
}

#[wasm_bindgen]
pub fn engine_version() -> String {
    env!("CARGO_PKG_VERSION").into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_json() {
        // about 40 x 30 m near Thonglor, road on the first edge
        let input = r#"{"plot":[[100.5850,13.7300],[100.58537,13.7300],[100.58537,13.73027],[100.5850,13.73027]],
            "edges":[{"kind":"road","road":1,"width":24},{"kind":"neighbour"},{"kind":"neighbour"},{"kind":"neighbour"}],
            "zone":{"code":"ย.9","far":7,"osr":0.045}}"#;
        let out: serde_json::Value = serde_json::from_str(&run(input)).unwrap();
        assert_eq!(out["ok"], true, "{out}");
        assert_eq!(out["envelopes"].as_array().unwrap().len(), 3);
        let bad: serde_json::Value = serde_json::from_str(&run(r#"{"plot":[[0,0],[1,1]],"edges":[],"zone":{"code":"x","far":1,"osr":0}}"#)).unwrap();
        assert_eq!(bad["ok"], false);
        assert_eq!(bad["error"]["code"], "too_few_corners");
    }
}
