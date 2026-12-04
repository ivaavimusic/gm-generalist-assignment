//! Example tests for generated designs, with numbers worked by hand.
use engine::*;

fn rect(w: f64, d: f64) -> Vec<Pt> {
    vec![[0.0, 0.0], [w, 0.0], [w, d], [0.0, d]]
}
fn y9() -> Zone {
    Zone::new("ย.9", 7.0, 0.045)
}
fn fit(r: &DesignResult) -> &Design {
    match r {
        DesignResult::Fit(d) => d,
        DesignResult::Unfit { strategy, reason } => panic!("{strategy:?} unfit {reason:?}"),
    }
}

#[test]
fn dump_corner() {
    let a = analyse(&SiteInput { plot: rect(50.0, 40.0), edges: vec![Edge::road(1, 24.0), Edge::Neighbour, Edge::Neighbour, Edge::road(2, 6.0)], zone: y9() }, None).unwrap();
    for r in designs(&a, &DesignOptions::default()) {
        let d = fit(&r);
        println!("{:?} {:?} gen {:?}", d.strategy, d.class, d.generated_in);
        for f in &d.floors { println!("  {:.1}-{:.1} {:?} {:.2}", f.z0, f.z1, f.use_, f.area); }
        for c in &d.checks { println!("  {} {} {:.3} {:?} {:.3} {}", c.id, c.label, c.value, c.bound, c.limit, c.pass); }
    }
}
