//! CLI driver for the Zhang L[1/2] elliptic-net prototype in
//! `cryptanalysis::ecdlp_l12`.
//!
//! `ca-ecdlp-l12 --demo` runs the F_4099 known-answer curve (order 4199,
//! Q = [7]P).  The explicit flags run the same odd-block sphere search on a
//! user-supplied prime-field long Weierstrass instance.

use clap::Parser;
use cryptanalysis_suite::cryptanalysis::ecdlp_l12::{
    curve_order_naive, find_log_sphere, find_order_sphere, params_for_prime, strip_2_and_p, Curve,
    Fp, Oracle, Point,
};

#[derive(Parser, Debug)]
#[command(name = "ca-ecdlp-l12")]
#[command(about = "Elliptic-net Omega sphere-search prototype (Zhang 2026, Sections 3-4)")]
struct Cli {
    /// Run the built-in F_4099 demonstration.
    #[arg(long)]
    demo: bool,
    /// Prime field modulus p > 3, p < 2^62.
    #[arg(long)]
    p: Option<u64>,
    #[arg(long, default_value_t = 0)]
    a1: u64,
    #[arg(long, default_value_t = 0)]
    a2: u64,
    #[arg(long, default_value_t = 0)]
    a3: u64,
    #[arg(long, default_value_t = 0)]
    a4: u64,
    #[arg(long, default_value_t = 0)]
    a6: u64,
    #[arg(long)]
    px: Option<u64>,
    #[arg(long)]
    py: Option<u64>,
    #[arg(long)]
    qx: Option<u64>,
    #[arg(long)]
    qy: Option<u64>,
    /// Known group order (or odd annihilator) for tiny demo instances.
    #[arg(long)]
    m: Option<u64>,
    /// Maximum number of lattice points materialised for one sphere.
    #[arg(long, default_value_t = 2_000_000)]
    point_limit: usize,
}

fn point_from_cli(x: Option<u64>, y: Option<u64>, p: u64) -> Point {
    match (x, y) {
        (Some(x), Some(y)) => Point::Affine {
            x: Fp::new(p, x),
            y: Fp::new(p, y),
        },
        _ => Point::Infinity,
    }
}

fn run_demo(cli: &Cli) {
    let p = 4099;
    let curve = Curve::new(p, 0, 0, 0, 1, 1);
    let p_point = Point::Affine {
        x: Fp::new(p, 0),
        y: Fp::new(p, 1),
    };
    let q_point = Point::Affine {
        x: Fp::new(p, 3319),
        y: Fp::new(p, 1630),
    };
    assert!(curve.on_curve(p_point));
    assert!(curve.on_curve(q_point));

    let ne = curve_order_naive(&curve);
    let m = strip_2_and_p(ne, p);
    println!("curve: y^2 = x^3 + x + 1 over F_{p}");
    println!("#E = {ne}, odd prime-to-p annihilator M = {m}");
    println!("P = (0,1), Q = (3319,1630) = [7]P");

    let params = params_for_prime(p);
    println!("params: {params:?}");

    let mut ord_oracle = Oracle::new_order(&curve, p_point, m);
    let t0 = std::time::Instant::now();
    let ord = find_order_sphere(&mut ord_oracle, &params, cli.point_limit)
        .expect("order search failed in prototype limits");
    println!(
        "order search -> {} (sphere/direct queries {}, {:.2?})",
        ord.value,
        ord.sphere_queries,
        t0.elapsed()
    );
    println!("  note: {}", ord.note);
    let r = ord.value;

    let mut log_oracle = Oracle::new_search(&curve, p_point, q_point, m);
    let t1 = std::time::Instant::now();
    match find_log_sphere(&mut log_oracle, &params, r, cli.point_limit) {
        Some(x) => {
            println!(
                "log search  -> {} (sphere/direct queries {}, {:.2?})",
                x.value,
                x.sphere_queries,
                t1.elapsed()
            );
            println!("  note: {}", x.note);
            assert_eq!(curve.mul(p_point, x.value), q_point);
            println!("verified: [{}]P = Q", x.value);
        }
        None => println!("log search  -> no solution"),
    }
}

fn main() {
    let cli = Cli::parse();
    if cli.demo || cli.p.is_none() {
        run_demo(&cli);
        return;
    }

    let p = cli.p.expect("checked above");
    assert!(p > 3, "prototype handles prime fields p > 3");
    let curve = Curve::new(p, cli.a1, cli.a2, cli.a3, cli.a4, cli.a6);
    let p_point = point_from_cli(cli.px, cli.py, p);
    assert!(curve.on_curve(p_point), "P is not on the curve");

    let ne = cli.m.unwrap_or_else(|| curve_order_naive(&curve));
    let m = strip_2_and_p(ne, p);
    println!("#E (or supplied) = {ne}, M = {m}");

    let params = params_for_prime(p);
    println!("params: {params:?}");
    let mut ord_oracle = Oracle::new_order(&curve, p_point, m);
    let t0 = std::time::Instant::now();
    let ord = find_order_sphere(&mut ord_oracle, &params, cli.point_limit)
        .expect("order search failed in prototype limits");
    println!("order = {} ({:.2?}); {}", ord.value, t0.elapsed(), ord.note);
    let r = ord.value;

    let q_point = point_from_cli(cli.qx, cli.qy, p);
    if q_point.is_infinity() {
        println!("Q = O -> log = 0");
        return;
    }
    assert!(curve.on_curve(q_point), "Q is not on the curve");
    if q_point == p_point {
        println!("Q = P -> log = 1");
        return;
    }
    if q_point == curve.neg(p_point) {
        println!("Q = -P -> log = {}", r - 1);
        return;
    }

    let mut log_oracle = Oracle::new_search(&curve, p_point, q_point, m);
    let t1 = std::time::Instant::now();
    match find_log_sphere(&mut log_oracle, &params, r, cli.point_limit) {
        Some(x) => {
            println!("log = {} ({:.2?}); {}", x.value, t1.elapsed(), x.note);
            assert_eq!(curve.mul(p_point, x.value), q_point);
        }
        None => println!("no discrete logarithm in <P>"),
    }
}
