//! Generalized-condition differential propagation over a [`HashCircuit`].
//!
//! Inputs are pairs of words `(x, x')` encoded bitwise as
//! [`GcWord`]
//! (the 16 generalized conditions of de Cannière–Rechberger). The circuit is
//! propagated gate by gate:
//!
//! * `Xor`, `And`, `Add`, rotation and shift use the existing exact
//!   per-operation projections [`gc_xor`], [`gc_and`], [`gc_add`],
//!   [`gc_rotr`], [`gc_shr`] (each bit is projected exactly; correlations
//!   between bits are dropped, so the joint result is a sound
//!   over-approximation);
//! * constants are fixed words, and the SSA wires keep overwritten register
//!   versions separate;
//! * any empty bit set is reported as a [`GcContradiction`]: no pair can
//!   satisfy the start assignment (a proof for this model, not a budget
//!   result).
//!
//! The propagation is a *differential characteristic* front end, not a
//! collision finder: it says which output conditions are implied by the
//! input conditions. [`GcPropagation::nominal_weight_bits`] is the product of
//! per-bit condition probabilities under an independence heuristic, and
//! [`super::empirical`] provides sampled probabilities on actual pairs.

use super::circuit::{rotr_w, GateKind, HashCircuit};
use crate::cryptanalysis::sym_techniques::hash::local_collision::{
    gc_add, gc_and, gc_rotr, gc_shr, gc_xor, Gc, GcWord,
};

/// Which side of the compression function receives a scanned difference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffSide {
    /// Chaining-value (block) words.
    Block,
    /// Message (key) words.
    Key,
}

/// Start assignment for generalized-condition propagation.
#[derive(Clone, Debug)]
pub struct GcStart {
    /// One condition word per block word.
    pub block: Vec<GcWord>,
    /// One condition word per key word.
    pub key: Vec<GcWord>,
}

impl GcStart {
    /// Equal, value-unknown chaining value and an equal, value-unknown
    /// message block.
    pub fn all_equal(circuit: &HashCircuit) -> Self {
        let w = circuit.word_bits;
        GcStart {
            block: vec![GcWord::equal(w); circuit.block_words],
            key: vec![GcWord::equal(w); circuit.key_words],
        }
    }

    /// Build from concrete word XOR differences: a zero bit is `-` (equal),
    /// a one bit is `x` (different, sign unknown). Both members may carry any
    /// value consistent with the difference.
    pub fn from_xor_differences(
        circuit: &HashCircuit,
        block_diff: &[u64],
        key_diff: &[u64],
    ) -> Self {
        let w = circuit.word_bits;
        let diff_word = |d: u64| GcWord {
            bits: (0..w)
                .map(|i| if (d >> i) & 1 == 1 { Gc::DIFF } else { Gc::EQ })
                .collect(),
        };
        assert_eq!(block_diff.len(), circuit.block_words);
        assert_eq!(key_diff.len(), circuit.key_words);
        GcStart {
            block: block_diff.iter().map(|&d| diff_word(d)).collect(),
            key: key_diff.iter().map(|&d| diff_word(d)).collect(),
        }
    }

    /// Build a start with the chaining value fixed to `fixed_block` (both
    /// members equal to the actual IV) and XOR differences on the message
    /// block only.
    pub fn fixed_block_key_differences(
        circuit: &HashCircuit,
        fixed_block: &[u64],
        key_diff: &[u64],
    ) -> Self {
        assert_eq!(fixed_block.len(), circuit.block_words);
        let w = circuit.word_bits;
        let zero_block = vec![0u64; circuit.block_words];
        let mut start = Self::from_xor_differences(circuit, &zero_block, key_diff);
        start.block = fixed_block
            .iter()
            .map(|&v| GcWord::constant(v, w))
            .collect();
        start
    }

    /// Build from exact concrete pairs (for soundness tests and path checks).
    pub fn from_pair(
        circuit: &HashCircuit,
        block1: &[u64],
        block2: &[u64],
        key1: &[u64],
        key2: &[u64],
    ) -> Self {
        let w = circuit.word_bits;
        GcStart {
            block: block1
                .iter()
                .zip(block2)
                .map(|(&a, &b)| GcWord::from_pair(a, b, w))
                .collect(),
            key: key1
                .iter()
                .zip(key2)
                .map(|(&a, &b)| GcWord::from_pair(a, b, w))
                .collect(),
        }
    }
}

/// A contradiction found during propagation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GcContradiction {
    /// Wire whose condition became empty.
    pub wire: usize,
    /// Bit position of the empty condition.
    pub bit: usize,
}

/// Result of propagating a [`GcStart`] through a circuit.
#[derive(Clone, Debug)]
pub struct GcPropagation {
    /// Output block word conditions.
    pub output: Vec<GcWord>,
    /// Output conditions indexed by wire.
    pub wires: Vec<GcWord>,
    /// Input block words after propagation.
    pub block: Vec<GcWord>,
    /// Input key words after propagation.
    pub key: Vec<GcWord>,
}

fn gc_rotl(a: &GcWord, k: usize) -> GcWord {
    let w = a.width();
    gc_rotr(a, (w - k % w) % w)
}

/// Propagate generalized conditions through `circuit`; see the [module docs](self).
pub fn propagate_gc(
    circuit: &HashCircuit,
    start: &GcStart,
) -> Result<GcPropagation, GcContradiction> {
    assert_eq!(start.block.len(), circuit.block_words);
    assert_eq!(start.key.len(), circuit.key_words);
    let w = circuit.word_bits;
    let mut wires: Vec<GcWord> = vec![GcWord::any(w); circuit.num_wires];
    for (i, g) in start.block.iter().enumerate() {
        wires[i] = g.clone();
    }
    for (i, g) in start.key.iter().enumerate() {
        wires[circuit.block_words + i] = g.clone();
    }
    for gate in &circuit.gates {
        let out = match &gate.kind {
            GateKind::Const { value } => GcWord::constant(*value, w),
            GateKind::Xor { a, b } => gc_xor(&wires[*a], &wires[*b]),
            GateKind::And { a, b } => gc_and(&wires[*a], &wires[*b]),
            GateKind::Add { a, b } => gc_add(&wires[*a], &wires[*b]),
            GateKind::Rotl { src, k } => gc_rotl(&wires[*src], *k),
            GateKind::Shr { src, k } => gc_shr(&wires[*src], *k),
        };
        if let Some(bit) = out.bits.iter().position(|g| g.is_empty()) {
            return Err(GcContradiction {
                wire: gate.out,
                bit,
            });
        }
        wires[gate.out] = out;
    }
    let output = circuit
        .output_wires
        .iter()
        .map(|&i| wires[i].clone())
        .collect();
    let block = (0..circuit.block_words).map(|i| wires[i].clone()).collect();
    let key = (0..circuit.key_words)
        .map(|i| wires[circuit.block_words + i].clone())
        .collect();
    Ok(GcPropagation {
        output,
        wires,
        block,
        key,
    })
}

impl GcPropagation {
    /// Number of output bits whose condition admits a difference (`x` set
    /// intersects `DIFF`).
    pub fn output_active_bits(&self) -> usize {
        self.output
            .iter()
            .flat_map(|w| w.bits.iter())
            .filter(|g| g.0 & Gc::DIFF.0 != 0)
            .count()
    }

    /// Number of output bits whose condition is narrower than `?` (i.e.
    /// carries any information beyond the trivial condition).
    pub fn output_informative_bits(&self) -> usize {
        self.output
            .iter()
            .flat_map(|w| w.bits.iter())
            .filter(|g| g.len() < 4)
            .count()
    }

    /// Number of output bits that are fixed-equal (`0`, `1` or `-`): the
    /// condition set is a subset of `-`.
    pub fn output_equal_bits(&self) -> usize {
        self.output
            .iter()
            .flat_map(|w| w.bits.iter())
            .filter(|g| g.subset_of(Gc::EQ))
            .count()
    }

    /// Total output bits.
    pub fn output_bits(&self) -> usize {
        self.output.iter().map(|w| w.width()).sum()
    }

    /// Whether every output bit allows only equal members.
    pub fn output_is_equal(&self) -> bool {
        self.output_equal_bits() == self.output_bits()
    }

    /// Product of per-bit condition probabilities under the independence
    /// heuristic (`|Gc| / 4` per bit), as `-log2`. Zero for an all-`?`
    /// output; not a probability of the joint event.
    pub fn nominal_weight_bits(&self) -> f64 {
        let w: f64 = self
            .output
            .iter()
            .flat_map(|w| w.bits.iter())
            .map(|g| -(g.len() as f64 / 4.0).log2())
            .sum();
        if w == 0.0 {
            0.0
        } else {
            w
        }
    }

    /// Whether a concrete output word pair satisfies every propagated output
    /// condition (soundness check).
    pub fn contains_output_pair(&self, a: &[u64], b: &[u64]) -> bool {
        self.output.len() == a.len()
            && a.len() == b.len()
            && self
                .output
                .iter()
                .zip(a.iter().zip(b))
                .all(|(g, (&x, &y))| g.contains_pair(x, y))
    }
}

/// One entry of a single-bit difference scan.
#[derive(Clone, Debug)]
pub struct DifferentialCandidate {
    /// Which input side was flipped.
    pub side: DiffSide,
    /// Global word-bit index inside that side (word `i / w`, bit `i % w`).
    pub bit_index: usize,
    /// `true` when propagation found no contradiction.
    pub consistent: bool,
    /// Output active / informative / total bits, and nominal weight.
    pub output_active_bits: usize,
    /// Output informative bits (narrower than `?`).
    pub output_informative_bits: usize,
    /// Nominal output weight under the independence heuristic.
    pub nominal_weight_bits: f64,
    /// Whether the output condition is fixed equal.
    pub output_is_equal: bool,
    /// Propagated output conditions when consistent.
    pub output: Vec<GcWord>,
}

impl DifferentialCandidate {
    /// A heuristic score used to rank scanned differences: informative output
    /// bits first, then the nominal weight (higher information first).
    pub fn score(&self) -> (usize, f64) {
        (self.output_informative_bits, self.nominal_weight_bits)
    }
}

/// Scan single-bit XOR differences on the chosen side, at most `max_bits`
/// bits from the start of that side (word order, least significant bit
/// first). Returns all consistent candidates ranked by
/// [`DifferentialCandidate::score`] (best first), with any contradictions
/// retained after them.
pub fn scan_single_bit_differences(
    circuit: &HashCircuit,
    side: DiffSide,
    max_bits: usize,
) -> Vec<DifferentialCandidate> {
    scan_single_bit_differences_with_block(circuit, side, max_bits, None)
}

/// Like [`scan_single_bit_differences`], but when `fixed_block` is `Some`
/// the chaining value is fixed to that IV (only key-side scans are valid;
/// the start block conditions are constants).
pub fn scan_single_bit_differences_with_block(
    circuit: &HashCircuit,
    side: DiffSide,
    max_bits: usize,
    fixed_block: Option<&[u64]>,
) -> Vec<DifferentialCandidate> {
    if fixed_block.is_some() {
        assert_eq!(side, DiffSide::Key);
    }
    let w = circuit.word_bits;
    let (nwords, total_bits) = match side {
        DiffSide::Block => (circuit.block_words, circuit.block_words * w),
        DiffSide::Key => (circuit.key_words, circuit.key_words * w),
    };
    let mut out = Vec::new();
    for bit_index in 0..total_bits.min(max_bits) {
        let word = bit_index / w;
        let bit = bit_index % w;
        let mut diffs = vec![0u64; nwords];
        diffs[word] |= 1u64 << bit;
        let mut block_diff = vec![0u64; circuit.block_words];
        let mut key_diff = vec![0u64; circuit.key_words];
        match side {
            DiffSide::Block => block_diff.copy_from_slice(&diffs),
            DiffSide::Key => key_diff.copy_from_slice(&diffs),
        }
        let start = match fixed_block {
            Some(iv) => GcStart::fixed_block_key_differences(circuit, iv, &key_diff),
            None => GcStart::from_xor_differences(circuit, &block_diff, &key_diff),
        };
        match propagate_gc(circuit, &start) {
            Ok(p) => out.push(DifferentialCandidate {
                side,
                bit_index,
                consistent: true,
                output_active_bits: p.output_active_bits(),
                output_informative_bits: p.output_informative_bits(),
                nominal_weight_bits: p.nominal_weight_bits(),
                output_is_equal: p.output_is_equal(),
                output: p.output,
            }),
            Err(_) => out.push(DifferentialCandidate {
                side,
                bit_index,
                consistent: false,
                output_active_bits: 0,
                output_informative_bits: 0,
                nominal_weight_bits: f64::INFINITY,
                output_is_equal: false,
                output: Vec::new(),
            }),
        }
    }
    out.sort_by(|a, b| {
        b.consistent
            .cmp(&a.consistent)
            .then_with(|| b.output_informative_bits.cmp(&a.output_informative_bits))
            .then_with(|| b.nominal_weight_bits.total_cmp(&a.nominal_weight_bits))
    });
    out
}

/// Apply the propagation to a concrete pair and return the output word pairs
/// (used by tests and by the report's soundness check).
pub fn concrete_output_pair(
    circuit: &HashCircuit,
    block1: &[u64],
    block2: &[u64],
    key1: &[u64],
    key2: &[u64],
) -> (Vec<u64>, Vec<u64>) {
    (
        circuit.eval_words(block1, key1),
        circuit.eval_words(block2, key2),
    )
}

/// Mask a concrete difference word to `w` bits (utility for callers).
pub fn mask_diff_word(w: usize, x: u64) -> u64 {
    x & super::circuit::mask_w(w)
}

/// Shuffle a word mask right by `k` within `w` bits (helper used by the
/// linear module, re-exported here for tests of rotation conventions).
pub fn rotr_word_mask(w: usize, m: u64, k: usize) -> u64 {
    rotr_w(m & super::circuit::mask_w(w), k, w)
}
