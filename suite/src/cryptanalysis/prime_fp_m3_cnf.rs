//! Canonical pure-CNF exporter core for the prime-field m3 CDCL(T) screen
//! (the `cnf-cost` encoding-cost control of PROTOCOL.md).
//!
//! Named components (the protocol requires the multiplier implementation,
//! gate basis and modular-reduction circuit to be named before freeze):
//!
//! - **gate basis**: two-input AND/OR, NOT, XOR and three-input IF-THEN-ELSE
//!   (ITE), Tseitin-encoded; every gate introduces one fresh variable and
//!   three clauses (except NOT: one),
//! - **adder**: ripple-carry full-adder chain (modular addition composes a
//!   w+1-bit carry adder with one conditional subtraction of p),
//! - **multiplier**: schoolbook partial-product multiplier — AND of every
//!   input-bit pair accumulated column-wise with full adders;
//!   Theta(w^2) gates by construction,
//! - **modular reduction**: restoring shift-subtract division of the 2w-bit
//!   product by p (w+1-bit remainder register, unsigned compare +
//!   conditional subtract per step),
//! - **comparison**: unsigned `<=` via ripple borrow propagation,
//! - **multiplexer**: one-hot selector over window constants, constant-folded
//!   per bit into an OR tree.
//!
//! Every gate/variable/clause is counted. Development scale: the predicate
//! export and the CNF-level agreement check build on this core.
//!
//! Sources checked:
//! - cryptanalysis:experiments/prime-field-m3-cdclt-20261031/PROTOCOL.md
//!   ("Frozen Boolean and range encodings": pure CNF is an encoding-cost
//!   control; multiplier/gate basis/reduction must be named; report actual
//!   gate, variable, clause and byte counts),
//!   cryptanalysis:suite/src/cryptanalysis/prime_fp_trail_truth.rs (ground
//!   truth the exported CNF must agree with),
//!   cryptanalysis:suite/src/cryptanalysis/prime_fp_m3_ir.rs (typed IR +
//!   layout the exporter mirrors).

use serde_json::{json, Value};

/// Named gate kinds (the protocol's naming requirement).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GateKind {
    And2,
    Or2,
    Not1,
    Xor2,
    Ite,
    FullAdder,
    SchoolbookPartialProduct,
    RestoringStep,
    Leu,
    MuxOrTree,
    ConstFold,
}

#[derive(Clone, Debug)]
struct Gate {
    kind: GateKind,
    #[allow(dead_code)]
    ins: Vec<i64>,
    outs: Vec<i64>,
}

#[derive(Default, Clone, Debug)]
pub struct GateCounts {
    pub and2: u64,
    pub or2: u64,
    pub not1: u64,
    pub xor2: u64,
    pub ite: u64,
    pub full_adder: u64,
    pub schoolbook_partial_product: u64,
    pub restoring_step: u64,
    pub leu: u64,
    pub mux_or_tree: u64,
    pub const_fold: u64,
}

impl GateCounts {
    pub fn total(&self) -> u64 {
        self.and2 + self.or2 + self.not1 + self.xor2 + self.ite
            + self.full_adder + self.schoolbook_partial_product + self.restoring_step
            + self.leu + self.mux_or_tree + self.const_fold
    }
    fn record(&mut self, kind: GateKind) {
        match kind {
            GateKind::And2 => self.and2 += 1,
            GateKind::Or2 => self.or2 += 1,
            GateKind::Not1 => self.not1 += 1,
            GateKind::Xor2 => self.xor2 += 1,
            GateKind::Ite => self.ite += 1,
            GateKind::FullAdder => self.full_adder += 1,
            GateKind::SchoolbookPartialProduct => self.schoolbook_partial_product += 1,
            GateKind::RestoringStep => self.restoring_step += 1,
            GateKind::Leu => self.leu += 1,
            GateKind::MuxOrTree => self.mux_or_tree += 1,
            GateKind::ConstFold => self.const_fold += 1,
        }
    }
}

/// Tseitin CNF builder with a named gate basis and full counters.
#[derive(Clone, Debug, Default)]
pub struct CnfBuilder {
    clauses: Vec<Vec<i64>>,
    nvars: i64,
    gates: Vec<Gate>,
    pub counts: GateCounts,
}

impl CnfBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn nvars(&self) -> i64 {
        self.nvars
    }

    pub fn clauses(&self) -> &[Vec<i64>] {
        &self.clauses
    }

    pub fn gate_count(&self) -> usize {
        self.gates.len()
    }

    pub fn new_var(&mut self) -> i64 {
        self.nvars += 1;
        self.nvars
    }

    /// Does the (possibly partial) assignment satisfy every clause it fully
    /// determines? Clauses touching unassigned variables are skipped. Used
    /// for single-gate biconditional tests.
    pub fn check_assignment(&self, assignment: &[(i64, bool)]) -> bool {
        let mut values = std::collections::HashMap::new();
        for &(v, val) in assignment {
            values.insert(v, val);
        }
        for clause in &self.clauses {
            let mut known = true;
            let mut sat = false;
            for &lit in clause {
                match values.get(&lit.abs()) {
                    Some(b) => sat |= if lit > 0 { *b } else { !*b },
                    None => {
                        known = false;
                        break;
                    }
                }
            }
            if known && !sat {
                return false;
            }
        }
        true
    }

    /// Evaluate the whole circuit under a partial input assignment (gates are
    /// primitive and allocated in dependency order). Returns the full
    /// variable-to-value map, or None when some clause is violated or a
    /// variable is left unknown.
    pub fn evaluate(
        &self,
        input_assign: &[(i64, bool)],
    ) -> Option<std::collections::HashMap<i64, bool>> {
        let mut values = std::collections::HashMap::new();
        for &(v, val) in input_assign {
            values.insert(v, val);
        }
        for clause in &self.clauses {
            if clause.len() == 1 {
                values.insert(clause[0].abs(), clause[0] > 0);
            }
        }
        for gate in &self.gates {
            let mut ins = Vec::new();
            let mut known = true;
            for &v in &gate.ins {
                match values.get(&v) {
                    Some(b) => ins.push(*b),
                    None => {
                        known = false;
                        break;
                    }
                }
            }
            if !known {
                continue;
            }
            let outs = match gate.kind {
                GateKind::And2 => vec![ins[0] && ins[1]],
                GateKind::Or2 => vec![ins[0] || ins[1]],
                GateKind::Not1 => vec![!ins[0]],
                GateKind::FullAdder => vec![
                    ins[0] ^ ins[1] ^ ins[2],
                    (ins[0] && ins[1]) || (ins[2] && (ins[0] ^ ins[1])),
                ],
                _ => continue, // composed kinds (Xor2/Ite) have no single gate
            };
            for (i, &o) in gate.outs.iter().enumerate() {
                values.insert(o, outs[i]);
            }
        }
        for clause in &self.clauses {
            let mut sat = false;
            for &lit in clause {
                match values.get(&lit.abs()) {
                    Some(b) => sat |= if lit > 0 { *b } else { !*b },
                    None => return None,
                }
            }
            if !sat {
                return None;
            }
        }
        Some(values)
    }

    fn add_clause(&mut self, lits: &[i64]) {
        self.clauses.push(lits.to_vec());
    }

    fn fresh_gate(&mut self, kind: GateKind, ins: Vec<i64>, outs: Vec<i64>) {
        self.counts.record(kind);
        self.gates.push(Gate { kind, ins, outs });
    }

    /// A variable forced FALSE (unit clause), used as adder carry-in seed.
    pub fn const_false(&mut self) -> i64 {
        let v = self.new_var();
        self.add_clause(&[-v]);
        v
    }

    /// A variable forced TRUE.
    pub fn const_true(&mut self) -> i64 {
        let v = self.new_var();
        self.add_clause(&[v]);
        v
    }

    /// c <-> (a AND b).
    pub fn and2(&mut self, a: i64, b: i64) -> i64 {
        let c = self.new_var();
        self.add_clause(&[-c, a]);
        self.add_clause(&[-c, b]);
        self.add_clause(&[c, -a, -b]);
        self.fresh_gate(GateKind::And2, vec![a, b], vec![c]);
        c
    }

    /// c <-> (a OR b).
    pub fn or2(&mut self, a: i64, b: i64) -> i64 {
        let c = self.new_var();
        self.add_clause(&[c, -a]);
        self.add_clause(&[c, -b]);
        self.add_clause(&[-c, a, b]);
        self.fresh_gate(GateKind::Or2, vec![a, b], vec![c]);
        c
    }

    /// c <-> NOT a.
    pub fn not1(&mut self, a: i64) -> i64 {
        let c = self.new_var();
        self.add_clause(&[c, a]);
        self.add_clause(&[-c, -a]);
        self.fresh_gate(GateKind::Not1, vec![a], vec![c]);
        c
    }

    /// c <-> (a XOR b), via AND/OR/NOT.
    pub fn xor2(&mut self, a: i64, b: i64) -> i64 {
        let na = self.not1(a);
        let nb = self.not1(b);
        let t1 = self.and2(a, nb);
        let t2 = self.and2(na, b);
        self.or2(t1, t2)
    }

    /// c <-> (s ? a : b).
    pub fn ite(&mut self, s: i64, a: i64, b: i64) -> i64 {
        let ns = self.not1(s);
        let t1 = self.and2(s, a);
        let t2 = self.and2(ns, b);
        self.or2(t1, t2)
    }

    /// One-bit full adder: returns (sum, carry).
    pub fn full_adder(&mut self, a: i64, b: i64, cin: i64) -> (i64, i64) {
        let axb = self.xor2(a, b);
        let sum = self.xor2(axb, cin);
        let t1 = self.and2(a, b);
        let t2 = self.and2(axb, cin);
        let carry = self.or2(t1, t2);
        self.fresh_gate(GateKind::FullAdder, vec![a, b, cin], vec![sum, carry]);
        (sum, carry)
    }

    /// Ripple-carry addition of two LSB-first bit vectors with an explicit
    /// carry-in; returns (sum bits, carry-out variable).
    pub fn ripple_add_cin(&mut self, x: &[i64], y: &[i64], cin: i64) -> (Vec<i64>, i64) {
        assert_eq!(x.len(), y.len());
        let mut sum = Vec::with_capacity(x.len());
        let mut carry = cin;
        for i in 0..x.len() {
            let (s, c) = self.full_adder(x[i], y[i], carry);
            sum.push(s);
            carry = c;
        }
        (sum, carry)
    }

    /// Ripple-carry addition with carry-in FALSE; returns (sum bits,
    /// carry-out variable).
    pub fn ripple_add(&mut self, x: &[i64], y: &[i64]) -> (Vec<i64>, i64) {
        let cin = self.const_false();
        self.ripple_add_cin(x, y, cin)
    }

    /// Ripple-carry subtraction x - y mod 2^w (LSB-first words): returns
    /// (difference bits, borrow-out variable; borrow TRUE means x < y).
    pub fn ripple_sub(&mut self, x: &[i64], y: &[i64]) -> (Vec<i64>, i64) {
        assert_eq!(x.len(), y.len());
        let ny: Vec<i64> = y.iter().map(|&v| self.not1(v)).collect();
        let one = self.const_true();
        // x - y = x + ~y + 1
        let (diff, carry) = self.ripple_add_cin(x, &ny, one);
        // carry-out TRUE means no borrow (x >= y)
        let borrow = self.not1(carry);
        (diff, borrow)
    }

    /// Unsigned comparison: returns a variable equal to (x >= y) on LSB-first
    /// words, computed as the carry-out of x + ~y + 1.
    pub fn ge_u(&mut self, x: &[i64], y: &[i64]) -> i64 {
        assert_eq!(x.len(), y.len());
        self.counts.record(GateKind::Leu);
        let ny: Vec<i64> = y.iter().map(|&v| self.not1(v)).collect();
        let mut carry = self.const_true(); // +1 for two's complement
        for i in 0..x.len() {
            let (_, c) = self.full_adder(x[i], ny[i], carry);
            carry = c;
        }
        carry
    }

    /// One-hot multiplexer over constant words: result bit b = OR over j of
    /// (sel_j AND const_j[b]), constant-folded per bit (a constant 0 bit
    /// drops the term; a constant 1 bit uses sel_j directly).
    pub fn mux_bits(&mut self, sel: &[i64], consts: &[u64], word_bits: usize) -> Vec<i64> {
        assert_eq!(sel.len(), consts.len());
        let mut out = Vec::with_capacity(word_bits);
        for b in 0..word_bits {
            let mut acc = self.const_false();
            let mut any = false;
            for (j, &c) in consts.iter().enumerate() {
                if (c >> b) & 1 == 1 {
                    acc = self.or2(acc, sel[j]);
                    any = true;
                } else {
                    self.counts.record(GateKind::ConstFold);
                }
            }
            if !any {
                // bit is 0 for every constant: result is FALSE (acc stays)
            }
            self.counts.record(GateKind::MuxOrTree);
            out.push(acc);
        }
        out
    }
}

// ---------------------------------------------------------------------------
// F_p arithmetic circuits (modular add/neg/sub, schoolbook mul + restoring
// reduction) — the named components of the pure-CNF cost control.
// ---------------------------------------------------------------------------

impl CnfBuilder {
    /// Constant word -> fresh bit variables (TRUE/FALSE per bit).
    pub fn const_bits(&mut self, value: u64, w: usize) -> Vec<i64> {
        (0..w).map(|i| {
            if (value >> i) & 1 == 1 {
                self.const_true()
            } else {
                self.const_false()
            }
        }).collect()
    }

    /// (x + y) mod p for w-bit words x, y < p.
    pub fn add_mod(&mut self, x: &[i64], y: &[i64], p: &[i64]) -> Vec<i64> {
        let (s, carry) = self.ripple_add(x, y);
        // x + y < 2p < 2^(w+1): subtract p exactly when x + y >= p, i.e.
        // carry out (x+y >= 2^w > p) or s >= p
        let ge = self.ge_u(&s, p);
        let sub_needed = self.or2(carry, ge);
        let (s_minus_p, _borrow) = self.ripple_sub(&s, p);
        (0..x.len()).map(|i| self.ite(sub_needed, s_minus_p[i], s[i])).collect()
    }

    /// (p - y) mod p for a w-bit y < p.
    pub fn neg_mod(&mut self, y: &[i64], p: &[i64]) -> Vec<i64> {
        let (raw, _borrow) = self.ripple_sub(p, y);
        // raw in [1, p]; raw == p only when y == 0 -> reduce to 0
        let ge = self.ge_u(&raw, p);
        let (raw_minus_p, _borrow2) = self.ripple_sub(&raw, p);
        (0..p.len()).map(|i| self.ite(ge, raw_minus_p[i], raw[i])).collect()
    }

    /// (x - y) mod p.
    pub fn sub_mod(&mut self, x: &[i64], y: &[i64], p: &[i64]) -> Vec<i64> {
        let ny = self.neg_mod(y, p);
        self.add_mod(x, &ny, p)
    }

    /// Column reduction: pairwise full adders; returns the column's sum bit
    /// and the carry bits (each going to the next column).
    fn reduce_column(&mut self, vals: &mut Vec<i64>) -> (i64, Vec<i64>) {
        let mut carries = Vec::new();
        let mut cur = std::mem::take(vals);
        while cur.len() > 1 {
            let mut next = Vec::new();
            let mut i = 0;
            while i + 1 < cur.len() {
                let zero = self.const_false();
                let (s, c) = self.full_adder(cur[i], cur[i + 1], zero);
                next.push(s);
                carries.push(c);
                i += 2;
            }
            if i < cur.len() {
                next.push(cur[i]);
            }
            cur = next;
        }
        debug_assert_eq!(cur.len(), 1);
        (cur[0], carries)
    }

    /// Schoolbook partial-product multiplier: x * y as 2w bits (LSB-first).
    pub fn schoolbook_mul(&mut self, x: &[i64], y: &[i64]) -> Vec<i64> {
        let w = x.len();
        assert_eq!(w, y.len());
        let mut cols: Vec<Vec<i64>> = vec![Vec::new(); 2 * w];
        for i in 0..w {
            for j in 0..w {
                let pp = self.and2(x[i], y[j]);
                self.counts.record(GateKind::SchoolbookPartialProduct);
                cols[i + j].push(pp);
            }
        }
        let mut carry_in: Vec<i64> = Vec::new();
        let mut result = Vec::with_capacity(2 * w);
        for k in 0..2 * w {
            let mut vals = std::mem::take(&mut carry_in);
            vals.append(&mut cols[k]);
            let (bit, outs) = self.reduce_column(&mut vals);
            result.push(bit);
            carry_in = outs;
        }
        result
    }

    /// Restoring shift-subtract reduction: z (2w bits) mod p (w bits), w bits.
    pub fn restoring_reduce(&mut self, z: &[i64], p: &[i64]) -> Vec<i64> {
        let zw = z.len();
        let pw = p.len();
        assert_eq!(zw, 2 * pw);
        // remainder register: pw+1 bits (r < 2p <= 2^(w+1) before reduction)
        let mut r: Vec<i64> = vec![self.const_false(); pw + 1];
        // p zero-extended to pw+1 bits: the pad bit goes on the MSB end
        let p_w1: Vec<i64> = p.iter().copied()
            .chain(std::iter::once(self.const_false()))
            .collect();
        for i in (0..zw).rev() {
            // r = (r << 1) | z[i]
            let mut shifted: Vec<i64> = Vec::with_capacity(pw + 1);
            shifted.push(z[i]);
            for j in 0..pw {
                shifted.push(r[j]);
            }
            r = shifted;
            // if r >= p: r -= p
            let ge = self.ge_u(&r, &p_w1);
            let (r_minus_p, _borrow3) = self.ripple_sub(&r, &p_w1);
            let mut new_r = Vec::with_capacity(pw + 1);
            for j in 0..pw + 1 {
                new_r.push(self.ite(ge, r_minus_p[j], r[j]));
            }
            r = new_r;
            self.counts.record(GateKind::RestoringStep);
        }
        r[..pw].to_vec()
    }

    /// (x * y) mod p for w-bit words.
    pub fn mul_mod(&mut self, x: &[i64], y: &[i64], p: &[i64]) -> Vec<i64> {
        let product = self.schoolbook_mul(x, y);
        self.restoring_reduce(&product, p)
    }

    /// x^2 mod p.
    pub fn sqr_mod(&mut self, x: &[i64], p: &[i64]) -> Vec<i64> {
        self.mul_mod(x, x, p)
    }

    /// Bitwise equality clauses between two equal-width bit vectors.
    pub fn eq_word(&mut self, a: &[i64], b: &[i64]) {
        assert_eq!(a.len(), b.len());
        for i in 0..a.len() {
            self.add_clause(&[-a[i], b[i]]);
            self.add_clause(&[a[i], -b[i]]);
        }
    }

    /// Force a bit vector to zero (unit clauses).
    pub fn zero_word(&mut self, a: &[i64]) {
        for &v in a {
            self.add_clause(&[-v]);
        }
    }
}

/// Receipt for the builder: the protocol's "actual gate, variable, clause and
/// byte counts" (bytes = serialized DIMACS size, filled by the exporter).
pub fn builder_receipt(builder: &CnfBuilder) -> Value {
    json!({
        "kind": "fp_m3_cnf_builder_receipt/v1",
        "variables": builder.nvars(),
        "clauses": builder.clauses().len(),
        "gates": builder.gate_count(),
        "gate_counts": {
            "and2": builder.counts.and2,
            "or2": builder.counts.or2,
            "not1": builder.counts.not1,
            "xor2": builder.counts.xor2,
            "ite": builder.counts.ite,
            "full_adder": builder.counts.full_adder,
            "schoolbook_partial_product": builder.counts.schoolbook_partial_product,
            "restoring_step": builder.counts.restoring_step,
            "leu": builder.counts.leu,
            "mux_or_tree": builder.counts.mux_or_tree,
            "const_fold": builder.counts.const_fold,
            "total": builder.counts.total(),
        },
    })
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Exhaustive truth-table test of every primitive gate's Tseitin encoding:
    /// the clause set restricted to the gate's variables is satisfied exactly
    /// when the output equals the gate's value.
    #[test]
    fn primitive_gate_encodings() {
        // AND2
        let mut b = CnfBuilder::new();
        let x = b.new_var();
        let y = b.new_var();
        let out = b.and2(x, y);
        for xv in [false, true] {
            for yv in [false, true] {
                for ov in [false, true] {
                    assert_eq!(b.check_assignment(&[(x, xv), (y, yv), (out, ov)]),
                               ov == (xv && yv), "AND2 encoding");
                }
            }
        }
        // OR2
        let mut b = CnfBuilder::new();
        let x = b.new_var();
        let y = b.new_var();
        let out = b.or2(x, y);
        for xv in [false, true] {
            for yv in [false, true] {
                for ov in [false, true] {
                    assert_eq!(b.check_assignment(&[(x, xv), (y, yv), (out, ov)]),
                               ov == (xv || yv), "OR2 encoding");
                }
            }
        }
        // NOT1
        let mut b = CnfBuilder::new();
        let x = b.new_var();
        let out = b.not1(x);
        for xv in [false, true] {
            for ov in [false, true] {
                assert_eq!(b.check_assignment(&[(x, xv), (out, ov)]), ov == !xv, "NOT1 encoding");
            }
        }
        // XOR2 (composed: full-circuit evaluation)
        let mut b = CnfBuilder::new();
        let x = b.new_var();
        let y = b.new_var();
        let out = b.xor2(x, y);
        for xv in [false, true] {
            for yv in [false, true] {
                let vals = b.evaluate(&[(x, xv), (y, yv)])
                    .expect("XOR2 circuit must stay consistent");
                assert_eq!(vals[&out], xv ^ yv, "XOR2 value");
            }
        }
        // ITE (composed)
        let mut b = CnfBuilder::new();
        let s = b.new_var();
        let a = b.new_var();
        let c = b.new_var();
        let out = b.ite(s, a, c);
        for sv in [false, true] {
            for av in [false, true] {
                for cv in [false, true] {
                    let vals = b.evaluate(&[(s, sv), (a, av), (c, cv)])
                        .expect("ITE circuit must stay consistent");
                    assert_eq!(vals[&out], if sv { av } else { cv }, "ITE value");
                }
            }
        }
        // FullAdder (single gate over composed intermediates)
        let mut b = CnfBuilder::new();
        let x = b.new_var();
        let y = b.new_var();
        let z = b.new_var();
        let (s, c) = b.full_adder(x, y, z);
        for xv in [false, true] {
            for yv in [false, true] {
                for zv in [false, true] {
                    let vals = b.evaluate(&[(x, xv), (y, yv), (z, zv)])
                        .expect("FullAdder circuit must stay consistent");
                    assert_eq!(vals[&s], xv ^ yv ^ zv, "FullAdder sum");
                    assert_eq!(vals[&c], (xv && yv) || (zv && (xv ^ yv)), "FullAdder carry");
                }
            }
        }
    }

    /// Ripple addition: exhaustive over small widths against u64 addition
    /// (full-circuit evaluation: every clause is checked).
    #[test]
    fn ripple_add_matches_u64() {
        for w in [2usize, 3, 4] {
            let mut b = CnfBuilder::new();
            let xb: Vec<i64> = (0..w).map(|_| b.new_var()).collect();
            let yb: Vec<i64> = (0..w).map(|_| b.new_var()).collect();
            let (sb, carry) = b.ripple_add(&xb, &yb);
            for xi in 0..(1u64 << w) {
                for yi in 0..(1u64 << w) {
                    let mut assign: Vec<(i64, bool)> = Vec::new();
                    for i in 0..w {
                        assign.push((xb[i], (xi >> i) & 1 == 1));
                        assign.push((yb[i], (yi >> i) & 1 == 1));
                    }
                    let vals = b.evaluate(&assign)
                        .unwrap_or_else(|| panic!("ripple_add w={w} x={xi} y={yi} inconsistent"));
                    for i in 0..w {
                        assert_eq!(vals[&sb[i]], ((xi + yi) >> i) & 1 == 1,
                                   "ripple_add sum bit w={w} x={xi} y={yi} bit={i}");
                    }
                    assert_eq!(vals[&carry], (xi + yi) >> w & 1 == 1,
                               "ripple_add carry w={w} x={xi} y={yi}");
                }
            }
        }
    }

    /// Ripple subtraction: exhaustive over small widths against u64 semantics
    /// (difference mod 2^w, borrow-out = (x < y)).
    #[test]
    fn ripple_sub_matches_u64() {
        let w = 4usize;
        let mut b = CnfBuilder::new();
        let xb: Vec<i64> = (0..w).map(|_| b.new_var()).collect();
        let yb: Vec<i64> = (0..w).map(|_| b.new_var()).collect();
        let (db, borrow) = b.ripple_sub(&xb, &yb);
        for xi in 0..(1u64 << w) {
            for yi in 0..(1u64 << w) {
                let mut assign: Vec<(i64, bool)> = Vec::new();
                for i in 0..w {
                    assign.push((xb[i], (xi >> i) & 1 == 1));
                    assign.push((yb[i], (yi >> i) & 1 == 1));
                }
                let vals = b.evaluate(&assign)
                    .unwrap_or_else(|| panic!("ripple_sub x={xi} y={yi} inconsistent"));
                for i in 0..w {
                    assert_eq!(vals[&db[i]], ((xi.wrapping_sub(yi)) >> i) & 1 == 1,
                               "ripple_sub diff bit x={xi} y={yi} bit={i}");
                }
                assert_eq!(vals[&borrow], xi < yi, "ripple_sub borrow x={xi} y={yi}");
            }
        }
    }

    /// Unsigned >= comparison against u64 semantics.
    #[test]
    fn ge_u_matches_u64() {
        let w = 4usize;
        let mut b = CnfBuilder::new();
        let xb: Vec<i64> = (0..w).map(|_| b.new_var()).collect();
        let yb: Vec<i64> = (0..w).map(|_| b.new_var()).collect();
        let ge = b.ge_u(&xb, &yb);
        for xi in 0..(1u64 << w) {
            for yi in 0..(1u64 << w) {
                let mut assign: Vec<(i64, bool)> = Vec::new();
                for i in 0..w {
                    assign.push((xb[i], (xi >> i) & 1 == 1));
                    assign.push((yb[i], (yi >> i) & 1 == 1));
                }
                let vals = b.evaluate(&assign)
                    .unwrap_or_else(|| panic!("ge_u x={xi} y={yi} inconsistent"));
                assert_eq!(vals[&ge], xi >= yi, "ge_u x={xi} y={yi}");
            }
        }
    }

    /// F_p arithmetic circuits (add_mod, mul_mod/schoolbook+restoring,
    /// sub_mod, neg_mod) exhaustively against u64 modular arithmetic at p=7.
    #[test]
    fn fp_arithmetic_circuits_match_u64() {
        let p = 7u64;
        let w = 3usize;
        let mut b = CnfBuilder::new();
        let x: Vec<i64> = (0..w).map(|_| b.new_var()).collect();
        let y: Vec<i64> = (0..w).map(|_| b.new_var()).collect();
        let p_var: Vec<i64> = b.const_bits(p, w);
        let sum = b.add_mod(&x, &y, &p_var);
        let prod = b.mul_mod(&x, &y, &p_var);
        let diff = b.sub_mod(&x, &y, &p_var);
        let neg = b.neg_mod(&y, &p_var);
        for xi in 0..p {
            for yi in 0..p {
                let mut assign: Vec<(i64, bool)> = Vec::new();
                for i in 0..w {
                    assign.push((x[i], (xi >> i) & 1 == 1));
                    assign.push((y[i], (yi >> i) & 1 == 1));
                }
                let vals = b.evaluate(&assign)
                    .unwrap_or_else(|| panic!("circuit inconsistent at x={xi} y={yi}"));
                for i in 0..w {
                    assert_eq!(vals[&sum[i]], ((xi + yi) % p >> i) & 1 == 1,
                               "add_mod x={xi} y={yi} bit={i}");
                    assert_eq!(vals[&prod[i]], ((xi * yi) % p >> i) & 1 == 1,
                               "mul_mod x={xi} y={yi} bit={i}");
                    assert_eq!(vals[&diff[i]], ((xi + p - yi) % p >> i) & 1 == 1,
                               "sub_mod x={xi} y={yi} bit={i}");
                    assert_eq!(vals[&neg[i]], ((p - yi) % p >> i) & 1 == 1,
                               "neg_mod y={yi} bit={i}");
                }
            }
        }
    }

    /// One-hot mux over constants (selecting each candidate in turn, and
    /// rejecting a wrong output bit).
    #[test]
    fn mux_bits_selects_constants() {
        let w = 3usize;
        let mut b = CnfBuilder::new();
        let sel: Vec<i64> = (0..3).map(|_| b.new_var()).collect();
        let consts = [0b101u64, 0b010u64, 0b111u64];
        let out = b.mux_bits(&sel, &consts, w);
        for j in 0..3 {
            let mut assign: Vec<(i64, bool)> = Vec::new();
            for k in 0..3 {
                assign.push((sel[k], k == j));
            }
            let vals = b.evaluate(&assign)
                .unwrap_or_else(|| panic!("mux j={j} inconsistent"));
            for i in 0..w {
                assert_eq!(vals[&out[i]], (consts[j] >> i) & 1 == 1,
                           "mux bit j={j} bit={i}");
            }
            // The correct full assignment satisfies every clause; flipping one
            // output bit must violate some clause (all variables are assigned,
            // so every clause is checked).
            let correct: Vec<(i64, bool)> =
                vals.iter().map(|(&v, &val)| (v, val)).collect();
            assert!(b.check_assignment(&correct), "mux correct assignment j={j}");
            for i in 0..w {
                let mut flipped = correct.clone();
                for entry in flipped.iter_mut() {
                    if entry.0 == out[i] {
                        entry.1 = !entry.1;
                    }
                }
                assert!(!b.check_assignment(&flipped),
                        "mux wrong bit j={j} bit={i} must violate a clause");
            }
        }
    }
}

