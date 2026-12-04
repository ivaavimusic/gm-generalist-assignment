//! Which Comprehensive Plan zone a plot is in.
use crate::data::ZoneFeature;
use crate::roads::DetectOptions;
use crate::{LonLat, SiteWarning, bbox_overlap, grown_bbox};
use engine::{LocalFrame, Pt, Ring, multi_area, seg_dist, segments_touch};
use serde::Serialize;

/// Zone rules as written in the Regulation for the Bangkok Comprehensive Plan B.E. 2556
/// (research/01-zoning.md): `(code, FAR, OSR as a fraction)`.
const REGULATION: [(&str, f64, f64); 10] = [
    ("ย.1", 1.0, 0.40),
    ("ย.2", 1.5, 0.20),
    ("ย.3", 2.5, 0.125),
    ("ย.4", 3.0, 0.10),
    ("ย.5", 4.0, 0.075),
    ("ย.6", 4.5, 0.065),
    ("ย.7", 5.0, 0.06),
    ("ย.8", 6.0, 0.05),
    ("ย.9", 7.0, 0.045),
    ("ย.10", 8.0, 0.04),
];

/// FAR and OSR (fraction) for a zone code as written in the Regulation text, if known.
pub fn regulation_values(code: &str) -> Option<(f64, f64)> {
    REGULATION.iter().find(|(c, _, _)| *c == code).map(|(_, f, o)| (*f, *o))
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneInfo {
    /// e.g. `ย.10` (Arabic numerals)
    pub code: String,
    /// e.g. `ย.10-4`
    pub subzone: String,
    pub far: f64,
    /// open space as a fraction of total floor area
    pub osr: f64,
    pub colour: Option<String>,
}

impl ZoneInfo {
    fn from(z: &ZoneFeature) -> Self {
        ZoneInfo { code: z.code.clone(), subzone: z.subzone.clone(), far: z.far, osr: z.osr, colour: z.colour.clone() }
    }
    fn same_rules(&self, o: &ZoneInfo) -> bool {
        self.code == o.code && self.far == o.far && self.osr == o.osr
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ZoneShare {
    pub zone: ZoneInfo,
    /// share of the plot area in this sub-zone, 0 to 1
    pub share: f64,
}

/// Outer ring counter-clockwise, holes clockwise (what the overlay's non-zero rule needs).
fn oriented(rings: Vec<Ring>) -> Vec<Ring> {
    rings
        .into_iter()
        .enumerate()
        .map(|(i, mut r)| {
            let a = engine::signed_area(&r);
            if (i == 0 && a < 0.0) || (i > 0 && a > 0.0) {
                r.reverse();
            }
            r
        })
        .collect()
}

/// Shortest distance between the plot outline and a zone outline (0 if they cross).
fn outline_gap(plot: &[Pt], rings: &[Ring]) -> f64 {
    let n = plot.len();
    let mut best = f64::MAX;
    for r in rings {
        let m = r.len();
        for j in 0..m {
            let (c, d) = (r[j], r[(j + 1) % m]);
            for i in 0..n {
                let (a, b) = (plot[i], plot[(i + 1) % n]);
                if segments_touch(a, b, c, d) {
                    return 0.0;
                }
                best = best.min(seg_dist(a, c, d)).min(seg_dist(c, a, b));
            }
        }
    }
    best
}

/// Outline precision for zone crossings, metres.
const ZONE_PRECISION: f64 = 1e-3;

pub(crate) fn lookup(
    zones: &[ZoneFeature],
    frame: &LocalFrame,
    ll: &[LonLat],
    local: &[Pt],
    opts: &DetectOptions,
    warnings: &mut Vec<SiteWarning>,
) -> (Option<ZoneInfo>, Vec<ZoneShare>) {
    let plot_area = engine::signed_area(local).abs();
    let plot_shape = vec![vec![engine::ccw(local.to_vec())]];
    let bb = grown_bbox(ll, frame, opts.zone_near + 1.0);

    let mut shares: Vec<ZoneShare> = vec![];
    let mut near: Vec<(ZoneInfo, f64)> = vec![];
    for z in zones.iter().filter(|z| bbox_overlap(&z.bbox, &bb)) {
        let rings: Vec<Ring> = z.rings.iter().map(|r| r.iter().map(|p| frame.to_local(*p)).collect()).collect();
        let rings = oriented(rings);
        let info = ZoneInfo::from(z);
        let inter = engine::intersect(&plot_shape, &vec![rings.clone()]);
        let share = (multi_area(&inter) / plot_area).clamp(0.0, 1.0);
        if share > 0.0 {
            match shares.iter_mut().find(|s| s.zone == info) {
                Some(s) => s.share = (s.share + share).min(1.0),
                None => shares.push(ZoneShare { zone: info.clone(), share }),
            }
        }
        if share < opts.min_zone_share {
            let gap = outline_gap(local, &rings);
            if gap <= opts.zone_near {
                near.push((info, gap));
            }
        }
    }
    shares.sort_by(|a, b| b.share.total_cmp(&a.share));

    // any crossing larger than the outline's precision (a 1 mm sliver along the whole outline)
    // counts: the stricter zone governs even when only a sliver of the plot is in it
    let perimeter: f64 = (0..local.len()).map(|i| engine::len(engine::sub(local[(i + 1) % local.len()], local[i]))).sum();
    let min_share = ZONE_PRECISION * perimeter / plot_area;
    let inside: Vec<&ZoneShare> = shares.iter().filter(|s| s.share > min_share).collect();
    let total: f64 = shares.iter().map(|s| s.share).sum();
    // stricter zone: lowest FAR, then highest OSR, then the larger share
    let governing = inside
        .iter()
        .min_by(|a, b| {
            a.zone.far.total_cmp(&b.zone.far).then(b.zone.osr.total_cmp(&a.zone.osr)).then(b.share.total_cmp(&a.share))
        })
        .map(|s| s.zone.clone());

    match &governing {
        None => warnings.push(SiteWarning::OutsideZoneData),
        Some(g) => {
            if total < 1.0 - opts.min_zone_share.max(0.01) {
                warnings.push(SiteWarning::PartlyOutsideZoneData { share_outside: 1.0 - total });
            }
            let mut codes: Vec<String> = vec![];
            for s in &inside {
                if !s.zone.same_rules(g) && !codes.contains(&s.zone.subzone) {
                    codes.push(s.zone.subzone.clone());
                }
            }
            if !codes.is_empty() {
                codes.insert(0, g.subzone.clone());
                warnings.push(SiteWarning::CrossesZoneBoundary { zones: codes, used: g.subzone.clone() });
            }
            let mut seen: Vec<String> = vec![];
            for (z, gap) in &near {
                if !z.same_rules(g) && !inside.iter().any(|s| s.zone.same_rules(z)) && !seen.contains(&z.subzone) {
                    seen.push(z.subzone.clone());
                    warnings.push(SiteWarning::NearZoneBoundary { zone: z.subzone.clone(), distance: *gap });
                }
            }
            if let Some((rf, ro)) = regulation_values(&g.code)
                && ((rf - g.far).abs() > 1e-9 || (ro - g.osr).abs() > 1e-9)
            {
                warnings.push(SiteWarning::ZoneSourceConflict {
                    subzone: g.subzone.clone(),
                    layer_far: g.far,
                    layer_osr: g.osr,
                    regulation_far: rf,
                    regulation_osr: ro,
                });
            }
        }
    }
    (governing, shares)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SiteData;

    const O: [f64; 2] = [100.585, 13.737];

    fn frame() -> LocalFrame {
        LocalFrame::new(O[0], O[1])
    }

    fn zone(code: &str, sub: &str, far: f64, osr_pct: f64, rings: &[&[Pt]]) -> ZoneFeature {
        let f = frame();
        let rings: Vec<Vec<LonLat>> = rings.iter().map(|r| r.iter().map(|p| f.to_lonlat(*p)).collect()).collect();
        let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for p in &rings[0] {
            b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
        }
        ZoneFeature { code: code.into(), subzone: sub.into(), far, osr: osr_pct / 100.0, colour: None, rings, bbox: b }
    }

    fn sq(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<Pt> {
        vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
    }

    fn plot(pts: &[Pt]) -> Vec<LonLat> {
        let f = frame();
        pts.iter().map(|p| f.to_lonlat(*p)).collect()
    }

    fn west_east() -> SiteData {
        // ย.10 west of x = 100, ย.7 east of it
        let w = sq(-500.0, -500.0, 100.0, 500.0);
        let e = sq(100.0, -500.0, 700.0, 500.0);
        SiteData::new(vec![], vec![zone("ย.10", "ย.10-4", 8.0, 4.0, &[&w]), zone("ย.7", "ย.7-16", 5.0, 6.0, &[&e])])
    }

    #[test]
    fn regulation_table() {
        assert_eq!(regulation_values("ย.9"), Some((7.0, 0.045)));
        assert_eq!(regulation_values("ย.10"), Some((8.0, 0.04)));
        assert_eq!(regulation_values("พ.3"), None);
    }

    #[test]
    fn plot_well_inside_one_zone() {
        let s = west_east().analyse(&plot(&sq(0.0, 0.0, 30.0, 20.0))).unwrap();
        let z = s.zone.as_ref().unwrap();
        assert_eq!((z.code.as_str(), z.far, z.osr), ("ย.10", 8.0, 0.04));
        assert_eq!(s.zones.len(), 1);
        assert!((s.zones[0].share - 1.0).abs() < 1e-6);
        assert!(!s.warnings.iter().any(|w| matches!(
            w,
            SiteWarning::CrossesZoneBoundary { .. } | SiteWarning::NearZoneBoundary { .. } | SiteWarning::ZoneSourceConflict { .. }
        )));
        assert_eq!(s.engine_zone(), Some(engine::Zone::new("ย.10", 8.0, 0.04)));
    }

    #[test]
    fn plot_across_boundary_uses_the_stricter_zone() {
        // 70% in ย.10, 30% in ย.7
        let s = west_east().analyse(&plot(&sq(30.0, 0.0, 130.0, 20.0))).unwrap();
        assert_eq!(s.zone.as_ref().unwrap().code, "ย.7");
        assert_eq!(s.zones.len(), 2);
        assert_eq!(s.zones[0].zone.code, "ย.10");
        assert!((s.zones[0].share - 0.7).abs() < 1e-6);
        assert!(s.warnings.contains(&SiteWarning::CrossesZoneBoundary {
            zones: vec!["ย.7-16".into(), "ย.10-4".into()],
            used: "ย.7-16".into()
        }));
    }

    #[test]
    fn plot_near_boundary_warns() {
        let s = west_east().analyse(&plot(&sq(60.0, 0.0, 94.0, 20.0))).unwrap();
        assert_eq!(s.zone.as_ref().unwrap().code, "ย.10");
        let near: Vec<_> = s.warnings.iter().filter(|w| matches!(w, SiteWarning::NearZoneBoundary { .. })).collect();
        assert_eq!(near.len(), 1);
        if let SiteWarning::NearZoneBoundary { zone, distance } = near[0] {
            assert_eq!(zone, "ย.7-16");
            assert!((distance - 6.0).abs() < 0.01);
        }
        // 20 m away: no warning
        let s = west_east().analyse(&plot(&sq(50.0, 0.0, 80.0, 20.0))).unwrap();
        assert!(!s.warnings.iter().any(|w| matches!(w, SiteWarning::NearZoneBoundary { .. })));
    }

    #[test]
    fn same_rules_subzones_do_not_warn() {
        let a = sq(-500.0, -500.0, 100.0, 500.0);
        let b = sq(100.0, -500.0, 700.0, 500.0);
        let d = SiteData::new(vec![], vec![zone("ย.10", "ย.10-4", 8.0, 4.0, &[&a]), zone("ย.10", "ย.10-8", 8.0, 4.0, &[&b])]);
        let s = d.analyse(&plot(&sq(80.0, 0.0, 120.0, 20.0))).unwrap();
        assert_eq!(s.zones.len(), 2);
        assert_eq!(s.zone.as_ref().unwrap().code, "ย.10");
        assert!(!s.warnings.iter().any(|w| matches!(w, SiteWarning::CrossesZoneBoundary { .. })));
    }

    #[test]
    fn outside_and_holes() {
        let outer = sq(-500.0, -500.0, 500.0, 500.0);
        let hole = sq(-50.0, -50.0, 50.0, 50.0);
        let d = SiteData::new(vec![], vec![zone("ย.9", "ย.9-23", 7.0, 4.5, &[&outer, &hole])]);
        let s = d.analyse(&plot(&sq(0.0, 0.0, 20.0, 20.0))).unwrap();
        assert!(s.zone.is_none());
        assert!(s.engine_input().is_none());
        assert!(s.warnings.contains(&SiteWarning::OutsideZoneData));
        let s = d.analyse(&plot(&sq(40.0, 0.0, 60.0, 20.0))).unwrap();
        assert_eq!(s.zone.as_ref().unwrap().code, "ย.9");
        assert!(s.warnings.iter().any(|w| matches!(w, SiteWarning::PartlyOutsideZoneData { share_outside } if (share_outside - 0.5).abs() < 1e-6)));
    }

    #[test]
    fn source_conflict_is_flagged() {
        let a = sq(-500.0, -500.0, 500.0, 500.0);
        let d = SiteData::new(vec![], vec![zone("ย.9", "ย.9-4", 6.0, 5.0, &[&a])]);
        let s = d.analyse(&plot(&sq(0.0, 0.0, 20.0, 20.0))).unwrap();
        assert_eq!(s.zone.as_ref().unwrap().far, 6.0, "layer values are used");
        assert!(s.warnings.contains(&SiteWarning::ZoneSourceConflict {
            subzone: "ย.9-4".into(),
            layer_far: 6.0,
            layer_osr: 0.05,
            regulation_far: 7.0,
            regulation_osr: 0.045
        }));
    }

    /// Audit 2026-12-04 finding 6: a 100 x 20 m plot with its last 0.09 m in a FAR 5 zone (0.09%
    /// of the plot, under the 0.1% warning share) still takes the stricter zone.
    #[test]
    fn audit_sliver_in_a_stricter_zone_governs() {
        let s = west_east().analyse(&plot(&sq(0.09, 0.0, 100.09, 20.0))).unwrap();
        assert_eq!(s.zone.as_ref().unwrap().code, "ย.7");
        assert_eq!(s.engine_zone().unwrap().far, 5.0);
        assert!(s.warnings.iter().any(|w| matches!(w, SiteWarning::CrossesZoneBoundary { used, .. } if used == "ย.7-16")));
        // a plot that only touches the boundary stays in its own zone
        let s = west_east().analyse(&plot(&sq(0.0, 0.0, 100.0, 20.0))).unwrap();
        assert_eq!(s.zone.as_ref().unwrap().code, "ย.10");
    }
}
