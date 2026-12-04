//! Floor area and open space caps.
use crate::rules::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Zone {
    pub code: String,
    /// floor area ratio: total floor area / plot area
    pub far: f64,
    /// open space ratio: open space / TOTAL FLOOR AREA (not plot area), as a fraction
    pub osr: f64,
}

impl Zone {
    pub fn new(code: &str, far: f64, osr: f64) -> Self {
        Zone { code: code.into(), far, osr }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Caps {
    pub plot_area: f64,
    /// FAR used for this class (zone FAR, and at most 10 for high-rise, T-05)
    pub far: f64,
    /// most floor area this class may have
    pub max_gfa: f64,
    /// true when `max_gfa` must not be reached (Low and Mid must stay under 10,000 m2)
    pub max_gfa_exclusive: bool,
    pub osr: f64,
    /// building-law open space floor as a share of the plot (O-01, O-03)
    pub open_space_floor: f64,
    pub permeable_share: f64,
}

impl Caps {
    /// Caps for a condo. `road_over_30000`: the plot has the 18 m road access that high-rise needs
    /// above 30,000 m2.
    pub fn new(plot_area: f64, zone: &Zone, class: HeightClass, road_over_30000: bool) -> Self {
        Self::for_type(plot_area, zone, class, road_over_30000, BuildingType::Condo)
    }
    /// Caps for a building type: only the building-law open space floor depends on it (30% of the
    /// plot for residential, 10% for other buildings).
    pub fn for_type(plot_area: f64, zone: &Zone, class: HeightClass, road_over_30000: bool, building_type: BuildingType) -> Self {
        let far = if class == HeightClass::High { zone.far.min(HIGHRISE_FAR_MAX) } else { zone.far };
        let by_far = far * plot_area;
        // Low and Mid: at 10,000 m2 a building is extra-large and takes the high-rise rules (Reg 33)
        // High: over 30,000 m2 needs an 18 m road (T-03), up to 30,000 m2 is fine on 10 m
        let (max_gfa, max_gfa_exclusive) = match class {
            HeightClass::High if !road_over_30000 => (by_far.min(HIGHRISE_LARGE_GFA), false),
            HeightClass::High => (by_far, false),
            _ if by_far >= EXTRA_LARGE_GFA => (EXTRA_LARGE_GFA, true),
            _ => (by_far, false),
        };
        Caps {
            plot_area,
            far,
            max_gfa,
            max_gfa_exclusive,
            osr: zone.osr,
            open_space_floor: building_type.open_space_floor(),
            permeable_share: PERMEABLE_SHARE,
        }
    }
    /// Open space needed for a given total floor area: the stricter of the zoning OSR and the
    /// building-law share of the plot (30% residential, 10% other).
    pub fn min_open_space(&self, gfa: f64) -> f64 {
        (self.osr * gfa).max(self.open_space_floor * self.plot_area)
    }
    /// Largest ground footprint that leaves that open space (open space = plot minus footprint).
    pub fn max_footprint(&self, gfa: f64) -> f64 {
        (self.plot_area - self.min_open_space(gfa)).max(0.0)
    }
    pub fn min_permeable(&self, gfa: f64) -> f64 {
        self.permeable_share * self.min_open_space(gfa)
    }
}
