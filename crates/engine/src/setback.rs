//! Per-edge setbacks. Method from the geometry spike: subtract from the plot a band along each
//! edge (its own distance on both sides) and a disc at each vertex for both adjacent distances.
//! Result = { x in plot : dist(x, edge i) >= d[i] for every i }, conservative by under 0.2%
//! of the distance at corners (discs are circumscribed 64-gons).
use crate::geom::*;
use crate::rules::*;

const DISC_SIDES: usize = 64;

/// `plot` must be counter-clockwise. `d[i]` is the setback of edge `i` (from `plot[i]` to `plot[i+1]`).
/// `extra` are further forbidden polygons (corner chamfers).
pub fn setback(plot: &[Pt], d: &[f64], extra: &[Ring]) -> Multi {
    assert!(signed_area(plot) > 0.0, "setback needs a counter-clockwise plot");
    assert_eq!(plot.len(), d.len());
    let n = plot.len();
    let mut forbidden: Multi = Vec::with_capacity(3 * n + extra.len());
    for i in 0..n {
        let (a, b) = (plot[i], plot[(i + 1) % n]);
        let l = len(sub(b, a));
        if l < 1e-9 || d[i] <= 0.0 {
            continue;
        }
        let nrm = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]; // inward for CCW
        // the strip covers both sides of the edge (with the corner discs it is the full band of points
        // closer than d to the edge): in a concave plot, part of the plot can lie on the outer side
        // of an edge near a reflex corner. At least 1 m outside also avoids coincident-edge slivers.
        let back = d[i].max(1.0);
        forbidden.push(vec![vec![
            [a[0] - nrm[0] * back, a[1] - nrm[1] * back],
            [b[0] - nrm[0] * back, b[1] - nrm[1] * back],
            [b[0] + nrm[0] * d[i], b[1] + nrm[1] * d[i]],
            [a[0] + nrm[0] * d[i], a[1] + nrm[1] * d[i]],
        ]]);
    }
    // discs at every vertex: strips alone miss points near blunt corners when distances differ
    for i in 0..n {
        let c = plot[i];
        let (r1, r2) = (d[(i + n - 1) % n], d[i]);
        let mut radii = vec![r1];
        if (r2 - r1).abs() > 1e-12 {
            radii.push(r2);
        }
        for r in radii {
            if r <= 0.0 {
                continue;
            }
            let rr = r / (std::f64::consts::PI / DISC_SIDES as f64).cos();
            let ring: Ring = (0..DISC_SIDES)
                .map(|k| {
                    let t = std::f64::consts::TAU * k as f64 / DISC_SIDES as f64;
                    [c[0] + rr * t.cos(), c[1] + rr * t.sin()]
                })
                .collect();
            forbidden.push(vec![ring]);
        }
    }
    for e in extra {
        forbidden.push(vec![ccw(e.clone())]);
    }
    let plot_m: Multi = vec![vec![plot.to_vec()]];
    // overlapping CCW shapes under NonZero fill act as one union
    difference(&plot_m, &forbidden)
}

/// S-05: where two road edges at least 3 m wide meet at an interior angle under 135 degrees,
/// the corner is cut by a 4 m chamfer at equal angles to both roads. Returns the cut triangles.
pub fn chamfers(plot: &[Pt], is_road: &[bool], width: &[f64]) -> Vec<Ring> {
    let n = plot.len();
    let mut out = vec![];
    for i in 0..n {
        let prev = (i + n - 1) % n;
        if !(is_road[prev] && is_road[i]) || width[prev] < CHAMFER_MIN_ROAD || width[i] < CHAMFER_MIN_ROAD {
            continue;
        }
        let v = plot[i];
        let (u1, u2) = (sub(plot[prev], v), sub(plot[(i + 1) % n], v));
        let (l1, l2) = (len(u1), len(u2));
        // interior angle of a CCW polygon at v
        let cross = orient(plot[prev], v, plot[(i + 1) % n]);
        if cross <= 0.0 {
            continue; // reflex or straight corner
        }
        let theta = (dot(u1, u2) / (l1 * l2)).clamp(-1.0, 1.0).acos();
        if theta.to_degrees() >= CHAMFER_MAX_ANGLE_DEG {
            continue;
        }
        let leg = (CHAMFER_LENGTH / 2.0) / (theta / 2.0).sin();
        let (l1c, l2c) = (leg.min(l1), leg.min(l2));
        out.push(vec![v, [v[0] + u2[0] / l2 * l2c, v[1] + u2[1] / l2 * l2c], [v[0] + u1[0] / l1 * l1c, v[1] + u1[1] / l1 * l1c]]);
    }
    out
}
