//! Lower a bounded multiplicative scalar node to the integer quadratic-phase
//! request consumed by an auxiliary-prime summation backend.
mod node;
#[allow(
    dead_code,
    reason = "the sibling reference also uses the elementary and quadratic controls"
)]
#[path = "../zhang_reference/precision.rs"]
mod precision;

fn main() -> Result<(), &'static str> {
    let (request, expected) = node::fixture()?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--request"] {
        println!("{}", request.request_json());
        return Ok(());
    }
    if !args.is_empty() {
        return Err("usage: zhang_query [--request]");
    }
    let residue = request.certified_residue()?;
    if residue != expected || request.replay()? != expected {
        return Err("lowered scalar node disagrees with direct field products");
    }
    println!(
        "Certified Gaussian scalar node matched direct field evaluation modulo {}",
        request.prime()
    );
    Ok(())
}
