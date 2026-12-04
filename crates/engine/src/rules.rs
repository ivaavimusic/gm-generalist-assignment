//! Rule values. Ids match the catalogue in research/02-building-rules.md.
use serde::{Deserialize, Serialize};

/// Building height class. Setbacks, open space and access rules depend on it,
/// and they apply to the whole building, not only the part above a level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HeightClass {
    /// up to 9 m
    Low,
    /// over 9 m and under 23 m
    Mid,
    /// 23 m or more, or 10,000 m2 or more of floor area (Reg 33 high-rise and extra-large)
    High,
}

pub const HIGH_RISE_HEIGHT: f64 = 23.0;
/// How far under 23 m the Mid cap sits (Mid is strictly under 23 m).
pub const MID_MARGIN: f64 = 0.01;
pub const EXTRA_LARGE_GFA: f64 = 10_000.0;

impl HeightClass {
    pub const ALL: [HeightClass; 3] = [HeightClass::Low, HeightClass::Mid, HeightClass::High];

    /// Height limit of the class. Mid is "under 23 m", so its cap sits 1 cm below 23 m.
    pub fn max_height(self) -> f64 {
        match self {
            HeightClass::Low => 9.0,
            HeightClass::Mid => HIGH_RISE_HEIGHT - MID_MARGIN,
            HeightClass::High => f64::INFINITY,
        }
    }
    pub fn for_height(h: f64) -> Self {
        if h <= 9.0 {
            HeightClass::Low
        } else if h < HIGH_RISE_HEIGHT {
            HeightClass::Mid
        } else {
            HeightClass::High
        }
    }
}

/// Setback from a public road, measured from our plot boundary, assumed to be the road edge.
/// S-02 to S-04 (Reg 55 cl.41, BMA 2544 cl.50): under 10 m, 6 m from the centreline;
/// 10 to 20 m, a tenth of the width; over 20 m, 2 m. Applied to every class (see DECISIONS.md).
/// S-09 (BMA 2544 cl.55): at least 1 m all round, 2 m once the building can pass 15 m.
/// S-10 (Reg 33 cl.4): high-rise at least 6 m.
pub fn road_setback(width: f64, class: HeightClass) -> f64 {
    let base = if width < 10.0 {
        (6.0 - width / 2.0).max(0.0)
    } else if width <= 20.0 {
        width / 10.0
    } else {
        2.0
    };
    let all_round = match class {
        HeightClass::Low => 1.0,
        HeightClass::Mid => 2.0,
        HeightClass::High => 6.0,
    };
    base.max(all_round)
}

/// Setback from a neighbour's boundary for walls with windows or balconies.
/// S-06 (2 m up to 9 m), S-07 (3 m from 9 to 23 m), S-10 (6 m for high-rise).
pub fn neighbour_setback(class: HeightClass) -> f64 {
    match class {
        HeightClass::Low => 2.0,
        HeightClass::Mid => 3.0,
        HeightClass::High => 6.0,
    }
}

/// H-02: height at any point at most twice the distance to the far edge of the road.
pub const HEIGHT_PLANE_RATIO: f64 = 2.0;
/// H-03, H-04: two roads within this distance, or meeting at a corner, may use the wider road.
pub const WIDER_ROAD_RANGE: f64 = 60.0;
/// S-05: chamfer length at road corners.
pub const CHAMFER_LENGTH: f64 = 4.0;
pub const CHAMFER_MIN_ROAD: f64 = 3.0;
pub const CHAMFER_MAX_ANGLE_DEG: f64 = 135.0;
/// T-03: high-rise needs one plot side of at least 12 m on a public road of at least 10 m
/// (18 m once total floor area passes 30,000 m2).
pub const HIGHRISE_FRONTAGE: f64 = 12.0;
pub const HIGHRISE_ROAD: f64 = 10.0;
pub const HIGHRISE_ROAD_LARGE: f64 = 18.0;
pub const HIGHRISE_LARGE_GFA: f64 = 30_000.0;
/// T-05: high-rise FAR ceiling.
pub const HIGHRISE_FAR_MAX: f64 = 10.0;
/// O-01, O-03: residential open space at least 30% of the plot.
pub const RESIDENTIAL_OPEN_SPACE: f64 = 0.30;
/// Zoning: at least half of the open space permeable for planting.
pub const PERMEABLE_SHARE: f64 = 0.5;
/// O-01, O-03 for buildings that are not residential (office): open space at least 10% of the
/// plot (Reg 55 cl.33 "other buildings", BMA 2544 cl.52, Reg 33 cl.6).
pub const NON_RESIDENTIAL_OPEN_SPACE: f64 = 0.10;

/// What the building is for. Rules that differ by use: open space floor, floor-to-floor height,
/// parking, the zone's use limits, and the EIA threshold. Default condo, so inputs written before
/// the type existed still read as condo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuildingType {
    /// residential complex (อาคารอยู่อาศัยรวม / อาคารชุด)
    #[default]
    Condo,
    /// office (สำนักงาน)
    Office,
}

impl BuildingType {
    pub const ALL: [BuildingType; 2] = [BuildingType::Condo, BuildingType::Office];

    pub fn is_residential(self) -> bool {
        self == BuildingType::Condo
    }
    /// Building-law open space floor as a share of the plot (O-01, O-03).
    pub fn open_space_floor(self) -> f64 {
        match self {
            BuildingType::Condo => RESIDENTIAL_OPEN_SPACE,
            BuildingType::Office => NON_RESIDENTIAL_OPEN_SPACE,
        }
    }
}
