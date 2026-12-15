//! Linear-mask trail search over a [`HashCircuit`].
//!
//! A linear trail starts from an output-block mask `λ_out` (one `u64` word
//! mask per output block word) and pulls masks backwards through the circuit
//! gates:
//!
//! * `Xor`, `Rotl`, `Shr` and constants propagate masks deterministically
//!   (with correlation `±1`, so weight 0); a mask on a constant word flips the
//!   sign iff the parity of `mask & value` is odd;
//! * a modular addition `z = a + b` branches over candidate input mask pairs
//!   `(v, t)` scored by the exact correlation
//!   `lin_corr_add_words(w, u, v, t)` (Wallén's carry transducer), and an
//!   addition by a constant `c` uses `lin_corr_add_const(w, u, v, c)`;
//! * a bitwise AND branches per active bit; each active output bit forces
//!   input masks on that bit and contributes correlation `±1/2` (weight 1).
//!
//! The accumulated `-log2 |correlation|` is the *trail weight* under the
//! usual piling-up assumption; `sign` is the product of the local signs. The
//! search is a bounded beam search: the candidate mask pool for additions is
//! `{0, single-bit masks, output mask}` and the AND branching is truncated,
//! so the result is an upper bound on the best correlation over the searched
//! fragment, not an exhaustive optimum. [`super::empirical`] measures the
//! actual parity correlation on samples.
//!
//! `lin_corr_add_words` and `lin_corr_add_const` are exact for word widths up
//! to 64 bits and are checked against exhaustive enumeration on small widths
//! and against the existing `arx::diff_linear` correlation for widths below
//! 64.

use super::circuit::{mask_w, rotr_w, GateKind, HashCircuit};
use std::collections::HashMap;

/// A linear trail through a circuit: output mask, induced input masks and
/// the piling-up weight/sign.
#[derive(Clone, Debug, PartialEq)]
pub struct LinearTrail {
    /// Output block mask (one word mask per output block word).
    pub output_mask: Vec<u64>,
    /// Induced block (chaining value) input mask.
    pub input_block_mask: Vec<u64>,
    /// Induced key (message block) input mask.
    pub input_key_mask: Vec<u64>,
    /// `-log2 |correlation|` (sum of local weights, piling-up).
    pub weight: f64,
    /// Product of local signs: `+1` or `-1`.
    pub sign: i8,
}

impl LinearTrail {
    /// Correlation predicted by the trail, `sign * 2^-weight`.
    pub fn correlation(&self) -> f64 {
        self.sign as f64 * 2f64.powf(-self.weight)
    }
}

/// Options for the bounded linear trail search.
#[derive(Clone, Debug)]
pub struct LinearSearchOptions {
    /// Number of partial states kept after each gate.
    pub beam_width: usize,
    /// Number of candidate input-mask pairs kept per addition gate.
    pub max_add_choices: usize,
    /// Number of candidate input-mask splits kept per AND gate.
    pub max_and_choices: usize,
    /// Number of distinct trails returned.
    pub top_k: usize,
}

impl Default for LinearSearchOptions {
    fn default() -> Self {
        LinearSearchOptions {
            beam_width: 8,
            max_add_choices: 4,
            max_and_choices: 8,
            top_k: 8,
        }
    }
}

/// Result of one bounded trail search.
#[derive(Clone, Debug)]
pub struct LinearSearchReport {
    /// Best trails, lowest weight first (deduplicated by input masks).
    pub trails: Vec<LinearTrail>,
    /// Number of partial states expanded (including beam members).
    pub expanded_states: u64,
    /// Number of distinct `(gate, output mask)` addition candidates computed.
    pub add_cache_entries: usize,
    /// Whether the local branch lists were truncated by the options.
    pub candidate_limited: bool,
}

/// Exact linear correlation of modular addition
/// `2^{-2w} Σ_{x,y} (-1)^{u·((x+y) mod 2^w) ⊕ v·x ⊕ t·y}` for `w <= 64`.
/// Uses the carry-state transducer (two states, signed `i128` counts).
pub fn lin_corr_add_words(w: usize, u: u64, v: u64, t: u64) -> f64 {
    assert!((1..=64).contains(&w));
    let mask = mask_w(w);
    let (u, v, t) = (u & mask, v & mask, t & mask);
    // f64 counts: for w = 64 the exact signed count reaches 4^64 = 2^128,
    // which overflows i128; f64 has ample range and the sign is preserved.
    let mut vec = [1.0f64, 0.0f64];
    for i in 0..w {
        let (ui, vi, ti) = ((u >> i) & 1, (v >> i) & 1, (t >> i) & 1);
        let mut next = [0.0f64, 0.0f64];
        for (carry, &cnt) in vec.iter().enumerate() {
            if cnt == 0.0 {
                continue;
            }
            for x in 0..2u64 {
                for y in 0..2u64 {
                    let s = x ^ y ^ carry as u64;
                    let cn = ((x & y) | (x & carry as u64) | (y & carry as u64)) as usize;
                    let sign = if (ui & s) ^ (vi & x) ^ (ti & y) == 1 {
                        -1.0
                    } else {
                        1.0
                    };
                    next[cn] += sign * cnt;
                }
            }
        }
        vec = next;
    }
    let r = (vec[0] + vec[1]) * 0.5f64.powi(2 * w as i32);
    if r.abs() > 1.0 - 1e-12 {
        r.signum()
    } else if r.abs() < 1e-15 {
        0.0
    } else {
        r
    }
}

/// Exact correlation of adding a fixed constant `c`:
/// `2^{-w} Σ_x (-1)^{u·((x+c) mod 2^w) ⊕ v·x}` for `w <= 64`.
pub fn lin_corr_add_const(w: usize, u: u64, v: u64, c: u64) -> f64 {
    assert!((1..=64).contains(&w));
    let mask = mask_w(w);
    let (u, v, c) = (u & mask, v & mask, c & mask);
    let mut vec = [1i128, 0i128];
    for i in 0..w {
        let (ci, ui, vi) = ((c >> i) & 1, (u >> i) & 1, (v >> i) & 1);
        let mut next = [0i128, 0i128];
        for (carry, &cnt) in vec.iter().enumerate() {
            if cnt == 0 {
                continue;
            }
            for x in 0..2u64 {
                let s = x ^ ci ^ carry as u64;
                let cn = ((x & ci) | (x & carry as u64) | (ci & carry as u64)) as usize;
                let sign = if (ui & s) ^ (vi & x) == 1 { -1 } else { 1 };
                next[cn] += sign * cnt;
            }
        }
        vec = next;
    }
    let r = (vec[0] + vec[1]) as f64 * 0.5f64.powi(w as i32);
    if r.abs() > 1.0 - 1e-12 {
        r.signum()
    } else if r.abs() < 1e-15 {
        0.0
    } else {
        r
    }
}

#[derive(Clone, Debug)]
struct Choice {
    /// Input mask on first operand (or only operand for AddConst).
    a: u64,
    /// Input mask on second operand (zero for AddConst).
    b: u64,
    /// `-log2 |local correlation|`.
    weight: f64,
    /// Local sign.
    sign: i8,
}

#[derive(Clone)]
struct BeamState {
    masks: Vec<u64>,
    weight: f64,
    sign: i8,
    pop: u64,
}

impl BeamState {
    fn xor_mask(&mut self, wire: usize, value: u64) {
        if value == 0 {
            return;
        }
        let old = self.masks[wire];
        let new = old ^ value;
        self.pop = self.pop + new.count_ones() as u64 - old.count_ones() as u64;
        self.masks[wire] = new;
    }
}

fn mask_pool(w: usize, u: u64) -> Vec<u64> {
    let mask = mask_w(w);
    let mut p = Vec::with_capacity(w + 2);
    p.push(0);
    p.push(u & mask);
    for i in 0..w {
        p.push(1u64 << i);
    }
    p.sort_unstable();
    p.dedup();
    p
}

fn add_choices_variable(w: usize, u: u64, max_choices: usize) -> (Vec<Choice>, bool) {
    if u == 0 {
        return (
            vec![Choice {
                a: 0,
                b: 0,
                weight: 0.0,
                sign: 1,
            }],
            false,
        );
    }
    let pool = mask_pool(w, u);
    let mut all = Vec::new();
    for (i, &va) in pool.iter().enumerate() {
        for &vb in &pool[i..] {
            let corr = lin_corr_add_words(w, u, va, vb);
            if corr.abs() > 1e-15 {
                let ch = Choice {
                    a: va,
                    b: vb,
                    weight: -corr.abs().log2(),
                    sign: if corr.is_sign_negative() { -1 } else { 1 },
                };
                all.push(ch.clone());
                // The correlation is symmetric in the two addends but the
                // induced wire masks are not: keep the swapped assignment too.
                if va != vb {
                    all.push(Choice { a: vb, b: va, ..ch });
                }
            }
        }
    }
    all.sort_by(|x, y| {
        x.weight
            .total_cmp(&y.weight)
            .then_with(|| x.a.cmp(&y.a))
            .then_with(|| x.b.cmp(&y.b))
    });
    let limited = all.len() > max_choices;
    all.truncate(max_choices);
    (all, limited)
}

fn add_choices_const(w: usize, u: u64, c: u64, max_choices: usize) -> (Vec<Choice>, bool) {
    if u == 0 {
        return (
            vec![Choice {
                a: 0,
                b: 0,
                weight: 0.0,
                sign: 1,
            }],
            false,
        );
    }
    let pool = mask_pool(w, u);
    let mut all = Vec::new();
    for &v in &pool {
        let corr = lin_corr_add_const(w, u, v, c);
        if corr.abs() > 1e-15 {
            all.push(Choice {
                a: v,
                b: 0,
                weight: -corr.abs().log2(),
                sign: if corr.is_sign_negative() { -1 } else { 1 },
            });
        }
    }
    all.sort_by(|x, y| x.weight.total_cmp(&y.weight).then_with(|| x.a.cmp(&y.a)));
    let limited = all.len() > max_choices;
    all.truncate(max_choices);
    (all, limited)
}

fn and_choices(w: usize, u: u64, max_choices: usize) -> (Vec<Choice>, bool) {
    if u == 0 {
        return (
            vec![Choice {
                a: 0,
                b: 0,
                weight: 0.0,
                sign: 1,
            }],
            false,
        );
    }
    let active: Vec<usize> = (0..w).filter(|&i| (u >> i) & 1 == 1).collect();
    let k = active.len();
    let weight = k as f64;
    let mut all: Vec<Choice> = Vec::new();
    let push_choice = |va: u64, vb: u64, all: &mut Vec<Choice>| {
        let sign = if (u & va & vb).count_ones() & 1 == 1 {
            -1
        } else {
            1
        };
        all.push(Choice {
            a: va,
            b: vb,
            weight,
            sign,
        });
    };
    // Exhaustive for very sparse output masks; structured splits otherwise.
    if k <= 2 {
        for assign in 0..4usize.pow(k as u32) {
            let mut va = 0u64;
            let mut vb = 0u64;
            for (j, &bit) in active.iter().enumerate() {
                let choice = (assign >> (2 * j)) & 3;
                if choice & 1 == 1 {
                    va |= 1u64 << bit;
                }
                if choice & 2 == 2 {
                    vb |= 1u64 << bit;
                }
            }
            push_choice(va, vb, &mut all);
        }
    } else {
        push_choice(u, 0, &mut all);
        push_choice(0, u, &mut all);
        push_choice(u, u, &mut all);
        for (j, &bit) in active.iter().enumerate() {
            if j % 2 == 0 {
                push_choice(1u64 << bit, 0, &mut all);
            } else {
                push_choice(0, 1u64 << bit, &mut all);
            }
        }
        let mut va = 0u64;
        let mut vb = 0u64;
        for (j, &bit) in active.iter().enumerate() {
            let mixed = (bit as u64)
                .wrapping_mul(0x9E37_79B9_7F4A_7C15)
                .wrapping_add(j as u64)
                .rotate_left(17);
            if mixed & 1 == 0 {
                va |= 1u64 << bit;
            } else {
                vb |= 1u64 << bit;
            }
        }
        push_choice(va, vb, &mut all);
    }
    let mut seen = std::collections::HashSet::new();
    all.retain(|c| seen.insert((c.a, c.b)));
    all.sort_by(|x, y| {
        let sx = x.a.count_ones() + x.b.count_ones();
        let sy = y.a.count_ones() + y.b.count_ones();
        sx.cmp(&sy)
            .then_with(|| x.a.cmp(&y.a))
            .then_with(|| x.b.cmp(&y.b))
    });
    let limited = all.len() > max_choices;
    all.truncate(max_choices);
    (all, limited)
}

fn finish_trail(circuit: &HashCircuit, st: &BeamState, output_mask: &[u64]) -> LinearTrail {
    let block = (0..circuit.block_words)
        .map(|i| st.masks[i])
        .collect::<Vec<_>>();
    let key = (0..circuit.key_words)
        .map(|i| st.masks[circuit.block_words + i])
        .collect::<Vec<_>>();
    LinearTrail {
        output_mask: output_mask.to_vec(),
        input_block_mask: block,
        input_key_mask: key,
        weight: st.weight,
        sign: st.sign,
    }
}

/// Bounded beam search for the best linear trails from `output_mask`
/// backwards through `circuit`; see the [module docs](self).
pub fn search_linear_trails(
    circuit: &HashCircuit,
    output_mask: &[u64],
    opts: &LinearSearchOptions,
) -> LinearSearchReport {
    assert_eq!(output_mask.len(), circuit.block_words);
    assert!(opts.beam_width > 0 && opts.top_k > 0);
    let w = circuit.word_bits;
    let mask = mask_w(w);
    let mut initial = BeamState {
        masks: vec![0u64; circuit.num_wires],
        weight: 0.0,
        sign: 1,
        pop: 0,
    };
    for (j, &m) in output_mask.iter().enumerate() {
        initial.xor_mask(circuit.output_wires[j], m & mask);
    }
    let mut beam = vec![initial];
    let mut expanded = 0u64;
    let mut candidate_limited = false;
    let mut add_cache: HashMap<(usize, u64), Vec<Choice>> = HashMap::new();
    let mut const_add_cache: HashMap<(usize, u64, u64), Vec<Choice>> = HashMap::new();
    let mut and_cache: HashMap<u64, Vec<Choice>> = HashMap::new();

    for gi in (0..circuit.gates.len()).rev() {
        let gate = &circuit.gates[gi];
        let mut next: Vec<BeamState> = Vec::new();
        for st in &beam {
            expanded += 1;
            let u = st.masks[gate.out] & mask;
            if u == 0 {
                next.push(st.clone());
                continue;
            }
            let mut base = st.clone();
            base.masks[gate.out] = 0;
            base.pop -= u.count_ones() as u64;
            // A known-constant wire contributes only the deterministic parity
            // m . value (a sign bit), with no branching into its inputs.
            if let Some(v) = circuit.constant_of(gate.out) {
                if (u & v).count_ones() & 1 == 1 {
                    base.sign = -base.sign;
                }
                next.push(base);
                continue;
            }
            match &gate.kind {
                GateKind::Const { value } => {
                    if ((u & value) & mask).count_ones() & 1 == 1 {
                        base.sign = -base.sign;
                    }
                    next.push(base);
                }
                GateKind::Xor { a, b } => {
                    base.xor_mask(*a, u);
                    base.xor_mask(*b, u);
                    next.push(base);
                }
                GateKind::Rotl { src, k } => {
                    let mv = rotr_w(u, *k, w);
                    base.xor_mask(*src, mv);
                    next.push(base);
                }
                GateKind::Shr { src, k } => {
                    let mv = if *k >= w { 0 } else { (u << *k) & mask };
                    base.xor_mask(*src, mv);
                    next.push(base);
                }
                GateKind::And { a, b } => {
                    let ca = circuit.constant_of(*a);
                    let cb = circuit.constant_of(*b);
                    match (ca, cb) {
                        (Some(ca), Some(cb)) => {
                            if ((u & (ca & cb)) & mask).count_ones() & 1 == 1 {
                                base.sign = -base.sign;
                            }
                            next.push(base);
                        }
                        (Some(c), None) | (None, Some(c)) => {
                            // For fixed y: with y_i = 0 the output bit is 0,
                            // with y_i = 1 the output bit is x_i; the only
                            // nonzero matching input mask is u & y.
                            let var_wire = if ca.is_some() { *b } else { *a };
                            base.xor_mask(var_wire, u & c);
                            next.push(base);
                        }
                        _ => {
                            let choices = and_cache
                                .entry(u)
                                .or_insert_with(|| {
                                    let (c, limited) = and_choices(w, u, opts.max_and_choices);
                                    candidate_limited |= limited;
                                    c
                                })
                                .clone();
                            for ch in choices {
                                let mut s = base.clone();
                                s.xor_mask(*a, ch.a);
                                s.xor_mask(*b, ch.b);
                                s.weight += ch.weight;
                                s.sign *= ch.sign;
                                next.push(s);
                            }
                        }
                    }
                }
                GateKind::Add { a, b } => {
                    let ca = circuit.constant_of(*a);
                    let cb = circuit.constant_of(*b);
                    match (ca, cb) {
                        (Some(ca), Some(cb)) => {
                            let sum = ca.wrapping_add(cb) & mask;
                            if ((u & sum) & mask).count_ones() & 1 == 1 {
                                base.sign = -base.sign;
                            }
                            next.push(base);
                        }
                        (Some(c), None) => {
                            let var_wire = *b;
                            let key = (gi, u, c);
                            let choices = const_add_cache
                                .entry(key)
                                .or_insert_with(|| {
                                    let (ch, limited) =
                                        add_choices_const(w, u, c, opts.max_add_choices);
                                    candidate_limited |= limited;
                                    ch
                                })
                                .clone();
                            for ch in choices {
                                let mut s = base.clone();
                                s.xor_mask(var_wire, ch.a);
                                s.weight += ch.weight;
                                s.sign *= ch.sign;
                                next.push(s);
                            }
                        }
                        (None, Some(c)) => {
                            let var_wire = *a;
                            let key = (gi, u, c);
                            let choices = const_add_cache
                                .entry(key)
                                .or_insert_with(|| {
                                    let (ch, limited) =
                                        add_choices_const(w, u, c, opts.max_add_choices);
                                    candidate_limited |= limited;
                                    ch
                                })
                                .clone();
                            for ch in choices {
                                let mut s = base.clone();
                                s.xor_mask(var_wire, ch.a);
                                s.weight += ch.weight;
                                s.sign *= ch.sign;
                                next.push(s);
                            }
                        }
                        _ => {
                            let key = (gi, u);
                            let choices = add_cache
                                .entry(key)
                                .or_insert_with(|| {
                                    let (ch, limited) =
                                        add_choices_variable(w, u, opts.max_add_choices);
                                    candidate_limited |= limited;
                                    ch
                                })
                                .clone();
                            for ch in choices {
                                let mut s = base.clone();
                                s.xor_mask(*a, ch.a);
                                s.xor_mask(*b, ch.b);
                                s.weight += ch.weight;
                                s.sign *= ch.sign;
                                next.push(s);
                            }
                        }
                    }
                }
            }
        }
        // Keep the best partial states by accumulated weight, then mask
        // sparsity as a deterministic tie-breaker.
        next.sort_by(|x, y| {
            x.weight
                .total_cmp(&y.weight)
                .then_with(|| x.pop.cmp(&y.pop))
                .then_with(|| x.sign.cmp(&y.sign))
        });
        next.truncate(opts.beam_width);
        beam = next;
    }

    // Masks reaching fixed block input wires (there is no Const gate for
    // input wires) are absorbed into the sign and cleared.
    for st in &mut beam {
        for (wire, m) in st.masks.iter_mut().enumerate().take(circuit.block_words) {
            if let Some(v) = circuit.constant_of(wire) {
                let u = *m & mask;
                if (u & v).count_ones() & 1 == 1 {
                    st.sign = -st.sign;
                }
                *m = 0;
            }
        }
        // Recompute the popcount tie-breaker after clearing fixed-block masks.
        st.pop = st.masks.iter().map(|m| m.count_ones() as u64).sum();
    }

    let mut trails: Vec<LinearTrail> = beam
        .iter()
        .map(|st| finish_trail(circuit, st, output_mask))
        .collect();
    trails.sort_by(|a, b| {
        a.weight
            .total_cmp(&b.weight)
            .then_with(|| b.sign.cmp(&a.sign))
    });
    let mut seen = std::collections::HashSet::new();
    trails.retain(|t| seen.insert((t.input_block_mask.clone(), t.input_key_mask.clone())));
    trails.truncate(opts.top_k);
    LinearSearchReport {
        trails,
        expanded_states: expanded,
        add_cache_entries: add_cache.len() + const_add_cache.len(),
        candidate_limited,
    }
}

/// Build a single-bit output mask vector (word order, least significant bit
/// first) over the block words.
pub fn single_bit_output_mask(circuit: &HashCircuit, bit_index: usize) -> Vec<u64> {
    let total = circuit.block_words * circuit.word_bits;
    assert!(bit_index < total);
    let mut m = vec![0u64; circuit.block_words];
    m[bit_index / circuit.word_bits] |= 1u64 << (bit_index % circuit.word_bits);
    m
}

/// Parity of a word mask against a word vector (dot product over GF(2)).
pub fn parity_dot(words: &[u64], mask: &[u64]) -> bool {
    words
        .iter()
        .zip(mask)
        .fold(0u32, |acc, (&x, &m)| acc ^ ((x & m).count_ones() & 1))
        & 1
        == 1
}
