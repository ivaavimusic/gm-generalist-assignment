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
    pub max_gfa: f64,
    pub osr: f64,
    /// building-law open space floor as a share of the plot (O-01, O-03)
    pub open_space_floor: f64,
    pub permeable_share: f64,
}

impl Caps {
    pub fn new(plot_area: f64, zone: &Zone, class: HeightClass) -> Self {
        let far = if class == HeightClass::High { zone.far.min(HIGHRISE_FAR_MAX) } else { zone.far };
        Caps {
            plot_area,
            far,
            max_gfa: far * plot_area,
            osr: zone.osr,
            open_space_floor: RESIDENTIAL_OPEN_SPACE,
            permeable_share: PERMEABLE_SHARE,
        }
    }
    /// Open space needed for a given total floor area: the stricter of the zoning OSR and the
    /// building-law 30% of plot.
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
