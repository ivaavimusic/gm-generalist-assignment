//! Browser bridge. `analyse_json` takes the site as JSON with the plot in longitude and
//! latitude, and returns JSON with everything in local metres around `frame` (east, north, up).
//! `site_init` loads the BMA roads and zones once; `live_json` then finds the roads and zone of a
//! plot, merges what the user set by hand, and runs the analysis, all in one call.
use engine::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

mod live;
pub use live::{live_json, site_init, site_json, site_loaded};

#[derive(Deserialize)]
pub(crate) struct Input {
    /// plot corners as [lon, lat]
    plot: Vec<[f64; 2]>,
    edges: Vec<Edge>,
    zone: Zone,
    /// demo area outline as [lon, lat], optional
    #[serde(default)]
    bounds: Option<Vec<[f64; 2]>>,
    /// designs only: input edge index the entry is on (default the widest road)
    #[serde(default)]
    entry_edge: Option<usize>,
    /// designs only: plot within 500 m of a mass-transit station
    #[serde(default)]
    near_station: bool,
    /// analysis only, for exploring: rules left out of the allowed space (default none).
    /// Designs ignore it and always follow every rule.
    #[serde(default)]
    disabled_rules: Vec<EnvelopeRule>,
    /// what the building is for; condo when left out, so older inputs read as before
    #[serde(default)]
    building_type: BuildingType,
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
pub(crate) struct Output<'a> {
    ok: bool,
    frame: LocalFrame,
    plot: &'a Plot,
    edges: &'a [Edge],
    zone: &'a Zone,
    building_type: BuildingType,
    /// what the zone allows for the building type on this plot
    use_limit: engine::checks::UseLimit,
    highrise: &'a HighriseAccess,
    warnings: &'a [Warning],
    envelopes: Vec<EnvelopeOut<'a>>,
}

pub(crate) fn err(code: &str, message: &str) -> String {
    serde_json::json!({ "ok": false, "error": { "code": code, "message": message } }).to_string()
}

/// Parse the input and run the analysis. Err is the JSON error reply.
fn prepare(input: &str) -> Result<(Input, LocalFrame, Analysis), String> {
    let inp: Input = serde_json::from_str(input).map_err(|e| err("bad_input", &e.to_string()))?;
    prepare_input(inp)
}

/// Parse the input and run the analysis with every rule on, whatever `disabled_rules` says.
fn prepare_all_rules(input: &str) -> Result<(Input, LocalFrame, Analysis), String> {
    let mut inp: Input = serde_json::from_str(input).map_err(|e| err("bad_input", &e.to_string()))?;
    inp.disabled_rules.clear();
    prepare_input(inp)
}

/// Run the analysis on a parsed input. Err is the JSON error reply.
pub(crate) fn prepare_input(inp: Input) -> Result<(Input, LocalFrame, Analysis), String> {
    if inp.plot.is_empty() {
        return Err(err("too_few_corners", "no corners"));
    }
    let n = inp.plot.len() as f64;
    let lon0 = inp.plot.iter().map(|p| p[0]).sum::<f64>() / n;
    let lat0 = inp.plot.iter().map(|p| p[1]).sum::<f64>() / n;
    let frame = LocalFrame::new(lon0, lat0);
    let plot: Vec<Pt> = inp.plot.iter().map(|p| frame.to_local(*p)).collect();
    let bounds: Option<Vec<Pt>> = inp.bounds.as_ref().map(|b| b.iter().map(|p| frame.to_local(*p)).collect());
    let site = SiteInput { plot, edges: inp.edges.clone(), zone: inp.zone.clone() };
    let a = analyse_full(&site, bounds.as_deref(), &RuleSet::without(&inp.disabled_rules), inp.building_type).map_err(|e| serde_json::json!({ "ok": false, "error": e }).to_string())?;
    Ok((inp, frame, a))
}

/// The analysis reply (`analyse_json`'s output) for a finished analysis.
pub(crate) fn output(frame: LocalFrame, a: &Analysis, near_station: bool) -> Output<'_> {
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
    Output {
        ok: true,
        frame,
        plot: &a.plot,
        edges: &a.edges,
        zone: &a.zone,
        building_type: a.building_type,
        use_limit: engine::checks::use_limit(a, near_station),
        highrise: &a.highrise,
        warnings: &a.warnings,
        envelopes,
    }
}

fn run(input: &str) -> String {
    let (inp, frame, a) = match prepare(input) {
        Ok(v) => v,
        Err(e) => return e,
    };
    serde_json::to_string(&output(frame, &a, inp.near_station)).unwrap_or_else(|e| err("internal", &e.to_string()))
}

#[derive(Serialize)]
struct DesignsOut<'a> {
    ok: bool,
    frame: LocalFrame,
    /// CCW edge the designs face (`edges` in the analysis are CCW too)
    entry_edge: usize,
    designs: &'a [DesignResult],
}

fn run_designs(input: &str) -> String {
    let (inp, frame, a) = match prepare_all_rules(input) {
        Ok(v) => v,
        Err(e) => return e,
    };
    // the entry edge comes in input order; the engine works on the CCW ring
    let entry_edge = inp.entry_edge.and_then(|e| a.plot.edge_src.iter().position(|&s| s == e));
    let out = designs(&a, &DesignOptions { entry_edge, near_station: inp.near_station });
    let entry = out.iter().find_map(|d| match d {
        DesignResult::Fit(d) => Some(d.entry_edge),
        DesignResult::Unfit { .. } => None,
    });
    let res = DesignsOut { ok: true, frame, entry_edge: entry.unwrap_or_else(|| engine::designs::default_entry(&a)), designs: &out };
    serde_json::to_string(&res).unwrap_or_else(|e| err("internal", &e.to_string()))
}

/// Generate the three designs with their checklists. Same input as `analyse_json`, plus
/// `entry_edge` (input order) and `near_station`; `building_type` (condo or office, default
/// condo) is read by both. Slower than `analyse_json` (tens of ms):
/// call it when a drag ends, not on every pointer move.
#[wasm_bindgen]
pub fn designs_json(input: &str) -> String {
    run_designs(input)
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

    #[test]
    fn designs_round_trip() {
        // the same plot drawn clockwise, entry on input edge 0 (the road)
        let input = r#"{"plot":[[100.5850,13.73027],[100.58537,13.73027],[100.58537,13.7300],[100.5850,13.7300]],
            "edges":[{"kind":"neighbour"},{"kind":"neighbour"},{"kind":"road","road":1,"width":24},{"kind":"neighbour"}],
            "zone":{"code":"ย.9","far":7,"osr":0.045},"entry_edge":2}"#;
        let s = run_designs(input);
        let out: serde_json::Value = serde_json::from_str(&s).unwrap();
        assert_eq!(out["ok"], true, "{out}");
        let ds = out["designs"].as_array().unwrap();
        assert_eq!(ds.len(), 3);
        // input edge 2 is the road; in the CCW ring that is the edge whose source is 2
        let entry = out["entry_edge"].as_u64().unwrap() as usize;
        let a = prepare(input).unwrap().2;
        assert_eq!(a.plot.edge_src[entry], 2);
        for d in ds {
            assert_eq!(d["status"], "fit", "{d}");
            assert_eq!(d["failed"], 0);
            let sum: f64 = d["floors"].as_array().unwrap().iter().map(|f| f["area"].as_f64().unwrap()).sum();
            assert!((sum - d["gfa"].as_f64().unwrap()).abs() < 0.01);
        }
        assert!(s.len() < 200_000, "designs JSON is {} bytes", s.len());
    }

    #[test]
    fn building_type_in_json() {
        let site = r#""plot":[[100.5850,13.7300],[100.58537,13.7300],[100.58537,13.73027],[100.5850,13.73027]],
            "edges":[{"kind":"road","road":1,"width":24},{"kind":"neighbour"},{"kind":"neighbour"},{"kind":"neighbour"}],
            "zone":{"code":"ย.9","far":7,"osr":0.045}"#;
        let with = |t: &str| format!("{{{site}{t}}}");
        // left out: condo, and the same output as asking for a condo
        assert_eq!(run_designs(&with("")), run_designs(&with(r#","building_type":"condo""#)));
        let office: serde_json::Value = serde_json::from_str(&run_designs(&with(r#","building_type":"office""#))).unwrap();
        let d = &office["designs"][0];
        assert_eq!(d["building_type"], "office");
        assert_eq!(d["estimates"]["units"], 0);
        assert!(d["checks"].as_array().unwrap().iter().any(|c| c["id"] == "Z-USE"));
        assert!(d["floors"].as_array().unwrap().iter().any(|f| f["use"] == "office"));
        // the analysis reports the type and the zone's limit for it
        let a: serde_json::Value = serde_json::from_str(&run(&with(r#","building_type":"office""#))).unwrap();
        assert_eq!(a["building_type"], "office");
        assert_eq!(a["use_limit"]["modelled"], true);
        let c: serde_json::Value = serde_json::from_str(&run(&with(""))).unwrap();
        assert_eq!(c["building_type"], "condo");
        // here the zone open space (4.5% of 8,400 m²) governs both types, so never more for an office
        assert!(a["envelopes"][0]["min_open_space"].as_f64().unwrap() <= c["envelopes"][0]["min_open_space"].as_f64().unwrap());
    }
}
