//! Exercise the Rust command used by both cryptanalysis and ca.
use serde_json::{json, Value};
use std::process::{Command, Output};

fn invoke(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ca-icx"))
        .arg("summation-gb")
        .args(args)
        .output()
        .unwrap()
}

fn report(args: &[&str]) -> Value {
    let out = invoke(args);
    assert!(out.status.success(), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

#[test]
fn full_basis_and_both_ledgers_match_the_rust_reference() {
    // crypto #7911, S4(x,y,z,1) for y² = x³ + x over F7 on {0,1}³.
    let args = [
        "--p",
        "7",
        "--b",
        "0",
        "--target-x",
        "1",
        "--domain",
        "0",
        "--domain",
        "1",
        "--json",
    ];
    let v = report(&args);
    assert_eq!(v["operation"], "summation-gb");
    assert_eq!(v["status"], "complete");
    assert!(v["software"].is_object());
    assert_eq!(v["order"], "lex");
    assert_eq!(v["points"], 4);
    assert_eq!(
        v["basis"],
        json!([
            [[[0, 0, 2], 1], [[0, 0, 1], 6]],
            [[[0, 2, 0], 1], [[0, 1, 0], 6]],
            [
                [[1, 0, 0], 1],
                [[0, 1, 1], 5],
                [[0, 1, 0], 1],
                [[0, 0, 1], 1],
                [[0, 0, 0], 6]
            ]
        ])
    );
    assert_eq!(
        v["field_operations"],
        json!({
            "grid":{"additions":15,"inversions":0,"multiplications":72,"subtractions":27},
            "interpolation":{"additions":144,"inversions":48,"multiplications":484,"subtractions":198}
        })
    );
    let out = invoke(&args[..args.len() - 1]);
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("lex x > y > z") && text.contains("interpolation"));
}

#[test]
fn dense_shared_domain_uses_unordered_triples() {
    let v = report(&[
        "--p",
        "23",
        "--target-x",
        "0",
        "--domain",
        "0,1,3,4,5,6,7,9,11,12,13,17,18,19",
        "--json",
    ]);
    assert_eq!(v["points"], 629);
    assert_eq!(v["basis"].as_array().unwrap().len(), 12);
    assert_eq!(v["grid_cells"], 2744);
    assert_eq!(v["grid_evaluations"], 560);
}

#[test]
fn empty_zero_set_is_success_and_invalid_domains_fail() {
    let empty = report(&["--p", "5", "--target-x", "1", "--domain", "0", "--json"]);
    assert_eq!(empty["points"], 0);
    assert_eq!(empty["basis"], json!([[[[0, 0, 0], 1]]]));
    let too_many = (0..101)
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(",");
    for (p, d) in [
        ("9", "0"),
        ("7", "0,0"),
        ("7", "7"),
        ("101", too_many.as_str()),
    ] {
        let out = invoke(&["--p", p, "--target-x", "0", "--domain", d, "--json"]);
        assert!(!out.status.success());
        let v: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(v["status"], "error");
        assert!(v.get("basis").is_none());
    }
}
