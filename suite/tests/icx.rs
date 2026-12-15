//! Integration tests for the `icx` binary: they run the actual executable
//! across the whole standardized-curve catalog, which is the completion
//! criterion for the engine ("you can run this against every curve").

use std::process::Command;

fn icx() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ca-icx"))
}

/// Parse the top-level JSON object printed by an `icx --json` invocation.
fn run_json(args: &[&str]) -> serde_json::Value {
    let out = icx().args(args).arg("--json").output().expect("run icx");
    assert!(
        out.status.success(),
        "icx {:?} exited with failure: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    serde_json::from_slice(&out.stdout)
        .unwrap_or_else(|e| panic!("icx {args:?} did not print valid JSON: {e}"))
}

#[test]
fn list_reports_every_family() {
    let v = run_json(&["list"]);
    assert_eq!(v["operation"], "list");
    let curves = v["curves"].as_array().expect("curves array");
    assert!(
        curves.len() >= 35,
        "catalog unexpectedly small: {}",
        curves.len()
    );
    // Every named field family is represented.
    let families: std::collections::HashSet<&str> =
        curves.iter().filter_map(|c| c["family"].as_str()).collect();
    for fam in ["prime", "binary", "koblitz"] {
        assert!(families.contains(fam), "family {fam} missing from listing");
    }
    // A provenance block records the dispatched field backend.
    assert!(v["software"]["field_backend"].is_string());
}

#[test]
fn inspect_verifies_every_catalog_curve() {
    // The load-bearing gate: run `icx inspect` on EVERY curve the catalog
    // lists, and require each to verify. This is what "run icx against every
    // standardized curve" means for the inspect front door.
    let list = run_json(&["list"]);
    let curves = list["curves"].as_array().unwrap().clone();
    assert!(!curves.is_empty());
    let mut checked = 0;
    for c in &curves {
        let name = c["name"].as_str().unwrap();
        let rep = run_json(&["inspect", name]);
        assert_eq!(
            rep["status"], "checks_passed",
            "curve {name} failed inspect"
        );
        assert_eq!(rep["verified"], true, "curve {name} not verified");
        checked += 1;
    }
    assert!(checked >= 35, "only {checked} curves checked");
}

#[test]
fn estimate_labels_prime_as_not_ic_relevant() {
    let v = run_json(&["estimate", "p256"]);
    assert_eq!(v["index_calculus"]["relevant"], false);
    // ~128-bit generic security.
    let sec = v["generic_attack"]["security_bits"].as_f64().unwrap();
    assert!((120.0..132.0).contains(&sec), "p256 security {sec}");
}

#[test]
fn estimate_labels_koblitz_as_ic_relevant() {
    let v = run_json(&["estimate", "sect163k1"]);
    assert_eq!(v["index_calculus"]["relevant"], true);
    assert_eq!(v["family"], "koblitz");
}

#[test]
fn xedni_audit_distinguishes_prime_and_binary_lift_domains() {
    let prime = run_json(&["xedni", "p256"]);
    assert_eq!(prime["operation"], "xedni");
    assert_eq!(prime["count"], 1);
    assert_eq!(prime["assessments"][0]["original_rational_lift"], true);
    assert_eq!(prime["assessments"][0]["minimum_global_field_degree"], 1);

    for (curve, family) in [("sect163r1", "binary"), ("sect163k1", "koblitz")] {
        let binary = run_json(&["xedni", curve]);
        assert_eq!(binary["assessments"][0]["family"], family);
        assert_eq!(binary["assessments"][0]["residue_degree"], 163);
        assert_eq!(binary["assessments"][0]["minimum_global_field_degree"], 163);
        assert_eq!(
            binary["assessments"][0]["evidence_status"],
            "primary-source-gated"
        );
    }
}

#[test]
fn xedni_koblitz_family_audit_preserves_each_extension_degree() {
    let report = run_json(&["xedni", "--family", "koblitz"]);
    let rows = report["assessments"].as_array().expect("assessments");
    assert!(!rows.is_empty());
    for row in rows {
        assert_eq!(row["family"], "koblitz");
        assert_eq!(row["minimum_global_field_degree"], row["residue_degree"]);
        assert_eq!(row["original_rational_lift"], false);
    }
}

#[test]
fn xedni_lift_cli_preserves_the_certified_affine_coset() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/xedni_lift_toy.json"
    );
    let v = run_json(&[
        "xedni-lift",
        "--input",
        fixture,
        "--radius",
        "1",
        "--max-candidates",
        "100",
    ]);
    assert_eq!(v["operation"], "xedni-lift");
    assert_eq!(v["result"]["exact_constraints_preserved"], true);
    assert_eq!(v["result"]["congruence_preserved"], true);
    assert_eq!(v["result"]["optimized_score"]["nonsingular"], true);
    assert!(
        v["result"]["optimized_score"]["discriminant_bits"]
            .as_u64()
            .unwrap()
            < v["result"]["baseline_score"]["discriminant_bits"]
                .as_u64()
                .unwrap()
    );
}

#[test]
fn xedni_lift_cli_supports_nine_point_general_cubic_mode() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/xedni_lift_nine_points.json"
    );
    let v = run_json(&[
        "xedni-lift",
        "--model",
        "plane-cubic",
        "--input",
        fixture,
        "--radius",
        "0",
        "--max-candidates",
        "1",
    ]);
    assert_eq!(v["operation"], "xedni-lift");
    assert_eq!(v["model"], "plane-cubic");
    assert_eq!(v["result"]["exact_constraints_preserved"], true);
    assert_eq!(v["result"]["congruence_preserved"], true);
    assert_eq!(v["result"]["discriminant_evaluated"], true);
    assert_eq!(v["result"]["optimized_score"]["nonsingular"], true);
    assert_eq!(v["result"]["optimized_score"]["discriminant"], "635904");
    assert_eq!(
        v["result"]["optimized_coefficients"],
        serde_json::json!(["1", "0", "0", "0", "0", "0", "-1", "-1", "0", "1"])
    );
}

#[test]
fn xedni_lift_cli_supports_jksst_projective_frame_mode() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/xedni_lift_jksst_p67.json"
    );
    let v = run_json(&[
        "xedni-lift",
        "--model",
        "jksst-plane-cubic",
        "--input",
        fixture,
        "--radius",
        "1",
        "--max-candidates",
        "32",
    ]);
    assert_eq!(v["operation"], "xedni-lift");
    assert_eq!(v["model"], "jksst-plane-cubic");
    assert_eq!(v["result"]["incidence_preserved"], true);
    assert_eq!(v["result"]["projective_congruence_preserved"], true);
    assert_eq!(v["result"]["discriminant_evaluated"], true);
    assert_eq!(v["result"]["optimized_score"]["nonsingular"], true);
    // On y^2 = x^3 - x + 1 mod 67, ord((0,1)) = 18, so 3G + 7G + 8G = O is collinear mod 67.
    assert!(!v["result"]["pre_lift_collinear_triples"]
        .as_array()
        .unwrap()
        .is_empty());
}

#[test]
fn xedni_solve_cli_recovers_non_collinear_discrete_log_and_reports_rho_gap() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/xedni_solve_p67_ord53.json"
    );
    let v = run_json(&["xedni-solve", "--input", fixture]);
    assert_eq!(v["operation"], "xedni-solve");
    assert_eq!(v["result"]["verified"], true);
    assert_eq!(v["result"]["recovered_discrete_log"], "29");
    assert!(
        v["result"]["non_collinear_relations_found"]
            .as_u64()
            .unwrap()
            >= 1
    );
    assert!(v["result"]["work_over_rho"].as_f64().unwrap() > 0.0);
}

#[test]
fn xedni_relations_cli_exports_certified_source_rows_and_recovers_coordinate_target() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/xedni_relations_p67.json"
    );
    let v = run_json(&["xedni-relations", "--input", fixture]);
    assert_eq!(v["operation"], "xedni-relations");
    assert_eq!(v["result"]["lifts_processed"], 2);
    assert_eq!(v["result"]["relation_rank"], 1);
    assert_eq!(v["result"]["verified"], true);
    assert_eq!(v["result"]["recovered_discrete_log"], "3");
    let rows = v["result"]["relations"].as_array().expect("relation rows");
    let target_row = rows
        .iter()
        .find(|row| row["scalars"] == serde_json::json!([1, -2, 1]))
        .expect("target-bearing relation");
    assert_eq!(target_row["generator_coefficient"], "50");
    assert_eq!(target_row["target_coefficient"], "1");
    assert_eq!(target_row["right_hand_side"], "3");
    assert_eq!(target_row["independent"], true);
    assert!(rows.iter().any(|row| row["duplicate"] == true));
}

#[test]
fn xedni_rank_control_cli_separates_availability_from_exact_relation_yield() {
    let fixture = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/xedni_rank_control.json"
    );
    let v = run_json(&["xedni-rank-control", "--input", fixture]);
    assert_eq!(v["operation"], "xedni-rank-control");
    let rows = v["result"]["rows"].as_array().expect("rank rows");
    assert_eq!(rows.len(), 4);
    let counts: Vec<u64> = rows
        .iter()
        .map(|row| row["integral_points_in_box"].as_u64().unwrap())
        .collect();
    assert_eq!(counts, [3, 6, 8, 11]);
    assert_eq!(rows[0]["rational_torsion_order"], 4);
    assert_eq!(rows[0]["selected_point_orders"], serde_json::json!([2, 2]));
    assert_eq!(rows[0]["certified_relations_found"], 0);
    assert!(rows[1]["non_collinear_relations_found"].as_u64().unwrap() > 0);
    let certificate = rows[1]["certified_relations"]
        .as_array()
        .unwrap()
        .iter()
        .find(|relation| relation["scalars"] == serde_json::json!([1, -2, 1]))
        .expect("known non-collinear rank-1 certificate");
    assert_eq!(certificate["is_collinear_alias"], false);
    assert_eq!(
        certificate["fixed_flex_scalars"],
        serde_json::json!([1, -2, 1])
    );
    assert_eq!(rows[2]["certified_relations_found"], 0);
    assert_eq!(rows[3]["certified_relations_found"], 0);
}

#[test]
fn aliases_resolve() {
    // NIST/SEC aliases must map to the canonical curve.
    for (alias, canonical) in [("nistp256", "p256"), ("k-163", "sect163k1")] {
        let v = run_json(&["inspect", alias]);
        assert_eq!(v["curve"]["name"], canonical, "alias {alias}");
    }
}

#[test]
fn unknown_curve_errors_cleanly() {
    let out = icx().args(["inspect", "no-such-curve"]).output().unwrap();
    assert!(!out.status.success());
}

#[test]
fn fes_cpu_backend_solves() {
    // The in-process CPU FES backend recovers the planted solution.
    let v = run_json(&[
        "fes",
        "--n",
        "16",
        "--m",
        "20",
        "--seed",
        "1",
        "--backend",
        "cpu",
    ]);
    assert_eq!(v["operation"], "fes");
    assert_eq!(v["backend"], "cpu");
    assert_eq!(
        v["planted_found"], true,
        "cpu FES missed the planted solution"
    );
}

#[test]
fn fes_worker_path_when_available() {
    // When a worker executable is provided (CI builds the host-emulation worker
    // and sets ICX_FES_WORKER; a GPU machine would point this at fes_cuda /
    // fes_metal), the binary drives it as a subprocess, re-verifies, and finds
    // the planted solution. Skipped where no worker is configured.
    let worker = match std::env::var("ICX_FES_WORKER") {
        Ok(w) if std::path::Path::new(&w).is_file() => w,
        _ => {
            eprintln!("no ICX_FES_WORKER configured; skipping worker-path test");
            return;
        }
    };
    let v = run_json(&[
        "fes",
        "--n",
        "18",
        "--m",
        "20",
        "--seed",
        "1",
        "--backend",
        "gpu",
    ]);
    assert_eq!(
        v["planted_found"], true,
        "worker FES missed the planted solution"
    );
    assert_ne!(v["backend"], "cpu", "expected the worker backend, got cpu");
    assert!(v["backend"].as_str().unwrap().contains(
        std::path::Path::new(&worker)
            .file_name()
            .unwrap()
            .to_str()
            .unwrap()
    ));
    // The worker's proposals must all verify (a worker can only propose).
    assert_eq!(v["verified"], v["solutions"]);
}

#[test]
fn run_koblitz_analogue_recovers_a_logarithm() {
    // `icx run` on a Koblitz curve executes a small same-family analogue and
    // must recover a verified logarithm, labelled as scaled.
    let v = run_json(&["run", "sect163k1", "--degree", "13", "--rho-runs", "0"]);
    assert_eq!(v["operation"], "run");
    assert_eq!(v["verified"], true, "koblitz analogue did not verify");
    assert_eq!(v["result"]["analogue"]["family"], "koblitz");
    assert_eq!(v["result"]["analogue"]["is_named_curve"], false);
    assert!(v["result"]["extrapolation_note"].is_string());
}

#[test]
fn run_prime_analogue_recovers_a_logarithm() {
    let v = run_json(&["run", "p256", "--bits", "14", "--rho-runs", "0"]);
    assert_eq!(v["verified"], true, "prime analogue did not verify");
    assert_eq!(v["result"]["ic_relevant"], false);
}

#[test]
fn char3_curves_are_present_and_verify() {
    // Characteristic-three coverage: the catalog carries verified F_3^m curves.
    let list = run_json(&["list", "--family", "char3"]);
    let curves = list["curves"].as_array().expect("curves");
    assert!(
        !curves.is_empty(),
        "no characteristic-three curves in catalog"
    );
    let name = curves[0]["name"].as_str().unwrap();
    let rep = run_json(&["inspect", name]);
    assert_eq!(
        rep["status"], "checks_passed",
        "char3 curve {name} failed inspect"
    );
    assert_eq!(rep["verified"], true);
    assert_eq!(rep["curve"]["family"], "char3");
    // Estimate works; the runnable pipeline is not available for char-3 yet.
    let est = run_json(&["estimate", name]);
    assert_eq!(est["family"], "char3");
}

#[test]
fn run_with_gray_code_fes_solver() {
    // The Gray-code FES solver plugs into the descent-algebraic oracle.
    let v = run_json(&[
        "run",
        "sect163k1",
        "--degree",
        "11",
        "--oracle",
        "descent-algebraic",
        "--solver",
        "fes-f2",
        "--rho-runs",
        "0",
    ]);
    assert_eq!(v["verified"], true, "FES-solved analogue did not verify");
}

#[test]
fn split_graph_cli_exposes_frozen_input_contract() {
    let help = icx().args(["split-graph", "--help"]).output().unwrap();
    assert!(help.status.success());
    let text = String::from_utf8_lossy(&help.stdout);
    for flag in ["--run-root", "--protocol", "--seed-manifest", "--output"] {
        assert!(text.contains(flag), "split-graph help lacks {flag}");
    }
    let missing = icx().arg("split-graph").output().unwrap();
    assert!(!missing.status.success());
}

#[test]
fn split_graph_fresh_and_verify_cli_expose_frozen_contracts() {
    let fresh = icx()
        .args(["split-graph-fresh", "--help"])
        .output()
        .unwrap();
    assert!(fresh.status.success());
    let fresh_text = String::from_utf8_lossy(&fresh.stdout);
    for flag in ["--protocol", "--seed-manifest", "--output"] {
        assert!(
            fresh_text.contains(flag),
            "split-graph-fresh help lacks {flag}"
        );
    }
    assert!(!icx()
        .arg("split-graph-fresh")
        .output()
        .unwrap()
        .status
        .success());

    let verify = icx()
        .args(["split-graph-verify", "--help"])
        .output()
        .unwrap();
    assert!(verify.status.success());
    let verify_text = String::from_utf8_lossy(&verify.stdout);
    for flag in ["--replay-protocol", "--output"] {
        assert!(
            verify_text.contains(flag),
            "split-graph-verify help lacks {flag}"
        );
    }
    assert!(!icx()
        .arg("split-graph-verify")
        .output()
        .unwrap()
        .status
        .success());
}

#[test]
fn cm19_complement_coordinates() {
    let report = run_json(&["cm19-complement"]);
    assert_eq!(report["f"], serde_json::json!([1, 3, 1, 1]));
    assert_eq!(report["fibres"].as_array().unwrap().len(), 11);
    assert_eq!(report["classes"].as_array().unwrap().len(), 121);
}

#[test]
fn cm19_prior_classes() {
    use std::collections::BTreeSet;
    let data = run_json(&["cm19-complement"]);
    let mut actual = BTreeSet::new();
    for row in data["classes"].as_array().unwrap() {
        let u = row[2].as_array().unwrap();
        let v = row[3].as_array().unwrap();
        let point = |i: usize| {
            row[i]
                .as_array()
                .map_or_else(|| "O".to_string(), |xy| format!("{}:{}", xy[0], xy[1]))
        };
        let coefficient =
            |a: &[serde_json::Value], i: usize| a.get(i).map_or(0, |x| x.as_u64().unwrap());
        let key = format!(
            "{},{},{},{},{},{},{},{}",
            u.len() - 1,
            u[0],
            coefficient(u, 1),
            coefficient(v, 0),
            coefficient(v, 1),
            point(4),
            point(5),
            row[8].as_str().unwrap()
        );
        assert!(actual.insert(key));
    }
    assert_eq!(actual.len(), 121);
    for row in include_str!("fixtures/cm19-classes.csv").lines().skip(1) {
        let fields: Vec<_> = row.split(',').collect();
        assert!(actual.remove(&fields[1..9].join(",")), "{row}");
    }
    assert!(actual.is_empty());
}
