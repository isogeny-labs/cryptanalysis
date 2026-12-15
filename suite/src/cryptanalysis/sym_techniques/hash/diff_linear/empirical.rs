//! Sampled differential and linear-parity bias on circuits and full hashes.
//!
//! These are measurements, not proofs: each estimate carries its sample
//! count and a standard-normal `z` under the null (`p = 1/2`). Scanning many
//! bits and reporting the largest `|z|` selects on noise, so the scan keeps
//! separate fresh-sample confirmations for its top candidates.

use super::circuit::{mask_w, HashCircuit};
use super::linear::{parity_dot, LinearTrail};
use crate::cryptanalysis::hash_attacks::HashFunction;
use rand::rngs::SmallRng;
use rand::{Rng, RngCore, SeedableRng};
use serde::{Deserialize, Serialize};

/// A parity/bias estimate, under the null `p1 = 1/2`.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct ParityEstimate {
    /// Number of samples.
    pub samples: u64,
    /// Samples whose measured bit (difference bit or parity) was 1.
    pub ones: u64,
    /// `ones / samples`.
    pub p1: f64,
    /// `p1 - 1/2`.
    pub bias: f64,
    /// `2 * bias * sqrt(samples)`, standard normal under the null.
    pub z: f64,
}

impl ParityEstimate {
    /// Construct from counts.
    pub fn from_counts(samples: u64, ones: u64) -> Self {
        let p1 = if samples == 0 {
            0.0
        } else {
            ones as f64 / samples as f64
        };
        let bias = p1 - 0.5;
        let z = 2.0 * bias * (samples as f64).sqrt();
        ParityEstimate {
            samples,
            ones,
            p1,
            bias,
            z,
        }
    }

    /// Standard error of `p1` (binomial).
    pub fn p1_std_err(&self) -> f64 {
        if self.samples == 0 {
            0.0
        } else {
            (self.p1 * (1.0 - self.p1) / self.samples as f64).sqrt()
        }
    }
}

/// One output bit of a sampled circuit differential.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CircuitBitBias {
    /// Output block word index.
    pub word: usize,
    /// Bit inside the word.
    pub bit: usize,
    /// Probability that this output bit differs between the two members.
    pub estimate: ParityEstimate,
}

/// Sampled circuit differential summary.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CircuitDifferentialSummary {
    /// Number of pairs sampled.
    pub samples: u64,
    /// Total output block bits.
    pub output_bits: usize,
    /// Output bits whose difference probability was not `1/2` at `|z| > 3`.
    pub biased_bits_at_z3: usize,
    /// Largest `|z|` over output bits.
    pub max_abs_z: f64,
    /// Output bits with the largest `|z|` (up to 8).
    pub top_bits: Vec<CircuitBitBias>,
}

/// Sample `block_diff`/`key_diff` XOR differences on a circuit with uniform
/// random block and key words.
pub fn sample_circuit_differential(
    circuit: &HashCircuit,
    block_diff: &[u64],
    key_diff: &[u64],
    samples: u64,
    seed: u64,
) -> CircuitDifferentialSummary {
    sample_circuit_differential_opt(circuit, None, block_diff, key_diff, samples, seed)
}

/// Sample a key-side XOR difference with the chaining value fixed to the
/// actual hash IV (the block in both members is `fixed_block`).
pub fn sample_circuit_differential_fixed(
    circuit: &HashCircuit,
    fixed_block: &[u64],
    key_diff: &[u64],
    samples: u64,
    seed: u64,
) -> CircuitDifferentialSummary {
    let block_diff = vec![0u64; circuit.block_words];
    sample_circuit_differential_opt(
        circuit,
        Some(fixed_block),
        &block_diff,
        key_diff,
        samples,
        seed,
    )
}

fn sample_circuit_differential_opt(
    circuit: &HashCircuit,
    fixed_block: Option<&[u64]>,
    block_diff: &[u64],
    key_diff: &[u64],
    samples: u64,
    seed: u64,
) -> CircuitDifferentialSummary {
    assert_eq!(block_diff.len(), circuit.block_words);
    assert_eq!(key_diff.len(), circuit.key_words);
    assert!(samples > 0);
    let w = circuit.word_bits;
    let m = mask_w(w);
    let out_bits = circuit.block_words * w;
    let mut counts = vec![0u64; out_bits];
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut block = vec![0u64; circuit.block_words];
    let mut key = vec![0u64; circuit.key_words];
    for _ in 0..samples {
        match fixed_block {
            Some(fb) => {
                assert_eq!(fb.len(), circuit.block_words);
                for (x, &v) in block.iter_mut().zip(fb) {
                    *x = v & m;
                }
            }
            None => {
                for x in &mut block {
                    *x = rng.gen::<u64>() & m;
                }
            }
        }
        for x in &mut key {
            *x = rng.gen::<u64>() & m;
        }
        let b2: Vec<u64> = block
            .iter()
            .zip(block_diff)
            .map(|(&x, &d)| (x ^ d) & m)
            .collect();
        let k2: Vec<u64> = key
            .iter()
            .zip(key_diff)
            .map(|(&x, &d)| (x ^ d) & m)
            .collect();
        let o1 = circuit.eval_words(&block, &key);
        let o2 = circuit.eval_words(&b2, &k2);
        for (j, (&a, &b)) in o1.iter().zip(&o2).enumerate() {
            let mut d = (a ^ b) & m;
            while d != 0 {
                let bit = d.trailing_zeros() as usize;
                counts[j * w + bit] += 1;
                d &= d - 1;
            }
        }
    }
    let mut bits: Vec<CircuitBitBias> = counts
        .iter()
        .enumerate()
        .map(|(idx, &ones)| CircuitBitBias {
            word: idx / w,
            bit: idx % w,
            estimate: ParityEstimate::from_counts(samples, ones),
        })
        .collect();
    let biased_bits_at_z3 = bits.iter().filter(|b| b.estimate.z.abs() > 3.0).count();
    let max_abs_z = bits
        .iter()
        .map(|b| b.estimate.z.abs())
        .fold(0.0f64, f64::max);
    bits.sort_by(|a, b| {
        b.estimate
            .z
            .abs()
            .total_cmp(&a.estimate.z.abs())
            .then_with(|| a.word.cmp(&b.word))
            .then_with(|| a.bit.cmp(&b.bit))
    });
    bits.truncate(8);
    CircuitDifferentialSummary {
        samples,
        output_bits: out_bits,
        biased_bits_at_z3,
        max_abs_z,
        top_bits: bits,
    }
}

/// Sample the parity correlation of one linear trail on a circuit with
/// uniform random block and key words. Returns the estimate and the
/// observed correlation `1 - 2*p1` (the trail predicts the trail's signed
/// correlation).
pub fn sample_circuit_linear(
    circuit: &HashCircuit,
    trail: &LinearTrail,
    samples: u64,
    seed: u64,
) -> ParityEstimate {
    sample_circuit_linear_opt(circuit, None, trail, samples, seed)
}

/// Like [`sample_circuit_linear`], with the chaining value fixed to
/// `fixed_block` and only the message block (key) sampled uniformly.
pub fn sample_circuit_linear_fixed(
    circuit: &HashCircuit,
    trail: &LinearTrail,
    fixed_block: &[u64],
    samples: u64,
    seed: u64,
) -> ParityEstimate {
    sample_circuit_linear_opt(circuit, Some(fixed_block), trail, samples, seed)
}

fn sample_circuit_linear_opt(
    circuit: &HashCircuit,
    fixed_block: Option<&[u64]>,
    trail: &LinearTrail,
    samples: u64,
    seed: u64,
) -> ParityEstimate {
    assert_eq!(trail.output_mask.len(), circuit.block_words);
    assert_eq!(trail.input_block_mask.len(), circuit.block_words);
    assert_eq!(trail.input_key_mask.len(), circuit.key_words);
    assert!(samples > 0);
    let w = circuit.word_bits;
    let m = mask_w(w);
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut block = vec![0u64; circuit.block_words];
    let mut key = vec![0u64; circuit.key_words];
    let mut ones = 0u64;
    for _ in 0..samples {
        match fixed_block {
            Some(fb) => {
                assert_eq!(fb.len(), circuit.block_words);
                for (x, &v) in block.iter_mut().zip(fb) {
                    *x = v & m;
                }
            }
            None => {
                for x in &mut block {
                    *x = rng.gen::<u64>() & m;
                }
            }
        }
        for x in &mut key {
            *x = rng.gen::<u64>() & m;
        }
        let out = circuit.eval_words(&block, &key);
        let par = parity_dot(&out, &trail.output_mask)
            ^ parity_dot(&block, &trail.input_block_mask)
            ^ parity_dot(&key, &trail.input_key_mask);
        ones += par as u64;
    }
    ParityEstimate::from_counts(samples, ones)
}

/// One selected candidate from a full-hash scan.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HashScanCandidate {
    /// Input message bit index in the scan buffer.
    pub input_bit: usize,
    /// Output digest bit index (least significant bit of byte `bit / 8`).
    pub output_bit: usize,
    /// Search-phase estimate (maximum selected from many pairs, biased up).
    pub search: ParityEstimate,
    /// Fresh-sample confirmation with an independent seed.
    pub confirm: ParityEstimate,
}

/// Differential or linear scan summary over a hash digest.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HashScanSummary {
    /// Search samples per `(input, output)` bit pair.
    pub samples: u64,
    /// Input bits scanned.
    pub input_bits: usize,
    /// Output bits scanned.
    pub output_bits: usize,
    /// Largest `|z|` in the search phase (selected, not a clean test).
    pub max_search_abs_z: f64,
    /// Top candidates with fresh confirmations.
    pub top: Vec<HashScanCandidate>,
}

/// Options for the empirical full-hash scan.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HashEmpiricalOptions {
    /// Search samples per candidate pair.
    pub samples: u64,
    /// Fresh confirmation samples for each top candidate.
    pub confirm_samples: u64,
    /// Seed for the search phase (confirmation uses a derived seed).
    pub seed: u64,
    /// Message length in bytes (a single short message; padding is handled by
    /// the hash itself).
    pub message_bytes: usize,
    /// Number of leading message bits scanned.
    pub input_bits: usize,
    /// Number of top candidates confirmed.
    pub top_k: usize,
}

impl Default for HashEmpiricalOptions {
    fn default() -> Self {
        HashEmpiricalOptions {
            samples: 512,
            confirm_samples: 4096,
            seed: 0x4841_5348_4449_4646,
            message_bytes: 16,
            input_bits: 16,
            top_k: 3,
        }
    }
}

fn random_message(rng: &mut SmallRng, bytes: usize) -> Vec<u8> {
    let mut v = vec![0u8; bytes];
    rng.fill_bytes(&mut v);
    v
}

fn flip_message_bit(msg: &mut [u8], bit: usize) {
    msg[bit / 8] ^= 1u8 << (bit % 8);
}

fn digest_bit(digest: &[u8], bit: usize) -> bool {
    (digest[bit / 8] >> (bit % 8)) & 1 == 1
}

fn hash_differential_bit_estimate<H: HashFunction + ?Sized>(
    hash: &H,
    input_bit: usize,
    output_bit: usize,
    message_bytes: usize,
    samples: u64,
    seed: u64,
) -> ParityEstimate {
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut ones = 0u64;
    for _ in 0..samples {
        let mut a = random_message(&mut rng, message_bytes);
        let mut b = a.clone();
        flip_message_bit(&mut b, input_bit);
        let ha = hash.hash(&a);
        let hb = hash.hash(&b);
        ones += (digest_bit(&ha, output_bit) ^ digest_bit(&hb, output_bit)) as u64;
        let _ = &mut a;
    }
    ParityEstimate::from_counts(samples, ones)
}

fn hash_linear_pair_estimate<H: HashFunction + ?Sized>(
    hash: &H,
    input_bit: usize,
    output_bit: usize,
    message_bytes: usize,
    samples: u64,
    seed: u64,
) -> ParityEstimate {
    let mut rng = SmallRng::seed_from_u64(seed);
    let mut ones = 0u64;
    for _ in 0..samples {
        let m = random_message(&mut rng, message_bytes);
        let h = hash.hash(&m);
        let par = digest_bit(&h, output_bit) ^ (((m[input_bit / 8] >> (input_bit % 8)) & 1) == 1);
        ones += par as u64;
    }
    ParityEstimate::from_counts(samples, ones)
}

fn scan_hash_differential<H: HashFunction + ?Sized>(
    hash: &H,
    opts: &HashEmpiricalOptions,
    n_input_bits: usize,
    output_bits: usize,
) -> HashScanSummary {
    let mut all: Vec<(usize, usize, ParityEstimate)> = Vec::new();
    let mut rng = SmallRng::seed_from_u64(opts.seed);
    let mut a = vec![0u8; opts.message_bytes];
    let mut b = vec![0u8; opts.message_bytes];
    for input_bit in 0..n_input_bits {
        let mut counts = vec![0u64; output_bits];
        for _ in 0..opts.samples {
            rng.fill_bytes(&mut a);
            b.copy_from_slice(&a);
            flip_message_bit(&mut b, input_bit);
            let ha = hash.hash(&a);
            let hb = hash.hash(&b);
            for (j, c) in counts.iter_mut().enumerate() {
                *c += (digest_bit(&ha, j) ^ digest_bit(&hb, j)) as u64;
            }
        }
        for (output_bit, &ones) in counts.iter().enumerate() {
            all.push((
                input_bit,
                output_bit,
                ParityEstimate::from_counts(opts.samples, ones),
            ));
        }
    }
    let max_search_abs_z = all.iter().map(|(_, _, e)| e.z.abs()).fold(0.0f64, f64::max);
    all.sort_by(|x, y| y.2.z.abs().total_cmp(&x.2.z.abs()));
    all.truncate(opts.top_k);
    let top = all
        .into_iter()
        .map(|(input_bit, output_bit, search)| {
            let confirm = hash_differential_bit_estimate(
                hash,
                input_bit,
                output_bit,
                opts.message_bytes,
                opts.confirm_samples,
                opts.seed ^ 0xC0FF_EE00_5EED_0001,
            );
            HashScanCandidate {
                input_bit,
                output_bit,
                search,
                confirm,
            }
        })
        .collect();
    HashScanSummary {
        samples: opts.samples,
        input_bits: n_input_bits,
        output_bits,
        max_search_abs_z,
        top,
    }
}

fn scan_hash_linear<H: HashFunction + ?Sized>(
    hash: &H,
    opts: &HashEmpiricalOptions,
    n_input_bits: usize,
    output_bits: usize,
) -> HashScanSummary {
    let samples = opts.samples as usize;
    assert!(samples > 0 && samples.is_multiple_of(64));
    let words = samples / 64;
    let mut in_cols = vec![0u64; n_input_bits * words];
    let mut out_cols = vec![0u64; output_bits * words];
    let mut rng = SmallRng::seed_from_u64(opts.seed);
    for s in 0..samples {
        let m = random_message(&mut rng, opts.message_bytes);
        let h = hash.hash(&m);
        let w = s / 64;
        let bitpos = 1u64 << (s % 64);
        for i in 0..n_input_bits {
            if (m[i / 8] >> (i % 8)) & 1 == 1 {
                in_cols[i * words + w] |= bitpos;
            }
        }
        for j in 0..output_bits {
            if digest_bit(&h, j) {
                out_cols[j * words + w] |= bitpos;
            }
        }
    }
    let mut all: Vec<(usize, usize, ParityEstimate)> = Vec::new();
    for i in 0..n_input_bits {
        let a = &in_cols[i * words..(i + 1) * words];
        for j in 0..output_bits {
            let b = &out_cols[j * words..(j + 1) * words];
            let ones: u64 = a
                .iter()
                .zip(b)
                .map(|(x, y)| (x ^ y).count_ones() as u64)
                .sum();
            all.push((i, j, ParityEstimate::from_counts(opts.samples, ones)));
        }
    }
    let max_search_abs_z = all.iter().map(|(_, _, e)| e.z.abs()).fold(0.0f64, f64::max);
    all.sort_by(|x, y| y.2.z.abs().total_cmp(&x.2.z.abs()));
    all.truncate(opts.top_k);
    let top = all
        .into_iter()
        .map(|(input_bit, output_bit, search)| {
            let confirm = hash_linear_pair_estimate(
                hash,
                input_bit,
                output_bit,
                opts.message_bytes,
                opts.confirm_samples,
                opts.seed ^ 0xC0FF_EE00_5EED_0002,
            );
            HashScanCandidate {
                input_bit,
                output_bit,
                search,
                confirm,
            }
        })
        .collect();
    HashScanSummary {
        samples: opts.samples,
        input_bits: n_input_bits,
        output_bits,
        max_search_abs_z,
        top,
    }
}

/// Empirical differential and linear-parity scan of a full hash digest.
/// Leading message bits are scanned against single output bits; the top
/// candidates are re-measured with fresh samples. For model-based analysis
/// of reduced compression functions use [`sample_circuit_differential`] and
/// [`sample_circuit_linear`].
pub fn scan_hash_empirical<H: HashFunction + ?Sized>(
    hash: &H,
    opts: &HashEmpiricalOptions,
) -> (HashScanSummary, HashScanSummary) {
    let max_bits = opts.message_bytes * 8;
    let n_input_bits = opts.input_bits.min(max_bits);
    let output_bits = hash.output_bytes() * 8;
    assert!(opts.samples > 0 && opts.samples.is_multiple_of(64));
    assert!(opts.top_k > 0);
    let diff = scan_hash_differential(hash, opts, n_input_bits, output_bits);
    let lin = scan_hash_linear(hash, opts, n_input_bits, output_bits);
    (diff, lin)
}
