//! Site data for a drawn plot, from the official BMA extract (Thonglor and Ekkamai).
//!
//! Given a plot in longitude and latitude, finds which edges face a public road (with its BMA
//! right-of-way width) and which Comprehensive Plan zone the plot is in (FAR, OSR), so the user
//! only draws the plot. The result converts straight into the engine's inputs
//! ([`Site::engine_input`]). No file access: load the GeoJSON text with
//! [`SiteData::from_geojson`].

pub mod data;
pub mod roads;
pub mod thai;
pub mod zones;

pub use data::{DataError, RoadFeature, WidthSource, ZoneFeature, parse_roads, parse_zones};
pub use roads::{DetectOptions, RoadMatch, RoadSummary};
pub use zones::{ZoneInfo, ZoneShare, regulation_values};

use engine::{LocalFrame, Pt};
use serde::Serialize;

/// `[longitude, latitude]` in degrees (WGS84).
pub type LonLat = [f64; 2];

/// The loaded road and zone layers. Build once, then call [`SiteData::analyse`] per plot.
#[derive(Clone, Debug)]
pub struct SiteData {
    pub roads: Vec<RoadFeature>,
    pub zones: Vec<ZoneFeature>,
    /// widest road half width plus slack, in metres: the search margin around a plot
    max_reach: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum SiteError {
    /// fewer than 3 distinct corners
    TooFewCorners,
    NotFinite,
    /// the corners enclose no area
    ZeroArea,
}

impl std::fmt::Display for SiteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SiteError::TooFewCorners => "a plot needs at least 3 corners",
            SiteError::NotFinite => "a corner is not a finite coordinate",
            SiteError::ZeroArea => "the plot encloses no area",
        })
    }
}

impl std::error::Error for SiteError {}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "code", rename_all = "snake_case")]
pub enum SiteWarning {
    /// no edge faces a road in the BMA data; the user has to mark one
    NoRoadEdge,
    /// this road's width is not in the BMA data and was estimated
    EstimatedRoadWidth { road: u32 },
    /// the match for this edge is weak (partial overlap, skewed or offset); worth a look
    LowConfidenceRoad { edge: usize, confidence: f64 },
    /// the road centreline is well inside the half width from this edge: the plot outline
    /// probably reaches into the road
    PlotOverlapsRoad { edge: usize, road: u32 },
    /// the plot is outside every zone polygon
    OutsideZoneData,
    /// part of the plot is outside every zone polygon
    PartlyOutsideZoneData { share_outside: f64 },
    /// the plot lies in zones with different rules; the stricter one (lowest FAR) is used
    CrossesZoneBoundary { zones: Vec<String>, used: String },
    /// a zone with different rules is within reach of the plot outline (map accuracy)
    NearZoneBoundary { zone: String, distance: f64 },
    /// the BMA layer gives different FAR or OSR from the Regulation text for this zone
    /// (known case: ย.9-4, see DATA-NOTICE.md). The layer values are used.
    ZoneSourceConflict { subzone: String, layer_far: f64, layer_osr: f64, regulation_far: f64, regulation_osr: f64 },
}

/// One plot edge, from corner `index` to corner `index + 1` in the order given.
#[derive(Clone, Debug, Serialize)]
pub struct SiteEdge {
    pub index: usize,
    pub length: f64,
    /// the public road this edge faces, if any
    pub road: Option<RoadMatch>,
}

/// Everything known about a drawn plot from the BMA data.
#[derive(Clone, Debug, Serialize)]
pub struct Site {
    /// origin of the local metres used below (the mean of the corners)
    pub frame: LocalFrame,
    /// corners in local metres, in the order given
    pub plot: Vec<Pt>,
    pub area: f64,
    /// one per input edge
    pub edges: Vec<SiteEdge>,
    /// distinct roads the plot faces, widest first
    pub roads: Vec<RoadSummary>,
    /// two or more roads: ask the user which side the entry is on
    pub needs_entry_choice: bool,
    /// zone whose rules apply (the stricter one if the plot is in several)
    pub zone: Option<ZoneInfo>,
    /// every zone the plot overlaps, with its share of the plot area, largest first
    pub zones: Vec<ZoneShare>,
    pub warnings: Vec<SiteWarning>,
}

impl Site {
    /// Indices of edges that face a road.
    pub fn road_edges(&self) -> Vec<usize> {
        self.edges.iter().filter(|e| e.road.is_some()).map(|e| e.index).collect()
    }

    /// Per-edge inputs for the engine, in the order given. A road along only part of an edge
    /// carries its matched frontage, so only that part counts for access (T-03); a road along
    /// the whole edge leaves `frontage` out.
    pub fn engine_edges(&self) -> Vec<engine::Edge> {
        self.edges
            .iter()
            .map(|e| match &e.road {
                Some(r) if r.frontage < e.length => engine::Edge::road_part(r.road, r.width, r.frontage),
                Some(r) => engine::Edge::road(r.road, r.width),
                None => engine::Edge::Neighbour,
            })
            .collect()
    }

    pub fn engine_zone(&self) -> Option<engine::Zone> {
        self.zone.as_ref().map(|z| engine::Zone::new(&z.code, z.far, z.osr))
    }

    /// Engine input in this site's local metres with a given zone.
    pub fn engine_input_with(&self, zone: engine::Zone) -> engine::SiteInput {
        engine::SiteInput { plot: self.plot.clone(), edges: self.engine_edges(), zone }
    }

    /// Engine input in this site's local metres, or `None` when no zone was found.
    pub fn engine_input(&self) -> Option<engine::SiteInput> {
        Some(self.engine_input_with(self.engine_zone()?))
    }
}

impl SiteData {
    /// Load the BMA roads and zones GeoJSON text.
    pub fn from_geojson(roads_json: &str, zones_json: &str) -> Result<Self, DataError> {
        Ok(Self::new(parse_roads(roads_json)?, parse_zones(zones_json)?))
    }

    pub fn new(roads: Vec<RoadFeature>, zones: Vec<ZoneFeature>) -> Self {
        let widest = roads.iter().map(|r| r.width).fold(0.0, f64::max);
        let max_reach = widest / 2.0 + DetectOptions::default().outside_slack;
        SiteData { roads, zones, max_reach }
    }

    pub fn analyse(&self, plot: &[LonLat]) -> Result<Site, SiteError> {
        self.analyse_with(plot, &DetectOptions::default())
    }

    pub fn analyse_with(&self, plot: &[LonLat], opts: &DetectOptions) -> Result<Site, SiteError> {
        let mut ll: Vec<LonLat> = plot.to_vec();
        if ll.iter().flatten().any(|v| !v.is_finite()) {
            return Err(SiteError::NotFinite);
        }
        ll = data::open_ring(ll);
        ll.dedup();
        if ll.len() < 3 {
            return Err(SiteError::TooFewCorners);
        }
        let n = ll.len() as f64;
        let frame = LocalFrame::new(ll.iter().map(|p| p[0]).sum::<f64>() / n, ll.iter().map(|p| p[1]).sum::<f64>() / n);
        let local: Vec<Pt> = ll.iter().map(|p| frame.to_local(*p)).collect();
        let signed = engine::signed_area(&local);
        if signed.abs() < 1e-6 {
            return Err(SiteError::ZeroArea);
        }

        let mut warnings = vec![];
        let reach = self.max_reach.max(opts.outside_slack) + 1.0;
        let (edges, road_list) = roads::detect(&self.roads, &frame, &ll, &local, reach, opts, &mut warnings);
        let (zone, zone_shares) = zones::lookup(&self.zones, &frame, &ll, &local, opts, &mut warnings);
        let needs_entry_choice = road_list.len() >= 2;
        Ok(Site {
            frame,
            plot: local,
            area: signed.abs(),
            edges,
            roads: road_list,
            needs_entry_choice,
            zone,
            zones: zone_shares,
            warnings,
        })
    }
}

/// Bounding box `[min lon, min lat, max lon, max lat]` of `pts`, grown by `margin` metres.
pub(crate) fn grown_bbox(pts: &[LonLat], frame: &LocalFrame, margin: f64) -> [f64; 4] {
    let (dx, dy) = (margin / frame.kx, margin / frame.ky);
    let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in pts {
        b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
    }
    [b[0] - dx, b[1] - dy, b[2] + dx, b[3] + dy]
}

pub(crate) fn bbox_overlap(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}
