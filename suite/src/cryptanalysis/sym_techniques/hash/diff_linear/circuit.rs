//! SSA word-level circuit extracted from ARX hash compression functions.
//!
//! [`HashCircuit::compile`] interprets the [`Layer::Arx`] operations, the
//! key schedule (`KeySchedule::Independent` or `KeySchedule::Nonlinear`) and
//! the Davies-Meyer feed-forward of a reduced or full [`Primitive`] into a
//! single-assignment DAG of word gates:
//!
//! * input wires are the block (chaining value) words followed by the key
//!   (message block) words, in the primitive's codec word order;
//! * every `Add`, `Xor`, `And`, constant, rotation and shift creates a fresh
//!   wire, so overwritten registers are distinct versions;
//! * the output wires are the feed-forward block words.
//!
//! Only arithmetic/Boolean word layers are supported; S-box, GF(2)-matrix
//! and bit-permutation layers are rejected (those primitives use the
//! [`trails`](crate::cryptanalysis::sym_techniques::trails) model instead).
//! The circuit is the common input to the generalized-condition differential
//! propagation ([`super::differential`]) and the linear-mask trail search
//! ([`super::linear`]). It has no claim of its own.

use crate::cryptanalysis::sym_ir::{ArxOp, FeedForward, KeySchedule, Layer, Primitive};
use std::collections::HashMap;

/// One word-level gate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GateKind {
    /// Constant word.
    Const {
        /// Value modulo `2^word_bits`.
        value: u64,
    },
    /// `out = a XOR b`.
    Xor {
        /// First operand wire.
        a: usize,
        /// Second operand wire.
        b: usize,
    },
    /// `out = a AND b`.
    And {
        /// First operand wire.
        a: usize,
        /// Second operand wire.
        b: usize,
    },
    /// `out = a + b mod 2^word_bits`.
    Add {
        /// First operand wire.
        a: usize,
        /// Second operand wire.
        b: usize,
    },
    /// `out = src <<< k`.
    Rotl {
        /// Source wire.
        src: usize,
        /// Rotation amount modulo `word_bits`.
        k: usize,
    },
    /// `out = src >> k` (zero fill).
    Shr {
        /// Source wire.
        src: usize,
        /// Shift amount in bits.
        k: usize,
    },
}

/// A gate with its output wire.
#[derive(Clone, Debug)]
pub struct Gate {
    /// Wire produced (always greater than every input wire).
    pub out: usize,
    /// Operation.
    pub kind: GateKind,
}

/// Word mask of width `w`.
pub fn mask_w(w: usize) -> u64 {
    if w >= 64 {
        u64::MAX
    } else {
        (1u64 << w) - 1
    }
}

/// Rotate left a `w`-bit word by `k` (taken modulo `w`).
pub fn rotl_w(x: u64, k: usize, w: usize) -> u64 {
    let k = k % w;
    if k == 0 {
        x
    } else {
        ((x << k) | (x >> (w - k))) & mask_w(w)
    }
}

/// Rotate right a `w`-bit word by `k` (taken modulo `w`).
pub fn rotr_w(x: u64, k: usize, w: usize) -> u64 {
    let k = k % w;
    if k == 0 {
        x
    } else {
        ((x >> k) | (x << (w - k))) & mask_w(w)
    }
}

/// An ARX hash compression function compiled to word gates; see the
/// [module docs](self).
#[derive(Clone, Debug)]
pub struct HashCircuit {
    /// Primitive name (with the analyzed round count in the report).
    pub name: String,
    /// ARX word width in bits (1..=64).
    pub word_bits: usize,
    /// Number of rounds included.
    pub num_rounds: usize,
    /// Block (chaining value) word count.
    pub block_words: usize,
    /// Key (message block) word count.
    pub key_words: usize,
    /// Total wire count.
    pub num_wires: usize,
    /// Input block wires (0..block_words).
    pub input_block: Vec<usize>,
    /// Input key wires (block_words..block_words+key_words).
    pub input_key: Vec<usize>,
    /// Output wires (feed-forward included).
    pub output_wires: Vec<usize>,
    /// Gates in topological order.
    pub gates: Vec<Gate>,
    /// Known constant value of every wire, when the wire is produced by a
    /// [`GateKind::Const`] gate.
    pub const_of_wire: Vec<Option<u64>>,
}

fn gate_inputs(kind: &GateKind) -> Vec<usize> {
    match *kind {
        GateKind::Const { .. } => Vec::new(),
        GateKind::Xor { a, b } | GateKind::And { a, b } | GateKind::Add { a, b } => vec![a, b],
        GateKind::Rotl { src, .. } | GateKind::Shr { src, .. } => vec![src],
    }
}

struct Builder {
    w: usize,
    mask: u64,
    num_wires: usize,
    gates: Vec<Gate>,
    const_of_wire: Vec<Option<u64>>,
    const_cache: HashMap<u64, usize>,
}

impl Builder {
    fn new(_name: &str, w: usize, block_words: usize, key_words: usize) -> Self {
        let input_wires = block_words + key_words;
        Builder {
            w,
            mask: mask_w(w),
            num_wires: input_wires,
            gates: Vec::new(),
            const_of_wire: vec![None; input_wires],
            const_cache: HashMap::new(),
        }
    }

    fn push(&mut self, kind: GateKind) -> usize {
        let out = self.num_wires;
        self.num_wires += 1;
        let constant = match kind {
            GateKind::Const { value } => Some(value & self.mask),
            _ => None,
        };
        self.const_of_wire.push(constant);
        self.gates.push(Gate { out, kind });
        out
    }

    fn constant(&mut self, value: u64) -> usize {
        let v = value & self.mask;
        if let Some(&wire) = self.const_cache.get(&v) {
            return wire;
        }
        let wire = self.push(GateKind::Const { value: v });
        self.const_cache.insert(v, wire);
        wire
    }

    fn applied_op(
        &mut self,
        op: &ArxOp,
        regs: &mut [usize],
        keys: Option<&[Vec<usize>]>,
    ) -> Result<(), String> {
        let w = self.w;
        match *op {
            ArxOp::Add { dst, a, b } => {
                let out = self.push(GateKind::Add {
                    a: regs[a],
                    b: regs[b],
                });
                regs[dst] = out;
            }
            ArxOp::Xor { dst, a, b } => {
                let out = self.push(GateKind::Xor {
                    a: regs[a],
                    b: regs[b],
                });
                regs[dst] = out;
            }
            ArxOp::And { dst, a, b } => {
                let out = self.push(GateKind::And {
                    a: regs[a],
                    b: regs[b],
                });
                regs[dst] = out;
            }
            ArxOp::Rotl { dst, src, k } => {
                let k = k % w;
                if k == 0 {
                    regs[dst] = regs[src];
                } else {
                    let out = self.push(GateKind::Rotl { src: regs[src], k });
                    regs[dst] = out;
                }
            }
            ArxOp::Shr { dst, src, k } => {
                if k >= w {
                    regs[dst] = self.constant(0);
                } else if k == 0 {
                    regs[dst] = regs[src];
                } else {
                    let out = self.push(GateKind::Shr { src: regs[src], k });
                    regs[dst] = out;
                }
            }
            ArxOp::Copy { dst, src } => {
                regs[dst] = regs[src];
            }
            ArxOp::XorConst { dst, value } => {
                let c = self.constant(value);
                let out = self.push(GateKind::Xor { a: regs[dst], b: c });
                regs[dst] = out;
            }
            ArxOp::AddConst { dst, value } => {
                let c = self.constant(value);
                let out = self.push(GateKind::Add { a: regs[dst], b: c });
                regs[dst] = out;
            }
            ArxOp::XorKey {
                dst,
                round_key,
                word,
            } => {
                let keys = keys.ok_or("round-key operand in a key-schedule step")?;
                let kw = *keys
                    .get(round_key)
                    .and_then(|v| v.get(word))
                    .ok_or("round-key word out of range")?;
                let out = self.push(GateKind::Xor {
                    a: regs[dst],
                    b: kw,
                });
                regs[dst] = out;
            }
            ArxOp::AddKey {
                dst,
                round_key,
                word,
            } => {
                let keys = keys.ok_or("round-key operand in a key-schedule step")?;
                let kw = *keys
                    .get(round_key)
                    .and_then(|v| v.get(word))
                    .ok_or("round-key word out of range")?;
                let out = self.push(GateKind::Add {
                    a: regs[dst],
                    b: kw,
                });
                regs[dst] = out;
            }
            _ => return Err("unsupported ARX operation in hash circuit".into()),
        }
        Ok(())
    }

    fn applied_layers(
        &mut self,
        layers: &[Layer],
        regs: &mut [usize],
        keys: Option<&[Vec<usize>]>,
    ) -> Result<(), String> {
        for layer in layers {
            match layer {
                Layer::Arx { word_bits, ops } => {
                    if *word_bits != self.w {
                        return Err(format!(
                            "mixed ARX word widths: {} vs {}",
                            self.w, word_bits
                        ));
                    }
                    for op in ops {
                        self.applied_op(op, regs, keys)?;
                    }
                }
                other => {
                    return Err(format!("non-ARX layer in hash circuit: {other:?}"));
                }
            }
        }
        Ok(())
    }
}

impl HashCircuit {
    /// Compile the first `rounds` rounds of `p` (including the key schedule
    /// and feed-forward). Returns a message if `p` uses a layer or key
    /// schedule outside the supported ARX fragment.
    pub fn compile(p: &Primitive, rounds: usize) -> Result<Self, String> {
        if rounds == 0 || rounds > p.num_rounds() {
            return Err(format!(
                "{}: rounds must be in 1..={}",
                p.name,
                p.num_rounds()
            ));
        }
        // Find the ARX word width over the used rounds and schedule steps.
        let mut w = None;
        let mut scan = |layer: &Layer| -> Result<(), String> {
            match layer {
                Layer::Arx { word_bits, .. } => {
                    if let Some(prev) = w {
                        if prev != *word_bits {
                            return Err(format!(
                                "{}: mixed ARX word widths {prev} and {word_bits}",
                                p.name
                            ));
                        }
                    } else {
                        w = Some(*word_bits);
                    }
                    Ok(())
                }
                other => Err(format!(
                    "{}: non-ARX layer {other:?} is not supported by the ARX hash circuit",
                    p.name
                )),
            }
        };
        let mut key_step_layers: Vec<Vec<Layer>> = Vec::new();
        match &p.key_schedule {
            KeySchedule::Independent { .. } => {}
            KeySchedule::Linear { .. } => {
                return Err(format!(
                    "{}: linear key schedule is not supported by the ARX hash circuit",
                    p.name
                ))
            }
            KeySchedule::Nonlinear { steps, .. } => {
                key_step_layers = steps.clone();
            }
        }
        for r in &p.rounds[..rounds] {
            for l in &r.layers {
                scan(l)?;
            }
        }
        for step in &key_step_layers {
            for l in step {
                scan(l)?;
            }
        }
        let w = w.ok_or_else(|| format!("{}: no ARX layer in {rounds} rounds", p.name))?;
        if w == 0 || w > 64 || !p.state_bits().is_multiple_of(w) || !p.block_bits.is_multiple_of(w)
        {
            return Err(format!("{}: ARX width {w} does not tile the state", p.name));
        }
        if !p.key_bits.is_multiple_of(w) {
            return Err(format!("{}: ARX width {w} does not tile the key", p.name));
        }
        let block_words = p.block_bits / w;
        let key_words = p.key_bits / w;
        let state_words = p.state_bits() / w;
        let mut b = Builder::new(&p.name, w, block_words, key_words);

        // Expand the key schedule into wire lists per round key.
        let round_keys: Vec<Vec<usize>> = match &p.key_schedule {
            KeySchedule::Independent {
                round_keys,
                round_key_bits,
            } => {
                if !round_key_bits.is_multiple_of(w) {
                    return Err(format!("{}: round-key width does not tile", p.name));
                }
                let per = round_key_bits / w;
                if round_keys * round_key_bits != p.key_bits {
                    return Err(format!("{}: independent schedule size mismatch", p.name));
                }
                (0..*round_keys)
                    .map(|rk| (0..per).map(|word| block_words + rk * per + word).collect())
                    .collect()
            }
            KeySchedule::Nonlinear {
                state_bits,
                steps,
                extract_offset,
                round_key_bits,
            } => {
                if !state_bits.is_multiple_of(w)
                    || !extract_offset.is_multiple_of(w)
                    || !round_key_bits.is_multiple_of(w)
                {
                    return Err(format!("{}: nonlinear schedule not word aligned", p.name));
                }
                let sched_words = state_bits / w;
                if sched_words < key_words {
                    return Err(format!("{}: schedule register shorter than key", p.name));
                }
                let mut sched: Vec<usize> = (0..sched_words)
                    .map(|i| {
                        if i < key_words {
                            block_words + i // input key wires
                        } else {
                            b.constant(0)
                        }
                    })
                    .collect();
                let off_words = extract_offset / w;
                let rk_words = round_key_bits / w;
                if off_words + rk_words > sched_words {
                    return Err(format!("{}: schedule extract out of range", p.name));
                }
                let mut out = Vec::with_capacity(steps.len() + 1);
                for i in 0..=steps.len() {
                    if i > 0 {
                        for l in &steps[i - 1] {
                            b.applied_layers(std::slice::from_ref(l), &mut sched, None)?;
                        }
                    }
                    out.push(sched[off_words..off_words + rk_words].to_vec());
                }
                out
            }
            KeySchedule::Linear { .. } => unreachable!(),
        };

        // Rounds.
        let mut regs: Vec<usize> = (0..state_words)
            .map(|i| {
                if i < block_words {
                    i // input block wires
                } else {
                    b.constant(0)
                }
            })
            .collect();
        for r in &p.rounds[..rounds] {
            b.applied_layers(&r.layers, &mut regs, Some(&round_keys))?;
        }

        // Feed-forward.
        let output_wires: Vec<usize> = match p.feed_forward {
            FeedForward::None => regs[..block_words].to_vec(),
            FeedForward::Xor => (0..block_words)
                .map(|j| b.push(GateKind::Xor { a: regs[j], b: j }))
                .collect(),
            FeedForward::AddWords { word_bits } => {
                if word_bits != w {
                    return Err(format!(
                        "{}: feed-forward word width {word_bits} differs from ARX width {w}",
                        p.name
                    ));
                }
                (0..block_words)
                    .map(|j| b.push(GateKind::Add { a: regs[j], b: j }))
                    .collect()
            }
        };
        let mut circuit = HashCircuit {
            name: format!("{} ({rounds} rounds)", p.name),
            word_bits: w,
            num_rounds: rounds,
            block_words,
            key_words,
            num_wires: b.num_wires,
            input_block: (0..block_words).collect(),
            input_key: (block_words..block_words + key_words).collect(),
            output_wires,
            gates: b.gates,
            const_of_wire: b.const_of_wire,
        };
        circuit.propagate_constants();
        Ok(circuit)
    }

    /// Mark the block (chaining-value) input wires as fixed constants with
    /// the given word values, then propagate constants through the DAG. Gc
    /// starts must then use constant block words, and the linear search
    /// treats every constant-derived wire as known (its mask becomes a sign
    /// bit instead of a variable). The circuit's evaluation still takes
    /// block words as an argument; callers pass the same fixed values.
    pub fn fix_block(&mut self, block_values: &[u64]) {
        assert_eq!(block_values.len(), self.block_words);
        let m = self.mask();
        for (i, &v) in block_values.iter().enumerate() {
            self.const_of_wire[i] = Some(v & m);
        }
        self.propagate_constants();
    }

    /// Propagate known-constant wires through gates in topological order.
    pub fn propagate_constants(&mut self) {
        let w = self.word_bits;
        let m = self.mask();
        for gi in 0..self.gates.len() {
            let out = self.gates[gi].out;
            if self.const_of_wire[out].is_some() {
                continue;
            }
            let value = match &self.gates[gi].kind {
                GateKind::Const { value } => Some(*value & m),
                GateKind::Xor { a, b } => match (self.constant_of(*a), self.constant_of(*b)) {
                    (Some(x), Some(y)) => Some(x ^ y),
                    _ => None,
                },
                GateKind::And { a, b } => match (self.constant_of(*a), self.constant_of(*b)) {
                    (Some(x), Some(y)) => Some(x & y),
                    _ => None,
                },
                GateKind::Add { a, b } => match (self.constant_of(*a), self.constant_of(*b)) {
                    (Some(x), Some(y)) => Some(x.wrapping_add(y) & m),
                    _ => None,
                },
                GateKind::Rotl { src, k } => self.constant_of(*src).map(|x| rotl_w(x, *k, w)),
                GateKind::Shr { src, k } => {
                    self.constant_of(*src)
                        .map(|x| if *k >= w { 0 } else { x >> *k })
                }
            };
            if value.is_some() {
                self.const_of_wire[out] = value;
            }
        }
    }

    /// Word mask of this circuit's word width.
    pub fn mask(&self) -> u64 {
        mask_w(self.word_bits)
    }

    /// Number of gates.
    pub fn num_gates(&self) -> usize {
        self.gates.len()
    }

    /// Constant value known on `wire`, if it is a constant gate output.
    pub fn constant_of(&self, wire: usize) -> Option<u64> {
        self.const_of_wire.get(wire).copied().flatten()
    }

    /// Evaluate the circuit on block and key words (both in codec word order).
    /// Returns the output block words.
    pub fn eval_words(&self, block: &[u64], key: &[u64]) -> Vec<u64> {
        assert_eq!(block.len(), self.block_words);
        assert_eq!(key.len(), self.key_words);
        let mut v = vec![0u64; self.num_wires];
        for (i, &x) in block.iter().enumerate() {
            v[i] = x & self.mask();
        }
        for (i, &x) in key.iter().enumerate() {
            v[self.block_words + i] = x & self.mask();
        }
        let w = self.word_bits;
        let m = self.mask();
        for g in &self.gates {
            let value = match g.kind {
                GateKind::Const { value } => value & m,
                GateKind::Xor { a, b } => v[a] ^ v[b],
                GateKind::And { a, b } => v[a] & v[b],
                GateKind::Add { a, b } => v[a].wrapping_add(v[b]) & m,
                GateKind::Rotl { src, k } => rotl_w(v[src], k, w),
                GateKind::Shr { src, k } => {
                    if k >= w {
                        0
                    } else {
                        v[src] >> k
                    }
                }
            };
            v[g.out] = value;
        }
        self.output_wires.iter().map(|&wi| v[wi]).collect()
    }

    /// Evaluate every wire (for tests and audit): returns the full value
    /// vector; block and key input wires are at the first positions.
    pub fn eval_all_wires(&self, block: &[u64], key: &[u64]) -> Vec<u64> {
        assert_eq!(block.len(), self.block_words);
        assert_eq!(key.len(), self.key_words);
        let mut v = vec![0u64; self.num_wires];
        for (i, &x) in block.iter().enumerate() {
            v[i] = x & self.mask();
        }
        for (i, &x) in key.iter().enumerate() {
            v[self.block_words + i] = x & self.mask();
        }
        let w = self.word_bits;
        let m = self.mask();
        for g in &self.gates {
            let value = match g.kind {
                GateKind::Const { value } => value & m,
                GateKind::Xor { a, b } => v[a] ^ v[b],
                GateKind::And { a, b } => v[a] & v[b],
                GateKind::Add { a, b } => v[a].wrapping_add(v[b]) & m,
                GateKind::Rotl { src, k } => rotl_w(v[src], k, w),
                GateKind::Shr { src, k } => {
                    if k >= w {
                        0
                    } else {
                        v[src] >> k
                    }
                }
            };
            v[g.out] = value;
        }
        v
    }
}

/// Check that wires are allocated in gate order and every gate input
/// precedes its output (the topological invariant of a compiled circuit).
pub fn gate_is_topological(c: &HashCircuit) -> bool {
    let base = c.block_words + c.key_words;
    c.gates.iter().enumerate().all(|(i, g)| {
        g.out == base + i && gate_inputs(&g.kind).into_iter().all(|wire| wire < g.out)
    })
}
