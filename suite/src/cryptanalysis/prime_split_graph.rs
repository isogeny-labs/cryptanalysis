//! Exact shared-sign elimination for the saved prime-field split-graph systems.
//!
//! The four secant branches use `epsilon*h(x) = m(x-r)-s` and
//! `eta*h(z) = m(z-r)-s`. Squaring those two equations gives one system whose
//! rational variety is exactly the union of the four sign varieties. This module
//! solves that union once, factors univariate polynomials without scanning field
//! elements, and recovers signed witnesses from the secant line. Nongraph controls
//! retain their explicit membership equations.
//!
//! A successor protocol also shares the complete common `g1,g2` normal forms
//! across the four original branches, completes each branch separately without
//! forming sign products, and caches duplicate secant witnesses by full root.
//!
//! The experiment is deliberately limited to two summands and public toy inputs.
//! Operation counters are deterministic diagnostics; the counting instrumentation
//! is not suitable for wall-time benchmarks.

use super::f4_fp::{
    addmod, eval, f4, invmod, mulmod, normalise, powmod, reduce, with_field_op_counting, F4Options,
    FieldOpCounts, Ordering, Poly,
};
use super::groebner_f4::cmp_monomial;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

const MAX_PAIR_DEGREE: u32 = 32;
const CZ_SHIFT_CAP: u64 = 4096;
const EXPECTED_CELLS: [&str; 4] = ["toy-p17-d2", "fp83-d3", "fp101-d4", "fp127-d5"];
const SIGN_BRANCHES: [[i8; 2]; 4] = [[1, 1], [1, -1], [-1, 1], [-1, -1]];

type Point = [u64; 2];
type Roots = BTreeSet<Vec<u64>>;

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Ops {
    pub field_adds: u64,
    pub field_muls: u64,
    pub field_inversions: u64,
    pub hash_calls: u64,
    pub primality_trial_divisions: u64,
    pub group_calls: u64,
    pub group_doublings: u64,
}

impl Ops {
    fn from_f4(counts: FieldOpCounts) -> Self {
        Self {
            field_adds: counts.field_adds,
            field_muls: counts.field_muls,
            field_inversions: counts.field_inversions,
            ..Self::default()
        }
    }

    fn charged_field_ops(&self) -> u64 {
        self.field_adds + self.field_muls + self.field_inversions
    }

    fn add_assign(&mut self, other: &Self) {
        self.field_adds += other.field_adds;
        self.field_muls += other.field_muls;
        self.field_inversions += other.field_inversions;
        self.hash_calls += other.hash_calls;
        self.primality_trial_divisions += other.primality_trial_divisions;
        self.group_calls += other.group_calls;
        self.group_doublings += other.group_doublings;
    }

    fn added(mut self, other: &Self) -> Self {
        self.add_assign(other);
        self
    }
}

#[derive(Clone, Debug)]
struct CounterField {
    p: u64,
    ops: Ops,
}

impl CounterField {
    fn new(p: u64) -> Self {
        assert!(p > 2, "this toy extractor requires an odd prime field");
        Self {
            p,
            ops: Ops::default(),
        }
    }

    fn add(&mut self, a: u64, b: u64) -> u64 {
        self.ops.field_adds += 1;
        (a + b) % self.p
    }

    fn sub(&mut self, a: u64, b: u64) -> u64 {
        self.ops.field_adds += 1;
        (a + self.p - b) % self.p
    }

    fn mul(&mut self, a: u64, b: u64) -> u64 {
        self.ops.field_muls += 1;
        ((a as u128 * b as u128) % self.p as u128) as u64
    }

    fn pow(&mut self, mut a: u64, mut n: u64) -> u64 {
        let mut out = 1;
        while n > 0 {
            if n & 1 == 1 {
                out = self.mul(out, a);
            }
            n >>= 1;
            if n > 0 {
                a = self.mul(a, a);
            }
        }
        out
    }

    fn inv(&mut self, a: u64) -> u64 {
        assert_ne!(a, 0, "noninvertible zero in exact toy arithmetic");
        self.ops.field_inversions += 1;
        self.pow(a, self.p - 2)
    }

    fn eval(&mut self, h: &[u64], x: u64) -> u64 {
        h.iter().rev().fold(0, |a, c| {
            let a = self.mul(a, x);
            self.add(a, *c)
        })
    }

    fn hash(&mut self, domain: &str, words: &[u64]) -> [u8; 32] {
        self.ops.hash_calls += 1;
        hash_words(domain, words)
    }

    fn prime(&mut self, n: u64) -> bool {
        if n < 2 {
            return false;
        }
        let mut divisor = 2u64;
        while divisor * divisor <= n {
            self.ops.primality_trial_divisions += 1;
            if n.is_multiple_of(divisor) {
                return false;
            }
            divisor += 1;
        }
        true
    }
}

fn hash_words(domain: &str, words: &[u64]) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(domain.as_bytes());
    hash.update([0]);
    for word in words {
        hash.update(word.to_be_bytes());
    }
    hash.finalize().into()
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn trim(mut p: Vec<u64>) -> Vec<u64> {
    while p.last() == Some(&0) {
        p.pop();
    }
    p
}

fn upoly_sub(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    let n = a.len().max(b.len());
    let mut out = vec![0; n];
    for i in 0..n {
        let bi = b.get(i).copied().unwrap_or(0);
        out[i] = addmod(a.get(i).copied().unwrap_or(0), (p - bi) % p, p);
    }
    trim(out)
}

fn upoly_mul(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, c) in a.iter().enumerate() {
        for (j, d) in b.iter().enumerate() {
            let product = mulmod(*c, *d, p);
            out[i + j] = addmod(out[i + j], product, p);
        }
    }
    trim(out)
}

fn upoly_monic(a: &[u64], p: u64) -> Result<Vec<u64>, String> {
    let Some(leading) = a.last().copied() else {
        return Err("zero polynomial has no monic normalization".into());
    };
    if leading == 1 {
        return Ok(a.to_vec());
    }
    let inv = invmod(leading, p);
    Ok(a.iter().map(|c| mulmod(*c, inv, p)).collect())
}

fn upoly_divrem(a: &[u64], b: &[u64], p: u64) -> Result<(Vec<u64>, Vec<u64>), String> {
    if b.is_empty() {
        return Err("polynomial division by zero".into());
    }
    let mut r = a.to_vec();
    let mut q = vec![0; a.len().saturating_sub(b.len()) + 1];
    let inv = invmod(*b.last().unwrap(), p);
    while r.len() >= b.len() && !r.is_empty() {
        let shift = r.len() - b.len();
        let scale = mulmod(*r.last().unwrap(), inv, p);
        q[shift] = scale;
        for (j, c) in b.iter().enumerate() {
            let product = mulmod(scale, *c, p);
            r[shift + j] = addmod(r[shift + j], (p - product) % p, p);
        }
        r = trim(r);
    }
    Ok((trim(q), r))
}

fn upoly_gcd(mut a: Vec<u64>, mut b: Vec<u64>, p: u64) -> Result<Vec<u64>, String> {
    while !b.is_empty() {
        let (_, r) = upoly_divrem(&a, &b, p)?;
        a = b;
        b = r;
    }
    upoly_monic(&a, p)
}

fn upoly_eval(a: &[u64], x: u64, p: u64) -> u64 {
    a.iter().rev().fold(0, |acc, c| {
        let product = mulmod(acc, x, p);
        addmod(product, *c, p)
    })
}

fn upoly_powmod(
    base: &[u64],
    mut exponent: u64,
    modulus: &[u64],
    p: u64,
) -> Result<Vec<u64>, String> {
    let mut out = vec![1];
    let mut b = upoly_divrem(base, modulus, p)?.1;
    while exponent > 0 {
        if exponent & 1 == 1 {
            out = upoly_divrem(&upoly_mul(&out, &b, p), modulus, p)?.1;
        }
        exponent >>= 1;
        if exponent > 0 {
            b = upoly_divrem(&upoly_mul(&b, &b, p), modulus, p)?.1;
        }
    }
    Ok(out)
}

fn split_linear_factors(g: &[u64], p: u64, out: &mut Vec<u64>) -> Result<(), String> {
    match g.len() {
        0 | 1 => return Ok(()),
        2 => {
            let inv = invmod(g[1], p);
            let neg = addmod(0, (p - g[0]) % p, p);
            out.push(mulmod(neg, inv, p));
            return Ok(());
        }
        _ => {}
    }
    let degree = g.len() - 1;
    for shift in 1..=CZ_SHIFT_CAP {
        let x_plus_a = vec![shift % p, 1];
        let powered = upoly_powmod(&x_plus_a, (p - 1) / 2, g, p)?;
        let candidate = upoly_sub(&powered, &[1], p);
        let divisor = upoly_gcd(g.to_vec(), candidate, p)?;
        if divisor.len() > 1 && divisor.len() - 1 < degree {
            let (quotient, remainder) = upoly_divrem(g, &divisor, p)?;
            if !remainder.is_empty() {
                return Err("nonexact univariate factor division".into());
            }
            split_linear_factors(&divisor, p, out)?;
            split_linear_factors(&upoly_monic(&quotient, p)?, p, out)?;
            return Ok(());
        }
    }
    Err("deterministic Cantor-Zassenhaus shift cap".into())
}

/// Every rational root of a univariate polynomial, without evaluating at a
/// succession of field elements. The gcd with X^p-X first removes all
/// nonrational and repeated factors.
fn rational_roots(coefficients: &[u64], p: u64) -> Result<Vec<u64>, String> {
    let f = trim(coefficients.to_vec());
    if f.len() <= 1 {
        return Ok(vec![]);
    }
    let f = upoly_monic(&f, p)?;
    let x = vec![0, 1];
    let xp = upoly_powmod(&x, p, &f, p)?;
    let rational = upoly_gcd(f, upoly_sub(&xp, &x, p), p)?;
    if rational.len() <= 1 {
        return Ok(vec![]);
    }
    let mut roots = Vec::new();
    split_linear_factors(&rational, p, &mut roots)?;
    roots.sort_unstable();
    roots.dedup();
    if roots.len() != rational.len() - 1 || roots.iter().any(|r| upoly_eval(&rational, *r, p) != 0)
    {
        return Err("incomplete univariate linear-factor extraction".into());
    }
    Ok(roots)
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct ExtractionStats {
    f4_runs: u64,
    linear_eliminations: u64,
    univariate_splits: u64,
    fglm_projections: u64,
    max_quotient_dimension: usize,
    max_rows: usize,
    max_cols: usize,
    max_degree_reached: u32,
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(tag = "status", content = "roots", rename_all = "snake_case")]
enum Extraction {
    Complete(Roots),
    Inconsistent,
    Undetermined(String),
}

fn specialise(f: &Poly, variable: usize, value: u64, p: u64) -> Vec<(Vec<u32>, u64)> {
    f.iter()
        .map(|(exponents, coefficient)| {
            let mut reduced = exponents.clone();
            let exponent = reduced.remove(variable);
            (
                reduced,
                mulmod(*coefficient, powmod(value, exponent as u64, p), p),
            )
        })
        .collect()
}

/// Find `x_i = Q(other variables)` in a basis, with a nonzero constant
/// coefficient on the single linear `x_i` term and no other occurrence of `x_i`.
/// This is exact triangular elimination, not a field-value assignment search.
fn linear_elimination(basis: &[Poly], n_vars: usize, p: u64) -> Option<(usize, Poly)> {
    for variable in 0..n_vars {
        for polynomial in basis {
            let mut coefficient = 0u64;
            let mut rest = Vec::new();
            let mut valid = true;
            for (exponents, c) in polynomial {
                if exponents[variable] == 0 {
                    let mut reduced = exponents.clone();
                    reduced.remove(variable);
                    rest.push((reduced, *c));
                } else if exponents[variable] == 1
                    && exponents
                        .iter()
                        .enumerate()
                        .all(|(j, exponent)| j == variable || *exponent == 0)
                    && coefficient == 0
                {
                    coefficient = *c;
                } else {
                    valid = false;
                    break;
                }
            }
            if valid && coefficient != 0 {
                let inverse = invmod(coefficient, p);
                let quotient: Vec<(Vec<u32>, u64)> = rest
                    .into_iter()
                    .map(|(exponents, c)| (exponents, mulmod((p - c) % p, inverse, p)))
                    .collect();
                return Some((variable, canonical_unscaled(&quotient, p)));
            }
        }
    }
    None
}

fn substitute_linear(basis: &[Poly], variable: usize, quotient: &Poly, p: u64) -> Vec<Poly> {
    basis
        .iter()
        .filter_map(|polynomial| {
            let mut terms = Vec::new();
            for (exponents, coefficient) in polynomial {
                let power = exponents[variable];
                let mut reduced = exponents.clone();
                reduced.remove(variable);
                // Keep the original coefficient: normalise is monic and would
                // silently turn a standalone term into coefficient one.
                let mut term = vec![(reduced, *coefficient)];
                for _ in 0..power {
                    term = multiply_poly_preserving_scale(&term, quotient, p);
                }
                terms.extend(term);
            }
            let reduced = normalise(&terms, p, Ordering::Grevlex);
            (!reduced.is_empty()).then_some(reduced)
        })
        .collect()
}

fn univariate_in(f: &Poly, n_vars: usize) -> Option<(usize, Vec<u64>)> {
    let mut used = BTreeSet::new();
    for (exponents, _) in f {
        for (i, exponent) in exponents.iter().enumerate() {
            if *exponent > 0 {
                used.insert(i);
            }
        }
    }
    if used.len() != 1 {
        return None;
    }
    let variable = *used.iter().next().unwrap();
    let mut coefficients = vec![
        0;
        f.iter()
            .map(|(e, _)| e[variable] as usize + 1)
            .max()
            .unwrap_or(0)
    ];
    for (exponents, coefficient) in f {
        coefficients[exponents[variable] as usize] = *coefficient;
    }
    debug_assert_eq!(n_vars, f.first().map_or(n_vars, |(e, _)| e.len()));
    Some((variable, trim(coefficients)))
}

fn monomial_divides(a: &[u32], b: &[u32]) -> bool {
    a.iter().zip(b).all(|(x, y)| x <= y)
}

/// Standard monomials of a zero-dimensional leading ideal, bounded to keep a
/// malformed or positive-dimensional input from becoming an unbounded search.
fn quotient_staircase(
    basis: &[Poly],
    n_vars: usize,
    bound: usize,
) -> Result<Vec<Vec<u32>>, String> {
    let leading: Vec<&[u32]> = basis.iter().map(|f| f[0].0.as_slice()).collect();
    let mut caps = vec![0u32; n_vars];
    for (variable, cap) in caps.iter_mut().enumerate() {
        *cap = leading
            .iter()
            .filter(|mono| {
                mono.iter()
                    .enumerate()
                    .all(|(j, exponent)| j == variable || *exponent == 0)
            })
            .map(|mono| mono[variable])
            .min()
            .ok_or_else(|| {
                "leading ideal has no pure power; quotient is not certified zero-dimensional"
                    .to_string()
            })?;
    }
    fn walk(
        variable: usize,
        monomial: &mut Vec<u32>,
        caps: &[u32],
        leading: &[&[u32]],
        bound: usize,
        out: &mut Vec<Vec<u32>>,
    ) -> Result<(), String> {
        if leading.iter().any(|lm| monomial_divides(lm, monomial)) {
            return Ok(());
        }
        if variable == caps.len() {
            out.push(monomial.clone());
            if out.len() > bound {
                return Err("FGLM quotient-dimension cap".into());
            }
            return Ok(());
        }
        for exponent in 0..caps[variable] {
            monomial[variable] = exponent;
            walk(variable + 1, monomial, caps, leading, bound, out)?;
        }
        monomial[variable] = 0;
        Ok(())
    }
    let mut out = Vec::new();
    walk(0, &mut vec![0; n_vars], &caps, &leading, bound, &mut out)?;
    out.sort_by(|a, b| cmp_monomial(a, b, Ordering::Grevlex));
    Ok(out)
}

fn multiplication_matrix(
    basis: &[Poly],
    standard: &[Vec<u32>],
    variable: usize,
    p: u64,
) -> Result<Vec<Vec<u64>>, String> {
    let columns: BTreeMap<Vec<u32>, usize> = standard
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, monomial)| (monomial, i))
        .collect();
    let mut matrix = Vec::new();
    for monomial in standard {
        let mut product = monomial.clone();
        product[variable] += 1;
        let reduced = reduce(&vec![(product, 1)], basis, p, Ordering::Grevlex);
        let mut row = vec![0; standard.len()];
        for (exponents, coefficient) in reduced {
            let column = columns.get(&exponents).ok_or_else(|| {
                "multiplication reduction left a nonstandard monomial".to_string()
            })?;
            row[*column] = coefficient;
        }
        matrix.push(row);
    }
    Ok(matrix)
}

fn matrix_mul(a: &[Vec<u64>], b: &[Vec<u64>], p: u64) -> Vec<Vec<u64>> {
    let n = a.len();
    let mut out = vec![vec![0; n]; n];
    for (i, row) in out.iter_mut().enumerate() {
        for (k, aik) in a[i].iter().enumerate() {
            if *aik == 0 {
                continue;
            }
            for (j, bkj) in b[k].iter().enumerate() {
                if *bkj != 0 {
                    let product = mulmod(*aik, *bkj, p);
                    row[j] = addmod(row[j], product, p);
                }
            }
        }
    }
    out
}

/// Characteristic polynomial of multiplication by one coordinate on the
/// quotient. Its rational roots are exactly the rational coordinate values;
/// repeated projections do not require a separating linear form.
fn fglm_projection_roots(
    basis: &[Poly],
    n_vars: usize,
    p: u64,
) -> Result<(Vec<u64>, usize), String> {
    let standard = quotient_staircase(basis, n_vars, 256)?;
    let dimension = standard.len();
    if dimension == 0 {
        return Ok((vec![], 0));
    }
    if dimension >= p as usize {
        return Err("Faddeev-LeVerrier requires quotient dimension below the odd prime".into());
    }
    let multiplication = multiplication_matrix(basis, &standard, 0, p)?;
    let mut a = vec![vec![0; dimension]; dimension];
    let mut coefficients = vec![1u64]; // c_0 in descending-degree order
    for k in 1..=dimension {
        let mut next = matrix_mul(&multiplication, &a, p);
        for i in 0..dimension {
            next[i][i] = addmod(next[i][i], coefficients[k - 1], p);
        }
        a = next;
        let product = matrix_mul(&multiplication, &a, p);
        let mut trace = 0u64;
        for i in 0..dimension {
            trace = addmod(trace, product[i][i], p);
        }
        let inverse = invmod(k as u64, p);
        coefficients.push(mulmod((p - trace) % p, inverse, p));
    }
    // Cayley-Hamilton is checked explicitly, so a recurrence implementation
    // error cannot silently become a root-discovery claim.
    let mut residual = matrix_mul(&multiplication, &a, p);
    for i in 0..dimension {
        residual[i][i] = addmod(residual[i][i], coefficients[dimension], p);
    }
    if residual.iter().flatten().any(|entry| *entry != 0) {
        return Err("FGLM characteristic-polynomial annihilation check failed".into());
    }
    coefficients.reverse(); // ascending coefficients for rational_roots
    Ok((rational_roots(&coefficients, p)?, dimension))
}

fn extract_recursive(
    input: &[Poly],
    n_vars: usize,
    p: u64,
    saved_basis: Option<&[Poly]>,
    stats: &mut ExtractionStats,
) -> Result<Extraction, String> {
    if n_vars == 0 {
        let inconsistent = input.iter().flatten().any(|(_, c)| *c % p != 0);
        return Ok(if inconsistent {
            Extraction::Inconsistent
        } else {
            Extraction::Complete(BTreeSet::from([vec![]]))
        });
    }
    let computed;
    let basis = if let Some(saved) = saved_basis {
        saved
    } else {
        let report = f4(
            input,
            n_vars,
            p,
            &F4Options::new(Ordering::Grevlex, MAX_PAIR_DEGREE),
        );
        stats.f4_runs += 1;
        stats.max_rows = stats.max_rows.max(report.max_rows);
        stats.max_cols = stats.max_cols.max(report.max_cols);
        stats.max_degree_reached = stats.max_degree_reached.max(report.degree_reached);
        if report.timed_out || report.staircase_at_stop.is_some() {
            return Ok(Extraction::Undetermined(
                "F4 stopped before a complete basis".into(),
            ));
        }
        if report.inconsistent {
            return Ok(Extraction::Inconsistent);
        }
        if report.pairs_above_bound > 0 {
            return Ok(Extraction::Undetermined("F4 pair-degree cap".into()));
        }
        computed = report.basis;
        &computed
    };

    if let Some((variable, quotient)) = linear_elimination(basis, n_vars, p) {
        stats.linear_eliminations += 1;
        let reduced = substitute_linear(basis, variable, &quotient, p);
        return match extract_recursive(&reduced, n_vars - 1, p, None, stats)? {
            Extraction::Inconsistent => Ok(Extraction::Inconsistent),
            Extraction::Undetermined(reason) => Ok(Extraction::Undetermined(reason)),
            Extraction::Complete(children) => {
                let mut solutions = BTreeSet::new();
                for mut child in children {
                    let value = eval(&quotient, &child, p);
                    child.insert(variable, value);
                    solutions.insert(child);
                }
                Ok(Extraction::Complete(solutions))
            }
        };
    }

    let mut best: Option<(usize, Vec<u64>)> = None;
    for polynomial in basis {
        if let Some((variable, coefficients)) = univariate_in(polynomial, n_vars) {
            let roots = rational_roots(&coefficients, p)?;
            stats.univariate_splits += 1;
            if best
                .as_ref()
                .is_none_or(|(_, current)| roots.len() < current.len())
            {
                best = Some((variable, roots));
            }
        }
    }
    let best = match best {
        Some(best) => Some(best),
        None => match fglm_projection_roots(basis, n_vars, p) {
            Ok((values, dimension)) => {
                stats.fglm_projections += 1;
                stats.max_quotient_dimension = stats.max_quotient_dimension.max(dimension);
                Some((0, values))
            }
            Err(error) => {
                return Ok(Extraction::Undetermined(format!(
                    "no univariate element and exact FGLM projection failed: {error}"
                )))
            }
        },
    };
    let Some((variable, values)) = best else {
        return Ok(Extraction::Undetermined(
            "no exact triangular or FGLM projection".into(),
        ));
    };
    if values.is_empty() {
        return Ok(Extraction::Inconsistent);
    }

    let mut solutions = BTreeSet::new();
    for value in values {
        let specialised: Vec<Poly> = basis
            .iter()
            .map(|g| normalise(&specialise(g, variable, value, p), p, Ordering::Grevlex))
            .filter(|g| !g.is_empty())
            .collect();
        match extract_recursive(&specialised, n_vars - 1, p, None, stats)? {
            Extraction::Inconsistent => {}
            Extraction::Undetermined(reason) => return Ok(Extraction::Undetermined(reason)),
            Extraction::Complete(children) => {
                for mut child in children {
                    child.insert(variable, value);
                    solutions.insert(child);
                }
            }
        }
    }
    if solutions.is_empty() {
        Ok(Extraction::Inconsistent)
    } else {
        Ok(Extraction::Complete(solutions))
    }
}

fn extract_polynomials_with_verification(
    input: &[Poly],
    original: &[Poly],
    n_vars: usize,
    p: u64,
) -> (Extraction, ExtractionStats, Ops) {
    let mut stats = ExtractionStats::default();
    let (extraction, ops) =
        with_field_op_counting(|| extract_recursive(input, n_vars, p, None, &mut stats));
    let mut extraction = extraction.unwrap_or_else(Extraction::Undetermined);
    if let Extraction::Complete(roots) = &extraction {
        let (verification, verification_ops) = with_field_op_counting(|| {
            for root in roots {
                if original.iter().any(|f| eval(f, root, p) != 0) {
                    return Err(
                        "returned root does not satisfy an original input generator".to_string()
                    );
                }
            }
            Ok::<(), String>(())
        });
        // The verification pass is part of extraction and therefore charged.
        let mut combined = ops;
        combined.field_adds += verification_ops.field_adds;
        combined.field_muls += verification_ops.field_muls;
        combined.field_inversions += verification_ops.field_inversions;
        if let Err(error) = verification {
            extraction = Extraction::Undetermined(error);
        }
        return (extraction, stats, Ops::from_f4(combined));
    }
    (extraction, stats, Ops::from_f4(ops))
}

fn extract_polynomials(
    input: &[Poly],
    n_vars: usize,
    p: u64,
) -> (Extraction, ExtractionStats, Ops) {
    extract_polynomials_with_verification(input, input, n_vars, p)
}

fn extract_saved_basis(
    basis: &[Poly],
    n_vars: usize,
    p: u64,
) -> (Extraction, ExtractionStats, Ops) {
    let mut stats = ExtractionStats::default();
    let (result, ops) =
        with_field_op_counting(|| extract_recursive(basis, n_vars, p, Some(basis), &mut stats));
    (
        result.unwrap_or_else(Extraction::Undetermined),
        stats,
        Ops::from_f4(ops),
    )
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Term {
    exponents: Vec<u32>,
    coefficient: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct CurveRecord {
    p: u64,
    a: u64,
    b: u64,
    #[serde(default)]
    group_order: Option<u64>,
    #[serde(default)]
    generator: Option<Point>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct System {
    id: String,
    p: u64,
    variables: Vec<String>,
    polynomials: Vec<Vec<Term>>,
    curve: CurveRecord,
    target: Point,
    base_x: Vec<u64>,
    base_points: Vec<Point>,
    arm: String,
    #[serde(default)]
    control_name: Option<String>,
    #[serde(default)]
    signs: Option<[i8; 2]>,
    #[serde(default)]
    expected_roots: Option<Vec<Vec<u64>>>,
    #[serde(default)]
    h_low_to_high: Option<Vec<u64>>,
    #[serde(default)]
    target_index: Option<usize>,
}

impl System {
    fn geometry(&self) -> String {
        self.control_name.clone().unwrap_or_else(|| {
            if self.arm.starts_with("candidate-") {
                "candidate".into()
            } else {
                "control".into()
            }
        })
    }

    fn n_vars(&self) -> usize {
        self.variables.len()
    }

    fn h(&self) -> Result<&[u64], String> {
        self.h_low_to_high
            .as_deref()
            .ok_or_else(|| format!("{} lacks the oriented interpolant", self.id))
    }
}

#[derive(Clone)]
struct ExpectedSystem {
    system: System,
    expected: Roots,
}

#[derive(Clone)]
struct TargetGroup {
    geometry: String,
    target_index: usize,
    dense: ExpectedSystem,
    branches: [ExpectedSystem; 4],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Relation {
    target: Point,
    p: Point,
    q: Point,
    root: Vec<u64>,
    terms: [(usize, i8); 2],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    branch: Option<[i8; 2]>,
}

impl PartialEq for Relation {
    fn eq(&self, other: &Self) -> bool {
        (&self.target, &self.p, &self.q) == (&other.target, &other.p, &other.q)
    }
}
impl Eq for Relation {}

impl Ord for Relation {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Deduplication is by the actual ordered group witness, not by its
        // presentation coordinates or the branch through which it was found.
        (&self.target, &self.p, &self.q).cmp(&(&other.target, &other.p, &other.q))
    }
}
impl PartialOrd for Relation {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Debug, Serialize)]
struct TargetArmRun {
    status: String,
    roots: Roots,
    root_occurrences: usize,
    unsat_systems: usize,
    relations: Vec<Relation>,
    solve_ops: Ops,
    witness_ops: Ops,
    extraction: ExtractionStats,
    error: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq, Eq)]
struct DegreeSharingStats {
    common_f4_runs: u64,
    branch_completions: u64,
    common_basis_polynomials: usize,
    common_max_rows: usize,
    common_max_cols: usize,
    common_max_degree_reached: u32,
    secant_cache_entries: usize,
    secant_cache_hits: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    parse_ops: Option<Ops>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    common_normal_form_ops: Option<Ops>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    branch_completion_ops: Option<Ops>,
}

#[derive(Clone, Debug, Serialize)]
struct TargetRun {
    geometry: String,
    target_index: usize,
    target: Point,
    dense: TargetArmRun,
    original_four_branch: TargetArmRun,
    shared: TargetArmRun,
    #[serde(skip_serializing_if = "Option::is_none")]
    degree_preserving: Option<TargetArmRun>,
    #[serde(skip_serializing_if = "Option::is_none")]
    degree_preserving_sharing: Option<DegreeSharingStats>,
}

fn terms_to_poly(terms: &[Term], n_vars: usize, p: u64) -> Result<Poly, String> {
    if terms
        .iter()
        .any(|t| t.exponents.len() != n_vars || t.coefficient >= p)
    {
        return Err("noncanonical saved polynomial".into());
    }
    let terms: Vec<(Vec<u32>, u64)> = terms
        .iter()
        .map(|t| (t.exponents.clone(), t.coefficient))
        .collect();
    Ok(normalise(&terms, p, Ordering::Grevlex))
}

fn multiply_poly(a: &Poly, b: &Poly, p: u64) -> Poly {
    let mut terms = Vec::new();
    for (ea, ca) in a {
        for (eb, cb) in b {
            let exponents = ea.iter().zip(eb).map(|(x, y)| x + y).collect();
            terms.push((exponents, mulmod(*ca, *cb, p)));
        }
    }
    normalise(&terms, p, Ordering::Grevlex)
}

fn canonical_unscaled(terms: &[(Vec<u32>, u64)], p: u64) -> Poly {
    let mut map = BTreeMap::new();
    for (exponents, coefficient) in terms {
        let entry = map.entry(exponents.clone()).or_insert(0);
        *entry = addmod(*entry, *coefficient, p);
    }
    let mut out: Poly = map.into_iter().filter(|(_, c)| *c != 0).collect();
    out.sort_by(|(a, _), (b, _)| cmp_monomial(b, a, Ordering::Grevlex));
    out
}

/// Multiplication for triangular substitution must preserve each term's scale.
/// `multiply_poly` is intentionally monic for ideal generators; applying it
/// directly to individual terms would destroy their relative coefficients.
fn multiply_poly_preserving_scale(a: &Poly, b: &Poly, p: u64) -> Poly {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let scale = mulmod(a[0].1, b[0].1, p);
    let mut out = multiply_poly(a, b, p);
    for (_, coefficient) in &mut out {
        *coefficient = mulmod(*coefficient, scale, p);
    }
    out
}

fn parse_saved_polynomials(system: &System) -> Result<Vec<Poly>, String> {
    system
        .polynomials
        .iter()
        .map(|terms| terms_to_poly(terms, system.n_vars(), system.p))
        .collect()
}

fn shared_polynomials(system_plus: &System, system_minus: &System) -> Result<Vec<Poly>, String> {
    if system_plus.arm != "candidate-secant" && system_plus.arm != "control-secant" {
        return Err(format!("{} is not a secant input", system_plus.id));
    }
    if system_plus.arm != system_minus.arm
        || system_plus.signs != Some([1, 1])
        || system_minus.signs != Some([-1, -1])
    {
        return Err("shared elimination requires the (++) and (--) inputs".into());
    }
    let plus = parse_saved_polynomials(system_plus)?;
    let minus = parse_saved_polynomials(system_minus)?;
    if plus.len() < 4 || minus.len() != plus.len() {
        return Err("secant input has fewer than four generators".into());
    }
    let control = system_plus.arm == "control-secant";
    let (qx_plus, qx_minus, qz_plus, qz_minus, memberships) = if control {
        if plus.len() != 6 {
            return Err("control secant must have six generators".into());
        }
        (
            &plus[2],
            &minus[2],
            &plus[4],
            &minus[4],
            vec![plus[3].clone(), plus[5].clone()],
        )
    } else {
        if plus.len() != 4 {
            return Err("candidate secant must have four generators".into());
        }
        (&plus[2], &minus[2], &plus[3], &minus[3], vec![])
    };
    // (h-L)(-h-L) = -(h^2-L^2): its zero set is exactly the
    // union of the two signs. Squaring only h-L would discard the opposite
    // branch, as the unit mutation control demonstrated before the experiment.
    let mut shared = vec![
        plus[0].clone(),
        plus[1].clone(),
        multiply_poly(qx_plus, qx_minus, system_plus.p),
        multiply_poly(qz_plus, qz_minus, system_plus.p),
    ];
    shared.extend(memberships);
    Ok(shared)
}

fn solve_polynomials(input: &[Poly], n_vars: usize, p: u64) -> (Extraction, ExtractionStats, Ops) {
    extract_polynomials(input, n_vars, p)
}

fn solve_system(
    system: &System,
    shared_partner: Option<&System>,
) -> (Extraction, ExtractionStats, Ops) {
    let (built, build_ops) = with_field_op_counting(|| {
        if let Some(partner) = shared_partner {
            shared_polynomials(system, partner)
        } else {
            parse_saved_polynomials(system)
        }
    });
    let polynomials = match built {
        Ok(polynomials) => polynomials,
        Err(error) => {
            return (
                Extraction::Undetermined(error),
                ExtractionStats::default(),
                Ops::from_f4(build_ops),
            )
        }
    };
    let (extraction, stats, solve_ops) = solve_polynomials(&polynomials, system.n_vars(), system.p);
    (extraction, stats, Ops::from_f4(build_ops).added(&solve_ops))
}

fn rhs(field: &mut CounterField, a: u64, b: u64, x: u64) -> u64 {
    let xx = field.mul(x, x);
    let xxx = field.mul(xx, x);
    let ax = field.mul(a, x);
    let sum = field.add(xxx, ax);
    field.add(sum, b)
}

fn point_add(
    field: &mut CounterField,
    curve: &CurveRecord,
    p: Option<Point>,
    q: Option<Point>,
) -> Option<Point> {
    field.ops.group_calls += 1;
    let (Some([x, y]), Some([z, w])) = (p, q) else {
        return p.or(q);
    };
    if x == z && field.add(y, w) == 0 {
        return None;
    }
    let (numerator, denominator) = if x == z {
        field.ops.group_doublings += 1;
        let xx = field.mul(x, x);
        let triple = field.mul(3 % field.p, xx);
        (field.add(triple, curve.a), field.mul(2 % field.p, y))
    } else {
        (field.sub(w, y), field.sub(z, x))
    };
    let inverse = field.inv(denominator);
    let slope = field.mul(numerator, inverse);
    let square = field.mul(slope, slope);
    let rx = field.sub(square, x);
    let rx = field.sub(rx, z);
    let delta = field.sub(x, rx);
    let yy = field.mul(slope, delta);
    let ry = field.sub(yy, y);
    Some([rx, ry])
}

fn tonelli_shanks(field: &mut CounterField, n: u64) -> Option<u64> {
    let n = n % field.p;
    if n == 0 {
        return Some(0);
    }
    if field.pow(n, (field.p - 1) / 2) != 1 {
        return None;
    }
    if field.p % 4 == 3 {
        return Some(field.pow(n, (field.p + 1) / 4));
    }
    let mut q = field.p - 1;
    let mut s = 0u32;
    while q.is_multiple_of(2) {
        q >>= 1;
        s += 1;
    }
    let mut z = 2u64;
    while field.pow(z, (field.p - 1) / 2) != field.p - 1 {
        z += 1;
    }
    let mut m = s;
    let mut c = field.pow(z, q);
    let mut t = field.pow(n, q);
    let mut r = field.pow(n, q.div_ceil(2));
    loop {
        if t == 0 {
            return Some(0);
        }
        if t == 1 {
            return Some(r);
        }
        let mut i = 1u32;
        let mut t2i = field.mul(t, t);
        while t2i != 1 {
            t2i = field.mul(t2i, t2i);
            i += 1;
            if i >= m {
                return None;
            }
        }
        let b = field.pow(c, 1u64 << (m - i - 1));
        m = i;
        c = field.mul(b, b);
        t = field.mul(t, c);
        r = field.mul(r, b);
    }
}

fn oriented_term(
    field: &mut CounterField,
    system: &System,
    point: Point,
) -> Result<(usize, i8), String> {
    let column = system
        .base_x
        .iter()
        .position(|x| *x == point[0])
        .ok_or_else(|| format!("witness abscissa {} is outside the base", point[0]))?;
    let h = field.eval(system.h()?, point[0]);
    if point[1] == h {
        Ok((column, 1))
    } else if point[1] == (field.p - h) % field.p {
        Ok((column, -1))
    } else {
        Err("witness ordinate is not on the oriented graph".into())
    }
}

fn relation_from_secant_root(
    field: &mut CounterField,
    system: &System,
    root: &[u64],
    branch: Option<[i8; 2]>,
) -> Result<Relation, String> {
    if root.len() != 3 {
        return Err("secant root does not have x,z,m coordinates".into());
    }
    let (x, z, m) = (root[0], root[1], root[2]);
    let (r, s) = (system.target[0], system.target[1]);
    let y = {
        let dx = field.sub(x, r);
        let mx = field.mul(m, dx);
        field.sub(mx, s)
    };
    let w = {
        let dz = field.sub(z, r);
        let mz = field.mul(m, dz);
        field.sub(mz, s)
    };
    let p = [x, y];
    let q = [z, w];
    if !system.base_points.contains(&p) || !system.base_points.contains(&q) {
        return Err("secant-line witness is outside the signed base".into());
    }
    if point_add(field, &system.curve, Some(p), Some(q)) != Some(system.target) {
        return Err("secant-line witness fails group replay".into());
    }
    let terms = [
        oriented_term(field, system, p)?,
        oriented_term(field, system, q)?,
    ];
    Ok(Relation {
        target: system.target,
        p,
        q,
        root: root.to_vec(),
        terms,
        branch,
    })
}

fn relations_for_roots(
    system: &System,
    roots: &Roots,
    dense: bool,
    branch: Option<[i8; 2]>,
) -> Result<(Vec<Relation>, Ops), String> {
    let mut field = CounterField::new(system.p);
    let mut relations = Vec::new();
    for root in roots {
        if dense {
            if root.len() != 2 {
                return Err("dense root does not have x,z coordinates".into());
            }
            let (x, z) = (root[0], root[1]);
            let xz = field.add(x, z);
            let sum = field.add(xz, system.target[0]);
            let Some(slope) = tonelli_shanks(&mut field, sum) else {
                return Err("dense root has no secant slope square root".into());
            };
            let mut found = Vec::new();
            let slopes: &[u64] = if slope == 0 {
                &[slope]
            } else {
                &[slope, (system.p - slope) % system.p]
            };
            for m in slopes {
                let candidate = [x, z, *m];
                if let Ok(relation) =
                    relation_from_secant_root(&mut field, system, &candidate, branch)
                {
                    found.push(relation);
                }
            }
            if found.len() != 1 {
                return Err(format!(
                    "dense root {root:?} has {} valid signed witnesses instead of one",
                    found.len()
                ));
            }
            let mut relation = found.remove(0);
            relation.root = root.clone();
            relations.push(relation);
        } else {
            relations.push(relation_from_secant_root(&mut field, system, root, branch)?);
        }
    }
    Ok((relations, field.ops))
}

#[derive(Default)]
struct SecantCache {
    relations: BTreeMap<Vec<u64>, Relation>,
    hits: usize,
}

fn relations_for_cached_secant_roots(
    system: &System,
    roots: &Roots,
    branch: Option<[i8; 2]>,
    cache: &mut SecantCache,
) -> Result<(Vec<Relation>, Ops), String> {
    let mut field = CounterField::new(system.p);
    let mut relations = Vec::new();
    for root in roots {
        if let Some(cached) = cache.relations.get(root) {
            let mut relation = cached.clone();
            relation.branch = branch;
            relations.push(relation);
            cache.hits += 1;
            continue;
        }
        let relation = relation_from_secant_root(&mut field, system, root, branch)?;
        cache.relations.insert(root.clone(), relation.clone());
        relations.push(relation);
    }
    Ok((relations, field.ops))
}

fn run_extracted_system(
    expected: &ExpectedSystem,
    extraction: Extraction,
    stats: ExtractionStats,
    solve_ops: Ops,
    dense: bool,
    branch: Option<[i8; 2]>,
    secant_cache: Option<&mut SecantCache>,
) -> TargetArmRun {
    match extraction {
        Extraction::Undetermined(error) => TargetArmRun {
            status: "undetermined".into(),
            roots: Roots::new(),
            root_occurrences: 0,
            unsat_systems: 0,
            relations: vec![],
            solve_ops,
            witness_ops: Ops::default(),
            extraction: stats,
            error: Some(error),
        },
        Extraction::Inconsistent => {
            if !expected.expected.is_empty() {
                TargetArmRun {
                    status: "root_mismatch".into(),
                    roots: Roots::new(),
                    root_occurrences: 0,
                    unsat_systems: 0,
                    relations: vec![],
                    solve_ops,
                    witness_ops: Ops::default(),
                    extraction: stats,
                    error: Some("solver returned UNSAT over a nonempty historical root set".into()),
                }
            } else {
                TargetArmRun {
                    status: "complete_unsat".into(),
                    roots: Roots::new(),
                    root_occurrences: 0,
                    unsat_systems: 1,
                    relations: vec![],
                    solve_ops,
                    witness_ops: Ops::default(),
                    extraction: stats,
                    error: None,
                }
            }
        }
        Extraction::Complete(roots) => {
            if roots != expected.expected {
                return TargetArmRun {
                    status: "root_mismatch".into(),
                    root_occurrences: roots.len(),
                    unsat_systems: 0,
                    roots,
                    relations: vec![],
                    solve_ops,
                    witness_ops: Ops::default(),
                    extraction: stats,
                    error: Some(
                        "returned root set differs from the frozen historical reference".into(),
                    ),
                };
            }
            let witnesses = if let Some(cache) = secant_cache {
                relations_for_cached_secant_roots(&expected.system, &roots, branch, cache)
            } else {
                relations_for_roots(&expected.system, &roots, dense, branch)
            };
            match witnesses {
                Ok((relations, witness_ops)) => TargetArmRun {
                    status: if roots.is_empty() {
                        "complete_unsat"
                    } else {
                        "complete"
                    }
                    .into(),
                    root_occurrences: roots.len(),
                    unsat_systems: usize::from(roots.is_empty()),
                    roots,
                    relations,
                    solve_ops,
                    witness_ops,
                    extraction: stats,
                    error: None,
                },
                Err(error) => TargetArmRun {
                    status: "witness_mismatch".into(),
                    root_occurrences: roots.len(),
                    unsat_systems: 0,
                    roots,
                    relations: vec![],
                    solve_ops,
                    witness_ops: Ops::default(),
                    extraction: stats,
                    error: Some(error),
                },
            }
        }
    }
}

fn run_one_system(
    expected: &ExpectedSystem,
    shared_partner: Option<&System>,
    dense: bool,
    branch: Option<[i8; 2]>,
) -> TargetArmRun {
    let (extraction, stats, solve_ops) = solve_system(&expected.system, shared_partner);
    run_extracted_system(expected, extraction, stats, solve_ops, dense, branch, None)
}

fn merge_extraction_stats(total: &mut ExtractionStats, next: &ExtractionStats) {
    total.f4_runs += next.f4_runs;
    total.linear_eliminations += next.linear_eliminations;
    total.univariate_splits += next.univariate_splits;
    total.fglm_projections += next.fglm_projections;
    total.max_quotient_dimension = total
        .max_quotient_dimension
        .max(next.max_quotient_dimension);
    total.max_rows = total.max_rows.max(next.max_rows);
    total.max_cols = total.max_cols.max(next.max_cols);
    total.max_degree_reached = total.max_degree_reached.max(next.max_degree_reached);
}

fn common_normal_forms(
    input: &[Poly],
    n_vars: usize,
    p: u64,
) -> Result<(Vec<Poly>, ExtractionStats), String> {
    let report = f4(
        input,
        n_vars,
        p,
        &F4Options::new(Ordering::Grevlex, MAX_PAIR_DEGREE),
    );
    let stats = ExtractionStats {
        f4_runs: 1,
        max_rows: report.max_rows,
        max_cols: report.max_cols,
        max_degree_reached: report.degree_reached,
        ..ExtractionStats::default()
    };
    if report.timed_out || report.staircase_at_stop.is_some() {
        return Err("common g1,g2 F4 stopped before a complete basis".into());
    }
    if report.inconsistent {
        return Err("common g1,g2 basis is unexpectedly inconsistent".into());
    }
    if report.pairs_above_bound > 0 {
        return Err("common g1,g2 F4 pair-degree cap".into());
    }
    Ok((report.basis, stats))
}

fn degree_preserving_failure(
    error: String,
    solve_ops: Ops,
    sharing: DegreeSharingStats,
) -> (TargetArmRun, DegreeSharingStats) {
    (
        TargetArmRun {
            status: "branch_incomplete".into(),
            roots: Roots::new(),
            root_occurrences: 0,
            unsat_systems: 0,
            relations: vec![],
            solve_ops,
            witness_ops: Ops::default(),
            extraction: ExtractionStats::default(),
            error: Some(error),
        },
        sharing,
    )
}

fn run_degree_preserving(group: &TargetGroup) -> (TargetArmRun, DegreeSharingStats) {
    let (run, mut sharing) = run_degree_preserving_config(group, &[0, 1, 2, 3], true);
    // The historical schema predates the fresh ablation's stage decomposition.
    // Keeping these optional fields absent preserves its exact receipt bytes.
    sharing.parse_ops = None;
    sharing.common_normal_form_ops = None;
    sharing.branch_completion_ops = None;
    (run, sharing)
}

fn run_degree_preserving_config(
    group: &TargetGroup,
    branch_order: &[usize],
    use_secant_cache: bool,
) -> (TargetArmRun, DegreeSharingStats) {
    let first = &group.branches[0].system;
    let mut sharing = DegreeSharingStats::default();
    if branch_order.len() != 4
        || branch_order.iter().any(|index| *index >= 4)
        || branch_order.iter().copied().collect::<BTreeSet<_>>().len() != 4
    {
        return degree_preserving_failure(
            "branch order is not a permutation of the four original branches".into(),
            Ops::default(),
            sharing,
        );
    }
    let (parsed, parse_ops) = with_field_op_counting(|| {
        group
            .branches
            .iter()
            .map(|branch| parse_saved_polynomials(&branch.system))
            .collect::<Result<Vec<_>, _>>()
    });
    let parse_ops = Ops::from_f4(parse_ops);
    sharing.parse_ops = Some(parse_ops.clone());
    let parsed = match parsed {
        Ok(parsed) => parsed,
        Err(error) => return degree_preserving_failure(error, parse_ops, sharing),
    };
    if parsed.iter().any(|polynomials| polynomials.len() < 2) {
        return degree_preserving_failure("a secant branch lacks g1,g2".into(), parse_ops, sharing);
    }
    for branch in &group.branches {
        let system = &branch.system;
        if system.curve != first.curve
            || system.target != first.target
            || system.base_x != first.base_x
            || system.base_points != first.base_points
            || system.h_low_to_high != first.h_low_to_high
        {
            return degree_preserving_failure(
                "four-branch secant cache metadata differs".into(),
                parse_ops,
                sharing,
            );
        }
    }
    if parsed
        .iter()
        .any(|polynomials| polynomials[..2] != parsed[0][..2])
    {
        return degree_preserving_failure(
            "the four original branches do not share identical g1,g2".into(),
            parse_ops,
            sharing,
        );
    }

    sharing.common_f4_runs = 1;
    let (common, common_ops) =
        with_field_op_counting(|| common_normal_forms(&parsed[0][..2], first.n_vars(), first.p));
    let common_ops = Ops::from_f4(common_ops);
    sharing.common_normal_form_ops = Some(common_ops.clone());
    let charged_prefix = parse_ops.added(&common_ops);
    let (common_basis, common_stats) = match common {
        Ok(common) => common,
        Err(error) => return degree_preserving_failure(error, charged_prefix, sharing),
    };
    sharing.common_basis_polynomials = common_basis.len();
    sharing.common_max_rows = common_stats.max_rows;
    sharing.common_max_cols = common_stats.max_cols;
    sharing.common_max_degree_reached = common_stats.max_degree_reached;

    let mut cache = SecantCache::default();
    let mut roots = Roots::new();
    let mut relations = Vec::new();
    let mut solve_ops = charged_prefix;
    let mut witness_ops = Ops::default();
    let mut stats = common_stats;
    let mut root_occurrences = 0;
    let mut unsat_systems = 0;
    let mut errors = Vec::new();
    let mut branch_completion_ops = Ops::default();
    for branch_index in branch_order {
        let branch = &group.branches[*branch_index];
        let original = &parsed[*branch_index];
        let mut completion = common_basis.clone();
        completion.extend(original.iter().skip(2).cloned());
        sharing.branch_completions += 1;
        let (extraction, branch_stats, branch_ops) =
            extract_polynomials_with_verification(&completion, original, first.n_vars(), first.p);
        let run = run_extracted_system(
            branch,
            extraction,
            branch_stats,
            branch_ops,
            false,
            branch.system.signs,
            use_secant_cache.then_some(&mut cache),
        );
        branch_completion_ops.add_assign(&run.solve_ops);
        solve_ops.add_assign(&run.solve_ops);
        witness_ops.add_assign(&run.witness_ops);
        merge_extraction_stats(&mut stats, &run.extraction);
        if run.status != "complete" && run.status != "complete_unsat" {
            errors.push(format!(
                "{:?}: {} ({})",
                branch.system.signs,
                run.status,
                run.error.unwrap_or_else(|| "unspecified".into())
            ));
        }
        root_occurrences += run.root_occurrences;
        unsat_systems += run.unsat_systems;
        roots.extend(run.roots);
        relations.extend(run.relations);
    }
    sharing.secant_cache_entries = if use_secant_cache {
        cache.relations.len()
    } else {
        0
    };
    sharing.secant_cache_hits = if use_secant_cache { cache.hits } else { 0 };
    sharing.branch_completion_ops = Some(branch_completion_ops);
    let complete = errors.is_empty();
    (
        TargetArmRun {
            status: if !complete {
                "branch_incomplete".into()
            } else if root_occurrences == 0 {
                "complete_unsat".into()
            } else {
                "complete".into()
            },
            roots,
            root_occurrences,
            unsat_systems,
            relations,
            solve_ops,
            witness_ops,
            extraction: stats,
            error: (!complete).then(|| errors.join("; ")),
        },
        sharing,
    )
}

fn run_original(group: &TargetGroup) -> TargetArmRun {
    let mut roots = Roots::new();
    let mut relations = Vec::new();
    let mut solve_ops = Ops::default();
    let mut witness_ops = Ops::default();
    let mut stats = ExtractionStats::default();
    let mut root_occurrences = 0;
    let mut unsat_systems = 0;
    let mut errors = Vec::new();
    for branch in &group.branches {
        let run = run_one_system(branch, None, false, branch.system.signs);
        solve_ops.add_assign(&run.solve_ops);
        witness_ops.add_assign(&run.witness_ops);
        stats.f4_runs += run.extraction.f4_runs;
        stats.linear_eliminations += run.extraction.linear_eliminations;
        stats.univariate_splits += run.extraction.univariate_splits;
        stats.fglm_projections += run.extraction.fglm_projections;
        stats.max_quotient_dimension = stats
            .max_quotient_dimension
            .max(run.extraction.max_quotient_dimension);
        stats.max_rows = stats.max_rows.max(run.extraction.max_rows);
        stats.max_cols = stats.max_cols.max(run.extraction.max_cols);
        stats.max_degree_reached = stats
            .max_degree_reached
            .max(run.extraction.max_degree_reached);
        if run.status != "complete" && run.status != "complete_unsat" {
            errors.push(format!(
                "{:?}: {} ({})",
                branch.system.signs,
                run.status,
                run.error.unwrap_or_else(|| "unspecified".into())
            ));
        }
        root_occurrences += run.root_occurrences;
        unsat_systems += run.unsat_systems;
        roots.extend(run.roots);
        relations.extend(run.relations);
    }
    let complete = errors.is_empty();
    TargetArmRun {
        status: if !complete {
            "branch_incomplete".into()
        } else if root_occurrences == 0 {
            "complete_unsat".into()
        } else {
            "complete".into()
        },
        roots,
        root_occurrences,
        unsat_systems,
        relations,
        solve_ops,
        witness_ops,
        extraction: stats,
        error: (!complete).then(|| errors.join("; ")),
    }
}

fn run_target(group: &TargetGroup, include_degree_preserving: bool) -> TargetRun {
    let shared_expected = ExpectedSystem {
        system: group.branches[0].system.clone(),
        expected: group
            .branches
            .iter()
            .flat_map(|branch| branch.expected.iter().cloned())
            .collect(),
    };
    let (degree_preserving, degree_preserving_sharing) = if include_degree_preserving {
        let (run, sharing) = run_degree_preserving(group);
        (Some(run), Some(sharing))
    } else {
        (None, None)
    };
    TargetRun {
        geometry: group.geometry.clone(),
        target_index: group.target_index,
        target: group.dense.system.target,
        dense: run_one_system(&group.dense, None, true, None),
        original_four_branch: run_original(group),
        shared: run_one_system(
            &shared_expected,
            Some(&group.branches[3].system),
            false,
            None,
        ),
        degree_preserving,
        degree_preserving_sharing,
    }
}

fn target_run_fingerprint(run: &TargetRun) -> String {
    digest(&serde_json::to_vec(run).expect("serialize target replay fingerprint"))
}

fn replay_rank_report(
    run: &TargetRun,
    columns: usize,
    modulus: u64,
    target_logs: &BTreeMap<Point, u64>,
) -> Result<Value, String> {
    let mut reports = BTreeMap::new();
    let mut arms = vec![
        ("same-base-dense", &run.dense),
        ("original-four-branch-secant", &run.original_four_branch),
        ("shared-sign-blind-elimination", &run.shared),
    ];
    if let Some(arm) = &run.degree_preserving {
        arms.push(("degree-preserving-four-branch-sharing", arm));
    }
    for (name, arm) in arms {
        let relations: BTreeSet<Relation> = arm.relations.iter().cloned().collect();
        let rank = rank_and_recover(&relations, columns, modulus, target_logs)?;
        reports.insert(
            name,
            json!({
                "rank": rank.rank,
                "consistent": rank.consistent,
                "recovered_logs": rank.recovered_logs,
                "ops": rank.ops,
            }),
        );
    }
    serde_json::to_value(reports).map_err(|e| e.to_string())
}

#[derive(Default)]
struct ArmAccumulator {
    setup_ops: Ops,
    solve_ops: Ops,
    witness_ops: Ops,
    rank_ops: Ops,
    relations: Vec<Relation>,
    root_occurrences: usize,
    unsat_systems: usize,
    f4_runs: u64,
    max_rows: usize,
    max_cols: usize,
    degree_sharing: DegreeSharingStats,
}

#[derive(Clone, Debug, Serialize)]
struct RankReport {
    rank: usize,
    columns: usize,
    consistent: bool,
    recovered_logs: Option<BTreeMap<usize, u64>>,
    ops: Ops,
}

fn rank_and_recover(
    relations: &BTreeSet<Relation>,
    columns: usize,
    modulus: u64,
    target_logs: &BTreeMap<Point, u64>,
) -> Result<RankReport, String> {
    let mut field = CounterField::new(modulus);
    let mut rows = Vec::new();
    for relation in relations {
        let mut row = vec![0u64; columns + 1];
        for (column, sign) in relation.terms {
            if sign == 1 {
                row[column] = field.add(row[column], 1);
            } else {
                row[column] = field.sub(row[column], 1);
            }
        }
        row[columns] = *target_logs
            .get(&relation.target)
            .ok_or_else(|| "target is absent from evaluator scalar custody map".to_string())?;
        rows.push(row);
    }

    let mut rank = 0usize;
    for column in 0..columns {
        let Some(pivot) = (rank..rows.len()).find(|row| rows[*row][column] != 0) else {
            continue;
        };
        rows.swap(rank, pivot);
        let inverse = field.inv(rows[rank][column]);
        for j in column..=columns {
            if rows[rank][j] != 0 {
                rows[rank][j] = field.mul(rows[rank][j], inverse);
            }
        }
        for i in 0..rows.len() {
            if i == rank || rows[i][column] == 0 {
                continue;
            }
            let factor = rows[i][column];
            for j in column..=columns {
                if rows[rank][j] != 0 {
                    let product = field.mul(factor, rows[rank][j]);
                    rows[i][j] = field.sub(rows[i][j], product);
                }
            }
        }
        rank += 1;
    }
    let consistent = rows
        .iter()
        .all(|row| row[..columns].iter().any(|coefficient| *coefficient != 0) || row[columns] == 0);
    let recovered_logs: Option<BTreeMap<usize, u64>> = (consistent && rank == columns).then(|| {
        (0..columns)
            .map(|column| (column, rows[column][columns]))
            .collect()
    });
    // A rank-deficient system has no recovered logarithm vector to check.
    // Its witnesses were already group-replayed; never substitute unit
    // coefficients as if they were recovered logarithms.
    if let Some(logs) = &recovered_logs {
        for relation in relations {
            let mut lhs = 0;
            for (column, sign) in relation.terms {
                let coefficient = logs[&column];
                if sign == 1 {
                    lhs = field.add(lhs, coefficient);
                } else {
                    lhs = field.sub(lhs, coefficient);
                }
            }
            if lhs != target_logs[&relation.target] {
                return Err(format!(
                    "RREF recovery relation consistency failed: relation {relation:?}, lhs {lhs}, rhs {}, rank {rank}, logs {recovered_logs:?}",
                    target_logs[&relation.target]
                ));
            }
        }
    }
    Ok(RankReport {
        rank,
        columns,
        consistent,
        recovered_logs,
        ops: field.ops,
    })
}

fn scalar_multiply(
    field: &mut CounterField,
    curve: &CurveRecord,
    generator: Point,
    mut scalar: u64,
) -> Option<Point> {
    let mut out = None;
    let mut base = Some(generator);
    while scalar > 0 {
        if scalar & 1 == 1 {
            out = point_add(field, curve, out, base);
        }
        scalar >>= 1;
        if scalar > 0 {
            base = point_add(field, curve, base, base);
        }
    }
    out
}

fn evaluator_target_logs(
    curve: &CurveRecord,
    targets: &BTreeSet<Point>,
) -> Result<(BTreeMap<Point, u64>, Ops), String> {
    let order = curve
        .group_order
        .ok_or_else(|| "missing toy group order".to_string())?;
    let generator = curve
        .generator
        .ok_or_else(|| "missing toy generator".to_string())?;
    let mut field = CounterField::new(curve.p);
    let mut logs = BTreeMap::new();
    let mut current = Some(generator);
    for scalar in 1..order {
        let point = current
            .ok_or_else(|| "generator reached identity before its declared order".to_string())?;
        if targets.contains(&point) {
            logs.insert(point, scalar);
        }
        current = point_add(&mut field, curve, current, Some(generator));
    }
    if current.is_some() || targets.iter().any(|target| !logs.contains_key(target)) {
        return Err("public generator does not cover the frozen target population".into());
    }
    Ok((logs, field.ops))
}

fn univariate_product(field: &mut CounterField, a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, c) in a.iter().enumerate() {
        for (j, d) in b.iter().enumerate() {
            let product = field.mul(*c, *d);
            out[i + j] = field.add(out[i + j], product);
        }
    }
    trim(out)
}

fn membership(field: &mut CounterField, roots: &[u64]) -> Vec<u64> {
    roots.iter().fold(vec![1], |polynomial, root| {
        let constant = field.sub(0, *root);
        univariate_product(field, &polynomial, &[constant, 1])
    })
}

fn interpolate(field: &mut CounterField, points: &[Point]) -> Result<Vec<u64>, String> {
    if points.is_empty() {
        return Err("empty interpolation".into());
    }
    let mut xs = BTreeSet::new();
    if points.iter().any(|[x, _]| !xs.insert(*x)) {
        return Err("duplicate interpolation abscissa".into());
    }
    let mut out = vec![0; points.len()];
    for (i, [xi, yi]) in points.iter().enumerate() {
        let mut basis = vec![1];
        let mut denominator = 1;
        for (j, [xj, _]) in points.iter().enumerate() {
            if i == j {
                continue;
            }
            let negative = field.sub(0, *xj);
            basis = univariate_product(field, &basis, &[negative, 1]);
            let difference = field.sub(*xi, *xj);
            denominator = field.mul(denominator, difference);
        }
        let inverse = field.inv(denominator);
        let scale = field.mul(*yi, inverse);
        for (j, coefficient) in basis.into_iter().enumerate() {
            let value = field.mul(coefficient, scale);
            out[j] = field.add(out[j], value);
        }
    }
    Ok(trim(out))
}

fn signed_points(field: &mut CounterField, roots: &[u64], h: &[u64]) -> Vec<Point> {
    let mut points = Vec::new();
    for x in roots {
        let y = field.eval(h, *x);
        let negative = field.sub(0, y);
        let low = y.min(negative);
        let high = y.max(negative);
        points.push([*x, low]);
        if low != high {
            points.push([*x, high]);
        }
    }
    points
}

fn low_ordinate(points: &[Point], x: u64) -> Result<u64, String> {
    points
        .iter()
        .find(|point| point[0] == x)
        .map(|point| point[1])
        .ok_or_else(|| "curve has no point at a control abscissa".to_string())
}

fn control_construction(
    field: &mut CounterField,
    curve: &CurveRecord,
    points: &[Point],
    d: usize,
    name: &str,
    expected_h: &[u64],
    expected_xs: &[u64],
) -> Result<(), String> {
    let mut xs: Vec<u64> = points
        .iter()
        .map(|point| point[0])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if name == "hash-x" {
        let mut ordered: Vec<_> = xs
            .into_iter()
            .map(|x| {
                (
                    field.hash(
                        "secant-graph-ladder/v1/control-x",
                        &[315, curve.p, curve.a, curve.b, d as u64, x],
                    ),
                    x,
                )
            })
            .collect();
        ordered.sort_unstable();
        xs = ordered.into_iter().map(|(_, x)| x).collect();
    }
    xs.truncate(2 * d);
    xs.sort_unstable();
    let hpoints: Vec<Point> = xs
        .iter()
        .map(|x| {
            let hash = field.hash(
                &format!("secant-graph-ladder/v1/control-y/{name}"),
                &[315, curve.p, curve.a, curve.b, d as u64, *x],
            );
            let y = low_ordinate(points, *x)?;
            Ok([*x, if hash[31] & 1 == 0 { y } else { curve.p - y }])
        })
        .collect::<Result<_, String>>()?;
    let h = interpolate(field, &hpoints)?;
    if h != expected_h || xs != expected_xs {
        return Err(format!(
            "{name} construction replay differs from the frozen arm"
        ));
    }
    Ok(())
}

fn parse_ops(value: &Value) -> Result<Ops, String> {
    serde_json::from_value(value.clone())
        .map_err(|error| format!("parse operation record: {error}"))
}

fn ladder_setup(
    run_root: &Path,
    case_path: &Path,
    systems: &[System],
) -> Result<(BTreeMap<String, Ops>, CurveRecord, Vec<Point>, Ops), String> {
    let case: Value = serde_json::from_slice(&fs::read(case_path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let curve: CurveRecord =
        serde_json::from_value(case["curve"].clone()).map_err(|e| e.to_string())?;
    let points: Vec<Point> =
        serde_json::from_value(case["curve"]["points"].clone()).map_err(|e| e.to_string())?;
    let d = case["d"]
        .as_u64()
        .ok_or_else(|| "case lacks d".to_string())? as usize;
    let slug = case["curve"]["slug"]
        .as_str()
        .ok_or_else(|| "case lacks curve slug".to_string())?;
    let manifest: Value = serde_json::from_slice(
        &fs::read(run_root.join("ladder/manifest.json")).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    let selection = manifest["curves"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|entry| entry["curve"]["slug"] == slug)
        .ok_or_else(|| "curve selection operations missing".to_string())?;
    let selection_ops = parse_ops(&selection["selection_operations"])?;
    let construction_ops = parse_ops(&case["construction_operations"])?;
    let mut assembly = BTreeMap::new();
    let mut aggregate = Ops::default();
    for arm in case["arms"].as_array().into_iter().flatten() {
        let name = arm["name"]
            .as_str()
            .ok_or_else(|| "arm lacks name".to_string())?
            .to_string();
        let h: Vec<u64> =
            serde_json::from_value(arm["h_low_to_high"].clone()).map_err(|e| e.to_string())?;
        let xs: Vec<u64> =
            serde_json::from_value(arm["x_values"].clone()).map_err(|e| e.to_string())?;
        let expected_points: Vec<Point> = systems
            .iter()
            .find(|system| system.geometry() == name)
            .map(|system| system.base_points.clone())
            .ok_or_else(|| format!("no saved system for arm {name}"))?;
        let mut field = CounterField::new(curve.p);
        if name != "candidate" {
            control_construction(&mut field, &curve, &points, d, &name, &h, &xs)?;
        }
        let actual_points = signed_points(&mut field, &xs, &h);
        if actual_points != expected_points {
            return Err(format!(
                "{name} signed-point replay differs from the frozen base"
            ));
        }
        let _ = membership(&mut field, &xs);
        field.ops.hash_calls += 2;
        aggregate.add_assign(&field.ops);
        assembly.insert(name, field.ops);
    }
    let historical_aggregate = parse_ops(&case["control_and_base_operations"])?;
    if aggregate != historical_aggregate {
        return Err(format!(
            "base assembly operation parity failed: replay {aggregate:?}, historical {historical_aggregate:?}"
        ));
    }
    let mut setup = BTreeMap::new();
    for (name, ops) in assembly {
        let mut total = selection_ops.clone().added(&ops);
        if name == "candidate" {
            total.add_assign(&construction_ops);
        }
        setup.insert(name, total);
    }
    Ok((setup, curve, points, selection_ops))
}

fn toy_setup(
    systems: &[System],
) -> Result<(BTreeMap<String, Ops>, CurveRecord, Vec<Point>), String> {
    let first = systems
        .first()
        .ok_or_else(|| "empty toy bundle".to_string())?;
    let curve = CurveRecord {
        group_order: Some(19),
        generator: Some([5, 1]),
        ..first.curve.clone()
    };
    let targets = systems
        .iter()
        .map(|system| system.target)
        .collect::<BTreeSet<_>>();
    let setup = ["candidate", "control"]
        .into_iter()
        .map(|name| (name.to_string(), Ops::default()))
        .collect();
    Ok((setup, curve, targets.into_iter().collect()))
}

fn load_expected_systems(
    f4_summary_path: &Path,
    systems: Vec<System>,
) -> Result<Vec<ExpectedSystem>, String> {
    let summary: Value =
        serde_json::from_slice(&fs::read(f4_summary_path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    let parent = f4_summary_path
        .parent()
        .ok_or_else(|| "summary has no parent".to_string())?;
    let mut result_paths = BTreeMap::new();
    for result in summary["results"].as_array().into_iter().flatten() {
        result_paths.insert(
            result["id"]
                .as_str()
                .ok_or_else(|| "summary result lacks id".to_string())?
                .to_string(),
            result["result_path"]
                .as_str()
                .ok_or_else(|| "summary result lacks path".to_string())?
                .to_string(),
        );
    }
    systems
        .into_iter()
        .map(|system| {
            let expected = if let Some(roots) = &system.expected_roots {
                roots.iter().cloned().collect()
            } else {
                let path = result_paths
                    .get(&system.id)
                    .ok_or_else(|| format!("no saved result for {}", system.id))?;
                let result: Value = serde_json::from_slice(
                    &fs::read(parent.join(path)).map_err(|e| e.to_string())?,
                )
                .map_err(|e| e.to_string())?;
                serde_json::from_value::<Vec<Vec<u64>>>(result["expected_roots"].clone())
                    .map_err(|e| format!("historical expected roots for {}: {e}", system.id))?
                    .into_iter()
                    .collect()
            };
            Ok(ExpectedSystem { system, expected })
        })
        .collect()
}

fn geometry_order(geometry: &str) -> u8 {
    match geometry {
        "candidate" => 0,
        "low-x" | "control" => 1,
        "hash-x" => 2,
        _ => 3,
    }
}

fn group_targets(systems: Vec<ExpectedSystem>) -> Result<Vec<TargetGroup>, String> {
    #[derive(Default)]
    struct MutableGroup {
        dense: Option<ExpectedSystem>,
        branches: BTreeMap<[i8; 2], ExpectedSystem>,
        target_index: usize,
    }
    let mut groups: BTreeMap<(String, Point), MutableGroup> = BTreeMap::new();
    for expected in systems {
        let geometry = expected.system.geometry();
        let key = (geometry, expected.system.target);
        let group = groups.entry(key).or_insert_with(|| MutableGroup {
            target_index: expected.system.target_index.unwrap_or(usize::MAX),
            ..MutableGroup::default()
        });
        if expected.system.arm.ends_with("dense") {
            if group.dense.replace(expected).is_some() {
                return Err("duplicate dense system in target group".into());
            }
        } else {
            let signs = expected
                .system
                .signs
                .ok_or_else(|| "secant branch lacks signs".to_string())?;
            if group.branches.insert(signs, expected).is_some() {
                return Err("duplicate sign branch in target group".into());
            }
        }
    }
    let mut out = Vec::new();
    for ((geometry, target), group) in groups {
        let mut dense = group
            .dense
            .ok_or_else(|| "target group lacks dense arm".to_string())?;
        let branches: [ExpectedSystem; 4] = SIGN_BRANCHES
            .iter()
            .map(|signs| {
                group
                    .branches
                    .get(signs)
                    .cloned()
                    .ok_or_else(|| format!("target {target:?} lacks sign branch {signs:?}"))
            })
            .collect::<Result<Vec<_>, _>>()?
            .try_into()
            .map_err(|_| "internal four-branch conversion failed".to_string())?;
        if dense.system.h_low_to_high.is_none() {
            dense.system.h_low_to_high = branches[0].system.h_low_to_high.clone();
        }
        let target_index = if dense.system.target_index.is_some() {
            group.target_index
        } else {
            out.iter()
                .filter(|existing: &&TargetGroup| existing.geometry == geometry)
                .count()
        };
        out.push(TargetGroup {
            geometry,
            target_index,
            dense,
            branches,
        });
    }
    out.sort_by_key(|group| {
        (
            geometry_order(&group.geometry),
            group.geometry.clone(),
            group.target_index,
            group.dense.system.target,
        )
    });
    Ok(out)
}

fn finalize_arm(
    geometry: &str,
    arm_name: &str,
    mut accumulator: ArmAccumulator,
    system: &System,
    target_logs: &BTreeMap<Point, u64>,
    curve: &CurveRecord,
) -> Result<Value, String> {
    let degree_sharing = (arm_name == "degree-preserving-four-branch-sharing")
        .then(|| accumulator.degree_sharing.clone());
    let entries = accumulator.relations.len();
    let relations: BTreeSet<Relation> = accumulator.relations.into_iter().collect();
    let duplicates_removed = entries - relations.len();
    let rank = rank_and_recover(
        &relations,
        system.base_x.len(),
        curve.group_order.unwrap(),
        target_logs,
    )?;
    accumulator.rank_ops = rank.ops.clone();
    let total = accumulator
        .setup_ops
        .clone()
        .added(&accumulator.solve_ops)
        .added(&accumulator.witness_ops)
        .added(&accumulator.rank_ops);
    let ordered = relations.len();
    let canonical_witnesses: Vec<(Point, Point, Point)> = relations
        .iter()
        .map(|relation| (relation.target, relation.p, relation.q))
        .collect();
    let relation_set_sha256 = digest(&serde_json::to_vec(&canonical_witnesses).unwrap());
    let unordered: BTreeSet<(Point, Point, Point)> = relations
        .iter()
        .map(|relation| {
            let pair = if relation.p <= relation.q {
                (relation.p, relation.q)
            } else {
                (relation.q, relation.p)
            };
            (relation.target, pair.0, pair.1)
        })
        .collect();
    let per_ordered = (ordered > 0).then(|| total.charged_field_ops() as f64 / ordered as f64);
    let per_independent =
        (rank.rank > 0).then(|| total.charged_field_ops() as f64 / rank.rank as f64);

    let mut replay_ops = Ops::default();
    let mut scalar_replay = true;
    if let Some(logs) = &rank.recovered_logs {
        let mut field = CounterField::new(curve.p);
        let generator = curve.generator.unwrap();
        for (column, x) in system.base_x.iter().enumerate() {
            let oriented = {
                let y = field.eval(system.h()?, *x);
                [*x, y]
            };
            if scalar_multiply(&mut field, curve, generator, logs[&column]) != Some(oriented) {
                scalar_replay = false;
            }
        }
        replay_ops = field.ops;
    } else {
        scalar_replay = false;
    }
    Ok(json!({
        "geometry": geometry,
        "arm": arm_name,
        "setup_ops": accumulator.setup_ops,
        "solve_ops": accumulator.solve_ops,
        "witness_ops": accumulator.witness_ops,
        "rank_ops": accumulator.rank_ops,
        "total_ops": total,
        "charged_field_ops": total.charged_field_ops(),
        "root_occurrences": accumulator.root_occurrences,
        "unsat_systems": accumulator.unsat_systems,
        "dedup_entries": entries,
        "duplicates_removed": duplicates_removed,
        "distinct_ordered_relations": ordered,
        "distinct_unordered_relations": unordered.len(),
        "relation_set_sha256": relation_set_sha256,
        "rank": rank.rank,
        "columns": rank.columns,
        "consistent": rank.consistent,
        "recovered_logs": rank.recovered_logs,
        "charged_field_ops_per_ordered_relation": per_ordered,
        "charged_field_ops_per_independent_row": per_independent,
        "f4_runs": accumulator.f4_runs,
        "max_rows": accumulator.max_rows,
        "max_cols": accumulator.max_cols,
        "degree_preserving_sharing": degree_sharing,
        "scalar_replay_passed": scalar_replay,
        "uncharged_scalar_replay_ops": replay_ops,
    }))
}

fn run_cell(
    run_root: &Path,
    spec: &Value,
    include_degree_preserving: bool,
) -> Result<Value, String> {
    let bundle_path = run_root.join(
        spec["bundle_path"]
            .as_str()
            .ok_or_else(|| "cell lacks bundle path".to_string())?,
    );
    let summary_path = run_root.join(
        spec["f4_summary_path"]
            .as_str()
            .ok_or_else(|| "cell lacks summary path".to_string())?,
    );
    if digest(&fs::read(&bundle_path).map_err(|e| e.to_string())?) != spec["bundle_sha256"] {
        return Err("bundle digest differs from frozen input manifest".into());
    }
    if digest(&fs::read(&summary_path).map_err(|e| e.to_string())?) != spec["f4_summary_sha256"] {
        return Err("F4 summary digest differs from frozen input manifest".into());
    }
    let bundle: Value = serde_json::from_slice(&fs::read(&bundle_path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let systems: Vec<System> =
        serde_json::from_value(bundle["systems"].clone()).map_err(|e| e.to_string())?;
    let expected = load_expected_systems(&summary_path, systems.clone())?;
    let groups = group_targets(expected)?;
    let (setup, curve, points, setup_evidence) = if spec["cell"] == "toy-p17-d2" {
        let (setup, curve, points) = toy_setup(&systems)?;
        (
            setup,
            curve,
            points,
            json!({"construction": "donated_historical_fixture", "construction_operations": Ops::default()}),
        )
    } else {
        let case_path = run_root.join(
            spec["case_path"]
                .as_str()
                .ok_or_else(|| "ladder cell lacks case path".to_string())?,
        );
        let case_bytes = fs::read(&case_path).map_err(|e| e.to_string())?;
        if digest(&case_bytes) != spec["case_sha256"] {
            return Err("case digest differs from frozen input manifest".into());
        }
        let case: Value = serde_json::from_slice(&case_bytes).map_err(|e| e.to_string())?;
        let (setup, curve, points, selection_ops) = ladder_setup(run_root, &case_path, &systems)?;
        let attempts_path = case_path.with_file_name("attempts.json");
        let attempts_bytes = fs::read(&attempts_path).map_err(|e| e.to_string())?;
        if digest(&attempts_bytes) != case["attempt_log_sha256"] {
            return Err("graph attempt log digest mismatch".into());
        }
        let attempts: Value = serde_json::from_slice(&attempts_bytes).map_err(|e| e.to_string())?;
        let attempt_rows = attempts
            .as_array()
            .into_iter()
            .flatten()
            .collect::<Vec<_>>();
        let accepted = attempt_rows
            .iter()
            .filter(|attempt| attempt[3] == "accepted")
            .count();
        let evidence = json!({
            "case_path": spec["case_path"],
            "graph_attempts": attempt_rows.len(),
            "accepted_graph_attempts": accepted,
            "rejected_graph_attempts": attempt_rows.len() - accepted,
            "construction_operations": case["construction_operations"],
            "control_and_base_operations_replayed_with_exact_parity": case["control_and_base_operations"],
            "curve_selection_operations": selection_ops,
            "attempt_log_sha256": case["attempt_log_sha256"],
        });
        (setup, curve, points, evidence)
    };
    let targets: BTreeSet<Point> = groups
        .iter()
        .map(|group| group.dense.system.target)
        .collect();
    if targets.len() != spec["finite_target_count"].as_u64().unwrap_or(0) as usize {
        return Err("frozen target population count mismatch".into());
    }
    let (target_logs, evaluator_fixture_ops) = evaluator_target_logs(&curve, &targets)?;

    let mut accumulators: BTreeMap<(String, String), ArmAccumulator> = BTreeMap::new();
    let mut target_records = Vec::new();
    let mut replay_records = Vec::new();
    let mut seen_geometries = BTreeSet::new();
    for group in &groups {
        let run = run_target(group, include_degree_preserving);
        if seen_geometries.insert(group.geometry.clone()) {
            let replay = run_target(group, include_degree_preserving);
            let rank = replay_rank_report(
                &run,
                group.dense.system.base_x.len(),
                curve.group_order.unwrap(),
                &target_logs,
            )?;
            let replay_rank = replay_rank_report(
                &replay,
                group.dense.system.base_x.len(),
                curve.group_order.unwrap(),
                &target_logs,
            )?;
            let semantic_match = target_run_fingerprint(&run) == target_run_fingerprint(&replay)
                && rank == replay_rank;
            replay_records.push(json!({
                "geometry": group.geometry,
                "target_index": group.target_index,
                "semantic_match": semantic_match,
                "rank_and_recovery_match": rank == replay_rank,
                "fingerprint_sha256": target_run_fingerprint(&run),
                "rank_and_recovery": rank,
            }));
        }
        let mut arms = vec![
            ("same-base-dense", &run.dense),
            ("original-four-branch-secant", &run.original_four_branch),
            ("shared-sign-blind-elimination", &run.shared),
        ];
        if let Some(arm) = &run.degree_preserving {
            arms.push(("degree-preserving-four-branch-sharing", arm));
        }
        for (arm_name, arm) in arms {
            let accumulator = accumulators
                .entry((group.geometry.clone(), arm_name.into()))
                .or_insert_with(|| ArmAccumulator {
                    setup_ops: setup.get(&group.geometry).cloned().unwrap_or_default(),
                    ..ArmAccumulator::default()
                });
            accumulator.solve_ops.add_assign(&arm.solve_ops);
            accumulator.witness_ops.add_assign(&arm.witness_ops);
            accumulator.root_occurrences += arm.root_occurrences;
            accumulator.unsat_systems += arm.unsat_systems;
            accumulator.f4_runs += arm.extraction.f4_runs;
            accumulator.max_rows = accumulator.max_rows.max(arm.extraction.max_rows);
            accumulator.max_cols = accumulator.max_cols.max(arm.extraction.max_cols);
            if arm_name == "degree-preserving-four-branch-sharing" {
                let sharing = run
                    .degree_preserving_sharing
                    .as_ref()
                    .ok_or_else(|| "degree-preserving run lacks sharing diagnostics".to_string())?;
                accumulator.degree_sharing.common_f4_runs += sharing.common_f4_runs;
                accumulator.degree_sharing.branch_completions += sharing.branch_completions;
                accumulator.degree_sharing.common_basis_polynomials +=
                    sharing.common_basis_polynomials;
                accumulator.degree_sharing.common_max_rows = accumulator
                    .degree_sharing
                    .common_max_rows
                    .max(sharing.common_max_rows);
                accumulator.degree_sharing.common_max_cols = accumulator
                    .degree_sharing
                    .common_max_cols
                    .max(sharing.common_max_cols);
                accumulator.degree_sharing.common_max_degree_reached = accumulator
                    .degree_sharing
                    .common_max_degree_reached
                    .max(sharing.common_max_degree_reached);
                accumulator.degree_sharing.secant_cache_entries += sharing.secant_cache_entries;
                accumulator.degree_sharing.secant_cache_hits += sharing.secant_cache_hits;
            }
            accumulator.relations.extend(arm.relations.clone());
        }
        target_records.push(run);
    }

    let mut arm_reports = BTreeMap::new();
    for ((geometry, arm_name), accumulator) in accumulators {
        let system = groups
            .iter()
            .find(|group| group.geometry == geometry)
            .map(|group| &group.dense.system)
            .ok_or_else(|| "geometry lost its dense system".to_string())?;
        let report = finalize_arm(
            &geometry,
            &arm_name,
            accumulator,
            system,
            &target_logs,
            &curve,
        )?;
        arm_reports.insert((geometry, arm_name), report);
    }

    let mut comparisons = Vec::new();
    let mut geometries: Vec<&String> = setup.keys().collect();
    geometries.sort_by_key(|geometry| geometry_order(geometry));
    for geometry in geometries {
        let dense = &arm_reports[&(geometry.clone(), "same-base-dense".into())];
        let original = &arm_reports[&(geometry.clone(), "original-four-branch-secant".into())];
        let shared = &arm_reports[&(geometry.clone(), "shared-sign-blind-elimination".into())];
        let mut relation_sets_match = dense["relation_set_sha256"]
            == original["relation_set_sha256"]
            && dense["relation_set_sha256"] == shared["relation_set_sha256"];
        let ratio = |numerator: &Value, denominator: &Value| {
            let denominator = denominator.as_u64().unwrap();
            (denominator != 0).then(|| numerator.as_u64().unwrap() as f64 / denominator as f64)
        };
        let mut comparison = json!({
            "geometry": geometry,
            "relation_sets_match": relation_sets_match,
            "shared_minus_dense_charged_field_ops": shared["charged_field_ops"].as_i64().unwrap() - dense["charged_field_ops"].as_i64().unwrap(),
            "shared_over_dense_charged_field_ops": ratio(&shared["charged_field_ops"], &dense["charged_field_ops"]),
            "shared_over_original_charged_field_ops": ratio(&shared["charged_field_ops"], &original["charged_field_ops"]),
            "shared_strictly_below_dense": shared["charged_field_ops"].as_u64().unwrap() < dense["charged_field_ops"].as_u64().unwrap(),
            "shared_strictly_below_original": shared["charged_field_ops"].as_u64().unwrap() < original["charged_field_ops"].as_u64().unwrap(),
        });
        if let Some(degree) = arm_reports.get(&(
            geometry.clone(),
            "degree-preserving-four-branch-sharing".into(),
        )) {
            relation_sets_match = relation_sets_match
                && dense["relation_set_sha256"] == degree["relation_set_sha256"];
            comparison["relation_sets_match"] = json!(relation_sets_match);
            comparison["degree_preserving_minus_dense_charged_field_ops"] = json!(
                degree["charged_field_ops"].as_i64().unwrap()
                    - dense["charged_field_ops"].as_i64().unwrap()
            );
            comparison["degree_preserving_over_dense_charged_field_ops"] = json!(ratio(
                &degree["charged_field_ops"],
                &dense["charged_field_ops"]
            ));
            comparison["degree_preserving_minus_original_charged_field_ops"] = json!(
                degree["charged_field_ops"].as_i64().unwrap()
                    - original["charged_field_ops"].as_i64().unwrap()
            );
            comparison["degree_preserving_over_original_charged_field_ops"] = json!(ratio(
                &degree["charged_field_ops"],
                &original["charged_field_ops"]
            ));
            comparison["degree_preserving_minus_shared_charged_field_ops"] = json!(
                degree["charged_field_ops"].as_i64().unwrap()
                    - shared["charged_field_ops"].as_i64().unwrap()
            );
            comparison["degree_preserving_strictly_below_dense"] = json!(
                degree["charged_field_ops"].as_u64().unwrap()
                    < dense["charged_field_ops"].as_u64().unwrap()
            );
            comparison["degree_preserving_strictly_below_original"] = json!(
                degree["charged_field_ops"].as_u64().unwrap()
                    < original["charged_field_ops"].as_u64().unwrap()
            );
        }
        comparisons.push(comparison);
    }
    Ok(json!({
        "cell": spec["cell"],
        "role": if spec["cell"] == "toy-p17-d2" { "fixed_fixture_diagnostic" } else { "prospective" },
        "curve": curve,
        "curve_point_count": points.len(),
        "setup_evidence": setup_evidence,
        "target_count": targets.len(),
        "target_runs": target_records,
        "replay_records": replay_records,
        "evaluator_fixture_ops_uncharged": evaluator_fixture_ops,
        "arms": arm_reports.into_iter().map(|((geometry, arm), report)| (format!("{geometry}/{arm}"), report)).collect::<BTreeMap<_,_>>(),
        "comparisons": comparisons,
    }))
}

fn run_historical_caps(run_root: &Path, manifest: &Value) -> Result<Vec<Value>, String> {
    let mut reports = Vec::new();
    for cap in manifest["historical_extraction_caps"]
        .as_array()
        .into_iter()
        .flatten()
    {
        let cell = cap["cell"]
            .as_str()
            .ok_or_else(|| "cap lacks cell".to_string())?;
        let directory = run_root
            .join("f4/ladder/icv1-fp7-tm11-1cabae54-d5")
            .join(cell);
        let input_path = directory.join("input.json");
        let solver_path = directory.join("solver.json");
        let result_path = directory.join("result.json");
        for (path, key) in [
            (&input_path, "input_sha256"),
            (&solver_path, "solver_sha256"),
            (&result_path, "result_sha256"),
        ] {
            if digest(&fs::read(path).map_err(|e| e.to_string())?) != cap[key] {
                return Err(format!("digest mismatch for {}", path.display()));
            }
        }
        let system: System =
            serde_json::from_slice(&fs::read(&input_path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        let solver: Value =
            serde_json::from_slice(&fs::read(&solver_path).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
        let terms: Vec<Vec<Term>> =
            serde_json::from_value(solver["reduced_basis"].clone()).map_err(|e| e.to_string())?;
        let (basis, parse_ops) = with_field_op_counting(|| {
            terms
                .iter()
                .map(|terms| terms_to_poly(terms, system.n_vars(), system.p))
                .collect::<Result<Vec<_>, _>>()
        });
        let basis = basis?;
        let (extraction, stats, extraction_ops) =
            extract_saved_basis(&basis, system.n_vars(), system.p);
        let expected: Roots = system
            .expected_roots
            .clone()
            .unwrap_or_default()
            .into_iter()
            .collect();
        let (status, roots, relations, witness_ops, error) = match extraction {
            Extraction::Complete(roots) if roots == expected => {
                match relations_for_roots(&system, &roots, false, system.signs) {
                    Ok((relations, ops)) => ("extraction_complete", roots, relations, ops, None),
                    Err(error) => (
                        "witness_mismatch",
                        roots,
                        vec![],
                        Ops::default(),
                        Some(error),
                    ),
                }
            }
            Extraction::Complete(roots) => (
                "root_mismatch",
                roots,
                vec![],
                Ops::default(),
                Some("new roots differ from the saved expected set".into()),
            ),
            Extraction::Inconsistent => (
                "root_mismatch",
                Roots::new(),
                vec![],
                Ops::default(),
                Some("saved basis extraction returned UNSAT".into()),
            ),
            Extraction::Undetermined(error) => (
                "extraction_undetermined",
                Roots::new(),
                vec![],
                Ops::default(),
                Some(error),
            ),
        };
        let total_ops = Ops::from_f4(parse_ops)
            .added(&extraction_ops)
            .added(&witness_ops);
        reports.push(json!({
            "cell": cell,
            "id": cap["id"],
            "arm": cap["arm"],
            "control_name": cap["control_name"],
            "target": cap["target"],
            "signs": cap["signs"],
            "historical_status": "censored_unknown_root_extraction_assignment_cap",
            "historical_record_modified": false,
            "lane1_status": status,
            "roots": roots,
            "expected_root_count": expected.len(),
            "group_witness_count": relations.len(),
            "ops": total_ops,
            "extraction": stats,
            "error": error,
        }));
    }
    if reports.len() != 26 {
        return Err("historical cap population is not exactly 26".into());
    }
    Ok(reports)
}

fn write_receipt(path: &Path, value: &Value, create: bool) -> Result<(), String> {
    let mut options = OpenOptions::new();
    options.write(true);
    if create {
        options.create_new(true);
    } else {
        options.truncate(true);
    }
    let mut output = options.open(path).map_err(|e| e.to_string())?;
    output
        .write_all(&serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    output.write_all(b"\n").map_err(|e| e.to_string())
}

/// Execute the frozen lane-1 discriminator and write a fresh raw JSON receipt.
pub fn run_protocol(
    run_root: &Path,
    protocol_path: &Path,
    seed_path: &Path,
    output_path: &Path,
) -> Result<Value, String> {
    let protocol_bytes = fs::read(protocol_path).map_err(|e| e.to_string())?;
    let protocol: Value = serde_json::from_slice(&protocol_bytes).map_err(|e| e.to_string())?;
    let include_degree_preserving = match protocol["schema"].as_str() {
        Some("lane1.split-graph-shared-elimination-protocol/v1") => false,
        Some("lane1.split-graph-degree-preserving-sharing-protocol/v1") => true,
        _ => return Err("protocol schema mismatch".into()),
    };
    if protocol["scope"]["summand_count"] != 2
        || protocol["scope"]["higher_arity"] != "out_of_scope_not_attempted"
    {
        return Err("protocol two-summand scope mismatch".into());
    }
    let seed_bytes = fs::read(seed_path).map_err(|e| e.to_string())?;
    if digest(&seed_bytes) != protocol["sources"]["seed_manifest_sha256"] {
        return Err("seed manifest digest differs from protocol".into());
    }
    let lane_dir = protocol_path
        .parent()
        .ok_or_else(|| "protocol has no parent".to_string())?;
    if include_degree_preserving {
        let predictions = fs::read(lane_dir.join("PREDICTIONS.md")).map_err(|e| e.to_string())?;
        if digest(&predictions) != protocol["sources"]["predictions_sha256"] {
            return Err("predictions digest differs from protocol".into());
        }
    }
    let input_path = lane_dir.join("inputs.json");
    let input_bytes = fs::read(&input_path).map_err(|e| e.to_string())?;
    if digest(&input_bytes) != protocol["sources"]["input_manifest_sha256"] {
        return Err("input manifest digest differs from protocol".into());
    }
    let manifest: Value = serde_json::from_slice(&input_bytes).map_err(|e| e.to_string())?;
    let cells = manifest["cells"]
        .as_array()
        .ok_or_else(|| "input manifest lacks cells".to_string())?;
    let ids: Vec<&str> = cells
        .iter()
        .filter_map(|cell| cell["cell"].as_str())
        .collect();
    if ids != EXPECTED_CELLS {
        return Err(format!("frozen cell list mismatch: {ids:?}"));
    }
    if output_path.exists() {
        return Err(format!(
            "refuse output overwrite: {}",
            output_path.display()
        ));
    }
    let mut report = json!({
        "schema": if include_degree_preserving { "lane1.split-graph-degree-preserving-sharing-results/v1" } else { "lane1.split-graph-shared-elimination-results/v1" },
        "study_id": protocol["study_id"],
        "protocol_sha256": digest(&protocol_bytes),
        "seed_manifest_sha256": digest(&seed_bytes),
        "input_manifest_sha256": digest(&input_bytes),
        "source_archive_sha256": manifest["source_archive_sha256"],
        "summand_count": 2,
        "higher_arity": "out_of_scope_not_attempted",
        "coordinate_cube_enumeration": false,
        "pair_table_recovery": false,
        "cells": [],
        "historical_extraction_caps": [],
        "summary": {
            "execution_status": "running",
            "completed_cell_count": 0,
            "unattempted_cells": ids.clone(),
            "historical_cap_records_modified": false,
            "timing_qualification": "L0_non_isolated_CPU_diagnostic_only_no_wall_time_claim",
            "new_pcc_claim": false
        }
    });
    if include_degree_preserving {
        report["degree_preserving_sign_products_formed"] = json!(false);
        report["predictions_sha256"] = protocol["sources"]["predictions_sha256"].clone();
    }
    write_receipt(output_path, &report, true)?;
    let mut cell_reports = Vec::new();
    for cell in cells {
        let cell_id = cell["cell"].as_str().unwrap_or("unknown");
        eprintln!("split-graph: starting {cell_id}");
        let outcome = match run_cell(run_root, cell, include_degree_preserving) {
            Ok(report) => report,
            Err(error) => json!({
                "cell": cell["cell"],
                "status": "cell_error",
                "error": error,
                "target_runs": [],
                "replay_records": [],
                "arms": {},
                "comparisons": []
            }),
        };
        cell_reports.push(outcome);
        report["cells"] = serde_json::to_value(&cell_reports).map_err(|e| e.to_string())?;
        report["summary"]["completed_cell_count"] = json!(cell_reports.len());
        report["summary"]["unattempted_cells"] =
            json!(ids.iter().skip(cell_reports.len()).collect::<Vec<_>>());
        write_receipt(output_path, &report, false)?;
        eprintln!("split-graph: finished {cell_id}");
    }
    let historical_caps = match run_historical_caps(run_root, &manifest) {
        Ok(caps) => caps,
        Err(error) => {
            report["summary"]["execution_status"] = json!("historical_cap_error");
            report["summary"]["historical_cap_error"] = json!(error);
            write_receipt(output_path, &report, false)?;
            return Err("historical cap extraction failed; partial receipt retained".into());
        }
    };
    let all_cells_executed = cell_reports
        .iter()
        .all(|cell| cell["status"] != "cell_error");
    let all_target_runs_complete = all_cells_executed
        && cell_reports.iter().all(|cell| {
            cell["target_runs"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|target| {
                    let complete = ["dense", "original_four_branch", "shared"]
                        .iter()
                        .all(|arm| {
                            matches!(
                                target[*arm]["status"].as_str(),
                                Some("complete" | "complete_unsat")
                            )
                        });
                    complete
                        && (!include_degree_preserving
                            || matches!(
                                target["degree_preserving"]["status"].as_str(),
                                Some("complete" | "complete_unsat")
                            ))
                })
        });
    let all_replays_match = all_cells_executed
        && cell_reports.iter().all(|cell| {
            cell["replay_records"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|replay| replay["semantic_match"] == true)
        });
    let cap_completions = historical_caps
        .iter()
        .filter(|cap| cap["lane1_status"] == "extraction_complete")
        .count();
    let all_relation_sets_match = all_cells_executed
        && cell_reports.iter().all(|cell| {
            cell["comparisons"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|comparison| comparison["relation_sets_match"] == true)
        });
    let all_scalar_replays_pass = all_cells_executed
        && cell_reports.iter().all(|cell| {
            cell["arms"]
                .as_object()
                .into_iter()
                .flatten()
                .all(|(_, arm)| arm["scalar_replay_passed"] == true)
        });
    let prospective_candidate_shared_below_dense_all = all_cells_executed
        && cell_reports
            .iter()
            .filter(|cell| cell["role"] == "prospective")
            .all(|cell| {
                cell["comparisons"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|comparison| comparison["geometry"] == "candidate")
                    .is_some_and(|comparison| comparison["shared_strictly_below_dense"] == true)
            });
    let prospective_candidate_degree_preserving_below_dense_all = include_degree_preserving
        && all_cells_executed
        && cell_reports
            .iter()
            .filter(|cell| cell["role"] == "prospective")
            .all(|cell| {
                cell["comparisons"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|comparison| comparison["geometry"] == "candidate")
                    .is_some_and(|comparison| {
                        comparison["degree_preserving_strictly_below_dense"] == true
                    })
            });
    let historical_r3_candidate_totals_match = include_degree_preserving
        && cell_reports.iter().all(|cell| {
            let expected = &protocol["controls"]["historical_r3_candidate_totals"]
                [cell["cell"].as_str().unwrap_or("")];
            [
                "same-base-dense",
                "original-four-branch-secant",
                "shared-sign-blind-elimination",
            ]
            .iter()
            .all(|arm| {
                let key = format!("candidate/{arm}");
                let actual = cell["arms"][key.as_str()]["charged_field_ops"].as_u64();
                actual.is_some() && actual == expected[*arm].as_u64()
            })
        });
    let all_correctness = all_target_runs_complete
        && all_replays_match
        && all_relation_sets_match
        && all_scalar_replays_pass
        && cap_completions == 26
        && (!include_degree_preserving || historical_r3_candidate_totals_match);
    let target_run_count: usize = cell_reports
        .iter()
        .map(|cell| cell["target_runs"].as_array().map_or(0, Vec::len))
        .sum();
    report["historical_extraction_caps"] =
        serde_json::to_value(&historical_caps).map_err(|e| e.to_string())?;
    let overall_verdict = if !all_correctness {
        "invalid_or_incomplete"
    } else if include_degree_preserving {
        if prospective_candidate_degree_preserving_below_dense_all {
            "degree_preserving_below_dense_all_prospective"
        } else {
            "degree_preserving_not_below_dense_at_least_one_prospective"
        }
    } else if prospective_candidate_shared_below_dense_all {
        "shared_below_dense_all_prospective"
    } else {
        "shared_not_below_dense_at_least_one_prospective"
    };
    let mut summary = json!({
        "execution_status": if all_cells_executed { "completed" } else { "incomplete" },
        "completed_cell_count": cell_reports.len(),
        "target_run_count": target_run_count,
        "unattempted_cells": [],
        "all_cells_executed": all_cells_executed,
        "all_target_runs_complete": all_target_runs_complete,
        "all_semantic_replays_match": all_replays_match,
        "all_relation_sets_match": all_relation_sets_match,
        "all_scalar_replays_pass": all_scalar_replays_pass,
        "all_correctness_checks_pass": all_correctness,
        "prospective_candidate_shared_below_dense_all": prospective_candidate_shared_below_dense_all,
        "overall_verdict": overall_verdict,
        "historical_cap_count": 26,
        "historical_cap_extraction_complete_count": cap_completions,
        "historical_cap_records_modified": false,
        "timing_qualification": "L0_non_isolated_CPU_diagnostic_only_no_wall_time_claim",
        "new_pcc_claim": false
    });
    if include_degree_preserving {
        summary["prospective_candidate_degree_preserving_below_dense_all"] =
            json!(prospective_candidate_degree_preserving_below_dense_all);
        summary["historical_r3_candidate_totals_match"] =
            json!(historical_r3_candidate_totals_match);
        summary["degree_preserving_sign_products_formed"] = json!(false);
    }
    report["summary"] = summary;
    write_receipt(output_path, &report, false)?;
    Ok(report)
}

const FRESH_ARM_NAMES: [&str; 6] = [
    "same-base-dense",
    "original-four-branch-secant",
    "common-fixed-no-cache",
    "common-reversed-no-cache",
    "common-fixed-cache",
    "common-reversed-cache",
];
const FRESH_FIXED_ORDER: [usize; 4] = [0, 1, 2, 3];
const FRESH_REVERSED_ORDER: [usize; 4] = [3, 2, 1, 0];

#[derive(Clone, Debug)]
struct FreshCurve {
    record: CurveRecord,
    points: Vec<Point>,
    slug: String,
    selection_ops: Ops,
    curve_attempts: usize,
}

#[derive(Clone, Debug)]
struct FreshGraph {
    h: Vec<u64>,
    xs: Vec<u64>,
    ops: Ops,
    attempts: Vec<Value>,
}

fn fresh_word(bytes: &[u8]) -> u64 {
    u64::from_be_bytes(bytes[..8].try_into().expect("eight digest bytes"))
}

fn fresh_curve_points(field: &mut CounterField, a: u64, b: u64) -> Vec<Point> {
    let mut roots = vec![Vec::new(); field.p as usize];
    for y in 0..field.p {
        let square = field.mul(y, y);
        roots[square as usize].push(y);
    }
    let mut points = Vec::new();
    for x in 0..field.p {
        let value = rhs(field, a, b, x);
        for y in &roots[value as usize] {
            points.push([x, *y]);
        }
    }
    points
}

fn fresh_select_curve(p: u64, seed: u64) -> Result<FreshCurve, String> {
    let mut field = CounterField::new(p);
    for attempt in 0..256u64 {
        let hash = field.hash("prime-split-graph-fresh/v1/curve", &[seed, p, attempt]);
        let a = 1 + fresh_word(&hash[..8]) % (p - 1);
        let b = 1 + fresh_word(&hash[8..16]) % (p - 1);
        let aa = field.mul(a, a);
        let aaa = field.mul(aa, a);
        let a4 = field.mul(4, aaa);
        let bb = field.mul(b, b);
        let b27 = field.mul(27, bb);
        let discriminant = field.add(a4, b27);
        if discriminant == 0 {
            continue;
        }
        let points = fresh_curve_points(&mut field, a, b);
        let order = points.len() as u64 + 1;
        if !field.prime(order) || order == p || order < 23 {
            continue;
        }
        let model = json!({"a":a.to_string(),"b":b.to_string(),"field":format!("fp-{p}"),"form":"y^2=x^3+a*x+b","p":p.to_string(),"v":"1"});
        field.ops.hash_calls += 1;
        let curve_hash = digest(&serde_json::to_vec(&model).map_err(|e| e.to_string())?);
        let inverse = field.inv(discriminant);
        let j_numerator = field.mul(1728 % p, a4);
        let j = field.mul(j_numerator, inverse);
        if j == 0 || j == 1728 % p {
            continue;
        }
        let trace = p as i64 + 1 - order as i64;
        let trace_label = if trace < 0 {
            format!("tm{}", -trace)
        } else {
            format!("t{trace}")
        };
        let bits = 64 - p.leading_zeros();
        return Ok(FreshCurve {
            record: CurveRecord {
                p,
                a,
                b,
                group_order: Some(order),
                generator: points.first().copied(),
            },
            points,
            slug: format!("icv1-fp{bits}-{trace_label}-{}", &curve_hash[..8]),
            selection_ops: field.ops,
            curve_attempts: attempt as usize + 1,
        });
    }
    Err(format!("fresh curve attempt cap on F_{p}"))
}

fn fresh_propose(
    field: &mut CounterField,
    curve: &FreshCurve,
    d: usize,
    seed: u64,
    attempt: u64,
) -> Result<Vec<u64>, String> {
    let mut order: Vec<_> = curve
        .points
        .iter()
        .map(|point| point[0])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|x| {
            let hash = field.hash(
                "prime-split-graph-fresh/v1/forced",
                &[
                    seed,
                    curve.record.p,
                    curve.record.a,
                    curve.record.b,
                    d as u64,
                    attempt,
                    x,
                ],
            );
            (hash, x)
        })
        .collect();
    order.sort_unstable();
    let forced = order
        .into_iter()
        .take(d + 1)
        .map(|(hash, x)| {
            let y = low_ordinate(&curve.points, x)?;
            Ok([
                x,
                if hash[31] & 1 == 0 {
                    y
                } else {
                    curve.record.p - y
                },
            ])
        })
        .collect::<Result<Vec<_>, String>>()?;
    interpolate(field, &forced)
}

fn fresh_graph(curve: &FreshCurve, d: usize, seed: u64) -> Result<FreshGraph, String> {
    let mut field = CounterField::new(curve.record.p);
    let mut seen = BTreeSet::new();
    let mut attempts = Vec::new();
    for attempt in 0..512u64 {
        let h = fresh_propose(&mut field, curve, d, seed, attempt)?;
        let degree = h.len().saturating_sub(1);
        let polynomial_sha256 = digest(&serde_json::to_vec(&h).map_err(|e| e.to_string())?);
        field.ops.hash_calls += 1;
        if degree != d {
            attempts.push(json!([
                attempt,
                degree,
                null,
                "degree_drop",
                &polynomial_sha256[..16]
            ]));
            continue;
        }
        if !seen.insert(h.clone()) {
            attempts.push(json!([
                attempt,
                degree,
                null,
                "duplicate_polynomial",
                &polynomial_sha256[..16]
            ]));
            continue;
        }
        let roots: Vec<u64> = (0..curve.record.p)
            .filter(|x| {
                let y = field.eval(&h, *x);
                let yy = field.mul(y, y);
                yy == rhs(&mut field, curve.record.a, curve.record.b, *x)
            })
            .collect();
        let status = if roots.len() == 2 * d {
            "accepted"
        } else {
            "residual_nonsplit_or_repeated"
        };
        attempts.push(json!([
            attempt,
            degree,
            roots.len(),
            status,
            &polynomial_sha256[..16]
        ]));
        if roots.len() != 2 * d {
            continue;
        }
        let mut norm = univariate_product(&mut field, &h, &h);
        for (i, c) in [curve.record.b, curve.record.a, 0, 1]
            .into_iter()
            .enumerate()
        {
            norm[i] = field.sub(norm[i], c);
        }
        let mut expected = membership(&mut field, &roots);
        let scale = field.mul(*h.last().unwrap(), *h.last().unwrap());
        for coefficient in &mut expected {
            *coefficient = field.mul(*coefficient, scale);
        }
        if trim(norm) != trim(expected) {
            return Err("fresh graph factorization identity failed".into());
        }
        return Ok(FreshGraph {
            h,
            xs: roots,
            ops: field.ops,
            attempts,
        });
    }
    Err(format!(
        "fresh graph attempt cap on F_{} d={d}",
        curve.record.p
    ))
}

fn fresh_control(
    field: &mut CounterField,
    curve: &FreshCurve,
    d: usize,
    seed: u64,
    name: &str,
) -> Result<(Vec<u64>, Vec<u64>), String> {
    let mut xs: Vec<u64> = curve
        .points
        .iter()
        .map(|point| point[0])
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    if name == "hash-x" {
        let mut ordered: Vec<_> = xs
            .into_iter()
            .map(|x| {
                (
                    field.hash(
                        "prime-split-graph-fresh/v1/control-x",
                        &[
                            seed,
                            curve.record.p,
                            curve.record.a,
                            curve.record.b,
                            d as u64,
                            x,
                        ],
                    ),
                    x,
                )
            })
            .collect();
        ordered.sort_unstable();
        xs = ordered.into_iter().map(|(_, x)| x).collect();
    }
    xs.truncate(2 * d);
    xs.sort_unstable();
    let points = xs
        .iter()
        .map(|x| {
            let hash = field.hash(
                &format!("prime-split-graph-fresh/v1/control-y/{name}"),
                &[
                    seed,
                    curve.record.p,
                    curve.record.a,
                    curve.record.b,
                    d as u64,
                    *x,
                ],
            );
            let y = low_ordinate(&curve.points, *x)?;
            Ok([
                *x,
                if hash[31] & 1 == 0 {
                    y
                } else {
                    curve.record.p - y
                },
            ])
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok((interpolate(field, &points)?, xs))
}

fn fresh_term(poly: &mut BTreeMap<Vec<u32>, u64>, exponents: &[u32], coefficient: i128, p: u64) {
    let coefficient = coefficient.rem_euclid(p as i128) as u64;
    let value = (poly.get(exponents).copied().unwrap_or(0) + coefficient) % p;
    if value == 0 {
        poly.remove(exponents);
    } else {
        poly.insert(exponents.to_vec(), value);
    }
}

fn fresh_terms(poly: BTreeMap<Vec<u32>, u64>) -> Vec<Term> {
    poly.into_iter()
        .map(|(exponents, coefficient)| Term {
            exponents,
            coefficient,
        })
        .collect()
}

fn fresh_member_poly(coefficients: &[u64], slot: usize, n_vars: usize) -> Vec<Term> {
    coefficients
        .iter()
        .enumerate()
        .filter_map(|(i, coefficient)| {
            if *coefficient == 0 {
                return None;
            }
            let mut exponents = vec![0; n_vars];
            exponents[slot] = i as u32;
            Some(Term {
                exponents,
                coefficient: *coefficient,
            })
        })
        .collect()
}

fn fresh_dense_polynomials(curve: &CurveRecord, member: &[u64], target_x: u64) -> Vec<Vec<Term>> {
    let mut s3 = BTreeMap::new();
    let p = curve.p;
    let a = curve.a as i128;
    let b = curve.b as i128;
    let r = target_x as i128;
    for (exponents, coefficient) in [
        ([2, 2], 1),
        ([1, 1], -2 * a - 2 * r * r),
        ([0, 0], a * a - 4 * b * r),
        ([2, 1], -2 * r),
        ([1, 2], -2 * r),
        ([2, 0], r * r),
        ([0, 2], r * r),
        ([1, 0], -2 * a * r - 4 * b),
        ([0, 1], -2 * a * r - 4 * b),
    ] {
        fresh_term(&mut s3, &exponents, coefficient, p);
    }
    vec![
        fresh_member_poly(member, 0, 2),
        fresh_member_poly(member, 1, 2),
        fresh_terms(s3),
    ]
}

fn fresh_secant_polynomials(
    curve: &CurveRecord,
    h: &[u64],
    member: &[u64],
    target: Point,
    signs: [i8; 2],
    complete_graph: bool,
) -> Vec<Vec<Term>> {
    let p = curve.p;
    let r = target[0] as i128;
    let s = target[1] as i128;
    let a = curve.a as i128;
    let mut g1 = BTreeMap::new();
    for (exponents, coefficient) in [
        ([0, 0, 2], 1),
        ([1, 0, 0], -1),
        ([0, 1, 0], -1),
        ([0, 0, 0], -r),
    ] {
        fresh_term(&mut g1, &exponents, coefficient, p);
    }
    let mut g2 = BTreeMap::new();
    for (exponents, coefficient) in [
        ([1, 1, 0], 1),
        ([0, 0, 2], -r),
        ([0, 0, 1], -2 * s),
        ([0, 0, 0], -r * r - a),
    ] {
        fresh_term(&mut g2, &exponents, coefficient, p);
    }
    let mut out = vec![fresh_terms(g1), fresh_terms(g2)];
    for (slot, sign) in signs.iter().enumerate() {
        let mut q = BTreeMap::new();
        for (i, coefficient) in h.iter().enumerate() {
            let mut exponents = [0, 0, 0];
            exponents[slot] = i as u32;
            fresh_term(
                &mut q,
                &exponents,
                (*sign as i128) * (*coefficient as i128),
                p,
            );
        }
        let mut mx = [0, 0, 1];
        mx[slot] = 1;
        fresh_term(&mut q, &mx, -1, p);
        fresh_term(&mut q, &[0, 0, 1], r, p);
        fresh_term(&mut q, &[0, 0, 0], s, p);
        out.push(fresh_terms(q));
        if !complete_graph {
            out.push(fresh_member_poly(member, slot, 3));
        }
    }
    out
}

fn fresh_slope(field: &mut CounterField, curve: &CurveRecord, p: Point, q: Point) -> u64 {
    let (numerator, denominator) = if p[0] == q[0] {
        let xx = field.mul(p[0], p[0]);
        let triple = field.mul(3, xx);
        (field.add(triple, curve.a), field.mul(2, p[1]))
    } else {
        (field.sub(q[1], p[1]), field.sub(q[0], p[0]))
    };
    let inverse = field.inv(denominator);
    field.mul(numerator, inverse)
}

#[derive(Clone)]
struct FreshArm {
    name: String,
    h: Vec<u64>,
    xs: Vec<u64>,
    points: Vec<Point>,
    member: Vec<u64>,
    complete: bool,
    setup_ops: Ops,
}

fn fresh_build_cell(
    spec: &Value,
    seed_spec: &Value,
    historical_slugs: &BTreeSet<String>,
) -> Result<
    (
        Vec<TargetGroup>,
        CurveRecord,
        Vec<Point>,
        BTreeMap<String, Ops>,
        Value,
        String,
    ),
    String,
> {
    let cell = spec["cell"]
        .as_str()
        .ok_or_else(|| "fresh cell lacks id".to_string())?;
    let p = spec["p"]
        .as_u64()
        .ok_or_else(|| "fresh cell lacks p".to_string())?;
    let d = spec["d"]
        .as_u64()
        .ok_or_else(|| "fresh cell lacks d".to_string())? as usize;
    if [17, 83, 101, 127].contains(&p) || d < 2 {
        return Err("fresh cell reuses a historical prime or has invalid degree".into());
    }
    let seed_hex = spec["cell_seed_hex"]
        .as_str()
        .ok_or_else(|| "fresh cell lacks seed".to_string())?;
    let seed = u64::from_str_radix(seed_hex.trim_start_matches("0x"), 16)
        .map_err(|e| format!("fresh cell seed: {e}"))?;
    if seed_spec["cell"] != spec["cell"]
        || seed_spec["cell_seed_hex"] != spec["cell_seed_hex"]
        || seed_spec["p"] != spec["p"]
        || seed_spec["d"] != spec["d"]
    {
        return Err("protocol and seed-manifest cell entries differ".into());
    }
    let derived = fresh_word(&hash_words(
        "prime-split-graph-fresh/v1/cell-seed",
        &[0x6d3f9a52c71e480b, p, d as u64],
    ));
    if derived != seed {
        return Err(format!("{cell} seed differs from frozen KDF"));
    }
    let curve = fresh_select_curve(p, seed)?;
    if historical_slugs.contains(&curve.slug) {
        return Err("fresh curve selection collided with a historical curve".into());
    }
    let graph = fresh_graph(&curve, d, seed)?;
    let mut arms = Vec::new();
    for name in ["candidate", "low-x", "hash-x"] {
        let complete = name == "candidate";
        let mut field = CounterField::new(p);
        let (h, xs) = if complete {
            (graph.h.clone(), graph.xs.clone())
        } else {
            fresh_control(&mut field, &curve, d, seed, name)?
        };
        let points = signed_points(&mut field, &xs, &h);
        let member = membership(&mut field, &xs);
        field.ops.hash_calls += 2;
        let mut setup_ops = curve.selection_ops.clone().added(&field.ops);
        if complete {
            setup_ops.add_assign(&graph.ops);
        }
        arms.push(FreshArm {
            name: name.into(),
            h,
            xs,
            points,
            member,
            complete,
            setup_ops,
        });
    }

    let mut systems = Vec::new();
    let mut reference_field = CounterField::new(p);
    for arm in &arms {
        let mut references: BTreeMap<Point, Vec<(usize, usize, u64)>> = BTreeMap::new();
        for (i, left) in arm.points.iter().enumerate() {
            for (j, right) in arm.points.iter().enumerate() {
                if let Some(target) = point_add(
                    &mut reference_field,
                    &curve.record,
                    Some(*left),
                    Some(*right),
                ) {
                    let slope = fresh_slope(&mut reference_field, &curve.record, *left, *right);
                    references.entry(target).or_default().push((i, j, slope));
                }
            }
        }
        let role = if arm.complete { "candidate" } else { "control" };
        for (target_index, target) in curve.points.iter().copied().enumerate() {
            let pairs = references.get(&target).cloned().unwrap_or_default();
            let dense_roots: Roots = pairs
                .iter()
                .map(|(i, j, _)| vec![arm.points[*i][0], arm.points[*j][0]])
                .collect();
            let id = format!("{}-d{d}-{}-t{target_index}", curve.slug, arm.name);
            let base = json!({
                "p": curve.record.p,
                "a": curve.record.a,
                "b": curve.record.b,
                "group_order": curve.record.group_order,
                "generator": curve.record.generator,
            });
            let curve_record: CurveRecord =
                serde_json::from_value(base).map_err(|e| e.to_string())?;
            systems.push(System {
                id: format!("{id}-dense"),
                p,
                variables: vec!["x".into(), "z".into()],
                polynomials: fresh_dense_polynomials(&curve.record, &arm.member, target[0]),
                curve: curve_record.clone(),
                target,
                base_x: arm.xs.clone(),
                base_points: arm.points.clone(),
                arm: format!("{role}-dense"),
                control_name: Some(arm.name.clone()),
                signs: None,
                expected_roots: Some(dense_roots.into_iter().collect()),
                h_low_to_high: Some(arm.h.clone()),
                target_index: Some(target_index),
            });
            for signs in SIGN_BRANCHES {
                let mut roots = Roots::new();
                for (i, j, slope) in &pairs {
                    let left = arm.points[*i];
                    let right = arm.points[*j];
                    let hp = reference_field.eval(&arm.h, left[0]);
                    let hq = reference_field.eval(&arm.h, right[0]);
                    let yp = if signs[0] == 1 { hp } else { p - hp };
                    let yq = if signs[1] == 1 { hq } else { p - hq };
                    if left[1] == yp && right[1] == yq {
                        roots.insert(vec![left[0], right[0], *slope]);
                    }
                }
                systems.push(System {
                    id: format!("{id}-secant-{}-{}", signs[0], signs[1]),
                    p,
                    variables: vec!["x".into(), "z".into(), "m".into()],
                    polynomials: fresh_secant_polynomials(
                        &curve.record,
                        &arm.h,
                        &arm.member,
                        target,
                        signs,
                        arm.complete,
                    ),
                    curve: curve_record.clone(),
                    target,
                    base_x: arm.xs.clone(),
                    base_points: arm.points.clone(),
                    arm: format!("{role}-secant"),
                    control_name: Some(arm.name.clone()),
                    signs: Some(signs),
                    expected_roots: Some(roots.into_iter().collect()),
                    h_low_to_high: Some(arm.h.clone()),
                    target_index: Some(target_index),
                });
            }
        }
    }
    let generated_systems_sha256 =
        digest(&serde_json::to_vec(&systems).map_err(|e| e.to_string())?);
    let expected = systems
        .into_iter()
        .map(|system| {
            let expected = system
                .expected_roots
                .clone()
                .unwrap_or_default()
                .into_iter()
                .collect();
            ExpectedSystem { system, expected }
        })
        .collect();
    let groups = group_targets(expected)?;
    let setup = arms
        .iter()
        .map(|arm| (arm.name.clone(), arm.setup_ops.clone()))
        .collect();
    let accepted = graph
        .attempts
        .iter()
        .filter(|attempt| attempt[3] == "accepted")
        .count();
    let evidence = json!({
        "fresh": true,
        "cell_seed_hex": seed_hex,
        "curve_slug": curve.slug,
        "curve_attempts": curve.curve_attempts,
        "curve_selection_operations": curve.selection_ops,
        "graph_attempts": graph.attempts.len(),
        "accepted_graph_attempts": accepted,
        "rejected_graph_attempts": graph.attempts.len() - accepted,
        "graph_attempt_log": graph.attempts,
        "graph_construction_operations": graph.ops,
        "reference_generation_ops_uncharged": reference_field.ops,
        "generated_systems_sha256": generated_systems_sha256,
    });
    Ok((
        groups,
        curve.record,
        curve.points,
        setup,
        evidence,
        generated_systems_sha256,
    ))
}

#[derive(Clone, Debug, Serialize)]
struct FreshTargetRun {
    geometry: String,
    target_index: usize,
    target: Point,
    #[serde(rename = "same-base-dense")]
    dense: TargetArmRun,
    #[serde(rename = "original-four-branch-secant")]
    original: TargetArmRun,
    #[serde(rename = "common-fixed-no-cache")]
    common_fixed_no_cache: TargetArmRun,
    #[serde(rename = "common-reversed-no-cache")]
    common_reversed_no_cache: TargetArmRun,
    #[serde(rename = "common-fixed-cache")]
    common_fixed_cache: TargetArmRun,
    #[serde(rename = "common-reversed-cache")]
    common_reversed_cache: TargetArmRun,
    #[serde(rename = "common-fixed-no-cache-sharing")]
    common_fixed_no_cache_sharing: DegreeSharingStats,
    #[serde(rename = "common-reversed-no-cache-sharing")]
    common_reversed_no_cache_sharing: DegreeSharingStats,
    #[serde(rename = "common-fixed-cache-sharing")]
    common_fixed_cache_sharing: DegreeSharingStats,
    #[serde(rename = "common-reversed-cache-sharing")]
    common_reversed_cache_sharing: DegreeSharingStats,
}

impl FreshTargetRun {
    fn arms(&self) -> [(&str, &TargetArmRun); 6] {
        [
            (FRESH_ARM_NAMES[0], &self.dense),
            (FRESH_ARM_NAMES[1], &self.original),
            (FRESH_ARM_NAMES[2], &self.common_fixed_no_cache),
            (FRESH_ARM_NAMES[3], &self.common_reversed_no_cache),
            (FRESH_ARM_NAMES[4], &self.common_fixed_cache),
            (FRESH_ARM_NAMES[5], &self.common_reversed_cache),
        ]
    }

    fn sharing(&self, arm: &str) -> Option<&DegreeSharingStats> {
        match arm {
            "common-fixed-no-cache" => Some(&self.common_fixed_no_cache_sharing),
            "common-reversed-no-cache" => Some(&self.common_reversed_no_cache_sharing),
            "common-fixed-cache" => Some(&self.common_fixed_cache_sharing),
            "common-reversed-cache" => Some(&self.common_reversed_cache_sharing),
            _ => None,
        }
    }
}

fn run_fresh_target(group: &TargetGroup) -> FreshTargetRun {
    let dense = run_one_system(&group.dense, None, true, None);
    let original = run_original(group);
    let (common_fixed_no_cache, common_fixed_no_cache_sharing) =
        run_degree_preserving_config(group, &FRESH_FIXED_ORDER, false);
    let (common_reversed_no_cache, common_reversed_no_cache_sharing) =
        run_degree_preserving_config(group, &FRESH_REVERSED_ORDER, false);
    let (common_fixed_cache, common_fixed_cache_sharing) =
        run_degree_preserving_config(group, &FRESH_FIXED_ORDER, true);
    let (common_reversed_cache, common_reversed_cache_sharing) =
        run_degree_preserving_config(group, &FRESH_REVERSED_ORDER, true);
    FreshTargetRun {
        geometry: group.geometry.clone(),
        target_index: group.target_index,
        target: group.dense.system.target,
        dense,
        original,
        common_fixed_no_cache,
        common_reversed_no_cache,
        common_fixed_cache,
        common_reversed_cache,
        common_fixed_no_cache_sharing,
        common_reversed_no_cache_sharing,
        common_fixed_cache_sharing,
        common_reversed_cache_sharing,
    }
}

fn fresh_rank_report(
    run: &FreshTargetRun,
    columns: usize,
    modulus: u64,
    target_logs: &BTreeMap<Point, u64>,
) -> Result<Value, String> {
    let mut reports = BTreeMap::new();
    for (name, arm) in run.arms() {
        let relations: BTreeSet<Relation> = arm.relations.iter().cloned().collect();
        let rank = rank_and_recover(&relations, columns, modulus, target_logs)?;
        reports.insert(
            name,
            json!({"rank":rank.rank,"consistent":rank.consistent,"recovered_logs":rank.recovered_logs,"ops":rank.ops}),
        );
    }
    serde_json::to_value(reports).map_err(|e| e.to_string())
}

fn add_optional_ops(total: &mut Option<Ops>, next: &Option<Ops>) {
    if let Some(next) = next {
        total.get_or_insert_with(Ops::default).add_assign(next);
    }
}

fn merge_fresh_sharing(total: &mut DegreeSharingStats, next: &DegreeSharingStats) {
    total.common_f4_runs += next.common_f4_runs;
    total.branch_completions += next.branch_completions;
    total.common_basis_polynomials += next.common_basis_polynomials;
    total.common_max_rows = total.common_max_rows.max(next.common_max_rows);
    total.common_max_cols = total.common_max_cols.max(next.common_max_cols);
    total.common_max_degree_reached = total
        .common_max_degree_reached
        .max(next.common_max_degree_reached);
    total.secant_cache_entries += next.secant_cache_entries;
    total.secant_cache_hits += next.secant_cache_hits;
    add_optional_ops(&mut total.parse_ops, &next.parse_ops);
    add_optional_ops(
        &mut total.common_normal_form_ops,
        &next.common_normal_form_ops,
    );
    add_optional_ops(
        &mut total.branch_completion_ops,
        &next.branch_completion_ops,
    );
}

fn ops_difference(left: &Value, right: &Value) -> Value {
    json!({
        "field_adds": left["field_adds"].as_i64().unwrap_or(0) - right["field_adds"].as_i64().unwrap_or(0),
        "field_muls": left["field_muls"].as_i64().unwrap_or(0) - right["field_muls"].as_i64().unwrap_or(0),
        "field_inversions": left["field_inversions"].as_i64().unwrap_or(0) - right["field_inversions"].as_i64().unwrap_or(0),
        "hash_calls": left["hash_calls"].as_i64().unwrap_or(0) - right["hash_calls"].as_i64().unwrap_or(0),
        "primality_trial_divisions": left["primality_trial_divisions"].as_i64().unwrap_or(0) - right["primality_trial_divisions"].as_i64().unwrap_or(0),
        "group_calls": left["group_calls"].as_i64().unwrap_or(0) - right["group_calls"].as_i64().unwrap_or(0),
        "group_doublings": left["group_doublings"].as_i64().unwrap_or(0) - right["group_doublings"].as_i64().unwrap_or(0),
    })
}

fn fresh_cache_identity(
    reports: &BTreeMap<(String, String), Value>,
    geometry: &str,
    order: &str,
) -> bool {
    let no_cache = &reports[&(geometry.into(), format!("common-{order}-no-cache"))];
    let cache = &reports[&(geometry.into(), format!("common-{order}-cache"))];
    no_cache["setup_ops"] == cache["setup_ops"]
        && no_cache["solve_ops"] == cache["solve_ops"]
        && no_cache["rank_ops"] == cache["rank_ops"]
        && ops_difference(&cache["total_ops"], &no_cache["total_ops"])
            == ops_difference(&cache["witness_ops"], &no_cache["witness_ops"])
}

fn run_fresh_cell(
    spec: &Value,
    seed_spec: &Value,
    historical_slugs: &BTreeSet<String>,
) -> Result<Value, String> {
    let (groups, curve, points, setup, setup_evidence, generated_systems_sha256) =
        fresh_build_cell(spec, seed_spec, historical_slugs)?;
    let targets: BTreeSet<Point> = groups
        .iter()
        .map(|group| group.dense.system.target)
        .collect();
    let (target_logs, evaluator_fixture_ops) = evaluator_target_logs(&curve, &targets)?;
    let mut accumulators: BTreeMap<(String, String), ArmAccumulator> = BTreeMap::new();
    let mut target_records = Vec::new();
    let mut replay_records = Vec::new();
    let mut seen_geometries = BTreeSet::new();
    for group in &groups {
        let run = run_fresh_target(group);
        if seen_geometries.insert(group.geometry.clone()) {
            let replay = run_fresh_target(group);
            let rank = fresh_rank_report(
                &run,
                group.dense.system.base_x.len(),
                curve.group_order.unwrap(),
                &target_logs,
            )?;
            let replay_rank = fresh_rank_report(
                &replay,
                group.dense.system.base_x.len(),
                curve.group_order.unwrap(),
                &target_logs,
            )?;
            let fingerprint = digest(&serde_json::to_vec(&run).map_err(|e| e.to_string())?);
            replay_records.push(json!({
                "geometry": group.geometry,
                "target_index": group.target_index,
                "semantic_match": fingerprint == digest(&serde_json::to_vec(&replay).map_err(|e| e.to_string())?),
                "rank_and_recovery_match": rank == replay_rank,
                "fingerprint_sha256": fingerprint,
                "rank_and_recovery": rank,
            }));
        }
        for (arm_name, arm) in run.arms() {
            let accumulator = accumulators
                .entry((group.geometry.clone(), arm_name.into()))
                .or_insert_with(|| ArmAccumulator {
                    setup_ops: setup.get(&group.geometry).cloned().unwrap_or_default(),
                    ..ArmAccumulator::default()
                });
            accumulator.solve_ops.add_assign(&arm.solve_ops);
            accumulator.witness_ops.add_assign(&arm.witness_ops);
            accumulator.root_occurrences += arm.root_occurrences;
            accumulator.unsat_systems += arm.unsat_systems;
            accumulator.f4_runs += arm.extraction.f4_runs;
            accumulator.max_rows = accumulator.max_rows.max(arm.extraction.max_rows);
            accumulator.max_cols = accumulator.max_cols.max(arm.extraction.max_cols);
            if let Some(sharing) = run.sharing(arm_name) {
                merge_fresh_sharing(&mut accumulator.degree_sharing, sharing);
            }
            accumulator.relations.extend(arm.relations.clone());
        }
        target_records.push(run);
    }

    let mut arm_reports = BTreeMap::new();
    for ((geometry, arm_name), accumulator) in accumulators {
        let system = groups
            .iter()
            .find(|group| group.geometry == geometry)
            .map(|group| &group.dense.system)
            .ok_or_else(|| "fresh geometry lost its dense system".to_string())?;
        let sharing = accumulator.degree_sharing.clone();
        let mut report = finalize_arm(
            &geometry,
            &arm_name,
            accumulator,
            system,
            &target_logs,
            &curve,
        )?;
        if arm_name.starts_with("common-") {
            report["degree_preserving_sharing"] =
                serde_json::to_value(sharing).map_err(|e| e.to_string())?;
        }
        arm_reports.insert((geometry, arm_name), report);
    }
    let mut comparisons = Vec::new();
    for geometry in ["candidate", "low-x", "hash-x"] {
        let dense = &arm_reports[&(geometry.into(), "same-base-dense".into())];
        let original = &arm_reports[&(geometry.into(), "original-four-branch-secant".into())];
        let fixed = &arm_reports[&(geometry.into(), "common-fixed-no-cache".into())];
        let reversed = &arm_reports[&(geometry.into(), "common-reversed-no-cache".into())];
        let fixed_cache = &arm_reports[&(geometry.into(), "common-fixed-cache".into())];
        let reversed_cache = &arm_reports[&(geometry.into(), "common-reversed-cache".into())];
        let relation_sets_match = FRESH_ARM_NAMES.iter().all(|arm| {
            arm_reports[&(geometry.into(), (*arm).into())]["relation_set_sha256"]
                == dense["relation_set_sha256"]
        });
        let ordering_identity = fixed["total_ops"] == reversed["total_ops"]
            && fixed["relation_set_sha256"] == reversed["relation_set_sha256"]
            && fixed["rank"] == reversed["rank"]
            && fixed["recovered_logs"] == reversed["recovered_logs"];
        let fixed_cache_identity = fresh_cache_identity(&arm_reports, geometry, "fixed");
        let reversed_cache_identity = fresh_cache_identity(&arm_reports, geometry, "reversed");
        let order_cache_identity = fixed_cache["total_ops"] == reversed_cache["total_ops"]
            && fixed_cache["relation_set_sha256"] == reversed_cache["relation_set_sha256"];
        let ratio = |left: &Value, right: &Value| {
            let denominator = right["charged_field_ops"].as_u64().unwrap();
            (denominator != 0)
                .then(|| left["charged_field_ops"].as_u64().unwrap() as f64 / denominator as f64)
        };
        comparisons.push(json!({
            "geometry": geometry,
            "relation_sets_match": relation_sets_match,
            "ordering_identity": ordering_identity,
            "fixed_cache_identity": fixed_cache_identity,
            "reversed_cache_identity": reversed_cache_identity,
            "order_cache_identity": order_cache_identity,
            "common_minus_original_charged_field_ops": fixed["charged_field_ops"].as_i64().unwrap() - original["charged_field_ops"].as_i64().unwrap(),
            "common_over_original_charged_field_ops": ratio(fixed, original),
            "common_minus_dense_charged_field_ops": fixed["charged_field_ops"].as_i64().unwrap() - dense["charged_field_ops"].as_i64().unwrap(),
            "common_over_dense_charged_field_ops": ratio(fixed, dense),
            "common_strictly_below_original": fixed["charged_field_ops"].as_u64().unwrap() < original["charged_field_ops"].as_u64().unwrap(),
            "common_strictly_below_dense": fixed["charged_field_ops"].as_u64().unwrap() < dense["charged_field_ops"].as_u64().unwrap(),
            "cache_minus_no_cache_witness_ops": ops_difference(&fixed_cache["witness_ops"], &fixed["witness_ops"]),
            "fixed_cache_hits": fixed_cache["degree_preserving_sharing"]["secant_cache_hits"],
            "reversed_cache_hits": reversed_cache["degree_preserving_sharing"]["secant_cache_hits"],
        }));
    }
    Ok(json!({
        "cell": spec["cell"],
        "role": "fresh_independent_replicate",
        "curve": curve,
        "curve_point_count": points.len(),
        "setup_evidence": setup_evidence,
        "generated_systems_sha256": generated_systems_sha256,
        "target_count": targets.len(),
        "target_run_count": target_records.len(),
        "target_runs": target_records,
        "replay_records": replay_records,
        "evaluator_fixture_ops_uncharged": evaluator_fixture_ops,
        "arms": arm_reports.into_iter().map(|((geometry, arm), report)| (format!("{geometry}/{arm}"), report)).collect::<BTreeMap<_,_>>(),
        "comparisons": comparisons,
    }))
}

/// Execute the preregistered fresh same-arity replication and ablation.
pub fn run_fresh_protocol(
    protocol_path: &Path,
    seed_path: &Path,
    output_path: &Path,
) -> Result<Value, String> {
    let protocol_bytes = fs::read(protocol_path).map_err(|e| e.to_string())?;
    let protocol: Value = serde_json::from_slice(&protocol_bytes).map_err(|e| e.to_string())?;
    if protocol["schema"] != "lane1.split-graph-fresh-ablation-protocol/v1"
        || protocol["frozen_before_outcomes"] != true
        || protocol["scope"]["summand_count"] != 2
        || protocol["scope"]["higher_arity"] != "out_of_scope_not_attempted"
    {
        return Err("fresh protocol schema or two-summand scope mismatch".into());
    }
    let seed_bytes = fs::read(seed_path).map_err(|e| e.to_string())?;
    if digest(&seed_bytes) != protocol["sources"]["seed_manifest_sha256"] {
        return Err("fresh seed manifest digest differs from protocol".into());
    }
    let seeds: Value = serde_json::from_slice(&seed_bytes).map_err(|e| e.to_string())?;
    if seeds["study_id"] != protocol["study_id"]
        || seeds["master_seed_hex"] != "0x6d3f9a52c71e480b"
    {
        return Err("fresh seed study or master seed mismatch".into());
    }
    let lane_dir = protocol_path
        .parent()
        .ok_or_else(|| "protocol has no parent".to_string())?;
    let predictions = fs::read(lane_dir.join("PREDICTIONS.md")).map_err(|e| e.to_string())?;
    if digest(&predictions) != protocol["sources"]["predictions_sha256"] {
        return Err("fresh predictions digest differs from protocol".into());
    }
    let cells = protocol["cells"]
        .as_array()
        .ok_or_else(|| "fresh protocol lacks cells".to_string())?;
    let seed_cells = seeds["cells"]
        .as_array()
        .ok_or_else(|| "fresh seed manifest lacks cells".to_string())?;
    if cells.len() != 3 || seed_cells.len() != cells.len() {
        return Err("fresh replication requires exactly three paired seed cells".into());
    }
    let historical_slugs: BTreeSet<String> = protocol["sources"]["historical_curve_slugs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|slug| slug.as_str().map(str::to_string))
        .collect();
    if historical_slugs.len() != 4 {
        return Err("fresh protocol lacks the four historical curve exclusions".into());
    }
    if cells
        .iter()
        .filter_map(|cell| cell["cell"].as_str())
        .collect::<BTreeSet<_>>()
        .len()
        != cells.len()
    {
        return Err("fresh cell IDs are missing or duplicated".into());
    }
    if output_path.exists() {
        return Err(format!(
            "refuse output overwrite: {}",
            output_path.display()
        ));
    }
    let ids: Vec<&str> = cells
        .iter()
        .filter_map(|cell| cell["cell"].as_str())
        .collect();
    let mut report = json!({
        "schema": "lane1.split-graph-fresh-ablation-results/v1",
        "study_id": protocol["study_id"],
        "protocol_sha256": digest(&protocol_bytes),
        "seed_manifest_sha256": digest(&seed_bytes),
        "predictions_sha256": protocol["sources"]["predictions_sha256"],
        "summand_count": 2,
        "higher_arity": "out_of_scope_not_attempted",
        "coordinate_cube_enumeration": false,
        "pair_table_recovery": false,
        "degree_preserving_sign_products_formed": false,
        "cells": [],
        "summary": {
            "execution_status": "running",
            "completed_cell_count": 0,
            "unattempted_cells": ids.clone(),
            "timing_qualification": "L0_non_isolated_CPU_diagnostic_only_no_wall_time_claim",
            "new_pcc_claim": false
        }
    });
    write_receipt(output_path, &report, true)?;
    let mut cell_reports = Vec::new();
    for (cell, seed) in cells.iter().zip(seed_cells.iter()) {
        let cell_id = cell["cell"].as_str().unwrap_or("unknown");
        eprintln!("split-graph-fresh: starting {cell_id}");
        let outcome = match run_fresh_cell(cell, seed, &historical_slugs) {
            Ok(report) => report,
            Err(error) => json!({
                "cell": cell["cell"], "status": "cell_error", "error": error,
                "target_runs": [], "replay_records": [], "arms": {}, "comparisons": []
            }),
        };
        cell_reports.push(outcome);
        report["cells"] = serde_json::to_value(&cell_reports).map_err(|e| e.to_string())?;
        report["summary"]["completed_cell_count"] = json!(cell_reports.len());
        report["summary"]["unattempted_cells"] =
            json!(ids.iter().skip(cell_reports.len()).collect::<Vec<_>>());
        write_receipt(output_path, &report, false)?;
        eprintln!("split-graph-fresh: finished {cell_id}");
    }
    let all_cells_executed = cell_reports
        .iter()
        .all(|cell| cell["status"] != "cell_error");
    let all_target_runs_complete = all_cells_executed
        && cell_reports.iter().all(|cell| {
            cell["target_runs"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|target| {
                    FRESH_ARM_NAMES.iter().all(|arm| {
                        matches!(
                            target[*arm]["status"].as_str(),
                            Some("complete" | "complete_unsat")
                        )
                    })
                })
        });
    let all_replays_match = all_cells_executed
        && cell_reports.iter().all(|cell| {
            cell["replay_records"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|replay| {
                    replay["semantic_match"] == true && replay["rank_and_recovery_match"] == true
                })
        });
    let all_relation_sets_match = all_cells_executed
        && cell_reports.iter().all(|cell| {
            cell["comparisons"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|comparison| comparison["relation_sets_match"] == true)
        });
    let all_scalar_replays_pass = all_cells_executed
        && cell_reports.iter().all(|cell| {
            cell["arms"]
                .as_object()
                .into_iter()
                .flatten()
                .all(|(_, arm)| arm["scalar_replay_passed"] == true)
        });
    let all_ablation_identities = all_cells_executed
        && cell_reports.iter().all(|cell| {
            cell["comparisons"]
                .as_array()
                .into_iter()
                .flatten()
                .all(|comparison| {
                    comparison["ordering_identity"] == true
                        && comparison["fixed_cache_identity"] == true
                        && comparison["reversed_cache_identity"] == true
                        && comparison["order_cache_identity"] == true
                })
        });
    let all_correctness = all_target_runs_complete
        && all_replays_match
        && all_relation_sets_match
        && all_scalar_replays_pass
        && all_ablation_identities;
    let target_run_count: usize = cell_reports
        .iter()
        .map(|cell| cell["target_run_count"].as_u64().unwrap_or(0) as usize)
        .sum();
    let fresh_candidate_below_dense: Vec<bool> = cell_reports
        .iter()
        .filter(|cell| cell["status"] != "cell_error")
        .map(|cell| {
            cell["comparisons"]
                .as_array()
                .into_iter()
                .flatten()
                .find(|comparison| comparison["geometry"] == "candidate")
                .is_some_and(|comparison| comparison["common_strictly_below_dense"] == true)
        })
        .collect();
    report["summary"] = json!({
        "execution_status": if all_cells_executed { "completed" } else { "incomplete" },
        "completed_cell_count": cell_reports.len(),
        "target_run_count": target_run_count,
        "unattempted_cells": [],
        "all_cells_executed": all_cells_executed,
        "all_target_runs_complete": all_target_runs_complete,
        "all_semantic_replays_match": all_replays_match,
        "all_relation_sets_match": all_relation_sets_match,
        "all_scalar_replays_pass": all_scalar_replays_pass,
        "all_ablation_identities_pass": all_ablation_identities,
        "all_correctness_checks_pass": all_correctness,
        "fresh_candidate_below_dense_by_cell": fresh_candidate_below_dense,
        "overall_verdict": if all_correctness { "fresh_same_arity_replication_correct" } else { "invalid_or_incomplete" },
        "timing_qualification": "L0_non_isolated_CPU_diagnostic_only_no_wall_time_claim",
        "new_pcc_claim": false
    });
    write_receipt(output_path, &report, false)?;
    Ok(report)
}

/// CLI wrapper for the fresh replication; all mathematical execution stays in Rust.
pub fn run_fresh_from_paths(
    protocol: PathBuf,
    seeds: PathBuf,
    output: PathBuf,
) -> Result<Value, String> {
    let report = run_fresh_protocol(&protocol, &seeds, &output)?;
    Ok(json!({
        "schema_version": 1,
        "operation": "split-graph-fresh",
        "status": if report["summary"]["execution_status"] == "completed" { "complete" } else { "error" },
        "scope": "fresh two-summand public toy exact operation-count replication and ablation; no timing or higher-arity claim",
        "output": output,
        "summary": report["summary"],
        "protocol_sha256": report["protocol_sha256"],
        "seed_manifest_sha256": report["seed_manifest_sha256"]
    }))
}

/// CLI wrapper that keeps all mathematical execution in the Rust suite.
pub fn run_from_paths(
    run_root: PathBuf,
    protocol: PathBuf,
    seeds: PathBuf,
    output: PathBuf,
) -> Result<Value, String> {
    let report = run_protocol(&run_root, &protocol, &seeds, &output)?;
    Ok(json!({
        "schema_version": 1,
        "operation": "split-graph",
        "status": if report["summary"]["execution_status"] == "completed" { "complete" } else { "error" },
        "scope": "two-summand public toy exact operation-count discriminator; no timing or higher-arity claim",
        "output": output,
        "summary": report["summary"],
        "protocol_sha256": report["protocol_sha256"],
        "input_manifest_sha256": report["input_manifest_sha256"]
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coefficients(roots: &[u64], p: u64) -> Vec<u64> {
        let mut field = CounterField::new(p);
        membership(&mut field, roots)
    }

    fn witness_system() -> System {
        System {
            id: "mutation".into(),
            p: 17,
            variables: vec!["x".into(), "z".into(), "m".into()],
            polynomials: vec![],
            curve: CurveRecord {
                p: 17,
                a: 2,
                b: 2,
                group_order: Some(19),
                generator: Some([5, 1]),
            },
            target: [10, 6],
            base_x: vec![5, 6, 10, 16],
            base_points: vec![
                [5, 1],
                [5, 16],
                [6, 3],
                [6, 14],
                [10, 6],
                [10, 11],
                [16, 4],
                [16, 13],
            ],
            arm: "candidate-secant".into(),
            control_name: None,
            signs: Some([1, 1]),
            expected_roots: None,
            h_low_to_high: Some(vec![9, 9, 4]),
            target_index: Some(0),
        }
    }

    fn actual_secant_fixture(signs: [i8; 2]) -> System {
        let polynomial = |terms: &[([u32; 3], u64)]| {
            terms
                .iter()
                .map(|(exponents, coefficient)| Term {
                    exponents: exponents.to_vec(),
                    coefficient: *coefficient,
                })
                .collect::<Vec<_>>()
        };
        let signed = |plus: u64, minus: u64, sign: i8| if sign == 1 { plus } else { minus };
        let mut system = witness_system();
        system.id = format!("actual-secant-{signs:?}");
        system.target = [0, 6];
        system.signs = Some(signs);
        system.polynomials = vec![
            polynomial(&[([0, 0, 2], 1), ([0, 1, 0], 16), ([1, 0, 0], 16)]),
            polynomial(&[([0, 0, 0], 15), ([0, 0, 1], 5), ([1, 1, 0], 1)]),
            polynomial(&[
                ([0, 0, 0], signed(15, 14, signs[0])),
                ([1, 0, 0], signed(9, 8, signs[0])),
                ([1, 0, 1], 16),
                ([2, 0, 0], signed(4, 13, signs[0])),
            ]),
            polynomial(&[
                ([0, 0, 0], signed(15, 14, signs[1])),
                ([0, 1, 0], signed(9, 8, signs[1])),
                ([0, 1, 1], 16),
                ([0, 2, 0], signed(4, 13, signs[1])),
            ]),
        ];
        system
    }

    #[test]
    fn univariate_roots_use_factors_not_field_scans() {
        let f = coefficients(&[0, 1, 4, 9, 16], 17);
        assert_eq!(rational_roots(&f, 17).unwrap(), vec![0, 1, 4, 9, 16]);
        let no_rational = vec![3, 0, 1];
        assert!(rational_roots(&no_rational, 17).unwrap().is_empty());
    }

    #[test]
    fn triangular_saved_basis_recovers_both_roots() {
        let ((basis, _), _) = with_field_op_counting(|| {
            (
                vec![
                    normalise(&[(vec![2, 0], 1), (vec![0, 0], 16)], 17, Ordering::Grevlex),
                    normalise(&[(vec![0, 1], 1), (vec![1, 0], 16)], 17, Ordering::Grevlex),
                ],
                (),
            )
        });
        let (variable, quotient) = linear_elimination(&basis, 2, 17).unwrap();
        assert_eq!(variable, 0);
        assert_eq!(quotient, normalise(&[(vec![1], 1)], 17, Ordering::Grevlex));
        let reduced = substitute_linear(&basis, variable, &quotient, 17);
        assert_eq!(
            reduced,
            vec![normalise(
                &[(vec![2], 1), (vec![0], 16)],
                17,
                Ordering::Grevlex,
            )]
        );
        let (extraction, _, _) = extract_saved_basis(&basis, 2, 17);
        assert_eq!(
            extraction,
            Extraction::Complete(BTreeSet::from([vec![1, 1], vec![16, 16]]))
        );
    }

    #[test]
    fn linear_elimination_recovers_a_saved_drl_triangle_without_assignment_search() {
        let p = 127;
        let basis = vec![
            normalise(
                &[
                    (vec![1, 0, 0], 1),
                    (vec![0, 1, 0], 65),
                    (vec![0, 0, 1], 107),
                    (vec![0, 0, 0], 65),
                ],
                p,
                Ordering::Grevlex,
            ),
            normalise(
                &[
                    (vec![0, 0, 2], 1),
                    (vec![0, 1, 0], 64),
                    (vec![0, 0, 1], 107),
                    (vec![0, 0, 0], 125),
                ],
                p,
                Ordering::Grevlex,
            ),
            normalise(
                &[
                    (vec![0, 1, 1], 1),
                    (vec![0, 1, 0], 114),
                    (vec![0, 0, 1], 76),
                    (vec![0, 0, 0], 19),
                ],
                p,
                Ordering::Grevlex,
            ),
            normalise(
                &[
                    (vec![0, 2, 0], 1),
                    (vec![0, 1, 0], 17),
                    (vec![0, 0, 1], 18),
                    (vec![0, 0, 0], 89),
                ],
                p,
                Ordering::Grevlex,
            ),
        ];
        let mut expected = BTreeSet::new();
        for z in 0..p {
            for m in 0..p {
                let x = (p - ((65 * z + 107 * m + 65) % p)) % p;
                if basis.iter().all(|f| eval(f, &[x, z, m], p) == 0) {
                    expected.insert(vec![x, z, m]);
                }
            }
        }
        let (variable, quotient) = linear_elimination(&basis, 3, p).unwrap();
        assert_eq!(variable, 0);
        let reduced = substitute_linear(&basis, variable, &quotient, p);
        for root in &expected {
            assert!(
                reduced.iter().all(|f| eval(f, &root[1..], p) == 0),
                "substitution lost root {root:?}; quotient {quotient:?}; reduced {reduced:?}"
            );
        }
        let (extraction, stats, _) = extract_saved_basis(&basis, 3, p);
        assert_eq!(extraction, Extraction::Complete(expected));
        assert!(stats.linear_eliminations >= 1);
    }

    #[test]
    fn fglm_projection_handles_repeated_coordinate_values() {
        let basis = vec![
            normalise(&[(vec![2, 0], 1), (vec![0, 0], 16)], 17, Ordering::Grevlex),
            normalise(&[(vec![0, 2], 1), (vec![0, 0], 16)], 17, Ordering::Grevlex),
        ];
        let (roots, dimension) = fglm_projection_roots(&basis, 2, 17).unwrap();
        assert_eq!(dimension, 4);
        assert_eq!(roots, vec![1, 16]);
    }

    #[test]
    fn missing_univariate_is_not_a_coordinate_fallback() {
        let basis = vec![normalise(
            &[(vec![1, 1], 1), (vec![0, 0], 1)],
            17,
            Ordering::Grevlex,
        )];
        let (extraction, _, _) = extract_saved_basis(&basis, 2, 17);
        assert!(matches!(extraction, Extraction::Undetermined(_)));
    }

    #[test]
    fn shared_product_has_all_four_sign_branches() {
        let p = 17;
        let (((branches, polys), _), _) = with_field_op_counting(|| {
            let branches: Vec<Poly> = [1, 16]
                .into_iter()
                .map(|sign| {
                    normalise(
                        &[
                            (vec![1, 0, 0], 4 * sign % p),
                            (vec![0, 0, 1], 16),
                            (vec![0, 0, 0], 3),
                        ],
                        p,
                        Ordering::Grevlex,
                    )
                })
                .collect();
            let product = multiply_poly(&branches[0], &branches[1], p);
            ((branches, product), ())
        });
        for x in 0..p {
            for m in 0..p {
                let in_union = branches
                    .iter()
                    .any(|branch| eval(branch, &[x, 0, m], p) == 0);
                assert_eq!(eval(&polys, &[x, 0, m], p) == 0, in_union);
            }
        }
    }

    #[test]
    fn shared_arm_uses_minus_minus_for_both_coordinates() {
        fn fixture(signs: [i8; 2]) -> System {
            let signed = |coefficient: u64, sign: i8| {
                if sign == 1 {
                    coefficient
                } else {
                    17 - coefficient
                }
            };
            let polynomial = |terms: &[([u32; 3], u64)]| {
                terms
                    .iter()
                    .map(|(exponents, coefficient)| Term {
                        exponents: exponents.to_vec(),
                        coefficient: *coefficient,
                    })
                    .collect::<Vec<_>>()
            };
            System {
                id: format!("signs-{signs:?}"),
                p: 17,
                variables: vec!["x".into(), "z".into(), "m".into()],
                polynomials: vec![
                    vec![],
                    vec![],
                    polynomial(&[
                        ([1, 0, 0], signed(4, signs[0])),
                        ([0, 0, 1], 16),
                        ([0, 0, 0], 3),
                    ]),
                    polynomial(&[
                        ([0, 1, 0], signed(5, signs[1])),
                        ([0, 0, 1], 2),
                        ([0, 0, 0], 1),
                    ]),
                ],
                curve: CurveRecord {
                    p: 17,
                    a: 2,
                    b: 2,
                    group_order: Some(19),
                    generator: Some([5, 1]),
                },
                target: [10, 6],
                base_x: vec![5],
                base_points: vec![[5, 1], [5, 16]],
                arm: "candidate-secant".into(),
                control_name: None,
                signs: Some(signs),
                expected_roots: None,
                h_low_to_high: Some(vec![9, 9, 4]),
                target_index: Some(0),
            }
        }
        let plus = fixture([1, 1]);
        let minus = fixture([-1, -1]);
        let (shared, _) = with_field_op_counting(|| shared_polynomials(&plus, &minus));
        let shared = shared.unwrap();
        let branches: Vec<Vec<Poly>> = SIGN_BRANCHES
            .iter()
            .map(|signs| parse_saved_polynomials(&fixture(*signs)).unwrap())
            .collect();
        for x in 0..17 {
            for z in 0..17 {
                for m in 0..17 {
                    let x_union = branches
                        .iter()
                        .any(|branch| eval(&branch[2], &[x, z, m], 17) == 0);
                    let z_union = branches
                        .iter()
                        .any(|branch| eval(&branch[3], &[x, z, m], 17) == 0);
                    assert_eq!(eval(&shared[2], &[x, z, m], 17) == 0, x_union);
                    assert_eq!(eval(&shared[3], &[x, z, m], 17) == 0, z_union);
                }
            }
        }
    }

    #[test]
    fn degree_preserving_completion_matches_original_without_sign_products() {
        let branches: [ExpectedSystem; 4] = SIGN_BRANCHES.map(|signs| {
            let system = actual_secant_fixture(signs);
            let (extraction, _, _) = solve_system(&system, None);
            let expected = match extraction {
                Extraction::Complete(roots) => roots,
                Extraction::Inconsistent => Roots::new(),
                other => panic!("original fixture failed: {other:?}"),
            };
            ExpectedSystem { system, expected }
        });
        let group = TargetGroup {
            geometry: "candidate".into(),
            target_index: 0,
            dense: branches[0].clone(),
            branches,
        };
        let original = run_original(&group);
        let (shared, stats) = run_degree_preserving(&group);
        assert_eq!(shared.status, original.status);
        assert_eq!(shared.roots, original.roots);
        assert_eq!(
            shared.relations.iter().cloned().collect::<BTreeSet<_>>(),
            original.relations.iter().cloned().collect::<BTreeSet<_>>()
        );
        assert_eq!(stats.common_f4_runs, 1);
        assert_eq!(stats.branch_completions, 4);
        assert_eq!(
            stats.secant_cache_entries + stats.secant_cache_hits,
            shared.root_occurrences
        );

        let mut mutated = group.clone();
        mutated.branches[1].system.polynomials[0].push(Term {
            exponents: vec![0, 0, 0],
            coefficient: 1,
        });
        let (invalid, _) = run_degree_preserving(&mutated);
        assert_eq!(invalid.status, "branch_incomplete");
        assert!(invalid.error.unwrap().contains("identical g1,g2"));
    }

    #[test]
    fn secant_cache_reuses_a_checked_full_root() {
        let system = witness_system();
        let roots = BTreeSet::from([vec![5, 6, 2]]);
        let mut cache = SecantCache::default();
        let (first, first_ops) =
            relations_for_cached_secant_roots(&system, &roots, Some([1, 1]), &mut cache).unwrap();
        let (second, second_ops) =
            relations_for_cached_secant_roots(&system, &roots, Some([-1, -1]), &mut cache).unwrap();
        assert_ne!(first_ops, Ops::default());
        assert_eq!(second_ops, Ops::default());
        assert_eq!(cache.hits, 1);
        assert_eq!(cache.relations.len(), 1);
        assert_eq!(first[0].p, second[0].p);
        assert_eq!(first[0].q, second[0].q);
        assert_eq!(second[0].branch, Some([-1, -1]));
    }

    #[test]
    fn historical_interpolation_and_group_parity() {
        let mut field = CounterField::new(17);
        let h = interpolate(&mut field, &[[5, 1], [6, 3], [10, 6]]).unwrap();
        assert_eq!(h, vec![9, 9, 4]);
        let curve = CurveRecord {
            p: 17,
            a: 2,
            b: 2,
            group_order: Some(19),
            generator: Some([5, 1]),
        };
        assert_eq!(
            point_add(&mut field, &curve, Some([5, 1]), Some([6, 3])),
            Some([10, 6])
        );
        assert_eq!(rhs(&mut field, 2, 2, 5), 1);
    }

    #[test]
    fn rank_recovery_matches_public_generator_logs() {
        let curve = CurveRecord {
            p: 17,
            a: 2,
            b: 2,
            group_order: Some(19),
            generator: Some([5, 1]),
        };
        let base_points = vec![
            [5, 1],
            [5, 16],
            [6, 3],
            [6, 14],
            [10, 6],
            [10, 11],
            [16, 4],
            [16, 13],
        ];
        let mut relations = BTreeSet::new();
        let mut targets = BTreeSet::new();
        let mut field = CounterField::new(17);
        for p in &base_points {
            for q in &base_points {
                if let Some(target) = point_add(&mut field, &curve, Some(*p), Some(*q)) {
                    targets.insert(target);
                    let system = System {
                        id: "rank-fixture".into(),
                        p: 17,
                        variables: vec!["x".into(), "z".into(), "m".into()],
                        polynomials: vec![],
                        curve: curve.clone(),
                        target,
                        base_x: vec![5, 6, 10, 16],
                        base_points: base_points.clone(),
                        arm: "candidate-secant".into(),
                        control_name: None,
                        signs: Some([1, 1]),
                        expected_roots: None,
                        h_low_to_high: Some(vec![9, 9, 4]),
                        target_index: Some(0),
                    };
                    let (numerator, denominator) = if p[0] == q[0] {
                        let xx = field.mul(p[0], p[0]);
                        let triple = field.mul(3, xx);
                        (field.add(triple, 2), field.mul(2, p[1]))
                    } else {
                        (field.sub(q[1], p[1]), field.sub(q[0], p[0]))
                    };
                    let inverse = field.inv(denominator);
                    let slope = field.mul(numerator, inverse);
                    let relation = relation_from_secant_root(
                        &mut field,
                        &system,
                        &[p[0], q[0], slope],
                        Some([1, 1]),
                    )
                    .unwrap();
                    relations.insert(relation);
                }
            }
        }
        let (target_logs, _) = evaluator_target_logs(&curve, &targets).unwrap();
        let rank = rank_and_recover(&relations, 4, 19, &target_logs).unwrap();
        assert_eq!(rank.rank, 4);
        assert_eq!(
            rank.recovered_logs,
            Some(BTreeMap::from([(0, 1), (1, 2), (2, 3), (3, 13)]))
        );
        for target in targets {
            let subset: BTreeSet<Relation> = relations
                .iter()
                .filter(|relation| relation.target == target)
                .cloned()
                .collect();
            rank_and_recover(&subset, 4, 19, &target_logs).unwrap();
        }
    }

    #[test]
    fn mutation_control_fails_group_witness_verification() {
        let system = witness_system();
        let mut field = CounterField::new(17);
        assert!(relation_from_secant_root(&mut field, &system, &[5, 6, 2], Some([1, 1])).is_ok());
        assert!(relation_from_secant_root(&mut field, &system, &[5, 6, 3], Some([1, 1])).is_err());
    }

    #[test]
    fn fresh_seed_vectors_match_the_frozen_manifest() {
        for (p, d, expected) in [
            (131, 3, 0x627d95d5a3245177),
            (137, 4, 0xc0e947e5eb65e95c),
            (149, 3, 0x103c624d0c10e969),
        ] {
            let hash = hash_words(
                "prime-split-graph-fresh/v1/cell-seed",
                &[0x6d3f9a52c71e480b, p, d as u64],
            );
            assert_eq!(fresh_word(&hash), expected);
        }
    }

    #[test]
    fn fresh_polynomial_builder_matches_known_secant_root() {
        let system = actual_secant_fixture([1, 1]);
        let mut field = CounterField::new(17);
        let member = membership(&mut field, &system.base_x);
        let generated = fresh_secant_polynomials(
            &system.curve,
            system.h().unwrap(),
            &member,
            system.target,
            [1, 1],
            true,
        );
        let generated = generated
            .iter()
            .map(|terms| terms_to_poly(terms, 3, 17).unwrap())
            .collect::<Vec<_>>();
        let saved = parse_saved_polynomials(&system).unwrap();
        assert_eq!(generated, saved);
        if let Extraction::Complete(roots) = solve_system(&system, None).0 {
            for root in roots {
                for polynomial in &generated {
                    assert_eq!(eval(polynomial, &root, 17), 0);
                }
            }
        }
    }

    #[test]
    fn degree_ablation_separates_order_cache_and_stage_counters() {
        let branches: [ExpectedSystem; 4] = SIGN_BRANCHES.map(|signs| {
            let system = actual_secant_fixture(signs);
            let expected = match solve_system(&system, None).0 {
                Extraction::Complete(roots) => roots,
                Extraction::Inconsistent => Roots::new(),
                other => panic!("original fixture failed: {other:?}"),
            };
            ExpectedSystem { system, expected }
        });
        let group = TargetGroup {
            geometry: "candidate".into(),
            target_index: 0,
            dense: branches[0].clone(),
            branches,
        };
        let (fixed, fixed_stats) = run_degree_preserving_config(&group, &FRESH_FIXED_ORDER, false);
        let (reversed, reversed_stats) =
            run_degree_preserving_config(&group, &FRESH_REVERSED_ORDER, false);
        let (cached, cached_stats) = run_degree_preserving_config(&group, &FRESH_FIXED_ORDER, true);
        let (reversed_cached, reversed_cached_stats) =
            run_degree_preserving_config(&group, &FRESH_REVERSED_ORDER, true);
        assert_eq!(fixed.solve_ops, reversed.solve_ops);
        assert_eq!(fixed.witness_ops, reversed.witness_ops);
        assert_eq!(fixed.roots, reversed.roots);
        assert_eq!(fixed_stats.secant_cache_hits, 0);
        assert_eq!(reversed_stats.secant_cache_hits, 0);
        assert_eq!(cached.solve_ops, fixed.solve_ops);
        if cached_stats.secant_cache_hits == 0 {
            assert_eq!(cached.witness_ops, fixed.witness_ops);
        } else {
            assert!(cached.witness_ops.charged_field_ops() < fixed.witness_ops.charged_field_ops());
        }
        assert_eq!(reversed_cached.solve_ops, cached.solve_ops);
        assert_eq!(reversed_cached.witness_ops, cached.witness_ops);
        assert_eq!(
            reversed_cached_stats.secant_cache_hits,
            cached_stats.secant_cache_hits
        );
        for (run, stats) in [
            (&fixed, &fixed_stats),
            (&reversed, &reversed_stats),
            (&cached, &cached_stats),
            (&reversed_cached, &reversed_cached_stats),
        ] {
            let decomposed = stats
                .parse_ops
                .clone()
                .unwrap()
                .added(stats.common_normal_form_ops.as_ref().unwrap())
                .added(stats.branch_completion_ops.as_ref().unwrap());
            assert_eq!(run.solve_ops, decomposed);
        }
    }
}
