//! Times designs on very large plots (audit finding 9): `cargo run --release -p engine --example huge_plot`.
use engine::*;
use std::time::Instant;

fn main() {
    let zone = Zone::new("ย.9", 7.0, 0.045);
    let square = |s: f64| vec![[0.0, 0.0], [s, 0.0], [s, s], [0.0, s]];
    // a 1,500 m L only 12 m wide: no full-size tower square fits anywhere
    let thin_l = vec![[0.0, 0.0], [1500.0, 0.0], [1500.0, 12.0], [12.0, 12.0], [12.0, 1500.0], [0.0, 1500.0]];
    let cases: Vec<(&str, Vec<Pt>)> = vec![("500 m square", square(500.0)), ("1,000 m square", square(1000.0)), ("1,500 m square", square(1500.0)), ("1,500 m thin L", thin_l)];
    for (name, plot) in cases {
        let n = plot.len();
        let mut edges = vec![Edge::Neighbour; n];
        edges[0] = Edge::road(1, 24.0);
        let a = analyse(&SiteInput { plot, edges, zone: zone.clone() }, None).unwrap();
        let t = Instant::now();
        let out = designs(&a, &DesignOptions::default());
        let fit = out.iter().filter(|d| matches!(d, DesignResult::Fit(_))).count();
        println!("{name}: {:.0} ms, {fit} of 3 designs fit", t.elapsed().as_secs_f64() * 1000.0);
    }
}
