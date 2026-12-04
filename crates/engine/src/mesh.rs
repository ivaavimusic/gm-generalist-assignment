//! Triangle mesh of the allowed space, in local metres with z up.
use crate::envelope::Envelope;
use crate::geom::*;

#[derive(Clone, Debug, Default, serde::Serialize)]
pub struct Mesh {
    /// x, y, z per vertex
    pub positions: Vec<f32>,
    pub indices: Vec<u32>,
    /// the first `top_indices` entries of `indices` are the roof surface
    pub top_indices: usize,
}

impl Mesh {
    /// Plan area of the roof surface (should equal the footprint area).
    pub fn top_area(&self) -> f64 {
        let p = |i: u32| [self.positions[3 * i as usize] as f64, self.positions[3 * i as usize + 1] as f64];
        self.indices[..self.top_indices]
            .chunks(3)
            .map(|t| orient(p(t[0]), p(t[1]), p(t[2])).abs() * 0.5)
            .sum()
    }
    fn push(&mut self, p: Pt, z: f64) -> u32 {
        self.positions.extend([p[0] as f32, p[1] as f32, z as f32]);
        (self.positions.len() / 3 - 1) as u32
    }
}

pub fn envelope_mesh(env: &Envelope) -> Mesh {
    let mut m = Mesh::default();
    // roof: one planar face per cell
    for ((c0, g), cell) in env.cells() {
        for shape in &cell {
            let (vs, idx) = triangulate(shape);
            let base = m.positions.len() / 3;
            for p in &vs {
                m.push(*p, c0 + dot(g, *p));
            }
            m.indices.extend(idx.iter().map(|&i| (base + i) as u32));
        }
    }
    m.top_indices = m.indices.len();
    // walls: split each footprint edge where the governing limit changes, so each quad is exact
    for shape in &env.footprint {
        for ring in shape {
            let n = ring.len();
            for i in 0..n {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                let mut ts = vec![0.0, 1.0];
                let mut cross = |fa: f64, fb: f64| {
                    if (fa < 0.0 && fb > 0.0) || (fa > 0.0 && fb < 0.0) {
                        ts.push(fa / (fa - fb));
                    }
                };
                // every linear piece pair (including floors) can swap along the edge
                let pieces: Vec<(f64, Pt)> = env
                    .limits
                    .iter()
                    .flat_map(|l| {
                        let mut v = vec![(l.c0, l.g)];
                        if l.floor.is_finite() {
                            v.push((l.floor, [0.0, 0.0]));
                        }
                        v
                    })
                    .collect();
                for (j, pj) in pieces.iter().enumerate() {
                    for pk in &pieces[j + 1..] {
                        let f = |p: Pt| (pj.0 + dot(pj.1, p)) - (pk.0 + dot(pk.1, p));
                        cross(f(a), f(b));
                    }
                }
                // and the limit switches on or off across each Beyond line
                for line in env.domain_lines() {
                    cross(dot(line.n, a) - line.c, dot(line.n, b) - line.c);
                }
                ts.sort_by(|x, y| x.partial_cmp(y).unwrap());
                for w in ts.windows(2) {
                    if w[1] - w[0] < 1e-12 {
                        continue;
                    }
                    let p0 = [a[0] + w[0] * (b[0] - a[0]), a[1] + w[0] * (b[1] - a[1])];
                    let p1 = [a[0] + w[1] * (b[0] - a[0]), a[1] + w[1] * (b[1] - a[1])];
                    let i0 = m.push(p0, 0.0);
                    let i1 = m.push(p1, 0.0);
                    // heights from the limits that apply along this piece (taken at its middle)
                    let mid = [(p0[0] + p1[0]) / 2.0, (p0[1] + p1[1]) / 2.0];
                    let i2 = m.push(p1, env.height_with(p1, mid));
                    let i3 = m.push(p0, env.height_with(p0, mid));
                    m.indices.extend([i0, i1, i2, i0, i2, i3]);
                }
            }
        }
    }
    // steps inside the footprint where a road plane switches on (H-04, 60 m along the narrow road)
    for st in env.steps() {
        let i0 = m.push(st.a, st.low[0]);
        let i1 = m.push(st.b, st.low[1]);
        let i2 = m.push(st.b, st.high[1]);
        let i3 = m.push(st.a, st.high[0]);
        m.indices.extend([i0, i1, i2, i0, i2, i3]);
    }
    m
}
