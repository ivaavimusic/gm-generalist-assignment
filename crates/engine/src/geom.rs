//! Plane geometry in local metres. Boolean operations use i_overlay.
use i_overlay::core::fill_rule::FillRule;
use i_overlay::core::overlay_rule::OverlayRule;
use i_overlay::float::single::SingleFloatOverlay;

pub type Pt = [f64; 2];
pub type Ring = Vec<Pt>;
/// `[outer, holes...]`
pub type Shape = Vec<Ring>;
pub type Multi = Vec<Shape>;

pub fn signed_area(r: &[Pt]) -> f64 {
    let n = r.len();
    (0..n)
        .map(|i| {
            let (a, b) = (r[i], r[(i + 1) % n]);
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f64>()
        * 0.5
}

pub fn ccw(mut r: Ring) -> Ring {
    if signed_area(&r) < 0.0 {
        r.reverse();
    }
    r
}

pub fn shape_area(s: &Shape) -> f64 {
    s.iter()
        .enumerate()
        .map(|(i, r)| if i == 0 { signed_area(r).abs() } else { -signed_area(r).abs() })
        .sum()
}

pub fn multi_area(m: &Multi) -> f64 {
    m.iter().map(shape_area).sum()
}

pub fn dot(a: Pt, b: Pt) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

pub fn sub(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1]]
}

pub fn len(a: Pt) -> f64 {
    dot(a, a).sqrt()
}

/// Cross product of (b - a) and (c - a).
pub fn orient(a: Pt, b: Pt, c: Pt) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Distance from `p` to segment `ab`.
pub fn seg_dist(p: Pt, a: Pt, b: Pt) -> f64 {
    let d = sub(b, a);
    let l2 = dot(d, d);
    let t = if l2 == 0.0 { 0.0 } else { (dot(sub(p, a), d) / l2).clamp(0.0, 1.0) };
    len([p[0] - a[0] - t * d[0], p[1] - a[1] - t * d[1]])
}

/// Do closed segments `ab` and `cd` share any point?
pub fn segments_touch(a: Pt, b: Pt, c: Pt, d: Pt) -> bool {
    let scale = (len(sub(b, a)) * len(sub(d, c))).max(1e-12);
    let eps = 1e-10 * scale;
    let sgn = |v: f64| if v > eps { 1 } else if v < -eps { -1 } else { 0 };
    let (o1, o2, o3, o4) = (sgn(orient(a, b, c)), sgn(orient(a, b, d)), sgn(orient(c, d, a)), sgn(orient(c, d, b)));
    let on = |p: Pt, q: Pt, r: Pt| {
        // r collinear with pq: is it within the bounding box?
        r[0] >= p[0].min(q[0]) - 1e-9 && r[0] <= p[0].max(q[0]) + 1e-9 && r[1] >= p[1].min(q[1]) - 1e-9 && r[1] <= p[1].max(q[1]) + 1e-9
    };
    if o1 * o2 < 0 && o3 * o4 < 0 {
        return true; // proper crossing
    }
    (o1 == 0 && on(a, b, c)) || (o2 == 0 && on(a, b, d)) || (o3 == 0 && on(c, d, a)) || (o4 == 0 && on(c, d, b))
}

pub fn point_in_ring(p: Pt, r: &[Pt]) -> bool {
    let mut inside = false;
    let n = r.len();
    let mut j = n - 1;
    for i in 0..n {
        if (r[i][1] > p[1]) != (r[j][1] > p[1])
            && p[0] < (r[j][0] - r[i][0]) * (p[1] - r[i][1]) / (r[j][1] - r[i][1]) + r[i][0]
        {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn point_in_shape(p: Pt, s: &Shape) -> bool {
    point_in_ring(p, &s[0]) && !s[1..].iter().any(|h| point_in_ring(p, h))
}

pub fn difference(a: &Multi, b: &Multi) -> Multi {
    if a.is_empty() {
        return vec![];
    }
    if b.is_empty() {
        return a.clone();
    }
    a.overlay(b, OverlayRule::Difference, FillRule::NonZero)
}

pub fn intersect(a: &Multi, b: &Multi) -> Multi {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    a.overlay(b, OverlayRule::Intersect, FillRule::NonZero)
}

pub fn union(a: &Multi, b: &Multi) -> Multi {
    a.overlay(b, OverlayRule::Union, FillRule::NonZero)
}

pub fn bbox(m: &Multi) -> (Pt, Pt) {
    let mut lo = [f64::MAX; 2];
    let mut hi = [f64::MIN; 2];
    for s in m {
        for p in &s[0] {
            for k in 0..2 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
    }
    (lo, hi)
}

/// Clip a convex polygon to the half-plane `g . p <= c` (Sutherland-Hodgman, one plane).
pub fn clip_halfplane(poly: &[Pt], g: Pt, c: f64) -> Ring {
    let n = poly.len();
    let mut out = Vec::with_capacity(n + 1);
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        let (fp, fq) = (dot(g, p) - c, dot(g, q) - c);
        if fp <= 0.0 {
            out.push(p);
        }
        if (fp < 0.0 && fq > 0.0) || (fp > 0.0 && fq < 0.0) {
            let t = fp / (fp - fq);
            out.push([p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])]);
        }
    }
    out
}

/// Axis-aligned box around `m`, grown by `pad`, as a CCW ring.
pub fn bbox_ring(m: &Multi, pad: f64) -> Ring {
    let (lo, hi) = bbox(m);
    vec![[lo[0] - pad, lo[1] - pad], [hi[0] + pad, lo[1] - pad], [hi[0] + pad, hi[1] + pad], [lo[0] - pad, hi[1] + pad]]
}

/// Triangulate a shape with earcutr. Returns (vertices, triangle indices).
pub fn triangulate(s: &Shape) -> (Vec<Pt>, Vec<usize>) {
    let mut flat = vec![];
    let mut holes = vec![];
    let mut verts = vec![];
    for (i, r) in s.iter().enumerate() {
        if i > 0 {
            holes.push(verts.len());
        }
        for p in r {
            flat.push(p[0]);
            flat.push(p[1]);
            verts.push(*p);
        }
    }
    let idx = earcutr::earcut(&flat, &holes, 2).unwrap_or_default();
    (verts, idx)
}
