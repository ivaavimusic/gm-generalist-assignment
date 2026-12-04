//! Parsing the BMA GeoJSON extracts (roads and zones). No file access: the caller passes the text.
use crate::thai::{arabic_numerals, name_keys};
use crate::LonLat;
use engine::LocalFrame;
use serde::Serialize;
use serde_json::Value;

/// Footpath allowance added to an estimated carriageway, both sides together (2 x 1.5 m).
pub const FOOTPATHS: f64 = 3.0;
/// Width of one traffic lane when estimating from the lane count.
pub const LANE_WIDTH: f64 = 3.25;
/// Width used when nothing is known about a road (the usual soi in the area).
pub const DEFAULT_WIDTH: f64 = 6.0;
/// Estimate from lanes only for roads of at least this many lanes; 2-lane sois in this data are
/// mostly 6 m, which the lane formula (9.5 m) would overstate. See DECISIONS.md.
pub const LANE_ESTIMATE_MIN_LANES: u32 = 4;
/// Features with a shared name closer than this are treated as one road.
pub const SAME_ROAD_GAP: f64 = 50.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WidthSource {
    /// BMA right-of-way width (ROAD_WIDTH)
    Official,
    /// estimated: surface width plus 1 m (ROW is usually about 1 m wider than the surface on sois
    /// here)
    Surface,
    /// estimated: lanes x 3.25 m plus 2 x 1.5 m footpaths
    Lanes,
    /// estimated: nothing known, 6 m soi default
    Default,
}

impl WidthSource {
    pub fn estimated(self) -> bool {
        self != WidthSource::Official
    }
}

/// Right-of-way width for a road record, and where it came from.
pub fn road_width(row: Option<f64>, surface: Option<f64>, lanes: Option<u32>) -> (f64, WidthSource) {
    let pos = |v: Option<f64>| v.filter(|w| w.is_finite() && *w > 0.0);
    if let Some(w) = pos(row) {
        (w, WidthSource::Official)
    } else if let Some(s) = pos(surface) {
        (s + 1.0, WidthSource::Surface)
    } else if let Some(l) = lanes.filter(|l| *l >= LANE_ESTIMATE_MIN_LANES) {
        (l as f64 * LANE_WIDTH + FOOTPATHS, WidthSource::Lanes)
    } else {
        (DEFAULT_WIDTH, WidthSource::Default)
    }
}

/// One BMA road record: a centreline (one or more lines) with its width.
#[derive(Clone, Debug, Serialize)]
pub struct RoadFeature {
    /// BMA feature id (or its position in the file when there is none)
    pub id: u32,
    /// edges on features with the same `road` are one road (same name, close together); the id is
    /// the smallest feature id in the group, so it does not change as a plot moves along the road
    pub road: u32,
    pub name: Option<String>,
    pub width: f64,
    pub width_source: WidthSource,
    pub surface_width: Option<f64>,
    pub lanes: Option<u32>,
    #[serde(skip)]
    pub lines: Vec<Vec<LonLat>>,
    /// `[min lon, min lat, max lon, max lat]`
    #[serde(skip)]
    pub bbox: [f64; 4],
    #[serde(skip)]
    pub keys: Vec<String>,
}

/// One zone polygon of the Comprehensive Plan layer.
#[derive(Clone, Debug, Serialize)]
pub struct ZoneFeature {
    /// zone code with Arabic numerals, e.g. `ย.10`
    pub code: String,
    /// sub-zone, e.g. `ย.10-4`
    pub subzone: String,
    /// floor area ratio
    pub far: f64,
    /// open space ratio as a fraction of total floor area (BMA gives percent)
    pub osr: f64,
    pub colour: Option<String>,
    /// `[outer, holes...]` in longitude and latitude
    #[serde(skip)]
    pub rings: Vec<Vec<LonLat>>,
    #[serde(skip)]
    pub bbox: [f64; 4],
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum DataError {
    Json { message: String },
    NotFeatureCollection,
    BadFeature { index: usize, reason: String },
}

impl std::fmt::Display for DataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataError::Json { message } => write!(f, "invalid JSON: {message}"),
            DataError::NotFeatureCollection => write!(f, "not a GeoJSON FeatureCollection"),
            DataError::BadFeature { index, reason } => write!(f, "feature {index}: {reason}"),
        }
    }
}

impl std::error::Error for DataError {}

fn features(text: &str) -> Result<Vec<Value>, DataError> {
    let v: Value = serde_json::from_str(text).map_err(|e| DataError::Json { message: e.to_string() })?;
    match (v.get("type").and_then(Value::as_str), v.get("features")) {
        (Some("FeatureCollection"), Some(Value::Array(f))) => Ok(f.clone()),
        _ => Err(DataError::NotFeatureCollection),
    }
}

fn bad(index: usize, reason: &str) -> DataError {
    DataError::BadFeature { index, reason: reason.into() }
}

fn point(v: &Value) -> Option<LonLat> {
    let a = v.as_array()?;
    let (x, y) = (a.first()?.as_f64()?, a.get(1)?.as_f64()?);
    (x.is_finite() && y.is_finite()).then_some([x, y])
}

fn line(v: &Value) -> Option<Vec<LonLat>> {
    v.as_array()?.iter().map(point).collect()
}

fn bbox_of<'a>(pts: impl Iterator<Item = &'a LonLat>) -> [f64; 4] {
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in pts {
        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    }
    b
}

fn num(props: &Value, key: &str) -> Option<f64> {
    props.get(key).and_then(Value::as_f64)
}

fn text(props: &Value, key: &str) -> Option<String> {
    props.get(key).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

/// Parse the roads GeoJSON (LineString or MultiLineString centrelines with ROAD_NAME,
/// ROAD_WIDTH, SURFACE_WIDTH, ROAD_LANE).
pub fn parse_roads(text_json: &str) -> Result<Vec<RoadFeature>, DataError> {
    let mut out = vec![];
    for (i, f) in features(text_json)?.iter().enumerate() {
        let g = f.get("geometry").ok_or_else(|| bad(i, "no geometry"))?;
        let coords = g.get("coordinates").ok_or_else(|| bad(i, "no coordinates"))?;
        let lines: Vec<Vec<LonLat>> = match g.get("type").and_then(Value::as_str) {
            Some("LineString") => vec![line(coords).ok_or_else(|| bad(i, "bad LineString"))?],
            Some("MultiLineString") => coords
                .as_array()
                .ok_or_else(|| bad(i, "bad MultiLineString"))?
                .iter()
                .map(line)
                .collect::<Option<_>>()
                .ok_or_else(|| bad(i, "bad MultiLineString"))?,
            _ => return Err(bad(i, "road geometry must be LineString or MultiLineString")),
        };
        let lines: Vec<_> = lines.into_iter().filter(|l| l.len() >= 2).collect();
        if lines.is_empty() {
            return Err(bad(i, "road has no line with two points"));
        }
        let props = f.get("properties").cloned().unwrap_or(Value::Null);
        let id = f.get("id").and_then(Value::as_u64).and_then(|v| u32::try_from(v).ok()).unwrap_or(i as u32);
        let name = text(&props, "ROAD_NAME").map(|n| arabic_numerals(&n));
        let surface_width = num(&props, "SURFACE_WIDTH").filter(|w| *w > 0.0);
        let lanes = num(&props, "ROAD_LANE").filter(|l| *l >= 1.0).map(|l| l.round() as u32);
        let (width, width_source) = road_width(num(&props, "ROAD_WIDTH"), surface_width, lanes);
        let keys = name.as_deref().map(name_keys).unwrap_or_default();
        let bbox = bbox_of(lines.iter().flatten());
        out.push(RoadFeature { id, road: id, name, width, width_source, surface_width, lanes, lines, bbox, keys });
    }
    group_roads(&mut out);
    Ok(out)
}

fn find(parent: &mut [usize], i: usize) -> usize {
    let mut r = i;
    while parent[r] != r {
        r = parent[r];
    }
    let mut j = i;
    while parent[j] != r {
        let next = parent[j];
        parent[j] = r;
        j = next;
    }
    r
}

/// Join features that share a name key and come within [`SAME_ROAD_GAP`] of each other.
fn group_roads(roads: &mut [RoadFeature]) {
    if roads.is_empty() {
        return;
    }
    let all = bbox_of(roads.iter().flat_map(|r| [[r.bbox[0], r.bbox[1]], [r.bbox[2], r.bbox[3]]]).collect::<Vec<_>>().iter());
    let frame = LocalFrame::new((all[0] + all[2]) / 2.0, (all[1] + all[3]) / 2.0);
    let local: Vec<Vec<Vec<[f64; 2]>>> =
        roads.iter().map(|r| r.lines.iter().map(|l| l.iter().map(|p| frame.to_local(*p)).collect()).collect()).collect();
    let mut parent: Vec<usize> = (0..roads.len()).collect();
    for i in 0..roads.len() {
        for j in i + 1..roads.len() {
            if !roads[i].keys.iter().any(|k| roads[j].keys.contains(k)) {
                continue;
            }
            if lines_gap(&local[i], &local[j]) <= SAME_ROAD_GAP {
                let (a, b) = (find(&mut parent, i), find(&mut parent, j));
                parent[a] = b;
            }
        }
    }
    let mut min_id = vec![u32::MAX; roads.len()];
    for (i, road) in roads.iter().enumerate() {
        let r = find(&mut parent, i);
        min_id[r] = min_id[r].min(road.id);
    }
    for (i, road) in roads.iter_mut().enumerate() {
        let r = find(&mut parent, i);
        road.road = min_id[r];
    }
}

fn lines_gap(a: &[Vec<[f64; 2]>], b: &[Vec<[f64; 2]>]) -> f64 {
    let mut best = f64::MAX;
    for la in a {
        for lb in b {
            for p in la {
                for w in lb.windows(2) {
                    best = best.min(engine::seg_dist(*p, w[0], w[1]));
                }
            }
            for p in lb {
                for w in la.windows(2) {
                    best = best.min(engine::seg_dist(*p, w[0], w[1]));
                }
            }
        }
    }
    best
}

/// Parse the zones GeoJSON (Polygon or MultiPolygon with LUP_ZONE, LUP_SUBZON, LUP_FAR, LUP_OSR in
/// percent, LUP_COLOUR). A MultiPolygon becomes one entry per polygon.
pub fn parse_zones(text_json: &str) -> Result<Vec<ZoneFeature>, DataError> {
    let mut out = vec![];
    for (i, f) in features(text_json)?.iter().enumerate() {
        let g = f.get("geometry").ok_or_else(|| bad(i, "no geometry"))?;
        let coords = g.get("coordinates").ok_or_else(|| bad(i, "no coordinates"))?;
        let polygon = |v: &Value| -> Option<Vec<Vec<LonLat>>> {
            let rings: Vec<Vec<LonLat>> = v.as_array()?.iter().map(line).collect::<Option<_>>()?;
            let rings: Vec<Vec<LonLat>> = rings.into_iter().map(open_ring).collect();
            (!rings.is_empty() && rings.iter().all(|r| r.len() >= 3)).then_some(rings)
        };
        let polys: Vec<Vec<Vec<LonLat>>> = match g.get("type").and_then(Value::as_str) {
            Some("Polygon") => vec![polygon(coords).ok_or_else(|| bad(i, "bad Polygon"))?],
            Some("MultiPolygon") => coords
                .as_array()
                .ok_or_else(|| bad(i, "bad MultiPolygon"))?
                .iter()
                .map(polygon)
                .collect::<Option<_>>()
                .ok_or_else(|| bad(i, "bad MultiPolygon"))?,
            _ => return Err(bad(i, "zone geometry must be Polygon or MultiPolygon")),
        };
        let props = f.get("properties").cloned().unwrap_or(Value::Null);
        let code = text(&props, "LUP_ZONE").map(|c| arabic_numerals(&c)).ok_or_else(|| bad(i, "no LUP_ZONE"))?;
        let subzone = text(&props, "LUP_SUBZON").map(|c| arabic_numerals(&c)).unwrap_or_else(|| code.clone());
        let far = num(&props, "LUP_FAR").filter(|v| v.is_finite() && *v > 0.0).ok_or_else(|| bad(i, "no LUP_FAR"))?;
        let osr = num(&props, "LUP_OSR").filter(|v| v.is_finite() && *v >= 0.0).ok_or_else(|| bad(i, "no LUP_OSR"))?;
        let colour = text(&props, "LUP_COLOUR");
        for rings in polys {
            let bbox = bbox_of(rings[0].iter());
            out.push(ZoneFeature {
                code: code.clone(),
                subzone: subzone.clone(),
                far,
                osr: osr / 100.0,
                colour: colour.clone(),
                rings,
                bbox,
            });
        }
    }
    Ok(out)
}

/// Drop the repeated closing point of a GeoJSON ring.
pub(crate) fn open_ring(mut r: Vec<LonLat>) -> Vec<LonLat> {
    while r.len() > 1 && r.first() == r.last() {
        r.pop();
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROADS: &str = r#"{"type":"FeatureCollection","features":[
      {"type":"Feature","id":7,"geometry":{"type":"LineString","coordinates":[[100.58,13.73],[100.58,13.731]]},
       "properties":{"ROAD_NAME":"ถนนทองหล่อ (สุขุมวิท ๕๕)","ROAD_WIDTH":22.5,"SURFACE_WIDTH":19,"ROAD_LANE":4}},
      {"type":"Feature","id":3,"geometry":{"type":"MultiLineString","coordinates":[[[100.58,13.731],[100.58,13.732]],[[100.58,13.732],[100.5801,13.733]]]},
       "properties":{"ROAD_NAME":"ถนนสุขุมวิท 55 (ซอยทองหล่อ)","ROAD_WIDTH":24,"SURFACE_WIDTH":18,"ROAD_LANE":6}},
      {"type":"Feature","id":9,"geometry":{"type":"LineString","coordinates":[[100.59,13.73],[100.591,13.73]]},
       "properties":{"ROAD_NAME":null,"ROAD_WIDTH":null,"SURFACE_WIDTH":null,"ROAD_LANE":null}},
      {"type":"Feature","id":11,"geometry":{"type":"LineString","coordinates":[[100.59,13.74],[100.591,13.74]]},
       "properties":{"ROAD_NAME":"ทองหล่อ 3","ROAD_WIDTH":null,"SURFACE_WIDTH":4.5,"ROAD_LANE":2}}
    ]}"#;

    const ZONES: &str = r#"{"type":"FeatureCollection","features":[
      {"type":"Feature","geometry":{"type":"Polygon","coordinates":[[[100.0,13.0],[100.1,13.0],[100.1,13.1],[100.0,13.0]]]},
       "properties":{"LUP_ZONE":"ย.๑๐","LUP_SUBZON":"ย.๑๐-๔","LUP_FAR":8,"LUP_OSR":4,"LUP_COLOUR":"เขตสีน้ำตาล"}}
    ]}"#;

    #[test]
    fn width_rules() {
        assert_eq!(road_width(Some(24.0), Some(18.0), Some(6)), (24.0, WidthSource::Official));
        assert_eq!(road_width(None, Some(9.25), Some(2)), (10.25, WidthSource::Surface));
        assert_eq!(road_width(Some(0.0), None, Some(4)), (16.0, WidthSource::Lanes));
        assert_eq!(road_width(None, None, Some(2)), (6.0, WidthSource::Default));
        assert_eq!(road_width(None, None, None), (6.0, WidthSource::Default));
        assert!(!WidthSource::Official.estimated());
        assert!(WidthSource::Default.estimated());
    }

    #[test]
    fn parses_roads_and_groups_same_road_under_two_names() {
        let r = parse_roads(ROADS).unwrap();
        assert_eq!(r.len(), 4);
        assert_eq!(r[0].id, 7);
        assert_eq!(r[0].name.as_deref(), Some("ถนนทองหล่อ (สุขุมวิท 55)"));
        assert_eq!(r[1].lines.len(), 2);
        assert_eq!(r[1].width, 24.0);
        // the two Thonglor records touch and share the key "ทองหล่อ"
        assert_eq!(r[0].road, 3);
        assert_eq!(r[1].road, 3);
        assert_eq!(r[2].road, 9);
        assert_eq!(r[2].width_source, WidthSource::Default);
        assert_eq!(r[3].width, 5.5);
        assert_eq!(r[3].width_source, WidthSource::Surface);
    }

    #[test]
    fn parses_zones_with_arabic_codes_and_fraction_osr() {
        let z = parse_zones(ZONES).unwrap();
        assert_eq!(z.len(), 1);
        assert_eq!(z[0].code, "ย.10");
        assert_eq!(z[0].subzone, "ย.10-4");
        assert_eq!(z[0].far, 8.0);
        assert!((z[0].osr - 0.04).abs() < 1e-12);
        assert_eq!(z[0].rings[0].len(), 3, "closing point dropped");
    }

    #[test]
    fn rejects_bad_input() {
        assert!(matches!(parse_roads("nope"), Err(DataError::Json { .. })));
        assert_eq!(parse_roads(r#"{"type":"Feature"}"#).unwrap_err(), DataError::NotFeatureCollection);
        let point = r#"{"type":"FeatureCollection","features":[{"type":"Feature","geometry":{"type":"Point","coordinates":[1,2]},"properties":{}}]}"#;
        assert!(matches!(parse_roads(point), Err(DataError::BadFeature { index: 0, .. })));
        let no_far = r#"{"type":"FeatureCollection","features":[{"type":"Feature","geometry":{"type":"Polygon","coordinates":[[[0,0],[1,0],[1,1],[0,0]]]},"properties":{"LUP_ZONE":"ย.๙"}}]}"#;
        assert!(matches!(parse_zones(no_far), Err(DataError::BadFeature { index: 0, .. })));
    }
}
