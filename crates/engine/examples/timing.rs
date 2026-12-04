//! Speed and a results table for three sample plots: `cargo run -p engine --release --example timing`.
use engine::*;
use std::time::Instant;

fn sites() -> Vec<(&'static str, SiteInput)> {
    let y9 = Zone::new("ย.9", 7.0, 0.045);
    vec![
        (
            "rectangle 40 x 30 m, 24 m road",
            SiteInput {
                plot: vec![[0.0, 0.0], [40.0, 0.0], [40.0, 30.0], [0.0, 30.0]],
                edges: vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour],
                zone: y9.clone(),
            },
        ),
        (
            "L 60 x 70 m, 6 m soi",
            SiteInput {
                plot: vec![[0.0, 0.0], [60.0, 0.0], [60.0, 25.0], [30.0, 25.0], [30.0, 70.0], [0.0, 70.0]],
                edges: vec![Edge::road(1, 6.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour, Edge::Neighbour, Edge::Neighbour],
                zone: y9.clone(),
            },
        ),
        (
            "corner 50 x 40 m, 24 m + 6 m",
            SiteInput {
                plot: vec![[0.0, 0.0], [50.0, 0.0], [50.0, 40.0], [0.0, 40.0]],
                edges: vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::road(2, 6.0)],
                zone: y9,
            },
        ),
    ]
}

fn main() {
    let l = vec![[0.0, 0.0], [60.0, 0.0], [60.0, 25.0], [30.0, 25.0], [30.0, 70.0], [0.0, 70.0]];
    let edges = vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::Neighbour, Edge::Neighbour, Edge::road(2, 6.0)];
    let input = SiteInput { plot: l, edges, zone: Zone::new("ย.9", 7.0, 0.045) };
    let t = Instant::now();
    let mut n = 0;
    for _ in 0..200 {
        let a = analyse(&input, None).unwrap();
        for e in &a.envelopes {
            n += envelope_mesh(e).indices.len();
        }
    }
    println!("analyse + 3 meshes: {:.3} ms per call ({n})", t.elapsed().as_secs_f64() * 1000.0 / 200.0);

    for (name, site) in sites() {
        let a = analyse(&site, None).unwrap();
        let reps = 10;
        let t = Instant::now();
        let mut out = vec![];
        for _ in 0..reps {
            out = designs(&a, &DesignOptions::default());
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0 / reps as f64;
        println!("\n{name}: plot {:.0} m2, all designs {ms:.1} ms", a.plot.area);
        println!("{:<14} {:<5} {:>6} {:>7} {:>9} {:>5} {:>13} {:>6} {:>6} {:>5} {:>4} {:<14}", "strategy", "class", "floors", "height", "GFA", "FAR", "open space", "units", "cars", "pass", "fail", "stopped by");
        for d in &out {
            match d {
                DesignResult::Fit(d) => println!(
                    "{:<14} {:<5} {:>6} {:>7.1} {:>9.1} {:>5.2} {:>7.0} ({:>3.0}%) {:>6} {:>6} {:>5} {:>4} {:<14}",
                    format!("{:?}", d.strategy),
                    format!("{:?}", d.class),
                    d.floors.len(),
                    d.height,
                    d.gfa,
                    d.far,
                    d.open_space,
                    d.open_space_share * 100.0,
                    d.estimates.units,
                    d.estimates.parking,
                    d.passed,
                    d.failed,
                    format!("{:?}", d.stopped_by)
                ),
                DesignResult::Unfit { strategy, reason } => println!("{strategy:?} unfit {}", reason.message),
            }
            if let DesignResult::Fit(d) = d {
                for c in d.checks.iter().filter(|c| !c.pass) {
                    println!("   FAIL {} {} value {:.3} limit {:.3}", c.id, c.label, c.value, c.limit);
                }
            }
        }
    }
}
