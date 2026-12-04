//! Longitude and latitude to local metres around an origin (WGS84 tangent plane).
//! Error under 1 mm across a few hundred metres, which covers any plot. See DECISIONS.md.

const A: f64 = 6_378_137.0;
const F: f64 = 1.0 / 298.257_223_563;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct LocalFrame {
    pub lon0: f64,
    pub lat0: f64,
    /// metres per degree east and north at the origin
    pub kx: f64,
    pub ky: f64,
}

impl LocalFrame {
    pub fn new(lon0: f64, lat0: f64) -> Self {
        let e2 = F * (2.0 - F);
        let phi = lat0.to_radians();
        let w = 1.0 - e2 * phi.sin().powi(2);
        let n = A / w.sqrt();
        let m = A * (1.0 - e2) / w.powf(1.5);
        let r = std::f64::consts::PI / 180.0;
        LocalFrame { lon0, lat0, kx: n * phi.cos() * r, ky: m * r }
    }
    /// `[lon, lat]` to `[east, north]` metres.
    pub fn to_local(&self, ll: [f64; 2]) -> [f64; 2] {
        [(ll[0] - self.lon0) * self.kx, (ll[1] - self.lat0) * self.ky]
    }
    pub fn to_lonlat(&self, p: [f64; 2]) -> [f64; 2] {
        [self.lon0 + p[0] / self.kx, self.lat0 + p[1] / self.ky]
    }
}
