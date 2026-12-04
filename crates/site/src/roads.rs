//! Which plot edges face a public road.
//!
//! Method, in local metres around the plot: a road centreline faces an edge when a stretch of it
//! runs roughly parallel to the edge (within `max_angle_deg`), on the outer side, about half the
//! road width away (from `-inside_slack` up to half width plus `outside_slack`), and overlaps the
//! edge along its length. The plot boundary is assumed to be the road edge, so the ideal offset is
//! exactly half the right-of-way width. Coverage is the share of the edge length the road runs
//! along; the road with the best coverage times fit wins, if coverage reaches `min_coverage`.
use crate::data::{RoadFeature, WidthSource};
use crate::{LonLat, SiteEdge, SiteWarning, bbox_overlap, grown_bbox};
use engine::{LocalFrame, Pt, dot, len, point_in_ring, sub};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct DetectOptions {
    /// largest angle between edge and centreline, degrees
    pub max_angle_deg: f64,
    /// how much farther than half the road width the centreline may be, metres
    pub outside_slack: f64,
    /// how far inside the plot line the centreline may be, metres
    pub inside_slack: f64,
    /// least share of the edge length the road must run along
    pub min_coverage: f64,
    /// confidence below this adds a warning
    pub low_confidence: f64,
    /// warn when a zone with other rules is this close to the plot, metres
    pub zone_near: f64,
    /// a zone holding less than this share of the plot is also checked for the near-boundary
    /// warning; any crossing beyond the outline's precision (1 mm) is in the zone and can govern
    pub min_zone_share: f64,
}

impl Default for DetectOptions {
    fn default() -> Self {
        DetectOptions {
            max_angle_deg: 20.0,
            outside_slack: 5.0,
            inside_slack: 1.0,
            min_coverage: 0.3,
            low_confidence: 0.5,
            zone_near: 10.0,
            min_zone_share: 0.001,
        }
    }
}

/// The road an edge faces.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RoadMatch {
    /// road id, shared by every edge on the same road (see [`RoadFeature::road`])
    pub road: u32,
    /// BMA feature that matched best
    pub feature: u32,
    pub name: Option<String>,
    /// right-of-way width in metres (engine: distance from this edge to the far side of the road)
    pub width: f64,
    pub width_source: WidthSource,
    pub estimated: bool,
    /// measured distance from the edge to the centreline, metres (ideal: width / 2)
    pub centreline_offset: f64,
    /// share of the edge length the road runs along, 0 to 1
    pub coverage: f64,
    /// longest continuous stretch of the edge the road runs along, metres (the engine's
    /// `frontage`, for the 12 m high-rise access rule T-03)
    pub frontage: f64,
    /// angle between edge and centreline, degrees
    pub angle_deg: f64,
    /// 0 to 1: coverage times how well angle and offset fit
    pub confidence: f64,
}

/// A road the plot faces, over all its edges.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RoadSummary {
    pub road: u32,
    pub name: Option<String>,
    /// widest width over its edges (for display; the engine decides access per edge)
    pub width: f64,
    pub estimated: bool,
    pub edges: Vec<usize>,
    /// total matched frontage over those edges, metres
    pub frontage: f64,
}

struct Hit {
    feature: usize,
    lo: f64,
    hi: f64,
    offset: f64,
    angle: f64,
}

pub(crate) fn detect(
    roads: &[RoadFeature],
    frame: &LocalFrame,
    ll: &[LonLat],
    local: &[Pt],
    reach: f64,
    opts: &DetectOptions,
    warnings: &mut Vec<SiteWarning>,
) -> (Vec<SiteEdge>, Vec<RoadSummary>) {
    let n = local.len();
    let ccw = engine::signed_area(local) > 0.0;
    let bb = grown_bbox(ll, frame, reach);
    let cands: Vec<(usize, Vec<Vec<Pt>>)> = roads
        .iter()
        .enumerate()
        .filter(|(_, r)| bbox_overlap(&r.bbox, &bb))
        .map(|(k, r)| (k, r.lines.iter().map(|l| l.iter().map(|p| frame.to_local(*p)).collect()).collect()))
        .collect();
    let max_sin = opts.max_angle_deg.to_radians().sin();

    let mut edges = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b) = (local[i], local[(i + 1) % n]);
        let l = len(sub(b, a));
        let mut site_edge = SiteEdge { index: i, length: l, road: None };
        if l < 1e-6 {
            edges.push(site_edge);
            continue;
        }
        let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let out = if ccw { [u[1], -u[0]] } else { [-u[1], u[0]] };
        let (elo, ehi) = ([a[0].min(b[0]), a[1].min(b[1])], [a[0].max(b[0]), a[1].max(b[1])]);

        let mut hits: Vec<Hit> = vec![];
        for (k, lines) in &cands {
            let f = &roads[*k];
            let hw = f.width / 2.0;
            let pad = hw + opts.outside_slack;
            for line in lines {
                for w in line.windows(2) {
                    let (p, q) = (w[0], w[1]);
                    // quick reject: segment box far from edge box
                    if p[0].max(q[0]) < elo[0] - pad
                        || p[0].min(q[0]) > ehi[0] + pad
                        || p[1].max(q[1]) < elo[1] - pad
                        || p[1].min(q[1]) > ehi[1] + pad
                    {
                        continue;
                    }
                    let v = sub(q, p);
                    let lv = len(v);
                    if lv < 1e-9 {
                        continue;
                    }
                    let sin = (u[0] * v[1] - u[1] * v[0]).abs() / lv;
                    if sin > max_sin {
                        continue;
                    }
                    let (tp, tq) = (dot(sub(p, a), u), dot(sub(q, a), u));
                    let (lo, hi) = (tp.min(tq).max(0.0), tp.max(tq).min(l));
                    if hi - lo < 1e-6 || (tq - tp).abs() < 1e-12 {
                        continue;
                    }
                    let off_at = |t: f64| {
                        let s = (t - tp) / (tq - tp);
                        dot(sub([p[0] + s * v[0], p[1] + s * v[1]], a), out)
                    };
                    // keep only the stretch whose offset is in the band (offset is linear in t)
                    let Some((lo, hi)) = clip_band(lo, hi, off_at(lo), off_at(hi), -opts.inside_slack, hw + opts.outside_slack) else {
                        continue;
                    };
                    if hi - lo < 1e-6 {
                        continue;
                    }
                    let offset = (off_at(lo) + off_at(hi)) / 2.0;
                    hits.push(Hit { feature: *k, lo, hi, offset, angle: sin.asin().to_degrees() });
                }
            }
        }

        // score each road (group of features)
        let mut groups: Vec<u32> = hits.iter().map(|h| roads[h.feature].road).collect();
        groups.sort_unstable();
        groups.dedup();
        let mut best: Option<RoadMatch> = None;
        for g in groups {
            let gh: Vec<&Hit> = hits.iter().filter(|h| roads[h.feature].road == g).collect();
            let covered = union_length(gh.iter().map(|h| (h.lo, h.hi)).collect());
            let mut frontage = longest_run(gh.iter().map(|h| (h.lo, h.hi)).collect());
            if frontage >= l - FULL_EDGE_TOL {
                frontage = l; // the whole edge (lon/lat round trips leave micrometres)
            }
            let coverage = (covered / l).min(1.0);
            if coverage < opts.min_coverage {
                continue;
            }
            // which record gives name and width: among records running along at least half as
            // much of the edge as the best one (duplicates of the same stretch exist), prefer an
            // official width, then the narrower road (conservative: a wider road raises the
            // height plane and can open high-rise access)
            let mut per_feature: Vec<(usize, f64)> = vec![];
            for h in &gh {
                match per_feature.iter_mut().find(|(k, _)| *k == h.feature) {
                    Some(e) => e.1 += h.hi - h.lo,
                    None => per_feature.push((h.feature, h.hi - h.lo)),
                }
            }
            let top = per_feature.iter().map(|x| x.1).fold(0.0, f64::max);
            let main = per_feature
                .iter()
                .filter(|x| x.1 >= 0.5 * top)
                .min_by(|x, y| {
                    let (r, q) = (&roads[x.0], &roads[y.0]);
                    (r.width_source.estimated().cmp(&q.width_source.estimated()))
                        .then(r.width.total_cmp(&q.width))
                        .then(y.1.total_cmp(&x.1))
                })
                .unwrap()
                .0;
            let f = &roads[main];
            let hw = f.width / 2.0;
            let wsum: f64 = gh.iter().map(|h| h.hi - h.lo).sum();
            let offset = gh.iter().map(|h| h.offset * (h.hi - h.lo)).sum::<f64>() / wsum;
            let angle = gh.iter().map(|h| h.angle * (h.hi - h.lo)).sum::<f64>() / wsum;
            let err = offset - hw;
            let off_q = if err >= 0.0 {
                1.0 - 0.5 * (err / opts.outside_slack.max(1e-9)).min(1.0)
            } else {
                1.0 - 0.5 * (-err / (hw + opts.inside_slack)).min(1.0)
            };
            let ang_q = 1.0 - 0.5 * (angle / opts.max_angle_deg.max(1e-9)).min(1.0);
            let confidence = coverage * off_q * ang_q;
            let name = f.name.clone().or_else(|| per_feature.iter().find_map(|(k, _)| roads[*k].name.clone()));
            let m = RoadMatch {
                road: g,
                feature: f.id,
                name,
                width: f.width,
                width_source: f.width_source,
                estimated: f.width_source.estimated(),
                centreline_offset: offset,
                coverage,
                frontage,
                angle_deg: angle,
                confidence,
            };
            if best.as_ref().is_none_or(|b| m.confidence > b.confidence) {
                best = Some(m);
            }
        }
        if let Some(m) = &best {
            if m.confidence < opts.low_confidence {
                warnings.push(SiteWarning::LowConfidenceRoad { edge: i, confidence: m.confidence });
            }
            if m.centreline_offset < m.width / 4.0 {
                warnings.push(SiteWarning::PlotOverlapsRoad { edge: i, road: m.road });
            }
        }
        site_edge.road = best;
        edges.push(site_edge);
    }

    // a road running into the plot is worth a warning even when it faces no edge (a road
    // crossing the plot matches none: it is not parallel to some edges and on the inner side of
    // the others)
    for (k, lines) in &cands {
        let road = roads[*k].road;
        if warnings.iter().any(|w| matches!(w, SiteWarning::PlotOverlapsRoad { road: r, .. } if *r == road)) {
            continue;
        }
        let mut hit: Option<(f64, usize)> = None;
        for line in lines {
            for w in line.windows(2) {
                let inside = inside_length(w[0], w[1], local);
                if inside > opts.inside_slack && hit.is_none_or(|h| inside > h.0) {
                    hit = Some((inside, nearest_edge(w[0], w[1], local)));
                }
            }
        }
        if let Some((_, edge)) = hit {
            warnings.push(SiteWarning::PlotOverlapsRoad { edge, road });
        }
    }

    let mut summaries: Vec<RoadSummary> = vec![];
    for e in &edges {
        let Some(m) = &e.road else { continue };
        match summaries.iter_mut().find(|s| s.road == m.road) {
            Some(s) => {
                if m.width > s.width {
                    s.width = m.width;
                    s.estimated = m.estimated;
                }
                if s.name.is_none() {
                    s.name = m.name.clone();
                }
                s.edges.push(e.index);
                s.frontage += m.frontage;
            }
            None => summaries.push(RoadSummary {
                road: m.road,
                name: m.name.clone(),
                width: m.width,
                estimated: m.estimated,
                edges: vec![e.index],
                frontage: m.frontage,
            }),
        }
    }
    summaries.sort_by(|a, b| b.width.total_cmp(&a.width).then(a.road.cmp(&b.road)));
    if summaries.is_empty() {
        warnings.push(SiteWarning::NoRoadEdge);
    }
    for s in &summaries {
        if s.estimated {
            warnings.push(SiteWarning::EstimatedRoadWidth { road: s.road });
        }
    }
    (edges, summaries)
}

/// A matched stretch this close to the edge length is the whole edge, metres.
const FULL_EDGE_TOL: f64 = 1e-3;

/// The part of `lo..hi` where a linear function going from `f_lo` to `f_hi` stays in `min..=max`.
fn clip_band(lo: f64, hi: f64, f_lo: f64, f_hi: f64, min: f64, max: f64) -> Option<(f64, f64)> {
    let df = f_hi - f_lo;
    if df.abs() < 1e-12 {
        return (f_lo >= min && f_lo <= max).then_some((lo, hi));
    }
    // t where f = v
    let at = |v: f64| lo + (v - f_lo) / df * (hi - lo);
    let (t0, t1) = if df > 0.0 { (at(min), at(max)) } else { (at(max), at(min)) };
    let (a, b) = (t0.max(lo), t1.min(hi));
    (b > a).then_some((a, b))
}

/// Longest single stretch covered by a set of intervals (touching intervals join).
fn longest_run(mut iv: Vec<(f64, f64)>) -> f64 {
    iv.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut best: f64 = 0.0;
    let mut cur: Option<(f64, f64)> = None;
    for (lo, hi) in iv {
        cur = match cur {
            Some((clo, chi)) if lo <= chi + 1e-6 => Some((clo, chi.max(hi))),
            _ => Some((lo, hi)),
        };
        if let Some((clo, chi)) = cur {
            best = best.max(chi - clo);
        }
    }
    best
}

/// Length of the segment `p q` inside the plot ring.
fn inside_length(p: Pt, q: Pt, ring: &[Pt]) -> f64 {
    let v = sub(q, p);
    let lv = len(v);
    if lv < 1e-9 {
        return 0.0;
    }
    let n = ring.len();
    let mut ts = vec![0.0, 1.0];
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let e = sub(b, a);
        let den = v[0] * e[1] - v[1] * e[0];
        if den.abs() < 1e-12 {
            continue;
        }
        let w = sub(a, p);
        let t = (w[0] * e[1] - w[1] * e[0]) / den;
        let u = (w[0] * v[1] - w[1] * v[0]) / den;
        if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
            ts.push(t);
        }
    }
    ts.sort_by(f64::total_cmp);
    ts.windows(2)
        .filter(|w| {
            let m = 0.5 * (w[0] + w[1]);
            point_in_ring([p[0] + m * v[0], p[1] + m * v[1]], ring)
        })
        .map(|w| (w[1] - w[0]) * lv)
        .sum()
}

/// The plot edge closest to the segment `p q` (0 distance when they cross).
fn nearest_edge(p: Pt, q: Pt, ring: &[Pt]) -> usize {
    let n = ring.len();
    let d = |i: usize| {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        if engine::segments_touch(p, q, a, b) {
            return 0.0;
        }
        engine::seg_dist(p, a, b).min(engine::seg_dist(q, a, b)).min(engine::seg_dist(a, p, q)).min(engine::seg_dist(b, p, q))
    };
    (0..n).min_by(|&i, &j| d(i).total_cmp(&d(j))).unwrap_or(0)
}

/// Total length covered by a set of intervals.
fn union_length(mut iv: Vec<(f64, f64)>) -> f64 {
    iv.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut total = 0.0;
    let mut cur: Option<(f64, f64)> = None;
    for (lo, hi) in iv {
        match cur {
            Some((clo, chi)) if lo <= chi => cur = Some((clo, chi.max(hi))),
            Some((clo, chi)) => {
                total += chi - clo;
                cur = Some((lo, hi));
            }
            None => cur = Some((lo, hi)),
        }
    }
    if let Some((clo, chi)) = cur {
        total += chi - clo;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::road_width;
    use crate::{SiteData, SiteWarning};

    pub const O: [f64; 2] = [100.585, 13.737];

    fn frame() -> LocalFrame {
        LocalFrame::new(O[0], O[1])
    }

    /// A road record from local-metre points (around `O`).
    fn road(id: u32, name: &str, width: Option<f64>, lines: &[&[Pt]]) -> RoadFeature {
        let f = frame();
        let lines: Vec<Vec<LonLat>> = lines.iter().map(|l| l.iter().map(|p| f.to_lonlat(*p)).collect()).collect();
        let (w, src) = road_width(width, None, Some(2));
        let mut b = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
        for p in lines.iter().flatten() {
            b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])];
        }
        RoadFeature {
            id,
            road: id,
            name: (!name.is_empty()).then(|| name.to_string()),
            width: w,
            width_source: src,
            surface_width: None,
            lanes: Some(2),
            lines,
            bbox: b,
            keys: crate::thai::name_keys(name),
        }
    }

    fn data(roads: Vec<RoadFeature>) -> SiteData {
        SiteData::new(roads, vec![])
    }

    fn plot(pts: &[Pt]) -> Vec<LonLat> {
        let f = frame();
        pts.iter().map(|p| f.to_lonlat(*p)).collect()
    }

    /// 30 x 20 rectangle, CCW, edge 0 along the south side (y = 0).
    const RECT: [Pt; 4] = [[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]];

    fn widths(site: &crate::Site) -> Vec<Option<f64>> {
        site.edges.iter().map(|e| e.road.as_ref().map(|r| r.width)).collect()
    }

    #[test]
    fn union_length_merges_overlaps() {
        assert_eq!(union_length(vec![]), 0.0);
        assert_eq!(union_length(vec![(0.0, 5.0), (3.0, 8.0), (10.0, 12.0)]), 10.0);
        assert_eq!(union_length(vec![(10.0, 12.0), (0.0, 1.0), (0.5, 0.7)]), 3.0);
    }

    #[test]
    fn south_road_at_half_width_is_found() {
        let d = data(vec![road(1, "ถนนทดสอบ", Some(12.0), &[&[[-50.0, -6.0], [80.0, -6.0]]])]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        assert_eq!(widths(&s), vec![Some(12.0), None, None, None]);
        let m = s.edges[0].road.as_ref().unwrap();
        assert!((m.centreline_offset - 6.0).abs() < 0.01);
        assert!((m.coverage - 1.0).abs() < 1e-9);
        assert!(m.confidence > 0.99);
        assert!(!m.estimated);
        assert_eq!(s.road_edges(), vec![0]);
        assert!(!s.needs_entry_choice);
        assert!(s.warnings.iter().all(|w| !matches!(w, SiteWarning::NoRoadEdge)));
    }

    #[test]
    fn clockwise_input_keeps_input_edge_order() {
        let d = data(vec![road(1, "", Some(12.0), &[&[[-50.0, -6.0], [80.0, -6.0]]])]);
        // CW: [0,0] -> [0,20] -> [30,20] -> [30,0]; the south side is edge 3 (from [30,0] to [0,0])
        let cw = [[0.0, 0.0], [0.0, 20.0], [30.0, 20.0], [30.0, 0.0]];
        let s = d.analyse(&plot(&cw)).unwrap();
        assert_eq!(widths(&s), vec![None, None, None, Some(12.0)]);
    }

    #[test]
    fn road_too_far_or_inside_is_not_matched() {
        // half width 6 + slack 5 = 11 m: 12 m away is too far
        let far = data(vec![road(1, "", Some(12.0), &[&[[-50.0, -12.0], [80.0, -12.0]]])]);
        let s = far.analyse(&plot(&RECT)).unwrap();
        assert!(s.road_edges().is_empty());
        assert!(s.warnings.contains(&SiteWarning::NoRoadEdge));
        // a centreline through the plot is on the inner side of both long edges
        let inside = data(vec![road(1, "", Some(12.0), &[&[[-50.0, 10.0], [80.0, 10.0]]])]);
        assert!(inside.analyse(&plot(&RECT)).unwrap().road_edges().is_empty());
    }

    #[test]
    fn skewed_road_is_rejected_slight_skew_kept_with_lower_confidence() {
        let line = |deg: f64| {
            let t = deg.to_radians().tan();
            // passes 6 m below the edge midpoint (x = 15)
            vec![[-30.0, -6.0 - 45.0 * t], [60.0, -6.0 + 45.0 * t]]
        };
        let l30 = line(30.0);
        let d = data(vec![road(1, "", Some(12.0), &[&l30])]);
        assert!(d.analyse(&plot(&RECT)).unwrap().road_edges().is_empty());
        let l10 = line(10.0);
        let d = data(vec![road(1, "", Some(12.0), &[&l10])]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        let m = s.edges[0].road.as_ref().unwrap();
        assert!((m.angle_deg - 10.0).abs() < 0.01);
        assert!(m.confidence < 0.9 && m.confidence > 0.5, "{}", m.confidence);
    }

    #[test]
    fn short_overlap_is_rejected_half_overlap_kept() {
        // road runs only under the first 5 m of the 30 m edge
        let d = data(vec![road(1, "", Some(8.0), &[&[[-50.0, -4.0], [5.0, -4.0]]])]);
        assert!(d.analyse(&plot(&RECT)).unwrap().road_edges().is_empty());
        let d = data(vec![road(1, "", Some(8.0), &[&[[-50.0, -4.0], [15.0, -4.0]]])]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        let m = s.edges[0].road.as_ref().unwrap();
        assert!((m.coverage - 0.5).abs() < 1e-6);
        assert!(s.warnings.contains(&SiteWarning::LowConfidenceRoad { edge: 0, confidence: m.confidence }));
    }

    #[test]
    fn corner_plot_two_roads_needs_entry_choice() {
        let d = data(vec![
            road(1, "ถนนใหญ่", Some(24.0), &[&[[-50.0, -12.0], [80.0, -12.0]]]),
            road(2, "ซอยเล็ก", Some(6.0), &[&[[33.0, -12.0], [33.0, 60.0]]]),
        ]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        assert_eq!(widths(&s), vec![Some(24.0), Some(6.0), None, None]);
        assert!(s.needs_entry_choice);
        assert_eq!(s.roads.len(), 2);
        assert_eq!(s.roads[0].road, 1, "widest first");
        assert!((s.roads[0].frontage - 30.0).abs() < 1e-3);
        assert_eq!(s.roads[1].edges, vec![1]);
        let e = s.engine_edges();
        assert_eq!(e[0], engine::Edge::road(1, 24.0));
        assert_eq!(e[1], engine::Edge::road(2, 6.0));
        assert_eq!(e[2], engine::Edge::Neighbour);
    }

    #[test]
    fn one_road_split_in_two_records_is_one_road() {
        // same road under two names that share an alias, split at x = 15
        let mut roads = vec![
            road(20, "ถนนทองหล่อ (สุขุมวิท 55)", Some(22.5), &[&[[15.0, -11.0], [80.0, -11.0]]]),
            road(10, "ถนนสุขุมวิท 55 (ซอยทองหล่อ)", Some(24.0), &[&[[-50.0, -11.0], [15.0, -11.0]]]),
        ];
        // grouping happens at parse time; emulate it
        for r in &mut roads {
            r.road = 10;
        }
        let d = data(roads);
        // L-shaped plot with two collinear edges on the road: [0,0]-[15,0] and [15,0]-[30,0]
        let l = [[0.0, 0.0], [15.0, 0.0], [30.0, 0.0], [30.0, 10.0], [15.0, 10.0], [15.0, 20.0], [0.0, 20.0]];
        let s = d.analyse(&plot(&l)).unwrap();
        assert_eq!(s.roads.len(), 1);
        assert_eq!(s.roads[0].road, 10);
        assert_eq!(s.roads[0].edges, vec![0, 1]);
        assert_eq!(s.roads[0].width, 24.0);
        assert!(!s.needs_entry_choice);
        // an edge straddling both records is fully covered
        let s = d.analyse(&plot(&RECT)).unwrap();
        assert!((s.edges[0].road.as_ref().unwrap().coverage - 1.0).abs() < 1e-9);
    }

    #[test]
    fn duplicate_records_prefer_official_then_narrower_width() {
        let line: &[Pt] = &[[-50.0, -7.0], [80.0, -7.0]];
        let mut roads = vec![road(3, "ก", None, &[line]), road(1, "ก", Some(15.0), &[line]), road(2, "ก", Some(14.0), &[line])];
        for r in &mut roads {
            r.road = 1;
        }
        let s = data(roads).analyse(&plot(&RECT)).unwrap();
        let m = s.edges[0].road.as_ref().unwrap();
        assert_eq!((m.road, m.feature, m.width, m.estimated), (1, 2, 14.0, false));
    }

    #[test]
    fn nearer_fitting_road_wins_over_a_poor_fit() {
        let d = data(vec![
            road(1, "", Some(6.0), &[&[[-50.0, -3.0], [80.0, -3.0]]]),
            road(2, "", Some(12.0), &[&[[-50.0, -9.5], [80.0, -9.5]]]),
        ]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        assert_eq!(s.edges[0].road.as_ref().unwrap().road, 1);
    }

    #[test]
    fn estimated_width_and_overlap_warnings() {
        let d = data(vec![road(5, "", None, &[&[[-50.0, -0.5], [80.0, -0.5]]])]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        let m = s.edges[0].road.as_ref().unwrap();
        assert_eq!(m.width, 6.0);
        assert!(m.estimated);
        assert!(s.warnings.contains(&SiteWarning::EstimatedRoadWidth { road: 5 }));
        assert!(s.warnings.contains(&SiteWarning::PlotOverlapsRoad { edge: 0, road: 5 }));
    }

    // ---------------- audit 2026-12-04 (designs and site) regressions ----------------

    /// Finding 2: a 12 m road alongside only 10 m of the 30 m edge passes the 30% match, but is
    /// only 10 m of frontage: no high-rise access (T-03 needs 12 m).
    #[test]
    fn audit_partial_match_carries_only_its_frontage() {
        let d = data(vec![road(1, "", Some(12.0), &[&[[-50.0, -6.0], [10.0, -6.0]]])]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        let m = s.edges[0].road.as_ref().expect("a third of the edge is matched");
        assert!((m.coverage - 1.0 / 3.0).abs() < 1e-3);
        assert!((m.frontage - 10.0).abs() < 1e-3);
        assert!((s.roads[0].frontage - 10.0).abs() < 1e-3);
        assert_eq!(s.engine_edges()[0], engine::Edge::road_part(1, 12.0, m.frontage));
        let a = engine::analyse(&s.engine_input_with(engine::Zone::new("ย.9", 7.0, 0.045)), None).unwrap();
        assert!(!a.highrise.allowed, "{:?}", a.highrise);
        assert!((a.highrise.frontage - 10.0).abs() < 1e-3);
        // the full edge on the same road keeps access
        let d = data(vec![road(1, "", Some(12.0), &[&[[-50.0, -6.0], [80.0, -6.0]]])]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        let a = engine::analyse(&s.engine_input_with(engine::Zone::new("ย.9", 7.0, 0.045)), None).unwrap();
        assert!(a.highrise.allowed);
    }

    /// Finding 4: a skewed centreline whose average offset is in the band, but only about 27% of
    /// it is, must not count its whole length.
    #[test]
    fn audit_segment_is_clipped_to_the_offset_band() {
        let plot150 = [[0.0, 0.0], [150.0, 0.0], [150.0, 30.0], [0.0, 30.0]];
        let d = data(vec![road(1, "", Some(12.0), &[&[[0.0, 20.0], [150.0, -25.0]]])]);
        let s = d.analyse(&plot(&plot150)).unwrap();
        // in the band (-1 m inside to 11 m out) from x = 63.3 to 103.3: 40 m of 150 m, under 30%
        assert!(s.edges[0].road.is_none(), "{:?}", s.edges[0].road);
        // with the threshold lowered, the coverage is the clipped share
        let opts = DetectOptions { min_coverage: 0.1, ..Default::default() };
        let s = d.analyse_with(&plot(&plot150), &opts).unwrap();
        let m = s.edges[0].road.as_ref().unwrap();
        assert!((m.coverage - 40.0 / 150.0).abs() < 1e-3, "{}", m.coverage);
        assert!((m.frontage - 40.0).abs() < 0.5, "{}", m.frontage);
    }

    /// Finding 5: among official duplicates, the narrower width wins even when the wider record
    /// runs along a little more of the edge.
    #[test]
    fn audit_duplicates_prefer_narrower_over_longer() {
        let mut roads = vec![
            road(1, "ก", Some(12.0), &[&[[-10.0, -5.0], [40.0, -5.0]]]),
            road(2, "ก", Some(9.0), &[&[[1.0, -5.0], [29.0, -5.0]]]),
        ];
        for r in &mut roads {
            r.road = 1;
        }
        let s = data(roads).analyse(&plot(&RECT)).unwrap();
        let m = s.edges[0].road.as_ref().unwrap();
        assert_eq!((m.feature, m.width), (2, 9.0));
    }

    /// Finding 7: a road running through the plot warns even though it faces no edge.
    #[test]
    fn audit_road_through_the_plot_warns() {
        let d = data(vec![road(4, "", Some(6.0), &[&[[15.0, -50.0], [15.0, 70.0]]])]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        assert!(s.road_edges().is_empty());
        assert!(
            s.warnings.iter().any(|w| matches!(w, SiteWarning::PlotOverlapsRoad { road: 4, .. })),
            "{:?}",
            s.warnings
        );
        // a road running past outside the plot does not
        let d = data(vec![road(4, "", Some(6.0), &[&[[40.0, -50.0], [40.0, 70.0]]])]);
        let s = d.analyse(&plot(&RECT)).unwrap();
        assert!(!s.warnings.iter().any(|w| matches!(w, SiteWarning::PlotOverlapsRoad { .. })));
    }

    #[test]
    fn bad_plots_are_errors() {
        let d = data(vec![]);
        assert_eq!(d.analyse(&plot(&RECT[..2])).unwrap_err(), crate::SiteError::TooFewCorners);
        assert_eq!(d.analyse(&[[f64::NAN, 0.0], [1.0, 1.0], [2.0, 0.0]]).unwrap_err(), crate::SiteError::NotFinite);
        assert_eq!(d.analyse(&plot(&[[0.0, 0.0], [10.0, 0.0], [20.0, 0.0]])).unwrap_err(), crate::SiteError::ZeroArea);
        // closing point repeated is fine
        let mut closed = plot(&RECT);
        closed.push(closed[0]);
        assert_eq!(d.analyse(&closed).unwrap().edges.len(), 4);
    }
}
