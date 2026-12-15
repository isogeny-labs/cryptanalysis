use cryptanalysis_suite::cryptanalysis::cheon_selector::run_selector_study;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.len() != 5 || args[1] != "--input" || args[3] != "--output" {
        return Err("usage: cheon-selector-replay --input INPUT --output OUTPUT".into());
    }
    run_selector_study(&args[2], &args[4])
}