//! Bounded S4 basis and field-operation report for summation-gb.
use crate::cryptanalysis::f4_fp::split_domain_fiber::{basis, Operations};
use clap::Args;
use serde_json::{json, Value};

#[derive(Args, Debug, Clone)]
pub struct SummationGbArgs {
    /// Prime modulus with 3 < p < 2^32.
    #[arg(long)]
    p: u64,
    /// Coefficient a of y² = x³ + ax + b.
    #[arg(long, default_value_t = 1)]
    a: u64,
    /// Coefficient b of y² = x³ + ax + b.
    #[arg(long, default_value_t = 1)]
    b: u64,
    /// Fixed fourth coordinate t in S4(x,y,z,t).
    #[arg(long)]
    target_x: u64,
    /// Shared domain of 1 to 161 distinct elements. Repeat or separate with commas.
    #[arg(long, value_delimiter = ',', required = true, num_args = 1..)]
    domain: Vec<u64>,
}

fn counts(ops: Operations) -> Value {
    json!({
        "additions": ops.additions, "subtractions": ops.subtractions,
        "multiplications": ops.multiplications, "inversions": ops.inversions,
    })
}

pub fn run(args: &SummationGbArgs) -> Result<Value, String> {
    let result = basis(args.p, args.a, args.b, args.target_x, &args.domain)?;
    let width = args.domain.len();
    Ok(json!({
        "schema_version": 1, "operation": "summation-gb", "status": "complete",
        "solver": "s4-fiber", "order": "lex", "variables":["x","y","z"],
        "p":args.p,"a":args.a,"b":args.b,"target_x":args.target_x,"domain":args.domain,
        "grid_cells":width.pow(3),"grid_evaluations":width*(width+1)*(width+2)/6,
        "points":result.points, "basis_count":result.basis.len(), "basis":result.basis,
        "field_operations":{"grid":counts(result.grid),"interpolation":counts(result.interpolation)},
    }))
}

pub fn display(report: &Value) {
    println!(
        "S4 over F_{}   lex x > y > z   {} points   {} basis polynomials",
        report["p"], report["points"], report["basis_count"]
    );
    println!(
        "{} evaluations for {} grid cells",
        report["grid_evaluations"], report["grid_cells"]
    );
    for stage in ["grid", "interpolation"] {
        let ops = &report["field_operations"][stage];
        println!(
            "{stage}   add {}   sub {}   mul {}   inv {}",
            ops["additions"], ops["subtractions"], ops["multiplications"], ops["inversions"]
        );
    }
    println!("Use --json for the full basis as [[x_exp,y_exp,z_exp],coefficient] terms.");
}
