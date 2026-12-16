//! Evaluate a small rectangle from the published ECCp-130 generator and target.
//! Run with cargo run --release --example prime_net -- A_MAX B_MAX.
use cryptanalysis_suite::ecc::{certicom::prime_challenge, prime_net::evaluate};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let a_max = args.next().ok_or("expected A_MAX B_MAX")?.parse()?;
    let b_max = args.next().ok_or("expected A_MAX B_MAX")?.parse()?;
    if args.next().is_some() {
        return Err("expected A_MAX B_MAX".into());
    }

    let (curve, q) = prime_challenge("ECCp-130").unwrap();
    let net = evaluate(&curve, &curve.generator(), &q, a_max, b_max)?;
    for b in 0..=b_max {
        for a in 0..=a_max {
            if let Some(value) = net.get(a, b) {
                println!("{a} {b} {value:x}");
            } else {
                println!("{a} {b} unresolved");
            }
        }
    }
    Ok(())
}
