//! Unified differential and linear cryptanalysis for hash functions.
//!
//! This module is the revamped entry point for hash differential/linear
//! analysis in the suite. It has two layers:
//!
//! 1. **Structural ARX engine** over [`sym_ir`](crate::cryptanalysis::sym_ir)
//!    compression functions compiled to a word-gate DAG
//!    ([`circuit::HashCircuit`]):
//!    * [`differential`]: generalized-condition propagation and single-bit
//!      difference scans through MD4, MD5, SHA-1, SHA-256, SHA-512, BLAKE2s
//!      and BLAKE2b compression functions (reduced or full rounds);
//!    * [`linear`]: backward linear-mask trail search with exact modular
//!      addition correlations `lin_corr_add_words` / `lin_corr_add_const`
//!      and AND branching;
//!    * `keccak_trails` supplies the structural two-round Keccak-f\[1600\]
//!      differential trail summary (the S-box/sponge partner).
//! 2. **Empirical layer** for every unkeyed hash adapter in
//!    [`cryptanalysis::hash_attacks`](crate::cryptanalysis::hash_attacks):
//!    bit-level differential bias and linear-parity bias scans with fresh
//!    confirmations, plus circuit-level sampling of the structural
//!    predictions.
//!
//! `analyze_hash(name, options)` produces one serializable
//! [`HashAnalysisReport`] and renders Markdown for the `hash-diff-linear`
//! command. No result here is a claim of a full-round collision or key
//! recovery: propagation is a sound over-approximation of a truncated model,
//! linear trails use the piling-up estimate and a bounded mask pool, and
//! empirical scans select on noise and carry fresh confirmations.

pub mod circuit;
pub mod differential;
pub mod empirical;
pub mod linear;

use crate::cryptanalysis::hash_attacks::unkeyed_hash_by_name;
use crate::cryptanalysis::sym_ir::primitives::{
    blake2b, blake2s, md4_compress, md5_compress, sha1_compress, sha256_compress, sha512_compress,
};
use crate::cryptanalysis::sym_ir::Primitive;
use crate::cryptanalysis::sym_techniques::hash::keccak_trails;
use circuit::HashCircuit;
use differential::{
    propagate_gc, scan_single_bit_differences, scan_single_bit_differences_with_block, DiffSide,
    GcStart,
};
use empirical::{
    sample_circuit_differential_fixed, sample_circuit_linear_fixed, scan_hash_empirical,
    CircuitDifferentialSummary, HashEmpiricalOptions, HashScanSummary,
};
use linear::{search_linear_trails, single_bit_output_mask, LinearSearchOptions, LinearTrail};
use rand::rngs::SmallRng;
use rand::{Rng, SeedableRng};
use serde::{Deserialize, Serialize};

/// Coverage class of a hash in the unified report.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverageKind {
    /// Structural ARX circuit (differential + linear).
    ArxCircuit,
    /// Sponge/S-box structural differential summary plus empirical scans.
    SboxStructural,
    /// Empirical bit-level differential and linear-parity scans only.
    EmpiricalOnly,
}

/// Options for [`analyze_hash`].
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DiffLinearOptions {
    /// `Some(n)`: analyze the first `n` rounds of an IR compression
    /// function. `None`: all rounds.
    pub rounds: Option<usize>,
    /// Samples for circuit-level empirical differential/linear checks.
    pub samples: u64,
    /// Deterministic seed for structural sampling and scans.
    pub seed: u64,
    /// Beam width of the linear trail search.
    pub beam_width: usize,
    /// Trails returned per output mask.
    pub top_k: usize,
    /// Candidate input-mask pairs kept per addition gate.
    pub max_add_choices: usize,
    /// Candidate input-mask splits kept per AND gate.
    pub max_and_choices: usize,
    /// Leading input bits scanned per side in the differential scan.
    pub scan_input_bits: usize,
    /// Leading output bits scanned by the linear trail search.
    pub scan_output_bits: usize,
    /// Message length in bytes for the full-hash empirical scan.
    pub hash_message_bytes: usize,
    /// Search samples per `(input, output)` bit pair in the full-hash scan.
    pub hash_empirical_samples: u64,
    /// Fresh confirmation samples for each top candidate.
    pub hash_confirm_samples: u64,
    /// Leading message bits scanned in the full-hash scan.
    pub hash_input_bits: usize,
}

impl Default for DiffLinearOptions {
    fn default() -> Self {
        DiffLinearOptions {
            rounds: Some(4),
            samples: 4096,
            seed: 0x4841_5348_4449_4646,
            beam_width: 4,
            top_k: 4,
            max_add_choices: 4,
            max_and_choices: 8,
            scan_input_bits: 8,
            scan_output_bits: 2,
            hash_message_bytes: 16,
            hash_empirical_samples: 512,
            hash_confirm_samples: 2048,
            hash_input_bits: 16,
        }
    }
}

/// A compact differential-scan candidate for reports.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DifferentialCandidateSummary {
    /// `"key"` (message block) or `"block"` (chaining value).
    pub side: String,
    /// Word-bit index on that side.
    pub bit_index: usize,
    /// Propagation found no contradiction.
    pub consistent: bool,
    /// Output bits allowing a difference.
    pub output_active_bits: usize,
    /// Output bits narrower than `?`.
    pub output_informative_bits: usize,
    /// Output bits fixed equal.
    pub output_equal_bits: usize,
    /// Nominal weight under the independence heuristic.
    pub nominal_weight_bits: f64,
    /// Output is fixed equal everywhere.
    pub output_is_equal: bool,
}

/// Differential propagation summary for the canonical single-bit message
/// difference (bit 0 of message word 0).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PropagationSummary {
    /// Input block XOR difference words.
    pub block_diff: Vec<u64>,
    /// Input key XOR difference words.
    pub key_diff: Vec<u64>,
    /// Propagated output conditions (`GcWord::render`, one string per word,
    /// most significant bit first).
    pub output_conditions: Vec<String>,
    /// Number of output bits allowing a difference.
    pub output_active_bits: usize,
    /// Number of output bits narrower than `?`.
    pub output_informative_bits: usize,
    /// Number of output bits fixed equal.
    pub output_equal_bits: usize,
    /// Total output bits.
    pub output_bits: usize,
    /// Whether every output bit is fixed equal.
    pub output_is_equal: bool,
    /// Independence-heuristic weight.
    pub nominal_weight_bits: f64,
}

/// Differential section of an ARX circuit report.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArxDifferentialReport {
    /// Canonical single-bit message difference propagation.
    pub canonical: Option<PropagationSummary>,
    /// Contradiction (if any) for the canonical difference.
    pub canonical_contradiction: Option<String>,
    /// Whether the propagated conditions contain a concrete matching pair's
    /// output difference (soundness check on one seeded pair).
    pub concrete_pair_contained: Option<bool>,
    /// Top key-side single-bit difference candidates.
    pub key_scan_top: Vec<DifferentialCandidateSummary>,
    /// Top block-side single-bit difference candidates.
    pub block_scan_top: Vec<DifferentialCandidateSummary>,
    /// Key-side candidates that propagation proved impossible.
    pub key_contradictions: usize,
    /// Block-side candidates that propagation proved impossible.
    pub block_contradictions: usize,
    /// Sampled output-bit differential biases for the canonical difference.
    pub empirical_canonical: CircuitDifferentialSummary,
}

/// Empirical check of a linear trail on a circuit.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrailEmpirical {
    /// Samples used.
    pub samples: u64,
    /// Trail-predicted signed correlation.
    pub predicted_correlation: f64,
    /// Observed `p1` (parity 1 probability).
    pub observed_p1: f64,
    /// Observed correlation `1 - 2*p1`.
    pub observed_correlation: f64,
    /// Standard-normal statistic of the observed parity against `1/2`.
    pub z: f64,
    /// Whether the observed correlation is within three binomial standard
    /// errors of the trail prediction.
    pub consistent_within_3sigma: bool,
}

/// One output bit's linear trail search result.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LinearOutputBitReport {
    /// Output block bit index (word order, LSB first).
    pub output_bit: usize,
    /// Output mask words.
    pub output_mask: Vec<u64>,
    /// Best trails returned for this output mask.
    pub trails: Vec<LinearTrailSummary>,
    /// Search counters.
    pub expanded_states: u64,
    /// Distinct `(gate, mask)` addition cache entries.
    pub add_cache_entries: usize,
    /// Local branching was truncated by the options.
    pub candidate_limited: bool,
    /// Empirical check of the best trail.
    pub empirical_best: Option<TrailEmpirical>,
}

/// Serializable linear trail entry.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LinearTrailSummary {
    /// Output mask words.
    pub output_mask: Vec<u64>,
    /// Induced block input mask words.
    pub input_block_mask: Vec<u64>,
    /// Induced key input mask words.
    pub input_key_mask: Vec<u64>,
    /// Piling-up weight `-log2 |corr|`.
    pub weight: f64,
    /// Sign of the piling-up correlation.
    pub sign: i8,
    /// Signed correlation `sign * 2^-weight`.
    pub predicted_correlation: f64,
}

impl From<&LinearTrail> for LinearTrailSummary {
    fn from(t: &LinearTrail) -> Self {
        LinearTrailSummary {
            output_mask: t.output_mask.clone(),
            input_block_mask: t.input_block_mask.clone(),
            input_key_mask: t.input_key_mask.clone(),
            weight: t.weight,
            sign: t.sign,
            predicted_correlation: t.correlation(),
        }
    }
}

/// Linear section of an ARX circuit report.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArxLinearReport {
    /// Per-scanned-output-bit trail results.
    pub output_bits: Vec<LinearOutputBitReport>,
    /// Best trail over all scanned output bits (lowest weight).
    pub best: Option<LinearTrailSummary>,
}

/// Structural Keccak-f\[1600\] differential summary from `keccak_trails`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeccakStructuralSummary {
    /// Minimum two-round kernel core weight in the searched space.
    pub two_round_best_weight: Option<u32>,
    /// Number of cores attaining it.
    pub two_round_best_count: u64,
    /// Kernel `a_1` states examined.
    pub examined: u64,
    /// Whether the bounded enumeration completed.
    pub complete: bool,
    /// Known literature value for comparison (2 rounds: 8), quoted not
    /// re-derived.
    pub literature_two_round_weight: u32,
}

/// Full-hash empirical scan section.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FullHashEmpirical {
    /// Message length used.
    pub message_bytes: usize,
    /// Differential scan.
    pub differential: HashScanSummary,
    /// Linear parity scan.
    pub linear: HashScanSummary,
}

/// Unified report for one hash.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HashAnalysisReport {
    /// Normalized hash name.
    pub hash: String,
    /// Structural coverage class.
    pub coverage: CoverageKind,
    /// Number of rounds analyzed structurally (if any).
    pub rounds_analyzed: Option<usize>,
    /// ARX differential section.
    pub differential: Option<ArxDifferentialReport>,
    /// ARX linear section.
    pub linear: Option<ArxLinearReport>,
    /// Keccak structural differential summary.
    pub keccak: Option<KeccakStructuralSummary>,
    /// Full-hash empirical differential/linear scan.
    pub full_hash_empirical: Option<FullHashEmpirical>,
    /// Claim-limit notes.
    pub notes: Vec<String>,
}

fn normalize_name(name: &str) -> String {
    name.trim().to_ascii_lowercase().replace('_', "-")
}

fn arx_primitive(name: &str, rounds: Option<usize>) -> Option<Result<Primitive, String>> {
    let result = match name {
        "md4" => match rounds {
            Some(r) if (1..=48).contains(&r) => Ok(md4_compress::steps(r)),
            Some(r) => Err(format!("md4 rounds must be in 1..=48, got {r}")),
            None => Ok(md4_compress::md4_compress()),
        },
        "md5" => match rounds {
            Some(r) if (1..=64).contains(&r) => Ok(md5_compress::steps(r)),
            Some(r) => Err(format!("md5 rounds must be in 1..=64, got {r}")),
            None => Ok(md5_compress::md5_compress()),
        },
        "sha1" | "sha-1" => match rounds {
            Some(r) if (1..=80).contains(&r) => Ok(sha1_compress::steps(r)),
            Some(r) => Err(format!("sha1 rounds must be in 1..=80, got {r}")),
            None => Ok(sha1_compress::sha1_compress()),
        },
        "sha256" | "sha-256" => match rounds {
            Some(r) if (1..=64).contains(&r) => Ok(sha256_compress::steps(r)),
            Some(r) => Err(format!("sha256 rounds must be in 1..=64, got {r}")),
            None => Ok(sha256_compress::sha256_compress()),
        },
        "sha512" | "sha-512" => match rounds {
            Some(r) if (1..=80).contains(&r) => Ok(sha512_compress::steps(r)),
            Some(r) => Err(format!("sha512 rounds must be in 1..=80, got {r}")),
            None => Ok(sha512_compress::sha512_compress()),
        },
        "blake2s" => match rounds {
            Some(r) if (1..=10).contains(&r) => Ok(blake2s::rounds(r)),
            Some(r) => Err(format!("blake2s rounds must be in 1..=10, got {r}")),
            None => Ok(blake2s::blake2s_compress()),
        },
        "blake2b" => match rounds {
            Some(r) if (1..=12).contains(&r) => Ok(blake2b::rounds(r)),
            Some(r) => Err(format!("blake2b rounds must be in 1..=12, got {r}")),
            None => Ok(blake2b::blake2b_compress()),
        },
        _ => return None,
    };
    Some(result)
}

fn keccak_structural() -> KeccakStructuralSummary {
    // The kernel search enumerates one-orbital a_1 states (3200 total) with
    // a budget; this is a structural summary, not a new search claim.
    let rep = keccak_trails::kernel_two_round_search(1, 3200);
    KeccakStructuralSummary {
        two_round_best_weight: rep.best_weight,
        two_round_best_count: rep.best_count,
        examined: rep.examined,
        complete: rep.complete,
        literature_two_round_weight: 8,
    }
}

fn hash_iv_words(name: &str, w: usize) -> Vec<u64> {
    let mask = circuit::mask_w(w);
    let vals: Vec<u64> = match name {
        "md4" => crate::hash::md4::INITIAL_STATE
            .iter()
            .map(|&v| v as u64)
            .collect(),
        "md5" => crate::cryptanalysis::md5_differential::MD5_IV
            .iter()
            .map(|&v| v as u64)
            .collect(),
        "sha1" => crate::hash::sha1::H0.iter().map(|&v| v as u64).collect(),
        "sha256" => crate::hash::sha256::H0.iter().map(|&v| v as u64).collect(),
        "sha512" => crate::hash::sha512::IV_512.to_vec(),
        "blake2s" => crate::hash::blake2s::IV.iter().map(|&v| v as u64).collect(),
        "blake2b" => crate::hash::blake2b::IV.to_vec(),
        _ => Vec::new(),
    };
    vals.into_iter().map(|v| v & mask).collect()
}

fn run_arx_report(
    name: &str,
    prim: &Primitive,
    opts: &DiffLinearOptions,
) -> Result<(ArxDifferentialReport, ArxLinearReport), String> {
    let rounds = prim.num_rounds();
    let circuit = HashCircuit::compile(prim, rounds)?;
    let w = circuit.word_bits;
    let iv = hash_iv_words(name, w);
    assert_eq!(iv.len(), circuit.block_words, "{name}: IV length");

    // ── Differential: standard IV, single-bit message difference ──
    let block_diff = vec![0u64; circuit.block_words];
    let mut key_diff = vec![0u64; circuit.key_words];
    key_diff[0] |= 1;
    let start = GcStart::fixed_block_key_differences(&circuit, &iv, &key_diff);
    let canonical = match propagate_gc(&circuit, &start) {
        Ok(p) => Some(PropagationSummary {
            block_diff: block_diff.clone(),
            key_diff: key_diff.clone(),
            output_conditions: p.output.iter().map(|g| g.render()).collect(),
            output_active_bits: p.output_active_bits(),
            output_informative_bits: p.output_informative_bits(),
            output_equal_bits: p.output_equal_bits(),
            output_bits: p.output_bits(),
            output_is_equal: p.output_is_equal(),
            nominal_weight_bits: p.nominal_weight_bits(),
        }),
        Err(_) => None,
    };
    let canonical_contradiction = canonical
        .is_none()
        .then_some("propagation contradiction on the canonical difference".to_string());
    let concrete_pair_contained = propagate_gc(&circuit, &start).ok().map(|prop| {
        let mut rng = SmallRng::seed_from_u64(opts.seed ^ 0x5EED_0001);
        let m = circuit.mask();
        let key1: Vec<u64> = (0..circuit.key_words)
            .map(|_| rng.gen::<u64>() & m)
            .collect();
        let key2: Vec<u64> = key1
            .iter()
            .zip(&key_diff)
            .map(|(&x, &d)| (x ^ d) & m)
            .collect();
        let o1 = circuit.eval_words(&iv, &key1);
        let o2 = circuit.eval_words(&iv, &key2);
        prop.contains_output_pair(&o1, &o2)
    });
    let to_summary =
        |side: DiffSide, c: &differential::DifferentialCandidate| DifferentialCandidateSummary {
            side: match side {
                DiffSide::Key => "key".into(),
                DiffSide::Block => "block".into(),
            },
            bit_index: c.bit_index,
            consistent: c.consistent,
            output_active_bits: c.output_active_bits,
            output_informative_bits: c.output_informative_bits,
            output_equal_bits: c
                .output
                .iter()
                .flat_map(|g| g.bits.iter())
                .filter(|b| {
                    b.subset_of(crate::cryptanalysis::sym_techniques::hash::local_collision::Gc::EQ)
                })
                .count(),
            nominal_weight_bits: c.nominal_weight_bits,
            output_is_equal: c.output_is_equal,
        };
    let key_scan = scan_single_bit_differences_with_block(
        &circuit,
        DiffSide::Key,
        opts.scan_input_bits,
        Some(&iv),
    );
    let block_scan = scan_single_bit_differences(&circuit, DiffSide::Block, opts.scan_input_bits);
    let key_contradictions = key_scan.iter().filter(|c| !c.consistent).count();
    let block_contradictions = block_scan.iter().filter(|c| !c.consistent).count();
    let key_scan_top: Vec<_> = key_scan
        .iter()
        .take(8)
        .map(|c| to_summary(DiffSide::Key, c))
        .collect();
    let block_scan_top: Vec<_> = block_scan
        .iter()
        .take(8)
        .map(|c| to_summary(DiffSide::Block, c))
        .collect();
    let empirical_canonical =
        sample_circuit_differential_fixed(&circuit, &iv, &key_diff, opts.samples, opts.seed);
    let differential = ArxDifferentialReport {
        canonical,
        canonical_contradiction,
        concrete_pair_contained,
        key_scan_top,
        block_scan_top,
        key_contradictions,
        block_contradictions,
        empirical_canonical,
    };

    // ── Linear: scan single-bit output masks ──
    let total_out_bits = circuit.block_words * w;
    let n_scan = opts.scan_output_bits.min(total_out_bits);
    let lin_opts = LinearSearchOptions {
        beam_width: opts.beam_width,
        max_add_choices: opts.max_add_choices,
        max_and_choices: opts.max_and_choices,
        top_k: opts.top_k,
    };
    // Linear trails on the actual fixed-IV compression function: block
    // input wires are constants, so masks reaching them become sign bits.
    let mut lin_circuit = circuit.clone();
    lin_circuit.fix_block(&iv);
    let mut output_reports = Vec::new();
    let mut best_trail: Option<LinearTrailSummary> = None;
    for bit in 0..n_scan {
        let mask = single_bit_output_mask(&lin_circuit, bit);
        let rep = search_linear_trails(&lin_circuit, &mask, &lin_opts);
        let summaries: Vec<LinearTrailSummary> =
            rep.trails.iter().map(LinearTrailSummary::from).collect();
        if let Some(best) = summaries.first() {
            if best_trail.as_ref().is_none_or(|b| best.weight < b.weight) {
                best_trail = Some(best.clone());
            }
        }
        let empirical_best = rep.trails.first().map(|t| {
            let est = sample_circuit_linear_fixed(
                &lin_circuit,
                t,
                &iv,
                opts.samples,
                opts.seed ^ 0x11A3_0001,
            );
            let predicted = t.correlation();
            let observed = 1.0 - 2.0 * est.p1;
            let se: f64 = 2.0 * est.p1_std_err();
            TrailEmpirical {
                samples: est.samples,
                predicted_correlation: predicted,
                observed_p1: est.p1,
                observed_correlation: observed,
                z: est.z,
                consistent_within_3sigma: (observed - predicted).abs() <= 3.0 * se.max(1e-12),
            }
        });
        output_reports.push(LinearOutputBitReport {
            output_bit: bit,
            output_mask: mask,
            trails: summaries,
            expanded_states: rep.expanded_states,
            add_cache_entries: rep.add_cache_entries,
            candidate_limited: rep.candidate_limited,
            empirical_best,
        });
    }
    let linear = ArxLinearReport {
        output_bits: output_reports,
        best: best_trail,
    };
    Ok((differential, linear))
}

/// Analyze one hash by normalized name; see the [module docs](self).
///
/// Supported ARX structural names: `md4`, `md5`, `sha1`/`sha-1`,
/// `sha256`/`sha-256`, `sha512`/`sha-512`, `blake2s`, `blake2b`.
/// `keccak-f1600` and `sha3-224/256/384/512` get the Keccak differential
/// summary plus full-hash empirical scans. Every other unkeyed hash adapter
/// in `hash_attacks` gets the full-hash empirical scans.
pub fn analyze_hash(name: &str, opts: &DiffLinearOptions) -> Result<HashAnalysisReport, String> {
    let normalized = normalize_name(name);
    let normalized = match normalized.as_str() {
        "keccak-f1600" | "keccak" | "sha3" | "sha-3" => "sha3-256".to_string(),
        "ripemd-160" => "ripemd160".to_string(),
        "streebog256" => "streebog-256".to_string(),
        "streebog512" => "streebog-512".to_string(),
        "cshake-128" => "cshake128".to_string(),
        "cshake-256" => "cshake256".to_string(),
        "shake-128" => "shake128".to_string(),
        "shake-256" => "shake256".to_string(),
        "skein-256" => "skein256".to_string(),
        "skein-512" => "skein512".to_string(),
        "skein-1024" => "skein1024".to_string(),
        "sha-3-256" => "sha3-256".to_string(),
        "sha-3-512" => "sha3-512".to_string(),
        "sha-3-224" => "sha3-224".to_string(),
        "sha-3-384" => "sha3-384".to_string(),
        "sha-1" => "sha1".to_string(),
        "sha-256" => "sha256".to_string(),
        "sha-512" => "sha512".to_string(),
        other => other.to_string(),
    };
    let name = normalized;
    let mut notes = Vec::new();
    if let Some(prim_result) = arx_primitive(&name, opts.rounds) {
        let prim = prim_result?;
        let rounds_analyzed = Some(prim.num_rounds());
        let (differential, linear) = run_arx_report(&name, &prim, opts)?;
        let adapter = unkeyed_hash_by_name(&name, None, &[], &[])?;
        let emp_opts = HashEmpiricalOptions {
            samples: opts.hash_empirical_samples,
            confirm_samples: opts.hash_confirm_samples,
            seed: opts.seed,
            message_bytes: opts.hash_message_bytes,
            input_bits: opts.hash_input_bits,
            top_k: 3,
        };
        let (diff, lin) = scan_hash_empirical(adapter.as_ref(), &emp_opts);
        notes.push(
            "Structural section is a reduced-round model unless rounds equal the full primitive; propagation is a sound over-approximation and linear trail weights use the piling-up heuristic with a bounded mask pool. The canonical/key-side differential scans, empirical sampling and linear trails fix the chaining value to the standard hash IV; the block-side scan treats the chaining value as an equal unknown pair (a chaining-value difference sensitivity, not a fixed-IV statement).".into(),
        );
        notes.push(
            "Empirical full-hash scan selects the largest |z| over input/output bit pairs; top candidates carry fresh-sample confirmations, other bits are not shown.".into(),
        );
        return Ok(HashAnalysisReport {
            hash: name,
            coverage: CoverageKind::ArxCircuit,
            rounds_analyzed,
            differential: Some(differential),
            linear: Some(linear),
            keccak: None,
            full_hash_empirical: Some(FullHashEmpirical {
                message_bytes: opts.hash_message_bytes,
                differential: diff,
                linear: lin,
            }),
            notes,
        });
    }
    if matches!(
        name.as_str(),
        "sha3-224" | "sha3-256" | "sha3-384" | "sha3-512"
    ) {
        let ks = keccak_structural();
        let adapter = unkeyed_hash_by_name(&name, None, &[], &[])?;
        let emp_opts = HashEmpiricalOptions {
            samples: opts.hash_empirical_samples,
            confirm_samples: opts.hash_confirm_samples,
            seed: opts.seed,
            message_bytes: opts.hash_message_bytes,
            input_bits: opts.hash_input_bits,
            top_k: 3,
        };
        let (diff, lin) = scan_hash_empirical(adapter.as_ref(), &emp_opts);
        notes.push(
            "Keccak structural summary is the existing keccak_trails two-round kernel search over one-orbital a_1 states (upper bound over that space); linear structural trails for S-box/sponge hashes use the existing trails::linear engine and are not part of this ARX report; the empirical full-hash linear parity scan is included.".into(),
        );
        notes.push(
            "Empirical full-hash scan selects the largest |z| over input/output bit pairs; top candidates carry fresh-sample confirmations.".into(),
        );
        return Ok(HashAnalysisReport {
            hash: name,
            coverage: CoverageKind::SboxStructural,
            rounds_analyzed: Some(2),
            differential: None,
            linear: None,
            keccak: Some(ks),
            full_hash_empirical: Some(FullHashEmpirical {
                message_bytes: opts.hash_message_bytes,
                differential: diff,
                linear: lin,
            }),
            notes,
        });
    }
    // Empirical-only for the remaining unkeyed hash adapters.
    let variable = matches!(
        name.as_str(),
        "shake128"
            | "shake256"
            | "cshake128"
            | "cshake256"
            | "blake2b"
            | "blake2s"
            | "skein256"
            | "skein512"
            | "skein1024"
    );
    let output_bytes = if variable { Some(32) } else { None };
    let adapter = unkeyed_hash_by_name(&name, output_bytes, &[], &[])?;
    let emp_opts = HashEmpiricalOptions {
        samples: opts.hash_empirical_samples,
        confirm_samples: opts.hash_confirm_samples,
        seed: opts.seed,
        message_bytes: opts.hash_message_bytes,
        input_bits: opts.hash_input_bits,
        top_k: 3,
    };
    let (diff, lin) = scan_hash_empirical(adapter.as_ref(), &emp_opts);
    notes.push(
        "No structural sym_ir description is wired for this hash; the report contains the empirical bit-level differential and linear-parity scans with fresh confirmations only.".into(),
    );
    notes.push(
        "Empirical full-hash scan selects the largest |z| over input/output bit pairs; top candidates carry fresh-sample confirmations.".into(),
    );
    Ok(HashAnalysisReport {
        hash: name,
        coverage: CoverageKind::EmpiricalOnly,
        rounds_analyzed: None,
        differential: None,
        linear: None,
        keccak: None,
        full_hash_empirical: Some(FullHashEmpirical {
            message_bytes: opts.hash_message_bytes,
            differential: diff,
            linear: lin,
        }),
        notes,
    })
}

fn fmt_mask(mask: &[u64]) -> String {
    mask.iter()
        .map(|w| format!("{w:016x}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Render a report as Markdown (the `hash-diff-linear` text output).
pub fn render_markdown(r: &HashAnalysisReport) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Hash differential/linear analysis: `{}`\n\n",
        r.hash
    ));
    s.push_str(&format!("- coverage: `{:?}`\n", r.coverage));
    if let Some(rounds) = r.rounds_analyzed {
        s.push_str(&format!("- rounds analyzed structurally: {rounds}\n"));
    }
    for n in &r.notes {
        s.push_str(&format!("- note: {n}\n"));
    }
    s.push('\n');
    if let Some(d) = &r.differential {
        s.push_str("## ARX differential propagation\n\n");
        if let Some(c) = &d.canonical {
            s.push_str(&format!(
                "- canonical difference: key words {:?}\n- output bits: {} (active {}, informative {}, equal {}) nominal weight {:.3}\n- equal output: {}\n",
                c.key_diff, c.output_bits, c.output_active_bits, c.output_informative_bits, c.output_equal_bits, c.nominal_weight_bits, c.output_is_equal
            ));
            s.push_str(&format!(
                "- output conditions: `{}`\n",
                c.output_conditions.join(" ")
            ));
        } else if let Some(c) = &d.canonical_contradiction {
            s.push_str(&format!("- canonical difference contradicted: {c}\n"));
        }
        if let Some(ok) = d.concrete_pair_contained {
            s.push_str(&format!(
                "- concrete pair contained in propagated output: {ok}\n"
            ));
        }
        s.push_str(&format!(
            "- scanned key bits: {} candidates ({} contradictions); block bits: {} candidates ({} contradictions)\n",
            d.key_scan_top.len() + d.key_contradictions,
            d.key_contradictions,
            d.block_scan_top.len() + d.block_contradictions,
            d.block_contradictions
        ));
        for c in d.key_scan_top.iter().chain(&d.block_scan_top).take(8) {
            s.push_str(&format!(
                "  - {} bit {}: consistent={} active={} informative={} weight={:.3}\n",
                c.side,
                c.bit_index,
                c.consistent,
                c.output_active_bits,
                c.output_informative_bits,
                c.nominal_weight_bits
            ));
        }
        s.push_str(&format!(
            "- sampled canonical differential: {} samples, max |z| = {:.2}, biased bits |z|>3: {}\n",
            d.empirical_canonical.samples,
            d.empirical_canonical.max_abs_z,
            d.empirical_canonical.biased_bits_at_z3
        ));
        s.push('\n');
    }
    if let Some(l) = &r.linear {
        s.push_str("## ARX linear mask trails\n\n");
        for ob in &l.output_bits {
            s.push_str(&format!(
                "- output bit {} (`{}`): {} trails, expanded {}, add-cache {}, candidate-limited {}\n",
                ob.output_bit,
                fmt_mask(&ob.output_mask),
                ob.trails.len(),
                ob.expanded_states,
                ob.add_cache_entries,
                ob.candidate_limited
            ));
            for t in ob.trails.iter().take(3) {
                s.push_str(&format!(
                    "  - weight {:.3}, sign {}, predicted correlation {:.3e}: block mask `{}` key mask `{}`\n",
                    t.weight,
                    t.sign,
                    t.predicted_correlation,
                    fmt_mask(&t.input_block_mask),
                    fmt_mask(&t.input_key_mask)
                ));
            }
            if let Some(e) = &ob.empirical_best {
                s.push_str(&format!(
                    "  - empirical: {} samples, observed corr {:.4} (p1 {:.4}, z {:.2}), predicted {:.4}, within 3σ: {}\n",
                    e.samples, e.observed_correlation, e.observed_p1, e.z, e.predicted_correlation, e.consistent_within_3sigma
                ));
            }
        }
        s.push('\n');
    }
    if let Some(k) = &r.keccak {
        s.push_str("## Keccak-f[1600] differential summary\n\n");
        s.push_str(&format!(
            "- two-round kernel core weight: {:?} (count {}, examined {}, complete {}); literature value {}\n\n",
            k.two_round_best_weight, k.two_round_best_count, k.examined, k.complete, k.literature_two_round_weight
        ));
    }
    if let Some(e) = &r.full_hash_empirical {
        s.push_str("## Full-hash empirical scan\n\n");
        s.push_str(&format!(
            "- message bytes: {}, search samples: {}, confirm samples per top candidate: {}\n",
            e.message_bytes,
            e.differential.samples,
            e.differential
                .top
                .first()
                .map(|c| c.confirm.samples)
                .unwrap_or(0)
        ));
        s.push_str(&format!(
            "- differential: input bits {} × output bits {}, max search |z| {:.2}\n",
            e.differential.input_bits, e.differential.output_bits, e.differential.max_search_abs_z
        ));
        for c in &e.differential.top {
            s.push_str(&format!(
                "  - input bit {} → output bit {}: search z {:.2}, confirm z {:.2} (p1 {:.4})\n",
                c.input_bit, c.output_bit, c.search.z, c.confirm.z, c.confirm.p1
            ));
        }
        s.push_str(&format!(
            "- linear: input bits {} × output bits {}, max search |z| {:.2}\n",
            e.linear.input_bits, e.linear.output_bits, e.linear.max_search_abs_z
        ));
        for c in &e.linear.top {
            s.push_str(&format!(
                "  - input bit {} → output bit {}: search z {:.2}, confirm z {:.2} (p1 {:.4})\n",
                c.input_bit, c.output_bit, c.search.z, c.confirm.z, c.confirm.p1
            ));
        }
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests;
