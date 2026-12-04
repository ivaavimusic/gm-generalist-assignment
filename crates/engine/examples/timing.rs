use engine::*;
use std::time::Instant;
fn main() {
    let l = vec![[0.0,0.0],[60.0,0.0],[60.0,25.0],[30.0,25.0],[30.0,70.0],[0.0,70.0]];
    let edges = vec![Edge::road(1,24.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour, Edge::Neighbour, Edge::road(2,6.0)];
    let input = SiteInput { plot: l, edges, zone: Zone::new("ย.9",7.0,0.045) };
    let t = Instant::now(); let mut n = 0;
    for _ in 0..200 { let a = analyse(&input, None).unwrap(); for e in &a.envelopes { n += envelope_mesh(e).indices.len(); } }
    println!("analyse + 3 meshes: {:.3} ms per call ({n})", t.elapsed().as_secs_f64() * 1000.0 / 200.0);
}
