#[path = "../../../suite/src/cryptanalysis/smaller_box.rs"]
mod smaller_box;

use smaller_box::{fixed_arity_balance, smaller_box_balance};

fn main() {
    println!("arity,candidate_num,candidate_den,original_num,original_den");
    for arity in 2..=10 {
        let candidate = smaller_box_balance(arity).unwrap().total_time;
        let original = fixed_arity_balance(arity).unwrap().total_time;
        println!(
            "{arity},{},{},{},{}",
            candidate.numerator, candidate.denominator, original.numerator, original.denominator
        );
    }
}
