use cryptanalysis_suite::cryptanalysis::cheon_lift::run_cheon_study;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() != 5 || args[1] != "--input" || args[3] != "--output" {
        return Err("usage: cheon-lifting-replay --input INPUT --output OUTPUT".into());
    }
    run_cheon_study(&args[2], &args[4])
}
