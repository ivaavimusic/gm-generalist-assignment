//! Site lookup in the browser: which plot edges face a BMA road (with its width) and which zone
//! the plot is in, merged with what the user set by hand, then the analysis, in one call.
//!
//! The roads and zones are loaded once with [`site_init`] and kept for the life of the worker.
//! [`live_json`] is cheap enough for every pointer move (the lookup is about 0.01 ms natively).
use crate::{Input, err, output, prepare_input};
use engine::{BuildingType, Edge, Zone};
use serde::{Deserialize, Serialize};
use site::{LonLat, RoadMatch, Site, SiteData};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static DATA: RefCell<Option<SiteData>> = const { RefCell::new(None) };
}

/// Road ids for roads the user marked by hand (the BMA ids are far below this).
pub const USER_ROAD_ID: u32 = 900_000;

/// Load the BMA roads and zones GeoJSON (the full extract files, not the map's `.min` ones,
/// which drop the name and width fields). Replaces anything loaded before.
#[wasm_bindgen]
pub fn site_init(roads_json: &str, zones_json: &str) -> String {
    match SiteData::from_geojson(roads_json, zones_json) {
        Ok(d) => {
            let (roads, zones) = (d.roads.len(), d.zones.len());
            DATA.with(|c| *c.borrow_mut() = Some(d));
            serde_json::json!({ "ok": true, "roads": roads, "zones": zones }).to_string()
        }
        Err(e) => serde_json::json!({ "ok": false, "error": e }).to_string(),
    }
}

#[wasm_bindgen]
pub fn site_loaded() -> bool {
    DATA.with(|c| c.borrow().is_some())
}

fn lookup(plot: &[LonLat]) -> Option<Result<Site, site::SiteError>> {
    DATA.with(|c| c.borrow().as_ref().map(|d| d.analyse(plot)))
}

/// The site alone for a plot given as `[[lon, lat], ...]`.
#[wasm_bindgen]
pub fn site_json(plot_json: &str) -> String {
    let plot: Vec<LonLat> = match serde_json::from_str(plot_json) {
        Ok(p) => p,
        Err(e) => return err("bad_input", &e.to_string()),
    };
    match lookup(&plot) {
        None => err("not_loaded", "site data not loaded"),
        Some(Ok(s)) => serde_json::json!({ "ok": true, "site": s }).to_string(),
        Some(Err(e)) => serde_json::json!({ "ok": false, "error": e }).to_string(),
    }
}

#[derive(Deserialize)]
pub(crate) struct LiveInput {
    pub plot: Vec<LonLat>,
    /// one per edge: what the user set by hand, or null to use the BMA data
    #[serde(default)]
    pub overrides: Vec<Option<Edge>>,
    /// zone set by hand, if any
    #[serde(default)]
    pub zone: Option<Zone>,
    /// zone used when the plot is outside the zone data and none was set by hand
    pub fallback_zone: Zone,
    /// edge (input order) the user picked as the entry, if any
    #[serde(default)]
    pub entry: Option<usize>,
    #[serde(default)]
    pub bounds: Option<Vec<LonLat>>,
    /// rules left out of the allowed space, for exploring only (default none)
    #[serde(default)]
    pub disabled_rules: Vec<engine::EnvelopeRule>,
    /// what the building is for (default condo)
    #[serde(default)]
    pub building_type: BuildingType,
}

#[derive(Serialize, Clone, Copy, PartialEq, Debug)]
#[serde(rename_all = "snake_case")]
pub enum EdgeSource {
    /// from the BMA roads
    Detected,
    /// set by the user
    User,
    /// nothing found and nothing set: a neighbour
    Default,
}

/// What we know about one edge, in input order.
#[derive(Serialize, Debug)]
pub struct EdgeInfo {
    pub source: EdgeSource,
    /// the BMA road found along this edge, even when the user overrode it
    pub detected: Option<RoadMatch>,
    /// road name, when the road is a BMA road
    pub name: Option<String>,
    /// the width in use was estimated (missing from the BMA data, or a road marked by hand
    /// whose width was not typed in)
    pub estimated: bool,
}

/// The inputs the analysis ran with, in input order: pass straight to `designs_json`.
#[derive(Serialize, Debug)]
pub struct Resolved {
    pub plot: Vec<LonLat>,
    pub edges: Vec<Edge>,
    pub zone: Zone,
    /// edge (input order) the entry is on: the user's pick when it is a road edge, otherwise the
    /// widest road (the engine's default); none without a road or a valid plot
    pub entry_edge: Option<usize>,
    pub info: Vec<EdgeInfo>,
    /// the zone came from the BMA zones (not set by hand, not the fallback)
    pub zone_detected: bool,
    /// two or more different roads: ask which side the entry is on
    pub needs_entry_choice: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Vec<LonLat>>,
    pub building_type: BuildingType,
}

/// Merge the site lookup with the user's choices. Pure, so it is tested natively.
pub(crate) fn resolve(inp: &LiveInput, site: Option<&Site>) -> Resolved {
    let n = inp.plot.len();
    // the lookup drops a repeated closing corner or duplicate corners; then its edges do not line
    // up with ours and only its zone is used
    let site_ok = site.filter(|s| s.edges.len() == n);
    let site_edges = site_ok.map(|s| &s.edges);
    // engine edges straight from the site crate, so any field it adds (frontage) flows through
    let engine_edges = site_ok.map(Site::engine_edges);
    let mut edges = Vec::with_capacity(n);
    let mut info = Vec::with_capacity(n);
    for i in 0..n {
        let detected = site_edges.and_then(|se| se[i].road.clone());
        let found = engine_edges.as_ref().map(|e| e[i]).filter(|e| matches!(e, Edge::Road { .. }));
        let user = inp.overrides.get(i).copied().flatten();
        let (edge, source, estimated) = match (user, &detected, found) {
            (Some(Edge::Road { road, width, .. }), Some(m), Some(mut e)) if road == m.road => {
                // the user changed the width of the road we found: keep everything else we know
                if let Edge::Road { width: w, .. } = &mut e {
                    *w = width;
                }
                (e, EdgeSource::User, m.estimated && (width - m.width).abs() < 1e-9)
            }
            (Some(e), _, _) => {
                // a road marked by hand keeps the estimate tag until its width is changed from the default
                let est = matches!(e, Edge::Road { road, width, .. } if road >= USER_ROAD_ID && (width - DEFAULT_WIDTH).abs() < 1e-9);
                (e, EdgeSource::User, est)
            }
            (None, Some(m), Some(e)) => (e, EdgeSource::Detected, m.estimated),
            (None, _, _) => (Edge::Neighbour, EdgeSource::Default, false),
        };
        let name = match edge {
            Edge::Road { road, .. } => detected.as_ref().filter(|m| m.road == road).and_then(|m| m.name.clone()).or_else(|| {
                // the same road found on another edge
                site_edges.and_then(|se| se.iter().filter_map(|e| e.road.as_ref()).find(|m| m.road == road).and_then(|m| m.name.clone()))
            }),
            Edge::Neighbour => None,
        };
        edges.push(edge);
        info.push(EdgeInfo { source, detected, name, estimated });
    }
    let (zone, zone_detected) = match (&inp.zone, site.and_then(Site::engine_zone)) {
        (Some(z), _) => (z.clone(), false),
        (None, Some(z)) => (z, true),
        (None, None) => (inp.fallback_zone.clone(), false),
    };
    let mut roads: Vec<u32> = edges.iter().filter_map(|e| if let Edge::Road { road, .. } = e { Some(*road) } else { None }).collect();
    roads.sort_unstable();
    roads.dedup();
    Resolved {
        plot: inp.plot.clone(),
        edges,
        zone,
        entry_edge: None,
        info,
        zone_detected,
        needs_entry_choice: roads.len() >= 2,
        bounds: inp.bounds.clone(),
        building_type: inp.building_type,
    }
}

/// Width given to an edge the user marks as a road when the BMA data has none for it.
pub const DEFAULT_WIDTH: f64 = 6.0;

#[derive(Serialize)]
struct SiteErr<'a> {
    code: &'a str,
}

/// Find the roads and zone, merge the user's choices, run the analysis. Input: `plot`,
/// `overrides` (one per edge, null to use the data), `zone` (null to use the data),
/// `fallback_zone`, `entry`, `bounds`, `disabled_rules` (rules left out of the allowed space, to
/// explore; `input` never carries it, so designs run from it follow every rule). Output: `{ ok, site, input, analysis }` where `input` is
/// what the analysis ran with (pass it to `designs_json`) and `analysis` is `analyse_json`'s reply.
#[wasm_bindgen]
pub fn live_json(input: &str) -> String {
    let inp: LiveInput = match serde_json::from_str(input) {
        Ok(v) => v,
        Err(e) => return err("bad_input", &e.to_string()),
    };
    live(&inp)
}

pub(crate) fn live(inp: &LiveInput) -> String {
    let found = lookup(&inp.plot);
    let site = found.as_ref().and_then(|r| r.as_ref().ok());
    let mut res = resolve(inp, site);
    let ainp = Input {
        plot: res.plot.clone(),
        edges: res.edges.clone(),
        zone: res.zone.clone(),
        bounds: res.bounds.clone(),
        entry_edge: None,
        near_station: false,
        disabled_rules: inp.disabled_rules.clone(),
        building_type: res.building_type,
    };
    let analysis = match prepare_input(ainp) {
        Ok((_, frame, a)) => {
            // the user's entry if it is a road edge, otherwise the engine's default, in input order
            let picked = inp.entry.filter(|&e| matches!(res.edges.get(e), Some(Edge::Road { .. })));
            let any_road = res.edges.iter().any(|e| matches!(e, Edge::Road { .. }));
            res.entry_edge = picked.or_else(|| any_road.then(|| a.plot.edge_src[engine::designs::default_entry(&a)]));
            serde_json::to_string(&output(frame, &a, false)).unwrap_or_else(|e| err("internal", &e.to_string()))
        }
        Err(e) => e,
    };
    let site_json = match &found {
        None => serde_json::json!({ "ok": false, "error": SiteErr { code: "not_loaded" } }).to_string(),
        Some(Ok(s)) => serde_json::json!({ "ok": true, "site": s }).to_string(),
        Some(Err(e)) => serde_json::json!({ "ok": false, "error": e }).to_string(),
    };
    let input_json = serde_json::to_string(&res).unwrap_or_else(|_| "null".into());
    format!(r#"{{"ok":true,"site":{site_json},"input":{input_json},"analysis":{analysis}}}"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../web/public/data/thonglor/");
        let roads = std::fs::read_to_string(format!("{dir}roads.geojson")).unwrap();
        let zones = std::fs::read_to_string(format!("{dir}zones.geojson")).unwrap();
        let r: serde_json::Value = serde_json::from_str(&site_init(&roads, &zones)).unwrap();
        assert_eq!(r["ok"], true, "{r}");
    }

    /// The Thonglor plot from `crates/site/tests/real_data.rs`, front edge on the 24 m road.
    const THONGLOR: &str = "[[100.58397155,13.73769488],[100.58405891,13.73795239],[100.58436611,13.73785271],[100.58427875,13.7375952]]";
    const Y9: &str = r#"{"code":"ย.9","far":7,"osr":0.045}"#;

    fn live_str(extra: &str) -> serde_json::Value {
        let s = live_json(&format!(r#"{{"plot":{THONGLOR},"fallback_zone":{Y9}{extra}}}"#));
        serde_json::from_str(&s).unwrap()
    }

    fn road_edges(v: &serde_json::Value) -> Vec<(usize, f64)> {
        v["input"]["edges"]
            .as_array()
            .unwrap()
            .iter()
            .enumerate()
            .filter(|(_, e)| e["kind"] == "road")
            .map(|(i, e)| (i, e["width"].as_f64().unwrap()))
            .collect()
    }

    #[test]
    fn building_type_passes_through() {
        load();
        let v = live_str("");
        assert_eq!(v["input"]["building_type"], "condo");
        assert_eq!(v["analysis"]["building_type"], "condo");
        let v = live_str(r#","building_type":"office""#);
        assert_eq!(v["input"]["building_type"], "office");
        assert_eq!(v["analysis"]["building_type"], "office");
        // ย.9 on Thonglor (24 m): an office of any size is allowed there
        assert_eq!(v["analysis"]["use_limit"]["open"], true, "{}", v["analysis"]["use_limit"]);
        assert_eq!(v["analysis"]["use_limit"]["max_gfa"], serde_json::Value::Null);
    }

    #[test]
    fn thonglor_plot_detects_road_and_zone_then_analyses() {
        load();
        let v = live_str("");
        assert_eq!(v["ok"], true);
        assert_eq!(v["site"]["ok"], true, "{}", v["site"]);
        assert_eq!(road_edges(&v), vec![(0, 24.0)]);
        assert_eq!(v["input"]["zone"]["code"], "ย.9");
        assert_eq!(v["input"]["zone"]["far"], 7.0);
        assert_eq!(v["input"]["zone_detected"], true);
        assert_eq!(v["site"]["site"]["zone"]["subzone"], "ย.9-19");
        assert_eq!(v["input"]["info"][0]["source"], "detected");
        assert_eq!(v["input"]["info"][1]["source"], "default");
        assert_eq!(v["input"]["entry_edge"], 0);
        assert_eq!(v["input"]["needs_entry_choice"], false);
        assert_eq!(v["analysis"]["ok"], true);
        assert_eq!(v["analysis"]["highrise"]["allowed"], true, "{}", v["analysis"]["highrise"]);
    }

    #[test]
    fn user_overrides_win() {
        load();
        // width edited on the road edge, and edge 2 marked as a road by hand
        let road = live_str("")["input"]["edges"][0]["road"].as_u64().unwrap();
        let v = live_str(&format!(
            r#","overrides":[{{"kind":"road","road":{road},"width":30}},null,{{"kind":"road","road":{},"width":6}},null],"entry":2"#,
            USER_ROAD_ID + 2
        ));
        assert_eq!(road_edges(&v), vec![(0, 30.0), (2, 6.0)]);
        assert_eq!(v["input"]["info"][0]["source"], "user");
        assert_eq!(v["input"]["info"][0]["estimated"], false);
        assert_eq!(v["input"]["info"][2]["estimated"], true, "hand-marked road keeps the default width");
        assert!(v["input"]["info"][0]["name"].as_str().unwrap().contains("ทองหล่อ"));
        assert_eq!(v["input"]["needs_entry_choice"], true);
        assert_eq!(v["input"]["entry_edge"], 2, "user's entry kept");
        // the detected road is turned off: neighbour, and no entry
        let v = live_str(r#","overrides":[{"kind":"neighbour"},null,null,null],"entry":0"#);
        assert!(road_edges(&v).is_empty());
        assert_eq!(v["input"]["entry_edge"], serde_json::Value::Null);
        assert_eq!(v["input"]["info"][0]["detected"]["width"], 24.0, "detection still reported");
        // zone set by hand wins
        let v = live_str(r#","zone":{"code":"ย.7","far":5,"osr":0.06}"#);
        assert_eq!(v["input"]["zone"]["code"], "ย.7");
        assert_eq!(v["input"]["zone_detected"], false);
    }

    #[test]
    fn entry_falls_back_to_the_widest_road() {
        load();
        // the user's entry on a neighbour edge is ignored
        let v = live_str(r#","entry":1"#);
        assert_eq!(v["input"]["entry_edge"], 0);
    }

    #[test]
    fn outside_the_data_uses_the_fallback_zone_and_bad_plots_still_answer() {
        load();
        let far = "[[100.70,13.80],[100.7003,13.80],[100.7003,13.8003],[100.70,13.8003]]";
        let v: serde_json::Value = serde_json::from_str(&live_json(&format!(r#"{{"plot":{far},"fallback_zone":{Y9}}}"#))).unwrap();
        assert_eq!(v["input"]["zone"]["code"], "ย.9");
        assert_eq!(v["input"]["zone_detected"], false);
        assert_eq!(v["analysis"]["ok"], true);
        let two = "[[100.70,13.80],[100.7003,13.80]]";
        let v: serde_json::Value = serde_json::from_str(&live_json(&format!(r#"{{"plot":{two},"fallback_zone":{Y9}}}"#))).unwrap();
        assert_eq!(v["ok"], true);
        assert_eq!(v["site"]["ok"], false);
        assert_eq!(v["analysis"]["ok"], false);
    }

    #[test]
    fn disabled_rules_change_only_the_allowed_space() {
        load();
        let base = live_str("");
        assert_eq!(live_str(r#","disabled_rules":[]"#), base, "an empty list is today's result");
        let v = live_str(r#","disabled_rules":["road_plane","road_setback"]"#);
        assert_eq!(v["input"], base["input"], "the input passed to designs carries no toggles");
        assert!(v["input"].get("disabled_rules").is_none());
        let high = |v: &serde_json::Value| v["analysis"]["envelopes"].as_array().unwrap().iter().find(|e| e["class"] == "high").unwrap().clone();
        let (on, off) = (high(&base), high(&v));
        assert!(off["max_height"].as_f64().unwrap() > on["max_height"].as_f64().unwrap());
        assert!(off["footprint_area"].as_f64().unwrap() > on["footprint_area"].as_f64().unwrap());
        assert_eq!(off["limits"][0]["source"]["kind"], "no_limit");
        assert_eq!(off["max_gfa"], on["max_gfa"]);
        // designs ignore the toggles even when handed them
        let mut inp = base["input"].clone();
        inp["disabled_rules"] = serde_json::json!(["road_plane", "road_setback", "neighbour_setback", "height_cap", "corner_cut"]);
        assert_eq!(crate::designs_json(&inp.to_string()), crate::designs_json(&base["input"].to_string()));
    }

    #[test]
    fn site_json_answers() {
        load();
        let v: serde_json::Value = serde_json::from_str(&site_json(THONGLOR)).unwrap();
        assert_eq!(v["ok"], true);
        assert_eq!(v["site"]["roads"][0]["width"], 24.0);
    }
}
