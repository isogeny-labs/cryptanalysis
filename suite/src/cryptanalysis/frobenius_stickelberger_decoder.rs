//! Lane 5: prescribed-element minimum circuits in Frobenius--Stickelberger jets.
//!
//! The solver in this module sees only a prime and public vectors.  In
//! particular, the elliptic-curve points used by the fixture evaluator are not
//! part of [`DecoderInput`].  The pinned quotient nullspace decoder (PQND)
//! contracts the prescribed vector, samples `(k+1)`-column information sets in
//! an affine permutation, lifts projective null vectors, and exactly resolves
//! degenerate information sets.  An exhaustive lower-weight screen certifies
//! minimum weight.

use blake3::Hasher;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const STUDY_ID: &str = "PFRS-L5-PQND-v1";
pub const SEED_DOMAIN: &str = "PFRS-L5-PQND-v1";
pub const PRNG_DOMAIN: &str = "PFRS-L5-PQND-v1/prng";
pub const NEXT_STUDY_ID: &str = "PFRS-L5-PQND-NEXT-v1";
pub const NEXT_SEED_DOMAIN: &str = "PFRS-L5-PQND-NEXT-v1";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cost {
    pub adds: u64,
    pub muls: u64,
    pub inversions: u64,
    pub candidate_solves: u64,
    pub subset_unrank_steps: u64,
    pub degenerate_solves: u64,
    pub schedule_gcd_steps: u64,
    #[serde(default)]
    pub rref_calls: u64,
    #[serde(default)]
    pub prng_blake3_blocks: u64,
    #[serde(default)]
    pub prng_uniform_draws: u64,
    #[serde(default)]
    pub list_insertions: u64,
    #[serde(default)]
    pub list_probes: u64,
    #[serde(default)]
    pub collision_candidates: u64,
    #[serde(default)]
    pub pivot_reuse_events: u64,
}

impl Cost {
    pub fn charged_ops(&self) -> u64 {
        self.adds + self.muls + self.inversions
    }

    /// Fully exposed successor unit work. This is not a wall-time estimate.
    pub fn unit_work(&self) -> u64 {
        self.charged_ops()
            + self.subset_unrank_steps
            + self.schedule_gcd_steps
            + self.degenerate_solves
            + self.rref_calls
            + self.prng_blake3_blocks
            + self.prng_uniform_draws
            + self.list_insertions
            + self.list_probes
            + self.collision_candidates
            + self.pivot_reuse_events
    }

    pub fn accumulate(&mut self, other: &Cost) {
        self.adds += other.adds;
        self.muls += other.muls;
        self.inversions += other.inversions;
        self.candidate_solves += other.candidate_solves;
        self.subset_unrank_steps += other.subset_unrank_steps;
        self.degenerate_solves += other.degenerate_solves;
        self.schedule_gcd_steps += other.schedule_gcd_steps;
        self.rref_calls += other.rref_calls;
        self.prng_blake3_blocks += other.prng_blake3_blocks;
        self.prng_uniform_draws += other.prng_uniform_draws;
        self.list_insertions += other.list_insertions;
        self.list_probes += other.list_probes;
        self.collision_candidates += other.collision_candidates;
        self.pivot_reuse_events += other.pivot_reuse_events;
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Circuit {
    pub support: Vec<usize>,
    pub coefficients: Vec<u64>,
}

impl Circuit {
    pub fn weight(&self) -> usize {
        self.support.len()
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecodeOutcome {
    pub circuit: Option<Circuit>,
    pub cost: Cost,
    pub exhaustive_hits: u64,
    pub information_sets_visited: u64,
    pub schedule_start: Option<u64>,
    pub schedule_stride: Option<u64>,
    #[serde(default)]
    pub peak_list_entries: u64,
    #[serde(default)]
    pub peak_list_bytes: u64,
    #[serde(default)]
    pub peak_rref_field_elements: u64,
    #[serde(default)]
    pub peak_auxiliary_bytes: u64,
    #[serde(default)]
    pub stern_zero_key_pairs: u64,
    #[serde(default)]
    pub stern_fallback_used: bool,
    pub error: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Point {
    pub x: u64,
    pub y: u64,
}

#[derive(Clone, Debug)]
pub struct DecoderInput<'a> {
    pub p: u64,
    pub k: usize,
    pub base: &'a [Vec<u64>],
    pub target: &'a [u64],
}

impl<'a> DecoderInput<'a> {
    pub fn validate(&self) -> Result<(), String> {
        if self.p < 5 {
            return Err("prime modulus is too small".into());
        }
        if self.k == 0 || self.k >= self.base.len() {
            return Err("require 0 < k < B".into());
        }
        if self.target.len() != self.k + 1 {
            return Err("target length must equal k+1".into());
        }
        if self.base.iter().any(|v| v.len() != self.k + 1) {
            return Err("every base vector must have length k+1".into());
        }
        if self.target.iter().all(|&x| x == 0) {
            return Err("target must be nonzero".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CellConfig {
    pub cell_id: String,
    pub k: usize,
    pub m: usize,
    #[serde(rename = "B")]
    pub b: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SeedManifest {
    pub study_id: String,
    pub master_seed_hex: String,
    pub cells: Vec<CellConfig>,
    pub replicate_ids: Vec<String>,
    pub target_ids: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FixtureRejection {
    pub target_id: String,
    pub attempt: u64,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicCase {
    pub case_id: String,
    pub cell_id: String,
    pub replicate: String,
    pub arm: String,
    pub k: usize,
    pub m: usize,
    pub b: usize,
    pub base: Vec<Vec<u64>>,
    pub targets: Vec<Vec<u64>>,
    pub jet_target_attempts: Vec<u64>,
    pub random_base_attempts: u64,
    pub rejections: Vec<FixtureRejection>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PublicBundle {
    pub study_id: String,
    pub curve_a: u64,
    pub curve_b: u64,
    pub p: u64,
    pub group_order: u64,
    pub cases: Vec<PublicCase>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CaseWitness {
    pub case_id: String,
    pub base_points: Option<Vec<Point>>,
    /// The target is `R`; the public prescribed vector is the jet of `-R`.
    pub target_points: Option<Vec<Point>>,
    pub supports: Vec<Vec<usize>>,
    pub coefficients: Vec<Vec<u64>>,
    pub planted_rank: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PrivateBundle {
    pub public: PublicBundle,
    pub witnesses: Vec<CaseWitness>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DerivedSeedReceipt {
    pub study_id: String,
    pub master_seed_hex: String,
    pub seeds: BTreeMap<String, String>,
}

pub fn add_mod(p: u64, a: u64, b: u64) -> u64 {
    ((a as u128 + b as u128) % p as u128) as u64
}

pub fn sub_mod(p: u64, a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { p - (b - a) }
}

pub fn mul_mod(p: u64, a: u64, b: u64) -> u64 {
    ((a as u128 * b as u128) % p as u128) as u64
}

pub fn inv_mod(p: u64, a: u64) -> Option<u64> {
    if a == 0 {
        return None;
    }
    let (mut old_r, mut r) = (a as i128, p as i128);
    let (mut old_s, mut s) = (1i128, 0i128);
    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
    }
    if old_r != 1 {
        return None;
    }
    Some(old_s.rem_euclid(p as i128) as u64)
}

fn counted_add(p: u64, a: u64, b: u64, cost: &mut Cost) -> u64 {
    cost.adds += 1;
    add_mod(p, a, b)
}

fn counted_sub(p: u64, a: u64, b: u64, cost: &mut Cost) -> u64 {
    cost.adds += 1;
    sub_mod(p, a, b)
}

fn counted_neg(p: u64, a: u64, cost: &mut Cost) -> u64 {
    cost.adds += 1;
    if a == 0 { 0 } else { p - a }
}

fn counted_mul(p: u64, a: u64, b: u64, cost: &mut Cost) -> u64 {
    cost.muls += 1;
    mul_mod(p, a, b)
}

fn counted_inv(p: u64, a: u64, cost: &mut Cost) -> Option<u64> {
    cost.inversions += 1;
    inv_mod(p, a)
}

#[derive(Clone, Debug)]
struct Rref {
    matrix: Vec<Vec<u64>>,
    pivots: Vec<(usize, usize)>,
}

fn rref(input: &[Vec<u64>], p: u64, cost: &mut Cost) -> Rref {
    cost.rref_calls += 1;
    if input.is_empty() {
        return Rref {
            matrix: Vec::new(),
            pivots: Vec::new(),
        };
    }
    let rows = input.len();
    let cols = input[0].len();
    let mut a = input.to_vec();
    let mut pivots = Vec::new();
    let mut rank = 0usize;
    for col in 0..cols {
        let Some(pivot) = (rank..rows).find(|&r| a[r][col] != 0) else {
            continue;
        };
        a.swap(rank, pivot);
        let inv = counted_inv(p, a[rank][col], cost).expect("nonzero pivot");
        for j in col..cols {
            if a[rank][j] != 0 {
                a[rank][j] = counted_mul(p, a[rank][j], inv, cost);
            }
        }
        for r in 0..rows {
            if r == rank || a[r][col] == 0 {
                continue;
            }
            let factor = a[r][col];
            for j in col..cols {
                if a[rank][j] != 0 {
                    let term = counted_mul(p, factor, a[rank][j], cost);
                    a[r][j] = counted_sub(p, a[r][j], term, cost);
                }
            }
        }
        pivots.push((rank, col));
        rank += 1;
        if rank == rows {
            break;
        }
    }
    Rref { matrix: a, pivots }
}

/// RREF with an explicitly updated row transform. Pivot search is restricted to
/// `input`; every row operation is also applied to the square `transform`.
fn rref_with_transform(
    input: &[Vec<u64>],
    transform: &[Vec<u64>],
    p: u64,
    cost: &mut Cost,
) -> (Rref, Vec<Vec<u64>>) {
    cost.rref_calls += 1;
    let rows = input.len();
    let cols = input.first().map_or(0, Vec::len);
    assert_eq!(transform.len(), rows);
    assert!(transform.iter().all(|row| row.len() == rows));
    let mut a = input.to_vec();
    let mut u = transform.to_vec();
    let mut pivots = Vec::new();
    let mut rank = 0usize;
    for col in 0..cols {
        let Some(pivot) = (rank..rows).find(|&r| a[r][col] != 0) else {
            continue;
        };
        a.swap(rank, pivot);
        u.swap(rank, pivot);
        let inv = counted_inv(p, a[rank][col], cost).expect("nonzero pivot");
        for j in col..cols {
            if a[rank][j] != 0 {
                a[rank][j] = counted_mul(p, a[rank][j], inv, cost);
            }
        }
        for j in 0..rows {
            if u[rank][j] != 0 {
                u[rank][j] = counted_mul(p, u[rank][j], inv, cost);
            }
        }
        for r in 0..rows {
            if r == rank || a[r][col] == 0 {
                continue;
            }
            let factor = a[r][col];
            for j in col..cols {
                if a[rank][j] != 0 {
                    let term = counted_mul(p, factor, a[rank][j], cost);
                    a[r][j] = counted_sub(p, a[r][j], term, cost);
                }
            }
            for j in 0..rows {
                if u[rank][j] != 0 {
                    let term = counted_mul(p, factor, u[rank][j], cost);
                    u[r][j] = counted_sub(p, u[r][j], term, cost);
                }
            }
        }
        pivots.push((rank, col));
        rank += 1;
        if rank == rows {
            break;
        }
    }
    (Rref { matrix: a, pivots }, u)
}

/// Solve `w = sum c_i v_i` on one support, requiring independent columns and
/// nonzero coefficients.  Those conditions make the returned support a circuit.
fn solve_target(
    base: &[Vec<u64>],
    target: &[u64],
    support: &[usize],
    p: u64,
    cost: &mut Cost,
) -> Option<Circuit> {
    cost.candidate_solves += 1;
    let m = target.len();
    let t = support.len();
    if t == 0 || t > m {
        return None;
    }
    let mut augmented = vec![vec![0u64; t + 1]; m];
    for (row, out) in augmented.iter_mut().enumerate() {
        for (j, &index) in support.iter().enumerate() {
            out[j] = base[index][row];
        }
        out[t] = target[row];
    }
    let reduced = rref(&augmented, p, cost);
    if reduced.pivots.iter().any(|&(_, col)| col == t) {
        return None;
    }
    let variable_pivots: Vec<(usize, usize)> = reduced
        .pivots
        .iter()
        .copied()
        .filter(|&(_, col)| col < t)
        .collect();
    if variable_pivots.len() != t {
        return None;
    }
    let mut coefficients = vec![0u64; t];
    for &(row, col) in &variable_pivots {
        coefficients[col] = reduced.matrix[row][t];
    }
    if coefficients.contains(&0) {
        return None;
    }
    Some(Circuit {
        support: support.to_vec(),
        coefficients,
    })
}

fn verify_circuit_counted(
    base: &[Vec<u64>],
    target: &[u64],
    circuit: &Circuit,
    p: u64,
    cost: &mut Cost,
) -> bool {
    if circuit.support.len() != circuit.coefficients.len() || circuit.support.is_empty() {
        return false;
    }
    let mut seen = vec![false; base.len()];
    for &index in &circuit.support {
        if index >= base.len() || seen[index] {
            return false;
        }
        seen[index] = true;
    }
    if circuit.coefficients.contains(&0) {
        return false;
    }
    for (row, &wanted) in target.iter().enumerate() {
        let mut acc = 0u64;
        for (&index, &coefficient) in circuit.support.iter().zip(&circuit.coefficients) {
            let term = counted_mul(p, coefficient, base[index][row], cost);
            acc = counted_add(p, acc, term, cost);
        }
        if acc != wanted {
            return false;
        }
    }
    true
}

pub fn verify_circuit(base: &[Vec<u64>], target: &[u64], circuit: &Circuit, p: u64) -> bool {
    verify_circuit_counted(base, target, circuit, p, &mut Cost::default())
}

pub fn binomial(n: usize, k: usize) -> u64 {
    if k > n {
        return 0;
    }
    let k = k.min(n - k);
    let mut result = 1u128;
    for i in 0..k {
        result = result * (n - i) as u128 / (i + 1) as u128;
    }
    u64::try_from(result).expect("panel binomial fits u64")
}

/// Lexicographic combination unranking, with `0 <= index < binomial(n,k)`.
pub fn unrank_combination(mut index: u64, n: usize, k: usize) -> Vec<usize> {
    assert!(k > 0 && k <= n && index < binomial(n, k));
    let mut out = Vec::with_capacity(k);
    let mut start = 0usize;
    for position in 0..k {
        let remaining = k - position - 1;
        let last = n - remaining - 1;
        let mut chosen = None;
        for x in start..=last {
            let count = binomial(n - x - 1, remaining);
            if index < count {
                chosen = Some(x);
                break;
            }
            index -= count;
        }
        let x = chosen.expect("combination index is in range");
        out.push(x);
        start = x + 1;
    }
    out
}

pub fn exhaustive_decode(input: &DecoderInput<'_>) -> DecodeOutcome {
    let mut outcome = DecodeOutcome::default();
    if let Err(error) = input.validate() {
        outcome.error = Some(error);
        return outcome;
    }
    for weight in 1..=input.k {
        let mut first = None;
        let mut hits = 0u64;
        for index in 0..binomial(input.base.len(), weight) {
            let support = unrank_combination(index, input.base.len(), weight);
            outcome.cost.subset_unrank_steps += 1;
            if let Some(circuit) = solve_target(
                input.base,
                input.target,
                &support,
                input.p,
                &mut outcome.cost,
            ) {
                hits += 1;
                if first.is_none() {
                    assert!(verify_circuit_counted(
                        input.base,
                        input.target,
                        &circuit,
                        input.p,
                        &mut outcome.cost,
                    ));
                    first = Some(circuit);
                }
            }
        }
        outcome.exhaustive_hits = hits;
        if first.is_some() {
            outcome.circuit = first;
            return outcome;
        }
    }
    outcome
}

fn projected_matrix(projected: &[Vec<u64>], sample: &[usize]) -> Vec<Vec<u64>> {
    let k = sample.len() - 1;
    let mut columns = vec![vec![0u64; sample.len()]; k];
    for (j, &index) in sample.iter().enumerate() {
        for row in 0..k {
            columns[row][j] = projected[index][row];
        }
    }
    columns
}

fn nullspace_from_rref(reduced: &Rref, columns: usize, p: u64, cost: &mut Cost) -> Vec<Vec<u64>> {
    let pivot_columns: Vec<usize> = reduced.pivots.iter().map(|&(_, col)| col).collect();
    let mut basis = Vec::new();
    for free in 0..columns {
        if pivot_columns.contains(&free) {
            continue;
        }
        let mut vector = vec![0u64; columns];
        vector[free] = 1;
        for &(row, col) in &reduced.pivots {
            vector[col] = counted_neg(p, reduced.matrix[row][free], cost);
        }
        basis.push(vector);
    }
    basis
}

fn quotient_nullspace(
    projected: &[Vec<u64>],
    sample: &[usize],
    p: u64,
    cost: &mut Cost,
) -> Vec<Vec<u64>> {
    cost.candidate_solves += 1;
    let columns = projected_matrix(projected, sample);
    let reduced = rref(&columns, p, cost);
    nullspace_from_rref(&reduced, sample.len(), p, cost)
}

fn gcd_with_steps(mut a: u64, mut b: u64, cost: &mut Cost) -> u64 {
    while b != 0 {
        cost.schedule_gcd_steps += 1;
        (a, b) = (b, a % b);
    }
    a
}

#[derive(Clone, Debug)]
struct SeedStream {
    seed: [u8; 32],
    counter: u64,
    block: [u8; 32],
    offset: usize,
}

impl SeedStream {
    fn new(seed: [u8; 32]) -> Self {
        Self {
            seed,
            counter: 0,
            block: [0u8; 32],
            offset: 32,
        }
    }

    fn refill(&mut self) {
        let mut hasher = Hasher::new();
        hasher.update(PRNG_DOMAIN.as_bytes());
        hasher.update(&[0]);
        hasher.update(&self.seed);
        hasher.update(&self.counter.to_le_bytes());
        self.block = *hasher.finalize().as_bytes();
        self.counter += 1;
        self.offset = 0;
    }

    fn next_u64(&mut self) -> u64 {
        if self.offset > 24 {
            self.refill();
        }
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&self.block[self.offset..self.offset + 8]);
        self.offset += 8;
        u64::from_le_bytes(bytes)
    }

    fn next_u64_counted(&mut self, cost: &mut Cost) -> u64 {
        if self.offset > 24 {
            self.refill();
            cost.prng_blake3_blocks += 1;
        }
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&self.block[self.offset..self.offset + 8]);
        self.offset += 8;
        u64::from_le_bytes(bytes)
    }

    fn uniform_below_counted(&mut self, n: u64, cost: &mut Cost) -> u64 {
        cost.prng_uniform_draws += 1;
        assert!(n > 0);
        let full = 1u128 << 64;
        let zone = full - full % n as u128;
        loop {
            let x = self.next_u64_counted(cost);
            if (x as u128) < zone {
                return x % n;
            }
        }
    }

    fn uniform_below(&mut self, n: u64) -> u64 {
        assert!(n > 0);
        let full = 1u128 << 64;
        let zone = full - full % n as u128;
        loop {
            let x = self.next_u64();
            if (x as u128) < zone {
                return x % n;
            }
        }
    }
}

pub fn derive_seed(master: &[u8; 32], stream_id: &str) -> [u8; 32] {
    let mut hasher = Hasher::new();
    hasher.update(SEED_DOMAIN.as_bytes());
    hasher.update(&[0]);
    hasher.update(master);
    hasher.update(stream_id.as_bytes());
    *hasher.finalize().as_bytes()
}

pub fn decode_stream_id(cell: &str, replicate: &str, target: &str, arm: &str) -> String {
    format!("cell={cell}/replicate={replicate}/target={target}/arm={arm}/phase=decoder/attempt=0")
}

pub fn derive_next_seed(master: &[u8; 32], stream_id: &str) -> [u8; 32] {
    let mut hasher = Hasher::new();
    hasher.update(NEXT_SEED_DOMAIN.as_bytes());
    hasher.update(&[0]);
    hasher.update(master);
    hasher.update(stream_id.as_bytes());
    *hasher.finalize().as_bytes()
}

pub fn next_stream_id(cell: &str, replicate: &str, target: &str, arm: &str, phase: &str) -> String {
    format!(
        "study={NEXT_STUDY_ID}/cell={cell}/replicate={replicate}/target={target}/arm={arm}/phase={phase}/attempt=0"
    )
}

pub fn pqnd_decode(input: &DecoderInput<'_>, decoder_seed: [u8; 32]) -> DecodeOutcome {
    let mut outcome = DecodeOutcome::default();
    outcome.cost.prng_blake3_blocks += 1; // child-seed KDF
    if let Err(error) = input.validate() {
        outcome.error = Some(error);
        return outcome;
    }
    let b = input.base.len();
    let k = input.k;

    // Exact minimum-weight certificate: exclude every lower-weight circuit.
    for weight in 1..k {
        let mut first = None;
        let mut hits = 0u64;
        for index in 0..binomial(b, weight) {
            let support = unrank_combination(index, b, weight);
            outcome.cost.subset_unrank_steps += 1;
            if let Some(circuit) = solve_target(
                input.base,
                input.target,
                &support,
                input.p,
                &mut outcome.cost,
            ) {
                hits += 1;
                if first.is_none() {
                    assert!(verify_circuit_counted(
                        input.base,
                        input.target,
                        &circuit,
                        input.p,
                        &mut outcome.cost,
                    ));
                    first = Some(circuit);
                }
            }
        }
        outcome.exhaustive_hits = hits;
        if first.is_some() {
            outcome.circuit = first;
            return outcome;
        }
    }

    // Contract the prescribed vector.  Row `pivot` is eliminated; the quotient
    // has exactly k coordinates.
    let pivot = input
        .target
        .iter()
        .position(|&x| x != 0)
        .expect("validated target");
    let pivot_inv =
        counted_inv(input.p, input.target[pivot], &mut outcome.cost).expect("nonzero target pivot");
    let mut ratios = Vec::new();
    for row in 0..=k {
        if row != pivot {
            ratios.push((
                row,
                counted_mul(input.p, input.target[row], pivot_inv, &mut outcome.cost),
            ));
        }
    }
    let mut projected = vec![vec![0u64; k]; b];
    outcome.peak_rref_field_elements = (k * (k + 1)) as u64;
    outcome.peak_auxiliary_bytes = ((b * k + k * (k + 1)) * 8) as u64;
    for (i, vector) in input.base.iter().enumerate() {
        for (quotient_row, &(source_row, ratio)) in ratios.iter().enumerate() {
            projected[i][quotient_row] = if ratio == 0 {
                vector[source_row]
            } else {
                let term = counted_mul(input.p, ratio, vector[pivot], &mut outcome.cost);
                counted_sub(input.p, vector[source_row], term, &mut outcome.cost)
            };
        }
    }

    let total = binomial(b, k + 1);
    let mut stream = SeedStream::new(decoder_seed);
    let start = stream.uniform_below_counted(total, &mut outcome.cost);
    let mut stride = 1 + stream.uniform_below_counted(total - 1, &mut outcome.cost);
    while gcd_with_steps(total, stride, &mut outcome.cost) != 1 {
        stride = 1 + stream.uniform_below_counted(total - 1, &mut outcome.cost);
    }
    outcome.schedule_start = Some(start);
    outcome.schedule_stride = Some(stride);

    for step in 0..total {
        let index = ((start as u128 + step as u128 * stride as u128) % total as u128) as u64;
        let sample = unrank_combination(index, b, k + 1);
        outcome.cost.subset_unrank_steps += 1;
        outcome.information_sets_visited += 1;
        let nullspace = quotient_nullspace(&projected, &sample, input.p, &mut outcome.cost);
        if nullspace.len() == 1 {
            let dependency = &nullspace[0];
            // Lift V*c = lambda*w at the eliminated coordinate.
            let mut numerator = 0u64;
            for (&column, &coefficient) in sample.iter().zip(dependency) {
                let term = counted_mul(
                    input.p,
                    coefficient,
                    input.base[column][pivot],
                    &mut outcome.cost,
                );
                numerator = counted_add(input.p, numerator, term, &mut outcome.cost);
            }
            let lambda = counted_mul(input.p, numerator, pivot_inv, &mut outcome.cost);
            if lambda == 0 {
                continue; // base-only dependency: the prescribed vector is absent
            }
            let support_size = dependency.iter().filter(|&&c| c != 0).count();
            if support_size != k {
                continue;
            }
            let lambda_inv = counted_inv(input.p, lambda, &mut outcome.cost)
                .expect("nonzero lifted target coefficient");
            let mut support = Vec::with_capacity(k);
            let mut coefficients = Vec::with_capacity(k);
            for (&column, &coefficient) in sample.iter().zip(dependency) {
                if coefficient != 0 {
                    support.push(column);
                    coefficients.push(counted_mul(
                        input.p,
                        coefficient,
                        lambda_inv,
                        &mut outcome.cost,
                    ));
                }
            }
            let circuit = Circuit {
                support,
                coefficients,
            };
            if verify_circuit_counted(
                input.base,
                input.target,
                &circuit,
                input.p,
                &mut outcome.cost,
            ) {
                outcome.circuit = Some(circuit);
                return outcome;
            }
        } else if nullspace.len() > 1 {
            // A degenerate information set can hide the desired circuit in a
            // larger nullspace.  Resolve every k-subset exactly and charge it.
            for omitted in 0..=k {
                let support: Vec<usize> = sample
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != omitted)
                    .map(|(_, &column)| column)
                    .collect();
                outcome.cost.subset_unrank_steps += 1;
                outcome.cost.degenerate_solves += 1;
                if let Some(circuit) = solve_target(
                    input.base,
                    input.target,
                    &support,
                    input.p,
                    &mut outcome.cost,
                ) {
                    assert!(verify_circuit_counted(
                        input.base,
                        input.target,
                        &circuit,
                        input.p,
                        &mut outcome.cost,
                    ));
                    outcome.circuit = Some(circuit);
                    return outcome;
                }
            }
        }
    }
    outcome
}

fn lower_weight_screen(input: &DecoderInput<'_>, outcome: &mut DecodeOutcome) -> bool {
    for weight in 1..input.k {
        let mut first = None;
        let mut hits = 0u64;
        for index in 0..binomial(input.base.len(), weight) {
            let support = unrank_combination(index, input.base.len(), weight);
            outcome.cost.subset_unrank_steps += 1;
            if let Some(circuit) = solve_target(
                input.base,
                input.target,
                &support,
                input.p,
                &mut outcome.cost,
            ) {
                hits += 1;
                if first.is_none() {
                    assert!(verify_circuit_counted(
                        input.base,
                        input.target,
                        &circuit,
                        input.p,
                        &mut outcome.cost,
                    ));
                    first = Some(circuit);
                }
            }
        }
        outcome.exhaustive_hits = hits;
        if first.is_some() {
            outcome.circuit = first;
            return true;
        }
    }
    false
}

fn canonicalize_circuit(circuit: &mut Circuit) {
    let mut pairs: Vec<(usize, u64)> = circuit
        .support
        .iter()
        .copied()
        .zip(circuit.coefficients.iter().copied())
        .collect();
    pairs.sort_by_key(|&(index, _)| index);
    circuit.support = pairs.iter().map(|&(index, _)| index).collect();
    circuit.coefficients = pairs.iter().map(|&(_, coefficient)| coefficient).collect();
}

/// Advance Knuth's revolving-door combination order by one column swap.
/// `state` has `k+1` entries: the ordered combination and sentinel `n`.
pub fn revolving_door_next(state: &mut [usize], n: usize, k: usize) -> bool {
    assert_eq!(state.len(), k + 1);
    assert_eq!(state[k], n);
    if k == 0 || k == n {
        return false;
    }
    if k % 2 == 1 {
        if state[0] + 1 < state[1] {
            state[0] += 1;
            return true;
        }
        let mut j = 1usize;
        while j < k {
            if state[j] > j {
                state[j] = state[j - 1];
                state[j - 1] = j - 1;
                return true;
            }
            j += 1;
            if state[j] + 1 < state[j + 1] {
                state[j - 1] = state[j];
                state[j] += 1;
                return true;
            }
            j += 1;
        }
        false
    } else {
        if state[0] > 0 {
            state[0] -= 1;
            return true;
        }
        let mut j = 1usize;
        if state[j] + 1 < state[j + 1] {
            state[j - 1] = state[j];
            state[j] += 1;
            return true;
        }
        j += 1;
        while j < k {
            if state[j] > j {
                state[j] = state[j - 1];
                state[j - 1] = j - 1;
                return true;
            }
            j += 1;
            if state[j] + 1 < state[j + 1] {
                state[j - 1] = state[j];
                state[j] += 1;
                return true;
            }
            j += 1;
        }
        false
    }
}

fn contract_target(
    input: &DecoderInput<'_>,
    outcome: &mut DecodeOutcome,
) -> (usize, u64, Vec<Vec<u64>>) {
    let b = input.base.len();
    let k = input.k;
    let pivot = input
        .target
        .iter()
        .position(|&x| x != 0)
        .expect("validated target");
    let pivot_inv =
        counted_inv(input.p, input.target[pivot], &mut outcome.cost).expect("nonzero target pivot");
    let mut ratios = Vec::new();
    for row in 0..=k {
        if row != pivot {
            ratios.push((
                row,
                counted_mul(input.p, input.target[row], pivot_inv, &mut outcome.cost),
            ));
        }
    }
    let mut projected = vec![vec![0u64; k]; b];
    for (i, vector) in input.base.iter().enumerate() {
        for (quotient_row, &(source_row, ratio)) in ratios.iter().enumerate() {
            projected[i][quotient_row] = if ratio == 0 {
                vector[source_row]
            } else {
                let term = counted_mul(input.p, ratio, vector[pivot], &mut outcome.cost);
                counted_sub(input.p, vector[source_row], term, &mut outcome.cost)
            };
        }
    }
    (pivot, pivot_inv, projected)
}

fn pqnd_gray_decode(
    input: &DecoderInput<'_>,
    decoder_seed: [u8; 32],
    reuse: bool,
) -> DecodeOutcome {
    let mut outcome = DecodeOutcome::default();
    outcome.cost.prng_blake3_blocks += 1; // child-seed KDF
    if let Err(error) = input.validate() {
        outcome.error = Some(error);
        return outcome;
    }
    if lower_weight_screen(input, &mut outcome) {
        return outcome;
    }
    let b = input.base.len();
    let k = input.k;
    let (pivot, pivot_inv, projected) = contract_target(input, &mut outcome);
    outcome.peak_rref_field_elements = (k * (k + 1)) as u64;
    outcome.peak_auxiliary_bytes = ((b * k + k * (k + 1)) * 8) as u64;
    if reuse {
        outcome.peak_auxiliary_bytes += (k * k * 8) as u64;
    }

    let mut stream = SeedStream::new(decoder_seed);
    let mut permutation: Vec<usize> = (0..b).collect();
    for i in 0..b {
        let j = i + stream.uniform_below_counted((b - i) as u64, &mut outcome.cost) as usize;
        permutation.swap(i, j);
    }
    outcome.schedule_start = Some(0);
    let total = binomial(b, k + 1);
    let mut door: Vec<usize> = (0..k + 1).collect();
    door.push(b);
    let mut reused_state: Option<(Vec<usize>, Rref, Vec<Vec<u64>>)> = None;

    for step in 0..total {
        if step > 0 {
            assert!(revolving_door_next(&mut door, b, k + 1));
        }
        let current: Vec<usize> = door[..k + 1]
            .iter()
            .map(|&index| permutation[index])
            .collect();
        outcome.cost.subset_unrank_steps += 1;
        outcome.information_sets_visited += 1;

        let (sample, nullspace) = if reuse {
            outcome.cost.candidate_solves += 1;
            if let Some((mut previous, reduced, transform)) = reused_state.take() {
                let departed = previous
                    .iter()
                    .position(|index| !current.contains(index))
                    .expect("revolving-door departure");
                let entering = *current
                    .iter()
                    .find(|index| !previous.contains(index))
                    .expect("revolving-door arrival");
                let mut entering_column = vec![0u64; k];
                for (row, out) in entering_column.iter_mut().enumerate() {
                    let mut acc = 0u64;
                    for j in 0..k {
                        let term = counted_mul(
                            input.p,
                            transform[row][j],
                            projected[entering][j],
                            &mut outcome.cost,
                        );
                        acc = counted_add(input.p, acc, term, &mut outcome.cost);
                    }
                    *out = acc;
                }
                let mut next_matrix = reduced.matrix;
                for row in 0..k {
                    next_matrix[row][departed] = entering_column[row];
                }
                previous[departed] = entering;
                outcome.cost.pivot_reuse_events += 1;
                let (next_reduced, next_transform) =
                    rref_with_transform(&next_matrix, &transform, input.p, &mut outcome.cost);
                let nullspace =
                    nullspace_from_rref(&next_reduced, k + 1, input.p, &mut outcome.cost);
                reused_state = Some((previous.clone(), next_reduced, next_transform));
                (previous, nullspace)
            } else {
                let matrix = projected_matrix(&projected, &current);
                let identity: Vec<Vec<u64>> = (0..k)
                    .map(|row| (0..k).map(|col| if row == col { 1 } else { 0 }).collect())
                    .collect();
                let (reduced, transform) =
                    rref_with_transform(&matrix, &identity, input.p, &mut outcome.cost);
                let nullspace = nullspace_from_rref(&reduced, k + 1, input.p, &mut outcome.cost);
                reused_state = Some((current.clone(), reduced, transform));
                (current, nullspace)
            }
        } else {
            let nullspace = quotient_nullspace(&projected, &current, input.p, &mut outcome.cost);
            (current, nullspace)
        };

        if nullspace.len() == 1 {
            let dependency = &nullspace[0];
            let mut numerator = 0u64;
            for (&column, &coefficient) in sample.iter().zip(dependency) {
                let term = counted_mul(
                    input.p,
                    coefficient,
                    input.base[column][pivot],
                    &mut outcome.cost,
                );
                numerator = counted_add(input.p, numerator, term, &mut outcome.cost);
            }
            let lambda = counted_mul(input.p, numerator, pivot_inv, &mut outcome.cost);
            if lambda == 0 {
                continue;
            }
            if dependency.iter().filter(|&&c| c != 0).count() != k {
                continue;
            }
            let lambda_inv = counted_inv(input.p, lambda, &mut outcome.cost)
                .expect("nonzero lifted target coefficient");
            let mut support = Vec::with_capacity(k);
            let mut coefficients = Vec::with_capacity(k);
            for (&column, &coefficient) in sample.iter().zip(dependency) {
                if coefficient != 0 {
                    support.push(column);
                    coefficients.push(counted_mul(
                        input.p,
                        coefficient,
                        lambda_inv,
                        &mut outcome.cost,
                    ));
                }
            }
            let mut circuit = Circuit {
                support,
                coefficients,
            };
            canonicalize_circuit(&mut circuit);
            if verify_circuit_counted(
                input.base,
                input.target,
                &circuit,
                input.p,
                &mut outcome.cost,
            ) {
                outcome.circuit = Some(circuit);
                return outcome;
            }
        } else if nullspace.len() > 1 {
            for omitted in 0..=k {
                let support: Vec<usize> = sample
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != omitted)
                    .map(|(_, &column)| column)
                    .collect();
                outcome.cost.subset_unrank_steps += 1;
                outcome.cost.degenerate_solves += 1;
                if let Some(mut circuit) = solve_target(
                    input.base,
                    input.target,
                    &support,
                    input.p,
                    &mut outcome.cost,
                ) {
                    canonicalize_circuit(&mut circuit);
                    assert!(verify_circuit_counted(
                        input.base,
                        input.target,
                        &circuit,
                        input.p,
                        &mut outcome.cost,
                    ));
                    outcome.circuit = Some(circuit);
                    return outcome;
                }
            }
        }
    }
    outcome
}

pub fn pqnd_gray_fresh_decode(input: &DecoderInput<'_>, decoder_seed: [u8; 32]) -> DecodeOutcome {
    pqnd_gray_decode(input, decoder_seed, false)
}

pub fn pqnd_pivot_reuse_decode(input: &DecoderInput<'_>, decoder_seed: [u8; 32]) -> DecodeOutcome {
    pqnd_gray_decode(input, decoder_seed, true)
}

#[allow(clippy::too_many_arguments)]
fn stern_candidate(
    reduced: &Rref,
    redundancy: &[usize],
    a: usize,
    b: usize,
    left_scale: u64,
    right_scale: u64,
    base_len: usize,
    k: usize,
    input: &DecoderInput<'_>,
    cost: &mut Cost,
) -> Option<Circuit> {
    let m = k + 1;
    let n = base_len + 1;
    let p = input.p;
    let mut full = vec![0u64; n];
    let mut weight = 2usize;
    for row in 0..m {
        let left = counted_mul(p, reduced.matrix[row][m + a], left_scale, cost);
        let right = counted_mul(p, reduced.matrix[row][m + b], right_scale, cost);
        let value = counted_sub(p, right, left, cost);
        if row < 2 {
            if value != 0 {
                return None;
            }
        } else {
            if value != 0 {
                weight += 1;
            }
            full[redundancy[row]] = value;
        }
    }
    full[a] = left_scale;
    full[b] = counted_neg(p, right_scale, cost);
    let target_coefficient = full[base_len];
    if weight != k + 1 || target_coefficient == 0 {
        return None;
    }
    let target_inv = counted_inv(p, target_coefficient, cost)?;
    let mut support = Vec::with_capacity(k);
    let mut coefficients = Vec::with_capacity(k);
    for (index, &coefficient) in full.iter().take(base_len).enumerate() {
        if coefficient != 0 {
            support.push(index);
            coefficients.push(counted_mul(p, coefficient, target_inv, cost));
        }
    }
    let circuit = Circuit {
        support,
        coefficients,
    };
    if verify_circuit_counted(input.base, input.target, &circuit, p, cost) {
        Some(circuit)
    } else {
        None
    }
}

/// Exact prescribed-target projective Stern with frozen `p=1`, `ell=2`.
pub fn projective_stern_decode(input: &DecoderInput<'_>, decoder_seed: [u8; 32]) -> DecodeOutcome {
    let mut outcome = DecodeOutcome::default();
    outcome.cost.prng_blake3_blocks += 1; // child-seed KDF
    if let Err(error) = input.validate() {
        outcome.error = Some(error);
        return outcome;
    }
    if lower_weight_screen(input, &mut outcome) {
        return outcome;
    }
    let b = input.base.len();
    let k = input.k;
    let m = k + 1;
    let n = b + 1;
    let p = input.p;
    let mut h = vec![vec![0u64; n]; m];
    for row in 0..m {
        for (col, vector) in input.base.iter().enumerate() {
            h[row][col] = vector[row];
        }
        h[row][b] = counted_neg(p, input.target[row], &mut outcome.cost);
    }

    let total = binomial(n, m);
    let mut stream = SeedStream::new(decoder_seed);
    let start = stream.uniform_below_counted(total, &mut outcome.cost);
    let mut stride = 1 + stream.uniform_below_counted(total - 1, &mut outcome.cost);
    while gcd_with_steps(total, stride, &mut outcome.cost) != 1 {
        stride = 1 + stream.uniform_below_counted(total - 1, &mut outcome.cost);
    }
    outcome.schedule_start = Some(start);
    outcome.schedule_stride = Some(stride);

    for step in 0..total {
        let index = ((start as u128 + step as u128 * stride as u128) % total as u128) as u64;
        let redundancy = unrank_combination(index, n, m);
        outcome.cost.subset_unrank_steps += 1;
        outcome.information_sets_visited += 1;
        outcome.cost.candidate_solves += 1;
        let mut augmented = vec![vec![0u64; m + n]; m];
        for row in 0..m {
            for (j, &column) in redundancy.iter().enumerate() {
                augmented[row][j] = h[row][column];
            }
            augmented[row][m..].copy_from_slice(&h[row]);
        }
        let reduced = rref(&augmented, p, &mut outcome.cost);
        outcome.peak_rref_field_elements =
            outcome.peak_rref_field_elements.max((m * (m + n)) as u64);
        let invertible = reduced.pivots.len() == m
            && reduced
                .pivots
                .iter()
                .enumerate()
                .all(|(row, &(actual_row, col))| actual_row == row && col == row);
        if !invertible {
            continue;
        }
        let in_redundancy = |column: usize| redundancy.contains(&column);
        let information: Vec<usize> = (0..n).filter(|&col| !in_redundancy(col)).collect();
        let mut left: BTreeMap<(u64, u64), Vec<(u64, usize)>> = BTreeMap::new();
        let mut right: BTreeMap<(u64, u64), Vec<(u64, usize)>> = BTreeMap::new();
        for &column in &information {
            let first = reduced.matrix[0][m + column];
            let second = reduced.matrix[1][m + column];
            let (key, scale) = if first != 0 {
                let inv = counted_inv(p, first, &mut outcome.cost).expect("nonzero key");
                ((1, counted_mul(p, second, inv, &mut outcome.cost)), inv)
            } else if second != 0 {
                let inv = counted_inv(p, second, &mut outcome.cost).expect("nonzero key");
                ((0, 1), inv)
            } else {
                ((0, 0), 1)
            };
            left.entry(key).or_default().push((scale, column));
            right.entry(key).or_default().push((scale, column));
            outcome.cost.list_insertions += 2;
        }
        let list_entries = (2 * information.len()) as u64;
        let list_bytes = list_entries * 32;
        outcome.peak_list_entries = outcome.peak_list_entries.max(list_entries);
        outcome.peak_list_bytes = outcome.peak_list_bytes.max(list_bytes);
        outcome.peak_auxiliary_bytes = outcome
            .peak_auxiliary_bytes
            .max(outcome.peak_rref_field_elements * 8 + list_bytes + (n * 8) as u64);

        for (key, left_entries) in &left {
            for &(left_scale, a) in left_entries {
                outcome.cost.list_probes += 1;
                let Some(right_entries) = right.get(key) else {
                    continue;
                };
                for &(right_scale, b) in right_entries {
                    if a >= b {
                        continue;
                    }
                    if *key == (0, 0) {
                        outcome.stern_zero_key_pairs += 1;
                        for alpha in 1..p {
                            outcome.cost.collision_candidates += 1;
                            if let Some(circuit) = stern_candidate(
                                &reduced,
                                &redundancy,
                                a,
                                b,
                                1,
                                alpha,
                                input.base.len(),
                                k,
                                input,
                                &mut outcome.cost,
                            ) {
                                outcome.circuit = Some(circuit);
                                return outcome;
                            }
                        }
                    } else {
                        outcome.cost.collision_candidates += 1;
                        if let Some(circuit) = stern_candidate(
                            &reduced,
                            &redundancy,
                            a,
                            b,
                            left_scale,
                            right_scale,
                            input.base.len(),
                            k,
                            input,
                            &mut outcome.cost,
                        ) {
                            outcome.circuit = Some(circuit);
                            return outcome;
                        }
                    }
                }
            }
        }
    }

    // Exact fallback for rank-deficient or otherwise uncovered inputs.
    outcome.stern_fallback_used = true;
    let mut first = None;
    let mut hits = 0u64;
    for index in 0..binomial(b, k) {
        let support = unrank_combination(index, b, k);
        outcome.cost.subset_unrank_steps += 1;
        if let Some(circuit) =
            solve_target(input.base, input.target, &support, p, &mut outcome.cost)
        {
            hits += 1;
            if first.is_none() {
                assert!(verify_circuit_counted(
                    input.base,
                    input.target,
                    &circuit,
                    p,
                    &mut outcome.cost,
                ));
                first = Some(circuit);
            }
        }
    }
    outcome.exhaustive_hits = hits;
    outcome.circuit = first;
    outcome
}

pub fn rank_rows(rows: &[Vec<u64>], modulus: u64) -> u64 {
    if rows.is_empty() {
        return 0;
    }
    let columns = rows[0].len();
    let matrix = rows.to_vec();
    if matrix.iter().any(|row| row.len() != columns) {
        return 0;
    }
    let mut cost = Cost::default();
    rref(&matrix, modulus, &mut cost).pivots.len() as u64
}

pub fn relation_row_support(b: usize, support: &[usize], modulus: u64) -> Vec<u64> {
    let mut row = vec![0u64; b];
    for &index in support {
        row[index] = 1 % modulus;
    }
    row
}

pub fn relation_row_coefficients(b: usize, support: &[usize], coefficients: &[u64]) -> Vec<u64> {
    let mut row = vec![0u64; b];
    for (&index, &coefficient) in support.iter().zip(coefficients) {
        row[index] = coefficient;
    }
    row
}

pub fn is_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n.is_multiple_of(2) {
        return n == 2;
    }
    let mut d = 3u64;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 2;
    }
    true
}

pub fn pow_mod(p: u64, mut base: u64, mut exponent: u64) -> u64 {
    let mut result = 1u64;
    while exponent != 0 {
        if exponent & 1 == 1 {
            result = mul_mod(p, result, base);
        }
        base = mul_mod(p, base, base);
        exponent >>= 1;
    }
    result
}

/// Tonelli--Shanks square roots in ascending order.  The input prime is odd.
pub fn sqrt_mod_prime(p: u64, a: u64) -> Vec<u64> {
    assert!(p > 2);
    debug_assert!(is_prime(p));
    let a = a % p;
    if a == 0 {
        return vec![0];
    }
    if pow_mod(p, a, (p - 1) / 2) != 1 {
        return Vec::new();
    }
    let root = if p % 4 == 3 {
        pow_mod(p, a, (p + 1) / 4)
    } else {
        let mut q = p - 1;
        let mut s = 0u32;
        while q.is_multiple_of(2) {
            q /= 2;
            s += 1;
        }
        let mut z = 2u64;
        while pow_mod(p, z, (p - 1) / 2) != p - 1 {
            z += 1;
        }
        let mut c = pow_mod(p, z, q);
        let mut x = pow_mod(p, a, q.div_ceil(2));
        let mut t = pow_mod(p, a, q);
        let mut m = s;
        while t != 1 {
            let mut i = 1u32;
            let mut t2i = mul_mod(p, t, t);
            while t2i != 1 {
                t2i = mul_mod(p, t2i, t2i);
                i += 1;
                assert!(i < m, "Tonelli--Shanks exponent invariant");
            }
            let mut b = c;
            for _ in 0..(m - i - 1) {
                b = mul_mod(p, b, b);
            }
            let b2 = mul_mod(p, b, b);
            x = mul_mod(p, x, b);
            t = mul_mod(p, t, b2);
            c = b2;
            m = i;
        }
        x
    };
    let other = if root == 0 { 0 } else { p - root };
    if root == other {
        vec![root]
    } else if root < other {
        vec![root, other]
    } else {
        vec![other, root]
    }
}

pub fn enumerate_curve_points(p: u64, a: u64, b: u64) -> Vec<Point> {
    let mut points = Vec::new();
    for x in 0..p {
        let rhs = add_mod(
            p,
            add_mod(p, mul_mod(p, mul_mod(p, x, x), x), mul_mod(p, a, x)),
            b,
        );
        for y in sqrt_mod_prime(p, rhs) {
            points.push(Point { x, y });
        }
    }
    points
}

pub fn point_neg(p: u64, point: Point) -> Point {
    Point {
        x: point.x,
        y: if point.y == 0 { 0 } else { p - point.y },
    }
}

pub fn point_add(p: u64, a: u64, left: Option<Point>, right: Option<Point>) -> Option<Point> {
    let Some(p1) = left else { return right };
    let Some(p2) = right else { return left };
    if p1.x == p2.x && add_mod(p, p1.y, p2.y) == 0 {
        return None;
    }
    let slope = if p1 == p2 {
        if p1.y == 0 {
            return None;
        }
        let numerator = add_mod(p, mul_mod(p, 3, mul_mod(p, p1.x, p1.x)), a);
        mul_mod(
            p,
            numerator,
            inv_mod(p, add_mod(p, p1.y, p1.y)).expect("nonzero denominator"),
        )
    } else {
        let numerator = sub_mod(p, p2.y, p1.y);
        let denominator = sub_mod(p, p2.x, p1.x);
        mul_mod(
            p,
            numerator,
            inv_mod(p, denominator).expect("distinct noninverse points"),
        )
    };
    let x3 = sub_mod(p, sub_mod(p, mul_mod(p, slope, slope), p1.x), p2.x);
    let y3 = sub_mod(p, mul_mod(p, slope, sub_mod(p, p1.x, x3)), p1.y);
    Some(Point { x: x3, y: y3 })
}

pub fn jet(p: u64, a: u64, point: Point, m: usize) -> Vec<u64> {
    assert!((3..=5).contains(&m));
    let mut out = vec![1, point.x, mul_mod(p, 2, point.y)];
    if m >= 4 {
        out.push(add_mod(
            p,
            mul_mod(p, 6, mul_mod(p, point.x, point.x)),
            mul_mod(p, 2, a),
        ));
    }
    if m >= 5 {
        out.push(mul_mod(p, 24, mul_mod(p, point.x, point.y)));
    }
    out
}

pub fn find_prime_order_curve(start_p: u64, a: u64, b: u64) -> (u64, u64, Vec<Point>) {
    let mut candidate = start_p;
    loop {
        if is_prime(candidate) {
            let points = enumerate_curve_points(candidate, a, b);
            let order = points.len() as u64 + 1;
            if is_prime(order) && order != candidate && order >= 64 {
                return (candidate, order, points);
            }
        }
        candidate += 1;
    }
}

fn hex_to_seed(hex: &str) -> [u8; 32] {
    let bytes = hex::decode(hex).expect("valid master seed hex");
    bytes.try_into().expect("32-byte master seed")
}

#[derive(Clone, Debug)]
pub struct SeedBook {
    master: [u8; 32],
    master_hex: String,
    pub seeds: BTreeMap<String, String>,
}

impl SeedBook {
    pub fn new(master_hex: &str) -> Self {
        Self {
            master: hex_to_seed(master_hex),
            master_hex: master_hex.to_string(),
            seeds: BTreeMap::new(),
        }
    }

    pub fn master(&self) -> [u8; 32] {
        self.master
    }

    pub fn record(&mut self, stream_id: &str) -> [u8; 32] {
        let seed = derive_seed(&self.master, stream_id);
        self.seeds.insert(stream_id.to_string(), hex::encode(seed));
        seed
    }

    pub fn receipt(self) -> DerivedSeedReceipt {
        DerivedSeedReceipt {
            study_id: STUDY_ID.into(),
            master_seed_hex: self.master_hex,
            seeds: self.seeds,
        }
    }
}

fn stream_id(
    cell: &str,
    replicate: &str,
    target: &str,
    arm: &str,
    phase: &str,
    attempt: usize,
) -> String {
    format!(
        "cell={cell}/replicate={replicate}/target={target}/arm={arm}/phase={phase}/attempt={attempt}"
    )
}

fn sample_distinct(stream: &mut SeedStream, n: usize, count: usize) -> Vec<usize> {
    let mut values: Vec<usize> = (0..n).collect();
    for i in 0..count {
        let j = i + stream.uniform_below((n - i) as u64) as usize;
        values.swap(i, j);
    }
    values.truncate(count);
    values.sort_unstable();
    values
}

fn canonical_base(points: &[Point], b: usize) -> Vec<Point> {
    let mut by_x = Vec::new();
    for &point in points {
        if by_x
            .last()
            .is_none_or(|previous: &Point| previous.x != point.x)
        {
            by_x.push(point);
        }
        if by_x.len() == b {
            break;
        }
    }
    by_x
}

fn direct_circuit(base: &[Vec<u64>], target: &[u64], support: &[usize], p: u64) -> Option<Circuit> {
    solve_target(base, target, support, p, &mut Cost::default())
}

fn admitted_unique(
    public: &PublicCase,
    target_index: usize,
    p: u64,
    planted_support: &[usize],
    planted_coefficients: &[u64],
) -> bool {
    let input = DecoderInput {
        p,
        k: public.k,
        base: &public.base,
        target: &public.targets[target_index],
    };
    let outcome = exhaustive_decode(&input);
    outcome.error.is_none()
        && outcome.exhaustive_hits == 1
        && outcome.circuit.as_ref().is_some_and(|circuit| {
            circuit.support == planted_support && circuit.coefficients == planted_coefficients
        })
}

fn empty_case(cell: &CellConfig, replicate: &str, arm: &str, target_count: usize) -> PublicCase {
    PublicCase {
        case_id: format!("{}-{replicate}-{arm}", cell.cell_id),
        cell_id: cell.cell_id.clone(),
        replicate: replicate.into(),
        arm: arm.into(),
        k: cell.k,
        m: cell.m,
        b: cell.b,
        base: Vec::new(),
        targets: Vec::with_capacity(target_count),
        jet_target_attempts: Vec::new(),
        random_base_attempts: 0,
        rejections: Vec::new(),
    }
}

fn record_rejection(case: &mut PublicCase, target_id: &str, attempt: usize, reason: &str) {
    case.rejections.push(FixtureRejection {
        target_id: target_id.into(),
        attempt: attempt as u64 + 1,
        reason: reason.into(),
    });
}

/// Generate the frozen paired fixtures.  All exhaustive calls here are
/// evaluator-side admission screens, never measured decoder runs.
pub fn generate_fixtures(manifest: &SeedManifest) -> (PrivateBundle, DerivedSeedReceipt) {
    assert_eq!(manifest.study_id, STUDY_ID);
    let (p, group_order, all_points) = find_prime_order_curve(1_000_003, 0, 7);
    let mut book = SeedBook::new(&manifest.master_seed_hex);

    // Materialize every decoder seed before any fixture admission outcome.
    for cell in &manifest.cells {
        for replicate in &manifest.replicate_ids {
            for target in &manifest.target_ids {
                for arm in ["jet", "random"] {
                    let id = decode_stream_id(&cell.cell_id, replicate, target, arm);
                    book.record(&id);
                }
            }
        }
    }

    let mut cases = Vec::new();
    let mut witnesses = Vec::new();
    for cell in &manifest.cells {
        assert_eq!(cell.m, cell.k + 1);
        for replicate in &manifest.replicate_ids {
            let base_id = stream_id(&cell.cell_id, replicate, "t00", "jet", "base", 0);
            let base_seed = book.record(&base_id);
            let base_points = if replicate == "r00" {
                canonical_base(&all_points, cell.b)
            } else {
                let mut stream = SeedStream::new(base_seed);
                let indices = sample_distinct(&mut stream, all_points.len(), cell.b);
                indices.into_iter().map(|index| all_points[index]).collect()
            };
            assert_eq!(base_points.len(), cell.b);
            let base_jets: Vec<Vec<u64>> = base_points
                .iter()
                .map(|&point| jet(p, 0, point, cell.m))
                .collect();
            let mut jet_case = empty_case(cell, replicate, "jet", manifest.target_ids.len());
            jet_case.base = base_jets;
            let mut supports = Vec::new();
            let mut coefficients = Vec::new();
            let mut target_points = Vec::new();
            let mut relation_rows = Vec::new();

            for target_id in &manifest.target_ids {
                let mut accepted = false;
                for attempt in 0..512 {
                    let id = stream_id(
                        &cell.cell_id,
                        replicate,
                        target_id,
                        "jet",
                        "support",
                        attempt,
                    );
                    let seed = book.record(&id);
                    let mut stream = SeedStream::new(seed);
                    let support = sample_distinct(&mut stream, cell.b, cell.k);
                    let target_point = support.iter().fold(None, |sum, &index| {
                        point_add(p, 0, sum, Some(base_points[index]))
                    });
                    let Some(target_point) = target_point else {
                        record_rejection(&mut jet_case, target_id, attempt, "identity_target");
                        continue;
                    };
                    let negative_target = point_neg(p, target_point);
                    if base_points.contains(&negative_target) {
                        record_rejection(
                            &mut jet_case,
                            target_id,
                            attempt,
                            "duplicate_target_vector",
                        );
                        continue;
                    }
                    let target_jet = jet(p, 0, negative_target, cell.m);
                    let Some(circuit) = direct_circuit(&jet_case.base, &target_jet, &support, p)
                    else {
                        record_rejection(
                            &mut jet_case,
                            target_id,
                            attempt,
                            "planted_circuit_not_independent",
                        );
                        continue;
                    };
                    jet_case.targets.push(target_jet);
                    let target_index = jet_case.targets.len() - 1;
                    let row = relation_row_support(cell.b, &support, group_order);
                    let mut candidate_rows = relation_rows.clone();
                    candidate_rows.push(row.clone());
                    let rank_ok =
                        rank_rows(&candidate_rows, group_order) as usize == candidate_rows.len();
                    let unique = admitted_unique(
                        &jet_case,
                        target_index,
                        p,
                        &support,
                        &circuit.coefficients,
                    );
                    if unique && rank_ok {
                        jet_case.jet_target_attempts.push(attempt as u64 + 1);
                        supports.push(support);
                        coefficients.push(circuit.coefficients);
                        target_points.push(target_point);
                        relation_rows.push(row);
                        accepted = true;
                        break;
                    }
                    let reason = match (unique, rank_ok) {
                        (false, false) => "not_unique_and_rank_deficit",
                        (false, true) => "not_unique_minimum",
                        (true, false) => "relation_rank_deficit",
                        (true, true) => unreachable!(),
                    };
                    record_rejection(&mut jet_case, target_id, attempt, reason);
                    jet_case.targets.pop();
                }
                assert!(accepted, "jet fixture attempt limit exceeded: {jet_case:?}");
            }
            let planted_rank = rank_rows(&relation_rows, group_order);
            assert_eq!(planted_rank as usize, manifest.target_ids.len());

            // Paired random base: same supports and normalized coefficients.
            let mut random_case = empty_case(cell, replicate, "random", manifest.target_ids.len());
            let mut random_accepted = false;
            for attempt in 0..512 {
                let id = stream_id(
                    &cell.cell_id,
                    replicate,
                    "t00",
                    "random",
                    "random-base",
                    attempt,
                );
                let seed = book.record(&id);
                let mut stream = SeedStream::new(seed);
                random_case.base = (0..cell.b)
                    .map(|_| {
                        let mut vector = vec![1u64];
                        vector.extend((1..cell.m).map(|_| stream.uniform_below(p)));
                        vector
                    })
                    .collect();
                random_case.targets = supports
                    .iter()
                    .zip(&coefficients)
                    .map(|(support, coeffs)| {
                        let mut target = vec![0u64; cell.m];
                        for (&index, &coefficient) in support.iter().zip(coeffs) {
                            for row in 0..cell.m {
                                let term = mul_mod(p, coefficient, random_case.base[index][row]);
                                target[row] = add_mod(p, target[row], term);
                            }
                        }
                        target
                    })
                    .collect();
                let unique = (0..random_case.targets.len()).all(|target_index| {
                    admitted_unique(
                        &random_case,
                        target_index,
                        p,
                        &supports[target_index],
                        &coefficients[target_index],
                    )
                });
                let rows: Vec<Vec<u64>> = supports
                    .iter()
                    .zip(&coefficients)
                    .map(|(support, coeffs)| relation_row_coefficients(cell.b, support, coeffs))
                    .collect();
                let rank_ok = rank_rows(&rows, p) as usize == manifest.target_ids.len();
                if unique && rank_ok {
                    random_case.random_base_attempts = attempt as u64 + 1;
                    random_accepted = true;
                    break;
                }
                let reason = match (unique, rank_ok) {
                    (false, false) => "not_unique_and_rank_deficit",
                    (false, true) => "not_unique_minimum",
                    (true, false) => "relation_rank_deficit",
                    (true, true) => unreachable!(),
                };
                record_rejection(&mut random_case, "all", attempt, reason);
            }
            assert!(
                random_accepted,
                "random fixture attempt limit exceeded: {random_case:?}"
            );

            let jet_id = jet_case.case_id.clone();
            cases.push(jet_case);
            witnesses.push(CaseWitness {
                case_id: jet_id,
                base_points: Some(base_points.clone()),
                target_points: Some(target_points),
                supports: supports.clone(),
                coefficients: coefficients.clone(),
                planted_rank,
            });
            let random_id = random_case.case_id.clone();
            let random_rank = rank_rows(
                &supports
                    .iter()
                    .zip(&coefficients)
                    .map(|(support, coeffs)| relation_row_coefficients(cell.b, support, coeffs))
                    .collect::<Vec<_>>(),
                p,
            );
            cases.push(random_case);
            witnesses.push(CaseWitness {
                case_id: random_id,
                base_points: None,
                target_points: None,
                supports,
                coefficients,
                planted_rank: random_rank,
            });
        }
    }

    let public = PublicBundle {
        study_id: STUDY_ID.into(),
        curve_a: 0,
        curve_b: 7,
        p,
        group_order,
        cases,
    };
    (PrivateBundle { public, witnesses }, book.receipt())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input<'a>(p: u64, k: usize, base: &'a [Vec<u64>], target: &'a [u64]) -> DecoderInput<'a> {
        DecoderInput { p, k, base, target }
    }

    #[test]
    fn arithmetic_and_rref_are_exact() {
        let p = 1009;
        for a in 0..50 {
            for b in 0..50 {
                assert_eq!(add_mod(p, a, b), (a + b) % p);
                assert_eq!(mul_mod(p, a, b), (a * b) % p);
                assert_eq!(sub_mod(p, a, b), (a + p - b) % p);
            }
        }
        for a in 1..100 {
            assert_eq!(mul_mod(p, a, inv_mod(p, a).unwrap()), 1);
        }
        let matrix = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 10]];
        let reduced = rref(&matrix, p, &mut Cost::default());
        assert_eq!(reduced.pivots.len(), 3);
        for (row, col) in reduced.pivots {
            assert_eq!(reduced.matrix[row][col], 1);
        }
    }

    #[test]
    fn tonelli_shanks_matches_naive_small_prime_enumeration() {
        for p in [5, 7, 11, 13, 17, 19, 23, 29, 31, 41, 101, 1009] {
            for a in 0..p {
                let expected: Vec<u64> = (0..p).filter(|&y| mul_mod(p, y, y) == a).collect();
                assert_eq!(sqrt_mod_prime(p, a), expected, "p={p}, a={a}");
            }
        }
    }

    #[test]
    fn combination_unrank_is_lexicographic_and_bijective() {
        for n in 1..9 {
            for k in 1..=n {
                let mut previous = None;
                for index in 0..binomial(n, k) {
                    let combination = unrank_combination(index, n, k);
                    assert_eq!(combination.len(), k);
                    assert!(combination.windows(2).all(|w| w[0] < w[1]));
                    if let Some(old) = previous {
                        assert!(old < combination);
                    }
                    previous = Some(combination);
                }
            }
        }
    }

    #[test]
    fn jet_fixture_has_prescribed_circuit_without_group_access() {
        let (p, _, points) = find_prime_order_curve(1009, 0, 7);
        for k in 2..=4 {
            let base_points = canonical_base(&points, 12);
            let support = vec![0, 2, 5, 7];
            let support = &support[..k];
            let target_point = support
                .iter()
                .fold(None, |sum, &index| {
                    point_add(p, 0, sum, Some(base_points[index]))
                })
                .unwrap();
            let base: Vec<Vec<u64>> = base_points.iter().map(|&pt| jet(p, 0, pt, k + 1)).collect();
            let target = jet(p, 0, point_neg(p, target_point), k + 1);
            let circuit = direct_circuit(&base, &target, support, p).unwrap();
            assert!(verify_circuit(&base, &target, &circuit, p));
        }
    }

    #[test]
    fn pqnd_matches_exhaustive_on_unique_random_fixture() {
        let p = 101;
        let base = vec![
            vec![1, 2, 3, 4],
            vec![1, 5, 7, 9],
            vec![1, 11, 13, 17],
            vec![1, 19, 23, 29],
            vec![1, 31, 37, 41],
            vec![1, 43, 47, 53],
        ];
        let support = vec![1, 3, 4];
        let coefficients = vec![7, 11, 13];
        let mut target = vec![0; 4];
        for (&index, &coefficient) in support.iter().zip(&coefficients) {
            for row in 0..4 {
                target[row] = add_mod(p, target[row], mul_mod(p, coefficient, base[index][row]));
            }
        }
        let exhaustive = exhaustive_decode(&input(p, 3, &base, &target));
        assert_eq!(exhaustive.exhaustive_hits, 1);
        let expected = exhaustive.circuit.clone().unwrap();
        let decoded = pqnd_decode(&input(p, 3, &base, &target), [42u8; 32]);
        assert_eq!(decoded.circuit, Some(expected));
        assert!(decoded.cost.charged_ops() < exhaustive.cost.charged_ops());
    }

    #[test]
    fn degenerate_information_set_is_resolved() {
        let p = 103;
        let base = vec![
            vec![1, 2, 4, 8],
            vec![2, 4, 8, 16],
            vec![3, 6, 12, 24],
            vec![1, 3, 9, 27],
            vec![1, 5, 25, 19],
        ];
        let projected = vec![
            vec![1, 0, 0],
            vec![2, 0, 0],
            vec![3, 0, 0],
            vec![0, 1, 0],
            vec![0, 0, 1],
        ];
        let basis = quotient_nullspace(&projected, &[0, 1, 2, 3], p, &mut Cost::default());
        assert_eq!(basis.len(), 2);
        let support = vec![0, 3, 4];
        let coefficients = vec![3, 5, 7];
        let mut target = vec![0; 4];
        for (&index, &coefficient) in support.iter().zip(&coefficients) {
            for row in 0..4 {
                target[row] = add_mod(p, target[row], mul_mod(p, coefficient, base[index][row]));
            }
        }
        let decoded = pqnd_decode(&input(p, 3, &base, &target), [7u8; 32]);
        assert!(decoded.circuit.is_some());
        assert!(verify_circuit(&base, &target, &decoded.circuit.unwrap(), p));
    }

    #[test]
    fn base_only_nullspace_is_not_a_prescribed_witness() {
        let p = 101;
        let base = vec![vec![1, 2, 3], vec![2, 4, 6], vec![1, 5, 7], vec![1, 11, 13]];
        let target = vec![1, 0, 0];
        let exhaustive = exhaustive_decode(&input(p, 2, &base, &target));
        assert!(exhaustive.circuit.is_none());
        let outcome = pqnd_decode(&input(p, 2, &base, &target), [9u8; 32]);
        assert!(outcome.circuit.is_none());
        assert_eq!(outcome.information_sets_visited, binomial(base.len(), 3));
    }

    #[test]
    fn fixture_generator_smoke_has_paired_unique_witnesses() {
        let manifest = SeedManifest {
            study_id: STUDY_ID.into(),
            master_seed_hex: "5eed5eed5eed5eed5eed5eed5eed5eed5eed5eed5eed5eed5eed5eed5eed5eed"
                .into(),
            cells: vec![CellConfig {
                cell_id: "k2B12".into(),
                k: 2,
                m: 3,
                b: 12,
            }],
            replicate_ids: vec!["r00".into()],
            target_ids: vec!["t00".into()],
        };
        let (private, seeds) = generate_fixtures(&manifest);
        assert!(private.public.p >= 1_000_003);
        assert!(is_prime(private.public.group_order));
        assert_eq!(private.public.cases.len(), 2);
        assert_eq!(private.witnesses.len(), 2);
        assert!(seeds.seeds.len() >= 4);
        for case in &private.public.cases {
            assert_eq!(case.targets.len(), 1);
            let witness = private
                .witnesses
                .iter()
                .find(|witness| witness.case_id == case.case_id)
                .unwrap();
            assert!(admitted_unique(
                case,
                0,
                private.public.p,
                &witness.supports[0],
                &witness.coefficients[0],
            ));
        }
    }

    #[test]
    fn relation_rank_uses_recovered_rows() {
        let rows = vec![
            relation_row_support(5, &[0, 2], 101),
            relation_row_support(5, &[1, 3], 101),
            relation_row_support(5, &[0, 2], 101),
        ];
        assert_eq!(rank_rows(&rows, 101), 2);
    }

    #[test]
    fn revolving_door_is_complete_and_single_swap() {
        for n in 1..10 {
            for k in 1..=n {
                let mut state: Vec<usize> = (0..k).collect();
                state.push(n);
                let mut previous: Option<Vec<usize>> = None;
                let mut seen = std::collections::BTreeSet::new();
                for index in 0..binomial(n, k) {
                    if index > 0 {
                        assert!(revolving_door_next(&mut state, n, k));
                    }
                    let current = state[..k].to_vec();
                    assert!(current.windows(2).all(|w| w[0] < w[1]));
                    if let Some(old) = previous {
                        let removed = old.iter().filter(|x| !current.contains(x)).count();
                        let added = current.iter().filter(|x| !old.contains(x)).count();
                        assert_eq!(
                            (removed, added),
                            (1, 1),
                            "n={n}, k={k}, index={index}: {old:?} -> {current:?}"
                        );
                    }
                    seen.insert(current.clone());
                    previous = Some(current);
                }
                assert_eq!(seen.len(), binomial(n, k) as usize);
                assert!(!revolving_door_next(&mut state, n, k));
            }
        }
    }

    #[test]
    fn successor_decoders_match_unique_random_fixture() {
        let p = 101;
        let base = vec![
            vec![1, 2, 3, 4],
            vec![1, 5, 7, 9],
            vec![1, 11, 13, 17],
            vec![1, 19, 23, 29],
            vec![1, 31, 37, 41],
            vec![1, 43, 47, 53],
        ];
        let support = vec![1, 3, 4];
        let coefficients = vec![7, 11, 13];
        let mut target = vec![0; 4];
        for (&index, &coefficient) in support.iter().zip(&coefficients) {
            for row in 0..4 {
                target[row] = add_mod(p, target[row], mul_mod(p, coefficient, base[index][row]));
            }
        }
        let expected = exhaustive_decode(&input(p, 3, &base, &target)).circuit;
        let gray = pqnd_gray_fresh_decode(&input(p, 3, &base, &target), [42u8; 32]);
        let reuse = pqnd_pivot_reuse_decode(&input(p, 3, &base, &target), [42u8; 32]);
        let stern = projective_stern_decode(&input(p, 3, &base, &target), [42u8; 32]);
        assert_eq!(gray.circuit, expected);
        assert_eq!(reuse.circuit, expected);
        assert_eq!(stern.circuit, expected);
        assert_eq!(
            reuse.cost.pivot_reuse_events + 1,
            reuse.information_sets_visited
        );
        assert_eq!(
            gray.information_sets_visited,
            reuse.information_sets_visited
        );
        assert!(stern.cost.list_insertions > 0);
        assert!(stern.cost.list_probes > 0);
        assert!(stern.peak_list_bytes > 0);
        assert!(gray.cost.prng_blake3_blocks >= 1);
        assert!(reuse.cost.prng_blake3_blocks >= 1);
        assert!(stern.cost.prng_blake3_blocks >= 1);
    }

    #[test]
    fn stern_base_only_dependency_is_not_a_prescribed_witness() {
        let p = 101;
        let base = vec![vec![1, 2, 3], vec![2, 4, 6], vec![1, 5, 7], vec![1, 11, 13]];
        let target = vec![1, 0, 0];
        let outcome = projective_stern_decode(&input(p, 2, &base, &target), [9u8; 32]);
        assert!(outcome.circuit.is_none());
        assert!(outcome.stern_fallback_used);
        assert_eq!(
            outcome.information_sets_visited,
            binomial(base.len() + 1, 3)
        );
    }
}
