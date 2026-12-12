//! Frozen-fixture successor driver for projective Stern and pivot-reuse PQND.
//! Decoder APIs receive only public vectors; private witnesses remain here.

use clap::{Parser, Subcommand};
use cryptanalysis_suite::cryptanalysis::frobenius_stickelberger_decoder::{
    CaseWitness, Circuit, Cost, DecodeOutcome, DecoderInput, NEXT_STUDY_ID, PrivateBundle,
    PublicCase, SeedManifest, decode_stream_id, derive_next_seed, derive_seed, exhaustive_decode,
    generate_fixtures, next_stream_id, pqnd_decode, pqnd_gray_fresh_decode,
    pqnd_pivot_reuse_decode, projective_stern_decode, rank_rows, relation_row_coefficients,
    relation_row_support, verify_circuit,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const MODULE_SOURCE: &str = include_str!("../cryptanalysis/frobenius_stickelberger_decoder.rs");
const CLI_SOURCE: &str = include_str!("lane5_pqnd_next.rs");
const DECODERS: [&str; 5] = [
    "exhaustive",
    "pqnd",
    "pqnd_gray_fresh",
    "pqnd_pivot_reuse",
    "projective_stern",
];

#[derive(Parser)]
#[command(
    name = "lane5-pqnd-next",
    about = "Frozen lane-5 successor discriminator"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Derive and freeze every successor schedule seed before decoding.
    Freeze {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        fixtures: PathBuf,
        #[arg(long)]
        out_dir: PathBuf,
    },
    /// Generate the pre-frozen larger-B holdout; call only after its gate passes.
    GenerateHoldout {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        out_dir: PathBuf,
    },
    /// Run paired decoders and exact representative replays.
    Run {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        panel_dir: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        parent_results: Option<PathBuf>,
        /// all, stern, reuse, or none (controls only).
        #[arg(long, default_value = "all")]
        candidates: String,
    },
}

#[derive(Clone, Debug, Deserialize)]
struct ParentPins {
    master_seed_hex: String,
    files: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
struct HoldoutConfig {
    master_seed_hex: String,
    cells: Vec<cryptanalysis_suite::cryptanalysis::frobenius_stickelberger_decoder::CellConfig>,
    replicate_ids: Vec<String>,
    target_ids: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct NextManifest {
    study_id: String,
    parent: ParentPins,
    holdout: HoldoutConfig,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct NextDerivedSeeds {
    study_id: String,
    master_seed_hex: String,
    seeds: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct FreezeReceipt {
    schema: String,
    study_id: String,
    source_commit: String,
    master_seed_hex: String,
    files: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TargetResult {
    target_id: String,
    exhaustive: DecodeOutcome,
    pqnd: DecodeOutcome,
    pqnd_gray_fresh: Option<DecodeOutcome>,
    pqnd_pivot_reuse: Option<DecodeOutcome>,
    projective_stern: Option<DecodeOutcome>,
    decoder_outputs_match: bool,
    private_witness_match: bool,
    all_witnesses_valid: bool,
    jet_group_witness_valid: Option<bool>,
    parent_pqnd_field_count_match: Option<bool>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CaseResult {
    case_id: String,
    cell_id: String,
    replicate: String,
    arm: String,
    k: usize,
    b: usize,
    targets: Vec<TargetResult>,
    planted_rank: u64,
    decoder_ranks: BTreeMap<String, u64>,
    rank_preserved: bool,
    fixture_rejections: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CellSummary {
    cell_id: String,
    arm: String,
    decoder: String,
    k: usize,
    b: usize,
    cases: usize,
    targets: usize,
    cost: Cost,
    field_ops: u64,
    unit_work: u64,
    pooled_a_to_pqnd: f64,
    pooled_w_to_pqnd: f64,
    minimum_case_w_to_pqnd: f64,
    median_case_w_to_pqnd: f64,
    maximum_case_w_to_pqnd: f64,
    information_sets: u64,
    peak_list_entries: u64,
    peak_list_bytes: u64,
    peak_rref_field_elements: u64,
    peak_auxiliary_bytes: u64,
    stern_zero_key_pairs: u64,
    stern_fallbacks: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ReplayResult {
    case_id: String,
    target_id: String,
    decoder: String,
    exact_outcome_match: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct RunReceipt {
    schema: String,
    study_id: String,
    source_commit: String,
    source_matches_freeze: bool,
    input_hashes_match_freeze: bool,
    module_sha256: String,
    cli_sha256: String,
    fixtures_sha256: String,
    derived_seeds_sha256: String,
    cases: Vec<CaseResult>,
    summaries: Vec<CellSummary>,
    replays: Vec<ReplayResult>,
    holdout_gate: BTreeMap<String, bool>,
    all_decoder_outputs_match: bool,
    all_private_witnesses_match: bool,
    all_witnesses_valid: bool,
    all_group_witnesses_valid: bool,
    all_ranks_preserved: bool,
    all_parent_pqnd_field_counts_match: Option<bool>,
    all_replays_pass: bool,
}

fn sha256_bytes(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn sha256_file(path: &Path) -> Result<String, Box<dyn Error>> {
    Ok(sha256_bytes(&fs::read(path)?))
}

fn write_json(path: &Path, value: &impl Serialize, pretty: bool) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut bytes = if pretty {
        serde_json::to_vec_pretty(value)?
    } else {
        serde_json::to_vec(value)?
    };
    bytes.push(b'\n');
    fs::write(path, bytes)?;
    Ok(())
}

fn source_commit() -> String {
    Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .map(|text| text.trim().to_string())
        .unwrap_or_else(|| "unknown".into())
}

fn read_manifest(path: &Path) -> Result<NextManifest, Box<dyn Error>> {
    let manifest: NextManifest = serde_json::from_slice(&fs::read(path)?)?;
    if manifest.study_id != NEXT_STUDY_ID {
        return Err("successor study ID mismatch".into());
    }
    Ok(manifest)
}

fn freeze_panel(
    config: &Path,
    fixtures: &Path,
    out_dir: &Path,
    master_seed_hex: &str,
) -> Result<(), Box<dyn Error>> {
    let private: PrivateBundle = serde_json::from_slice(&fs::read(fixtures)?)?;
    let master: [u8; 32] = hex::decode(master_seed_hex)?
        .try_into()
        .map_err(|_| "master seed must be 32 bytes")?;
    let mut seeds = BTreeMap::new();
    for case in &private.public.cases {
        for target_index in 0..case.targets.len() {
            let target = format!("t{target_index:02}");
            for phase in ["pqnd-gray-schedule", "stern-schedule"] {
                let id = next_stream_id(&case.cell_id, &case.replicate, &target, &case.arm, phase);
                let seed = derive_next_seed(&master, &id);
                if seeds.insert(id.clone(), hex::encode(seed)).is_some() {
                    return Err(format!("duplicate successor stream {id}").into());
                }
            }
        }
    }
    fs::create_dir_all(out_dir)?;
    let derived = NextDerivedSeeds {
        study_id: NEXT_STUDY_ID.into(),
        master_seed_hex: master_seed_hex.into(),
        seeds,
    };
    let derived_path = out_dir.join("derived_seeds.json");
    write_json(&derived_path, &derived, false)?;
    let private_path = out_dir.join("fixtures_private.json");
    if fixtures != private_path {
        fs::copy(fixtures, &private_path)?;
    }
    let public_path = out_dir.join("fixtures_public.json");
    write_json(&public_path, &private.public, false)?;

    let mut files = BTreeMap::new();
    for (name, path) in [
        ("fixtures_private.json", private_path.as_path()),
        ("fixtures_public.json", public_path.as_path()),
        ("derived_seeds.json", derived_path.as_path()),
        ("SEED_MANIFEST.json", config),
        (
            "PROTOCOL.md",
            Path::new("../research/prime_field_relation_next_20261211/pqnd/PROTOCOL.md"),
        ),
        (
            "PREDICTIONS.md",
            Path::new("../research/prime_field_relation_next_20261211/pqnd/PREDICTIONS.md"),
        ),
        (
            "AMENDMENT-20261211.md",
            Path::new("../research/prime_field_relation_next_20261211/pqnd/AMENDMENT-20261211.md"),
        ),
        (
            "ENVIRONMENT.json",
            Path::new("../research/prime_field_relation_next_20261211/pqnd/ENVIRONMENT.json"),
        ),
        (
            "module",
            Path::new("src/cryptanalysis/frobenius_stickelberger_decoder.rs"),
        ),
        ("cli", Path::new("src/bin/lane5_pqnd_next.rs")),
        ("mod", Path::new("src/cryptanalysis/mod.rs")),
        ("lock", Path::new("Cargo.lock")),
    ] {
        files.insert(name.into(), sha256_file(path)?);
    }
    let receipt = FreezeReceipt {
        schema: "pfrs-lane5-next-freeze/v1".into(),
        study_id: NEXT_STUDY_ID.into(),
        source_commit: source_commit(),
        master_seed_hex: master_seed_hex.into(),
        files,
    };
    write_json(&out_dir.join("FREEZE.json"), &receipt, true)?;
    println!("froze {} successor seeds", derived.seeds.len());
    Ok(())
}

fn generate_holdout(config: &Path, out_dir: &Path) -> Result<(), Box<dyn Error>> {
    let manifest = read_manifest(config)?;
    let holdout = &manifest.holdout;
    let fixture_manifest = SeedManifest {
        study_id: cryptanalysis_suite::cryptanalysis::frobenius_stickelberger_decoder::STUDY_ID
            .into(),
        master_seed_hex: holdout.master_seed_hex.clone(),
        cells: holdout.cells.clone(),
        replicate_ids: holdout.replicate_ids.clone(),
        target_ids: holdout.target_ids.clone(),
    };
    let (private, parent_seeds) = generate_fixtures(&fixture_manifest);
    fs::create_dir_all(out_dir)?;
    let fixtures = out_dir.join("fixtures_private.json");
    write_json(&fixtures, &private, false)?;
    write_json(
        &out_dir.join("fixtures_public.json"),
        &private.public,
        false,
    )?;
    write_json(
        &out_dir.join("parent_derived_seeds.json"),
        &parent_seeds,
        false,
    )?;
    freeze_panel(config, &fixtures, out_dir, &holdout.master_seed_hex)?;
    println!(
        "generated {} fresh holdout cases",
        private.public.cases.len()
    );
    Ok(())
}

fn selected_decoders(candidates: &str) -> Result<Vec<&'static str>, Box<dyn Error>> {
    match candidates {
        "all" => Ok(DECODERS.to_vec()),
        "stern" => Ok(vec!["exhaustive", "pqnd", "projective_stern"]),
        "reuse" => Ok(vec!["exhaustive", "pqnd", "pqnd_pivot_reuse"]),
        "none" => Ok(vec!["exhaustive", "pqnd"]),
        _ => Err("candidates must be all, stern, reuse, or none".into()),
    }
}

fn decode(
    decoder: &str,
    input: &DecoderInput<'_>,
    case: &PublicCase,
    target_id: &str,
    master: &[u8; 32],
) -> DecodeOutcome {
    match decoder {
        "exhaustive" => exhaustive_decode(input),
        "pqnd" => {
            let id = decode_stream_id(&case.cell_id, &case.replicate, target_id, &case.arm);
            pqnd_decode(input, derive_seed(master, &id))
        }
        "pqnd_gray_fresh" | "pqnd_pivot_reuse" => {
            let id = next_stream_id(
                &case.cell_id,
                &case.replicate,
                target_id,
                &case.arm,
                "pqnd-gray-schedule",
            );
            let seed = derive_next_seed(master, &id);
            if decoder == "pqnd_gray_fresh" {
                pqnd_gray_fresh_decode(input, seed)
            } else {
                pqnd_pivot_reuse_decode(input, seed)
            }
        }
        "projective_stern" => {
            let id = next_stream_id(
                &case.cell_id,
                &case.replicate,
                target_id,
                &case.arm,
                "stern-schedule",
            );
            projective_stern_decode(input, derive_next_seed(master, &id))
        }
        _ => panic!("unknown decoder {decoder}"),
    }
}

fn outcome<'a>(target: &'a TargetResult, decoder: &str) -> Option<&'a DecodeOutcome> {
    match decoder {
        "exhaustive" => Some(&target.exhaustive),
        "pqnd" => Some(&target.pqnd),
        "pqnd_gray_fresh" => target.pqnd_gray_fresh.as_ref(),
        "pqnd_pivot_reuse" => target.pqnd_pivot_reuse.as_ref(),
        "projective_stern" => target.projective_stern.as_ref(),
        _ => None,
    }
}

fn sum_cost<'a>(outcomes: impl Iterator<Item = &'a DecodeOutcome>) -> Cost {
    let mut total = Cost::default();
    for item in outcomes {
        total.accumulate(&item.cost);
    }
    total
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(f64::total_cmp);
    if values.len() % 2 == 0 {
        (values[values.len() / 2 - 1] + values[values.len() / 2]) / 2.0
    } else {
        values[values.len() / 2]
    }
}

fn summarize(cases: &[CaseResult], decoders: &[&str]) -> Vec<CellSummary> {
    let mut keys: Vec<(String, String)> = cases
        .iter()
        .map(|case| (case.cell_id.clone(), case.arm.clone()))
        .collect();
    keys.sort();
    keys.dedup();
    let mut summaries = Vec::new();
    for (cell_id, arm) in keys {
        let selected: Vec<&CaseResult> = cases
            .iter()
            .filter(|case| case.cell_id == cell_id && case.arm == arm)
            .collect();
        let pqnd = sum_cost(
            selected
                .iter()
                .flat_map(|case| case.targets.iter().map(|target| &target.pqnd)),
        );
        for &decoder in decoders {
            let cost = sum_cost(selected.iter().flat_map(|case| {
                case.targets
                    .iter()
                    .filter_map(move |target| outcome(target, decoder))
            }));
            let mut case_ratios: Vec<f64> = selected
                .iter()
                .map(|case| {
                    let candidate = sum_cost(
                        case.targets
                            .iter()
                            .filter_map(|target| outcome(target, decoder)),
                    );
                    let baseline = sum_cost(case.targets.iter().map(|target| &target.pqnd));
                    candidate.unit_work() as f64 / baseline.unit_work() as f64
                })
                .collect();
            let first = selected[0];
            let outcomes: Vec<&DecodeOutcome> = selected
                .iter()
                .flat_map(|case| case.targets.iter())
                .filter_map(|target| outcome(target, decoder))
                .collect();
            summaries.push(CellSummary {
                cell_id: cell_id.clone(),
                arm: arm.clone(),
                decoder: decoder.into(),
                k: first.k,
                b: first.b,
                cases: selected.len(),
                targets: outcomes.len(),
                field_ops: cost.charged_ops(),
                unit_work: cost.unit_work(),
                pooled_a_to_pqnd: cost.charged_ops() as f64 / pqnd.charged_ops() as f64,
                pooled_w_to_pqnd: cost.unit_work() as f64 / pqnd.unit_work() as f64,
                minimum_case_w_to_pqnd: case_ratios.iter().copied().fold(f64::INFINITY, f64::min),
                median_case_w_to_pqnd: median(&mut case_ratios),
                maximum_case_w_to_pqnd: case_ratios
                    .iter()
                    .copied()
                    .fold(f64::NEG_INFINITY, f64::max),
                information_sets: outcomes
                    .iter()
                    .map(|item| item.information_sets_visited)
                    .sum(),
                peak_list_entries: outcomes
                    .iter()
                    .map(|item| item.peak_list_entries)
                    .max()
                    .unwrap_or(0),
                peak_list_bytes: outcomes
                    .iter()
                    .map(|item| item.peak_list_bytes)
                    .max()
                    .unwrap_or(0),
                peak_rref_field_elements: outcomes
                    .iter()
                    .map(|item| item.peak_rref_field_elements)
                    .max()
                    .unwrap_or(0),
                peak_auxiliary_bytes: outcomes
                    .iter()
                    .map(|item| item.peak_auxiliary_bytes)
                    .max()
                    .unwrap_or(0),
                stern_zero_key_pairs: outcomes.iter().map(|item| item.stern_zero_key_pairs).sum(),
                stern_fallbacks: outcomes
                    .iter()
                    .filter(|item| item.stern_fallback_used)
                    .count() as u64,
                cost,
            });
        }
    }
    summaries
}

fn group_witness_valid(
    case: &PublicCase,
    witness: &CaseWitness,
    target_index: usize,
    circuit: &Option<Circuit>,
    p: u64,
) -> Option<bool> {
    use cryptanalysis_suite::cryptanalysis::frobenius_stickelberger_decoder::point_add;
    let circuit = circuit.as_ref()?;
    let points = witness.base_points.as_ref()?;
    let target = witness.target_points.as_ref()?[target_index];
    let sum = circuit.support.iter().fold(None, |acc, &index| {
        point_add(p, 0, acc, Some(points[index]))
    });
    Some(sum == Some(target) && case.arm == "jet")
}

fn legacy_pqnd_matches(current: &DecodeOutcome, parent: &DecodeOutcome) -> bool {
    current.circuit == parent.circuit
        && current.cost.charged_ops() == parent.cost.charged_ops()
        && current.cost.candidate_solves == parent.cost.candidate_solves
        && current.cost.subset_unrank_steps == parent.cost.subset_unrank_steps
        && current.cost.degenerate_solves == parent.cost.degenerate_solves
        && current.cost.schedule_gcd_steps == parent.cost.schedule_gcd_steps
        && current.information_sets_visited == parent.information_sets_visited
        && current.schedule_start == parent.schedule_start
        && current.schedule_stride == parent.schedule_stride
}

#[allow(clippy::too_many_lines)]
fn run(
    config: &Path,
    panel_dir: &Path,
    out: &Path,
    parent_results: Option<&Path>,
    candidates: &str,
) -> Result<(), Box<dyn Error>> {
    let manifest = read_manifest(config)?;
    let decoders = selected_decoders(candidates)?;
    let fixtures_path = panel_dir.join("fixtures_private.json");
    let derived_path = panel_dir.join("derived_seeds.json");
    let freeze_path = panel_dir.join("FREEZE.json");
    let private: PrivateBundle = serde_json::from_slice(&fs::read(&fixtures_path)?)?;
    let derived: NextDerivedSeeds = serde_json::from_slice(&fs::read(&derived_path)?)?;
    let freeze: FreezeReceipt = serde_json::from_slice(&fs::read(&freeze_path)?)?;
    let master: [u8; 32] = hex::decode(&derived.master_seed_hex)?
        .try_into()
        .map_err(|_| "master seed must be 32 bytes")?;
    if derived.master_seed_hex != freeze.master_seed_hex {
        return Err("freeze/master mismatch".into());
    }
    let module_hash = sha256_bytes(MODULE_SOURCE.as_bytes());
    let cli_hash = sha256_bytes(CLI_SOURCE.as_bytes());
    let fixtures_hash = sha256_file(&fixtures_path)?;
    let derived_hash = sha256_file(&derived_path)?;
    let source_matches = freeze.files.get("module") == Some(&module_hash)
        && freeze.files.get("cli") == Some(&cli_hash)
        && freeze.files.get("mod") == Some(&sha256_file(Path::new("src/cryptanalysis/mod.rs"))?)
        && freeze.files.get("lock") == Some(&sha256_file(Path::new("Cargo.lock"))?);
    let input_matches = freeze.files.get("fixtures_private.json") == Some(&fixtures_hash)
        && freeze.files.get("fixtures_public.json")
            == Some(&sha256_file(&panel_dir.join("fixtures_public.json"))?)
        && freeze.files.get("derived_seeds.json") == Some(&derived_hash)
        && freeze.files.get("SEED_MANIFEST.json") == Some(&sha256_file(config)?)
        && freeze.files.get("PROTOCOL.md")
            == Some(&sha256_file(Path::new(
                "../research/prime_field_relation_next_20261211/pqnd/PROTOCOL.md",
            ))?)
        && freeze.files.get("PREDICTIONS.md")
            == Some(&sha256_file(Path::new(
                "../research/prime_field_relation_next_20261211/pqnd/PREDICTIONS.md",
            ))?)
        && freeze.files.get("AMENDMENT-20261211.md")
            == Some(&sha256_file(Path::new(
                "../research/prime_field_relation_next_20261211/pqnd/AMENDMENT-20261211.md",
            ))?)
        && freeze.files.get("ENVIRONMENT.json")
            == Some(&sha256_file(Path::new(
                "../research/prime_field_relation_next_20261211/pqnd/ENVIRONMENT.json",
            ))?);
    if !source_matches || !input_matches {
        return Err("source or frozen input hash mismatch; refusing measured decode".into());
    }
    for case in &private.public.cases {
        for target_index in 0..case.targets.len() {
            let target = format!("t{target_index:02}");
            for phase in ["pqnd-gray-schedule", "stern-schedule"] {
                let id = next_stream_id(&case.cell_id, &case.replicate, &target, &case.arm, phase);
                let expected = derive_next_seed(&master, &id);
                if derived.seeds.get(&id) != Some(&hex::encode(expected)) {
                    return Err(format!("derived successor seed mismatch: {id}").into());
                }
            }
        }
    }

    let parent: Option<serde_json::Value> = match parent_results {
        Some(path) => {
            if sha256_file(path)?
                != *manifest
                    .parent
                    .files
                    .get("results.json")
                    .ok_or("missing parent results pin")?
            {
                return Err("parent results hash mismatch".into());
            }
            Some(serde_json::from_slice(&fs::read(path)?)?)
        }
        None => None,
    };
    let parent_cases: BTreeMap<String, &serde_json::Value> = parent
        .as_ref()
        .and_then(|value| value.get("cases"))
        .and_then(serde_json::Value::as_array)
        .map(|cases| {
            cases
                .iter()
                .filter_map(|case| {
                    case.get("case_id")
                        .and_then(serde_json::Value::as_str)
                        .map(|id| (id.to_string(), case))
                })
                .collect()
        })
        .unwrap_or_default();

    let mut case_results = Vec::new();
    for case in &private.public.cases {
        let witness = private
            .witnesses
            .iter()
            .find(|witness| witness.case_id == case.case_id)
            .ok_or("missing evaluator witness")?;
        let mut target_results = Vec::new();
        for (target_index, target) in case.targets.iter().enumerate() {
            let target_id = format!("t{target_index:02}");
            let input = DecoderInput {
                p: private.public.p,
                k: case.k,
                base: &case.base,
                target,
            };
            let exhaustive = decode("exhaustive", &input, case, &target_id, &master);
            let pqnd = decode("pqnd", &input, case, &target_id, &master);
            let gray = decoders
                .contains(&"pqnd_gray_fresh")
                .then(|| decode("pqnd_gray_fresh", &input, case, &target_id, &master));
            let reuse = decoders
                .contains(&"pqnd_pivot_reuse")
                .then(|| decode("pqnd_pivot_reuse", &input, case, &target_id, &master));
            let stern = decoders
                .contains(&"projective_stern")
                .then(|| decode("projective_stern", &input, case, &target_id, &master));
            let expected = exhaustive.circuit.clone();
            let all_outcomes: Vec<&DecodeOutcome> = [&exhaustive, &pqnd]
                .into_iter()
                .chain(gray.iter())
                .chain(reuse.iter())
                .chain(stern.iter())
                .collect();
            let outputs = all_outcomes.iter().all(|item| item.circuit == expected);
            let private_match = all_outcomes.iter().all(|item| {
                item.circuit.as_ref().is_some_and(|circuit| {
                    circuit.support == witness.supports[target_index]
                        && circuit.coefficients == witness.coefficients[target_index]
                })
            });
            let witnesses_valid = all_outcomes.iter().all(|item| {
                item.circuit.as_ref().is_some_and(|circuit| {
                    verify_circuit(&case.base, target, circuit, private.public.p)
                })
            });
            let group_valid = if case.arm == "jet" {
                let mut valid = true;
                for item in &all_outcomes {
                    valid &= group_witness_valid(
                        case,
                        witness,
                        target_index,
                        &item.circuit,
                        private.public.p,
                    ) == Some(true);
                }
                Some(valid)
            } else {
                None
            };
            let parent_match = parent_cases.get(&case.case_id).map(|parent_case| {
                let parent_target = parent_case
                    .get("targets")
                    .and_then(serde_json::Value::as_array)
                    .and_then(|targets| targets.get(target_index))
                    .and_then(|target| target.get("pqnd"))
                    .expect("parent target");
                let parent_outcome: DecodeOutcome =
                    serde_json::from_value(parent_target.clone()).expect("parent outcome");
                legacy_pqnd_matches(&pqnd, &parent_outcome)
            });
            target_results.push(TargetResult {
                target_id,
                exhaustive,
                pqnd,
                pqnd_gray_fresh: gray,
                pqnd_pivot_reuse: reuse,
                projective_stern: stern,
                decoder_outputs_match: outputs,
                private_witness_match: private_match,
                all_witnesses_valid: witnesses_valid,
                jet_group_witness_valid: group_valid,
                parent_pqnd_field_count_match: parent_match,
            });
        }
        let rank_modulus = if case.arm == "jet" {
            private.public.group_order
        } else {
            private.public.p
        };
        let mut ranks = BTreeMap::new();
        for &decoder in &decoders {
            let rows: Vec<Vec<u64>> = target_results
                .iter()
                .map(|target| {
                    let Some(circuit) =
                        outcome(target, decoder).and_then(|item| item.circuit.as_ref())
                    else {
                        return vec![0; case.b];
                    };
                    if case.arm == "jet" {
                        relation_row_support(case.b, &circuit.support, rank_modulus)
                    } else {
                        relation_row_coefficients(case.b, &circuit.support, &circuit.coefficients)
                    }
                })
                .collect();
            ranks.insert(decoder.into(), rank_rows(&rows, rank_modulus));
        }
        let rank_preserved = ranks.values().all(|&rank| rank == witness.planted_rank);
        case_results.push(CaseResult {
            case_id: case.case_id.clone(),
            cell_id: case.cell_id.clone(),
            replicate: case.replicate.clone(),
            arm: case.arm.clone(),
            k: case.k,
            b: case.b,
            targets: target_results,
            planted_rank: witness.planted_rank,
            decoder_ranks: ranks,
            rank_preserved,
            fixture_rejections: case.rejections.len(),
        });
    }

    let mut replays = Vec::new();
    let mut replay_keys = Vec::new();
    for case in &case_results {
        let key = (case.k, case.arm.clone());
        if replay_keys.contains(&key) {
            continue;
        }
        replay_keys.push(key);
        let public_case = private
            .public
            .cases
            .iter()
            .find(|candidate| candidate.case_id == case.case_id)
            .ok_or("missing replay case")?;
        let input = DecoderInput {
            p: private.public.p,
            k: case.k,
            base: &public_case.base,
            target: &public_case.targets[0],
        };
        for &decoder in &decoders {
            let replay = decode(decoder, &input, public_case, "t00", &master);
            replays.push(ReplayResult {
                case_id: case.case_id.clone(),
                target_id: "t00".into(),
                decoder: decoder.into(),
                exact_outcome_match: outcome(&case.targets[0], decoder) == Some(&replay),
            });
        }
    }

    let summaries = summarize(&case_results, &decoders);
    let all_correct = case_results.iter().all(|case| {
        case.targets.iter().all(|target| {
            target.decoder_outputs_match
                && target.private_witness_match
                && target.all_witnesses_valid
        })
    });
    let mut holdout_gate = BTreeMap::new();
    for candidate in ["pqnd_pivot_reuse", "projective_stern"] {
        if !decoders.contains(&candidate) {
            continue;
        }
        let mut qualifies = all_correct;
        for k in [2usize, 3, 4] {
            let Some(max_b) = case_results
                .iter()
                .filter(|case| case.k == k)
                .map(|case| case.b)
                .max()
            else {
                continue;
            };
            for arm in ["jet", "random"] {
                qualifies &= summaries.iter().any(|summary| {
                    summary.decoder == candidate
                        && summary.k == k
                        && summary.b == max_b
                        && summary.arm == arm
                        && summary.pooled_w_to_pqnd < 1.0
                });
            }
        }
        holdout_gate.insert(candidate.into(), qualifies);
    }
    let all_parent_matches = parent_results.map(|_| {
        case_results.iter().all(|case| {
            case.targets
                .iter()
                .all(|target| target.parent_pqnd_field_count_match == Some(true))
        })
    });
    let receipt = RunReceipt {
        schema: "pfrs-lane5-next-results/v1".into(),
        study_id: NEXT_STUDY_ID.into(),
        source_commit: source_commit(),
        source_matches_freeze: source_matches,
        input_hashes_match_freeze: input_matches,
        module_sha256: module_hash,
        cli_sha256: cli_hash,
        fixtures_sha256: fixtures_hash,
        derived_seeds_sha256: derived_hash,
        all_decoder_outputs_match: case_results.iter().all(|case| {
            case.targets
                .iter()
                .all(|target| target.decoder_outputs_match)
        }),
        all_private_witnesses_match: case_results.iter().all(|case| {
            case.targets
                .iter()
                .all(|target| target.private_witness_match)
        }),
        all_witnesses_valid: case_results
            .iter()
            .all(|case| case.targets.iter().all(|target| target.all_witnesses_valid)),
        all_group_witnesses_valid: case_results.iter().all(|case| {
            case.targets
                .iter()
                .all(|target| target.jet_group_witness_valid.unwrap_or(true))
        }),
        all_ranks_preserved: case_results.iter().all(|case| case.rank_preserved),
        all_parent_pqnd_field_counts_match: all_parent_matches,
        all_replays_pass: replays.iter().all(|replay| replay.exact_outcome_match),
        cases: case_results,
        summaries,
        replays,
        holdout_gate,
    };
    write_json(out, &receipt, false)?;
    for summary in &receipt.summaries {
        if summary.b
            == receipt
                .cases
                .iter()
                .filter(|case| case.k == summary.k)
                .map(|case| case.b)
                .max()
                .unwrap_or(0)
        {
            println!(
                "{} {} {}: A/PQND={:.6}, W/PQND={:.6}, W={}",
                summary.cell_id,
                summary.arm,
                summary.decoder,
                summary.pooled_a_to_pqnd,
                summary.pooled_w_to_pqnd,
                summary.unit_work
            );
        }
    }
    println!(
        "results: cases={}, correct={}, rank={}, parent={:?}, replay={}, gates={:?}",
        receipt.cases.len(),
        receipt.all_decoder_outputs_match && receipt.all_private_witnesses_match,
        receipt.all_ranks_preserved,
        receipt.all_parent_pqnd_field_counts_match,
        receipt.all_replays_pass,
        receipt.holdout_gate
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Freeze {
            config,
            fixtures,
            out_dir,
        } => {
            let manifest = read_manifest(&config)?;
            for (name, pin) in &manifest.parent.files {
                let path = fixtures
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .join(name);
                if path.exists() && sha256_file(&path)? != *pin {
                    return Err(format!("restored parent hash mismatch: {name}").into());
                }
            }
            freeze_panel(
                &config,
                &fixtures,
                &out_dir,
                &manifest.parent.master_seed_hex,
            )
        }
        Commands::GenerateHoldout { config, out_dir } => generate_holdout(&config, &out_dir),
        Commands::Run {
            config,
            panel_dir,
            out,
            parent_results,
            candidates,
        } => run(
            &config,
            &panel_dir,
            &out,
            parent_results.as_deref(),
            &candidates,
        ),
    }
}
