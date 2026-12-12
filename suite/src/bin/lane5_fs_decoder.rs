//! Frozen-fixture driver for research lane 5.  The decoder functions receive
//! only [`DecoderInput`]; private witnesses stay in this evaluator process.

use clap::{Parser, Subcommand};
use cryptanalysis_suite::cryptanalysis::frobenius_stickelberger_decoder::{
    decode_stream_id, derive_seed, exhaustive_decode, generate_fixtures, pqnd_decode, rank_rows,
    relation_row_coefficients, relation_row_support, verify_circuit, Circuit, Cost, DecodeOutcome,
    DecoderInput, PrivateBundle, PublicCase, SeedManifest, STUDY_ID,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const MODULE_SOURCE: &str = include_str!("../cryptanalysis/frobenius_stickelberger_decoder.rs");
const CLI_SOURCE: &str = include_str!("lane5_fs_decoder.rs");

#[derive(Parser)]
#[command(
    name = "lane5-fs-decoder",
    about = "Lane 5 pinned quotient nullspace decoder"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Generate and freeze paired fixtures and every derived seed.
    Freeze {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        out_dir: PathBuf,
    },
    /// Run exhaustive/PQND on frozen fixtures and replay representatives.
    Run {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        fixtures: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct FreezeReceipt {
    schema: String,
    study_id: String,
    source_commit: String,
    unix_seconds: u64,
    files: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct TargetResult {
    target_id: String,
    exhaustive: DecodeOutcome,
    pqnd: DecodeOutcome,
    decoder_outputs_match: bool,
    private_witness_match: bool,
    both_witnesses_valid: bool,
    jet_group_witness_valid: Option<bool>,
    charged_ratio: f64,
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
    exhaustive_rank: u64,
    pqnd_rank: u64,
    rank_preserved: bool,
    jet_target_attempts: Vec<u64>,
    random_base_attempts: u64,
    fixture_rejections: usize,
    exhaustive_ops: u64,
    pqnd_ops: u64,
    case_ratio: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CellSummary {
    cell_id: String,
    arm: String,
    k: usize,
    b: usize,
    cases: usize,
    targets: usize,
    exhaustive_ops: u64,
    pqnd_ops: u64,
    pooled_ratio: f64,
    minimum_case_ratio: f64,
    median_case_ratio: f64,
    maximum_case_ratio: f64,
    exhaustive_candidate_solves: u64,
    pqnd_candidate_solves: u64,
    exhaustive_subset_steps: u64,
    pqnd_subset_steps: u64,
    pqnd_degenerate_solves: u64,
    fixture_rejections: usize,
    all_outputs_match: bool,
    all_private_witnesses_match: bool,
    all_witnesses_valid: bool,
    all_group_witnesses_valid: bool,
    all_ranks_preserved: bool,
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
    manifest_sha256: String,
    fixtures_sha256: String,
    derived_seeds_sha256: String,
    cases: Vec<CaseResult>,
    summaries: Vec<CellSummary>,
    replays: Vec<ReplayResult>,
    all_decoder_outputs_match: bool,
    all_private_witnesses_match: bool,
    all_witnesses_valid: bool,
    all_group_witnesses_valid: bool,
    all_ranks_preserved: bool,
    all_replays_pass: bool,
}

fn sha256_bytes(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn sha256_file(path: &Path) -> Result<String, Box<dyn Error>> {
    Ok(sha256_bytes(&fs::read(path)?))
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    fs::write(path, bytes)?;
    Ok(())
}

fn write_json_compact(path: &Path, value: &impl Serialize) -> Result<(), Box<dyn Error>> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut bytes = serde_json::to_vec(value)?;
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

fn unix_seconds() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |duration| duration.as_secs())
}

fn freeze(config: &Path, out_dir: &Path) -> Result<(), Box<dyn Error>> {
    let manifest: SeedManifest = serde_json::from_slice(&fs::read(config)?)?;
    let (private, seeds) = generate_fixtures(&manifest);
    fs::create_dir_all(out_dir)?;
    let public_path = out_dir.join("fixtures_public.json");
    let private_path = out_dir.join("fixtures_private.json");
    let seeds_path = out_dir.join("derived_seeds.json");
    write_json_compact(&public_path, &private.public)?;
    write_json_compact(&private_path, &private)?;
    write_json_compact(&seeds_path, &seeds)?;

    let module_path = Path::new("src/cryptanalysis/frobenius_stickelberger_decoder.rs");
    let cli_path = Path::new("src/bin/lane5_fs_decoder.rs");
    let mod_path = Path::new("src/cryptanalysis/mod.rs");
    let lock_path = Path::new("Cargo.lock");
    let protocol_path = out_dir.join("PROTOCOL.md");
    let amendment_path = out_dir.join("AMENDMENT-20261210.md");
    let environment_path = out_dir.join("ENVIRONMENT.json");
    let mut files = BTreeMap::new();
    for (name, path) in [
        ("fixtures_public.json", public_path.as_path()),
        ("fixtures_private.json", private_path.as_path()),
        ("derived_seeds.json", seeds_path.as_path()),
        ("SEED_MANIFEST.json", config),
        ("PROTOCOL.md", protocol_path.as_path()),
        ("AMENDMENT-20261210.md", amendment_path.as_path()),
        ("ENVIRONMENT.json", environment_path.as_path()),
        (
            "suite/src/cryptanalysis/frobenius_stickelberger_decoder.rs",
            module_path,
        ),
        ("suite/src/bin/lane5_fs_decoder.rs", cli_path),
        ("suite/src/cryptanalysis/mod.rs", mod_path),
        ("suite/Cargo.lock", lock_path),
    ] {
        files.insert(name.to_string(), sha256_file(path)?);
    }
    let receipt = FreezeReceipt {
        schema: "pfrs-lane5-freeze/v1".into(),
        study_id: STUDY_ID.into(),
        source_commit: source_commit(),
        unix_seconds: unix_seconds(),
        files,
    };
    write_json(&out_dir.join("FREEZE.json"), &receipt)?;
    println!(
        "frozen {} cases ({} jet + {} random), p={}, N={}, seeds={}",
        private.public.cases.len(),
        private
            .public
            .cases
            .iter()
            .filter(|case| case.arm == "jet")
            .count(),
        private
            .public
            .cases
            .iter()
            .filter(|case| case.arm == "random")
            .count(),
        private.public.p,
        private.public.group_order,
        seeds.seeds.len()
    );
    Ok(())
}

fn sum_cost<'a>(outcomes: impl Iterator<Item = &'a DecodeOutcome>) -> Cost {
    let mut total = Cost::default();
    for outcome in outcomes {
        total.accumulate(&outcome.cost);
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

fn summarize(cases: &[CaseResult]) -> Vec<CellSummary> {
    let mut keys: Vec<(String, String)> = cases
        .iter()
        .map(|case| (case.cell_id.clone(), case.arm.clone()))
        .collect();
    keys.sort();
    keys.dedup();
    keys.into_iter()
        .map(|(cell_id, arm)| {
            let selected: Vec<&CaseResult> = cases
                .iter()
                .filter(|case| case.cell_id == cell_id && case.arm == arm)
                .collect();
            let exhaustive_ops = selected.iter().map(|case| case.exhaustive_ops).sum();
            let pqnd_ops = selected.iter().map(|case| case.pqnd_ops).sum();
            let exhaustive = sum_cost(
                selected
                    .iter()
                    .flat_map(|case| case.targets.iter().map(|target| &target.exhaustive)),
            );
            let pqnd = sum_cost(
                selected
                    .iter()
                    .flat_map(|case| case.targets.iter().map(|target| &target.pqnd)),
            );
            let mut ratios: Vec<f64> = selected.iter().map(|case| case.case_ratio).collect();
            let minimum_case_ratio = ratios.iter().copied().fold(f64::INFINITY, f64::min);
            let maximum_case_ratio = ratios.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let median_case_ratio = median(&mut ratios);
            let first = selected[0];
            CellSummary {
                cell_id,
                arm,
                k: first.k,
                b: first.b,
                cases: selected.len(),
                targets: selected.iter().map(|case| case.targets.len()).sum(),
                exhaustive_ops,
                pqnd_ops,
                pooled_ratio: pqnd_ops as f64 / exhaustive_ops as f64,
                minimum_case_ratio,
                median_case_ratio,
                maximum_case_ratio,
                exhaustive_candidate_solves: exhaustive.candidate_solves,
                pqnd_candidate_solves: pqnd.candidate_solves,
                exhaustive_subset_steps: exhaustive.subset_unrank_steps,
                pqnd_subset_steps: pqnd.subset_unrank_steps,
                pqnd_degenerate_solves: pqnd.degenerate_solves,
                fixture_rejections: selected.iter().map(|case| case.fixture_rejections).sum(),
                all_outputs_match: selected.iter().all(|case| {
                    case.targets
                        .iter()
                        .all(|target| target.decoder_outputs_match)
                }),
                all_private_witnesses_match: selected.iter().all(|case| {
                    case.targets
                        .iter()
                        .all(|target| target.private_witness_match)
                }),
                all_witnesses_valid: selected.iter().all(|case| {
                    case.targets
                        .iter()
                        .all(|target| target.both_witnesses_valid)
                }),
                all_group_witnesses_valid: selected.iter().all(|case| {
                    case.targets
                        .iter()
                        .all(|target| target.jet_group_witness_valid.unwrap_or(true))
                }),
                all_ranks_preserved: selected.iter().all(|case| case.rank_preserved),
            }
        })
        .collect()
}

fn group_witness_valid(
    case: &PublicCase,
    witness: &crate::CaseWitnessAlias,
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

// A private alias avoids exposing evaluator witnesses to the decoder module.
type CaseWitnessAlias =
    cryptanalysis_suite::cryptanalysis::frobenius_stickelberger_decoder::CaseWitness;

fn run(config: &Path, fixtures: &Path, out: &Path) -> Result<(), Box<dyn Error>> {
    let manifest: SeedManifest = serde_json::from_slice(&fs::read(config)?)?;
    let private: PrivateBundle = serde_json::from_slice(&fs::read(fixtures)?)?;
    if manifest.study_id != STUDY_ID || private.public.study_id != STUDY_ID {
        return Err("study ID mismatch".into());
    }
    let out_dir = out.parent().unwrap_or_else(|| Path::new("."));
    let seeds_path = out_dir.join("derived_seeds.json");
    let freeze_path = out_dir.join("FREEZE.json");
    let seeds: cryptanalysis_suite::cryptanalysis::frobenius_stickelberger_decoder::DerivedSeedReceipt =
        serde_json::from_slice(&fs::read(&seeds_path)?)?;
    let freeze: FreezeReceipt = serde_json::from_slice(&fs::read(&freeze_path)?)?;
    let fixtures_hash = sha256_file(fixtures)?;
    let public_hash = sha256_file(&out_dir.join("fixtures_public.json"))?;
    let seeds_hash = sha256_file(&seeds_path)?;
    let manifest_hash = sha256_file(config)?;
    let protocol_hash = sha256_file(&out_dir.join("PROTOCOL.md"))?;
    let amendment_hash = sha256_file(&out_dir.join("AMENDMENT-20261210.md"))?;
    let environment_hash = sha256_file(&out_dir.join("ENVIRONMENT.json"))?;
    let input_hashes_match = freeze.files.get("fixtures_private.json") == Some(&fixtures_hash)
        && freeze.files.get("fixtures_public.json") == Some(&public_hash)
        && freeze.files.get("derived_seeds.json") == Some(&seeds_hash)
        && freeze.files.get("SEED_MANIFEST.json") == Some(&manifest_hash)
        && freeze.files.get("PROTOCOL.md") == Some(&protocol_hash)
        && freeze.files.get("AMENDMENT-20261210.md") == Some(&amendment_hash)
        && freeze.files.get("ENVIRONMENT.json") == Some(&environment_hash);
    if !input_hashes_match {
        return Err("frozen input hash mismatch; refusing measured decode".into());
    }
    let module_hash = sha256_bytes(MODULE_SOURCE.as_bytes());
    let cli_hash = sha256_bytes(CLI_SOURCE.as_bytes());
    let mod_hash = sha256_file(Path::new("src/cryptanalysis/mod.rs"))?;
    let lock_hash = sha256_file(Path::new("Cargo.lock"))?;
    let source_matches = freeze
        .files
        .get("suite/src/cryptanalysis/frobenius_stickelberger_decoder.rs")
        == Some(&module_hash)
        && freeze.files.get("suite/src/bin/lane5_fs_decoder.rs") == Some(&cli_hash)
        && freeze.files.get("suite/src/cryptanalysis/mod.rs") == Some(&mod_hash)
        && freeze.files.get("suite/Cargo.lock") == Some(&lock_hash);
    if !source_matches {
        return Err(
            "source changed after fixture freeze; refreeze or amend before outcomes".into(),
        );
    }
    let master = hex::decode(&seeds.master_seed_hex)?
        .try_into()
        .map_err(|_| "master seed must be 32 bytes")?;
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
            let exhaustive = exhaustive_decode(&input);
            let stream_id = decode_stream_id(&case.cell_id, &case.replicate, &target_id, &case.arm);
            let decoder_seed = derive_seed(&master, &stream_id);
            if seeds.seeds.get(&stream_id) != Some(&hex::encode(decoder_seed)) {
                return Err(
                    format!("derived decoder seed missing or mismatched: {stream_id}").into(),
                );
            }
            let pqnd = pqnd_decode(&input, decoder_seed);
            let decoder_outputs_match = exhaustive.circuit == pqnd.circuit;
            let private_witness_match = exhaustive.circuit.as_ref().is_some_and(|circuit| {
                circuit.support == witness.supports[target_index]
                    && circuit.coefficients == witness.coefficients[target_index]
            }) && pqnd.circuit.as_ref().is_some_and(|circuit| {
                circuit.support == witness.supports[target_index]
                    && circuit.coefficients == witness.coefficients[target_index]
            });
            let both_witnesses_valid = exhaustive.circuit.as_ref().is_some_and(|circuit| {
                verify_circuit(&case.base, target, circuit, private.public.p)
            }) && pqnd.circuit.as_ref().is_some_and(|circuit| {
                verify_circuit(&case.base, target, circuit, private.public.p)
            });
            let jet_group_witness_valid = if case.arm == "jet" {
                let ex_valid = group_witness_valid(
                    case,
                    witness,
                    target_index,
                    &exhaustive.circuit,
                    private.public.p,
                );
                let pq_valid = group_witness_valid(
                    case,
                    witness,
                    target_index,
                    &pqnd.circuit,
                    private.public.p,
                );
                Some(ex_valid == Some(true) && pq_valid == Some(true))
            } else {
                None
            };
            let charged_ratio =
                pqnd.cost.charged_ops() as f64 / exhaustive.cost.charged_ops() as f64;
            target_results.push(TargetResult {
                target_id,
                exhaustive,
                pqnd,
                decoder_outputs_match,
                private_witness_match,
                both_witnesses_valid,
                jet_group_witness_valid,
                charged_ratio,
            });
        }
        let exhaustive_rows: Vec<Vec<u64>> = target_results
            .iter()
            .map(|target| {
                let Some(circuit) = target.exhaustive.circuit.as_ref() else {
                    return vec![0; case.b];
                };
                if case.arm == "jet" {
                    relation_row_support(case.b, &circuit.support, private.public.group_order)
                } else {
                    relation_row_coefficients(case.b, &circuit.support, &circuit.coefficients)
                }
            })
            .collect();
        let pqnd_rows: Vec<Vec<u64>> = target_results
            .iter()
            .map(|target| {
                let Some(circuit) = target.pqnd.circuit.as_ref() else {
                    return vec![0; case.b];
                };
                if case.arm == "jet" {
                    relation_row_support(case.b, &circuit.support, private.public.group_order)
                } else {
                    relation_row_coefficients(case.b, &circuit.support, &circuit.coefficients)
                }
            })
            .collect();
        let rank_modulus = if case.arm == "jet" {
            private.public.group_order
        } else {
            private.public.p
        };
        let exhaustive_rank = rank_rows(&exhaustive_rows, rank_modulus);
        let pqnd_rank = rank_rows(&pqnd_rows, rank_modulus);
        let exhaustive_cost = sum_cost(target_results.iter().map(|target| &target.exhaustive));
        let pqnd_cost = sum_cost(target_results.iter().map(|target| &target.pqnd));
        let exhaustive_ops = exhaustive_cost.charged_ops();
        let pqnd_ops = pqnd_cost.charged_ops();
        case_results.push(CaseResult {
            case_id: case.case_id.clone(),
            cell_id: case.cell_id.clone(),
            replicate: case.replicate.clone(),
            arm: case.arm.clone(),
            k: case.k,
            b: case.b,
            targets: target_results,
            planted_rank: witness.planted_rank,
            exhaustive_rank,
            pqnd_rank,
            rank_preserved: exhaustive_rank == witness.planted_rank
                && pqnd_rank == witness.planted_rank,
            jet_target_attempts: case.jet_target_attempts.clone(),
            random_base_attempts: case.random_base_attempts,
            fixture_rejections: case.rejections.len(),
            exhaustive_ops,
            pqnd_ops,
            case_ratio: pqnd_ops as f64 / exhaustive_ops as f64,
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
            .ok_or("missing public replay case")?;
        let target = &public_case.targets[0];
        let input = DecoderInput {
            p: private.public.p,
            k: case.k,
            base: &public_case.base,
            target,
        };
        let stream_id = decode_stream_id(&case.cell_id, &case.replicate, "t00", &case.arm);
        let seed = derive_seed(&master, &stream_id);
        let original = &case.targets[0];
        let exhaustive_replay = exhaustive_decode(&input);
        let pqnd_replay = pqnd_decode(&input, seed);
        replays.push(ReplayResult {
            case_id: case.case_id.clone(),
            target_id: "t00".into(),
            decoder: "exhaustive".into(),
            exact_outcome_match: exhaustive_replay == original.exhaustive,
        });
        replays.push(ReplayResult {
            case_id: case.case_id.clone(),
            target_id: "t00".into(),
            decoder: "pqnd".into(),
            exact_outcome_match: pqnd_replay == original.pqnd,
        });
    }

    let summaries = summarize(&case_results);
    let receipt = RunReceipt {
        schema: "pfrs-lane5-results/v1".into(),
        study_id: STUDY_ID.into(),
        source_commit: source_commit(),
        source_matches_freeze: source_matches,
        input_hashes_match_freeze: input_hashes_match,
        module_sha256: module_hash,
        cli_sha256: cli_hash,
        manifest_sha256: manifest_hash,
        fixtures_sha256: fixtures_hash,
        derived_seeds_sha256: seeds_hash,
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
        all_witnesses_valid: case_results.iter().all(|case| {
            case.targets
                .iter()
                .all(|target| target.both_witnesses_valid)
        }),
        all_group_witnesses_valid: case_results.iter().all(|case| {
            case.targets
                .iter()
                .all(|target| target.jet_group_witness_valid.unwrap_or(true))
        }),
        all_ranks_preserved: case_results.iter().all(|case| case.rank_preserved),
        all_replays_pass: replays.iter().all(|replay| replay.exact_outcome_match),
        cases: case_results,
        summaries,
        replays,
    };
    write_json_compact(out, &receipt)?;
    for summary in &receipt.summaries {
        println!(
            "{} {}: pooled A ratio {:.6}, case median {:.6}, rank={}, outputs={}",
            summary.cell_id,
            summary.arm,
            summary.pooled_ratio,
            summary.median_case_ratio,
            summary.all_ranks_preserved,
            summary.all_outputs_match
        );
    }
    println!(
        "results: cases={}, correct={}, rank={}, replay={}",
        receipt.cases.len(),
        receipt.all_decoder_outputs_match && receipt.all_private_witnesses_match,
        receipt.all_ranks_preserved,
        receipt.all_replays_pass
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Freeze { config, out_dir } => freeze(&config, &out_dir),
        Commands::Run {
            config,
            fixtures,
            out,
        } => run(&config, &fixtures, &out),
    }
}
