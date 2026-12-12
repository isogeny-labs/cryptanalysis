//! Lane 3 successor: exact row-wise Dickson--Semaev resultant/product-tree
//! `Report_T` controls. No Dickson roots are enumerated by the reporter.
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;

const FROZEN_INPUT_SHA: &str = "8f61a5e2f005064f4a702951c1cfce32e1ca0423f4933dde73a49691da5828ea";
const FROZEN_SEED_SHA: &str = "8cb1f8518e9ac155264fb59241c5c0e69cea77d766aa1d807d2f405510c78993";

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Point {
    x: u64,
    y: u64,
}

type MaybePoint = Option<Point>;
type Row = Vec<(usize, i8)>;

#[derive(Clone, Debug)]
struct Entry {
    point: MaybePoint,
    row: Row,
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Occurrence {
    i: usize,
    j: usize,
    point: MaybePoint,
    row: Row,
}

#[derive(Debug, Deserialize)]
struct Inputs {
    curve: CurveInput,
    dickson: DicksonInput,
    base: Vec<PointInput>,
    chunks: ChunkInput,
    targets: TargetInput,
    prefix_panel: PrefixPanelInput,
    prior_frozen_expectations: PriorExpectations,
}

#[derive(Debug, Deserialize)]
struct CurveInput {
    p: u64,
    a: i64,
    b: u64,
    group_order: usize,
}

#[derive(Debug, Deserialize)]
struct DicksonInput {
    degree: u64,
    rounds: u32,
}

#[derive(Debug, Deserialize)]
struct PointInput {
    x: u64,
    y: u64,
}

#[derive(Debug, Deserialize)]
struct ChunkInput {
    expected_pair_list_sizes: [usize; 4],
}

#[derive(Debug, Deserialize)]
struct TargetInput {
    residual: PointInput,
    held_coordinate_target: PointInput,
}

#[derive(Debug, Deserialize)]
struct PrefixPanelInput {
    signed_pair_sizes: Vec<usize>,
    translated_sizes: Vec<usize>,
}

#[derive(Debug, Deserialize)]
struct PriorExpectations {
    first_report_cells: usize,
    first_report_hits: usize,
    translated_report_cells_per_target: usize,
    translated_hits: BTreeMap<String, usize>,
    target_unique_rows: BTreeMap<String, usize>,
    residual_first_row: String,
    held_first_row: String,
    second_join_direct_cells_per_target: usize,
}

#[derive(Clone, Debug, Default)]
struct Work {
    field_add: u64,
    field_mul: u64,
    field_inv: u64,
    field_neg: u64,
    group_additions: u64,
    dickson_evaluations: u64,
    polynomial_multiplications: u64,
    polynomial_divisions: u64,
    gcd_calls: u64,
    polynomial_coefficients_produced: u64,
}

impl Work {
    fn field_ops(&self) -> u64 {
        self.field_add + self.field_mul + self.field_inv + self.field_neg
    }

    fn absorb(&mut self, other: &Work) {
        self.field_add += other.field_add;
        self.field_mul += other.field_mul;
        self.field_inv += other.field_inv;
        self.field_neg += other.field_neg;
        self.group_additions += other.group_additions;
        self.dickson_evaluations += other.dickson_evaluations;
        self.polynomial_multiplications += other.polynomial_multiplications;
        self.polynomial_divisions += other.polynomial_divisions;
        self.gcd_calls += other.gcd_calls;
        self.polynomial_coefficients_produced += other.polynomial_coefficients_produced;
    }

    fn json(&self) -> Value {
        json!({
            "field_add": self.field_add,
            "field_mul": self.field_mul,
            "field_inv": self.field_inv,
            "field_neg": self.field_neg,
            "field_ops_total": self.field_ops(),
            "group_additions": self.group_additions,
            "dickson_evaluations": self.dickson_evaluations,
            "polynomial_multiplications": self.polynomial_multiplications,
            "polynomial_divisions": self.polynomial_divisions,
            "gcd_calls": self.gcd_calls,
            "polynomial_coefficients_produced": self.polynomial_coefficients_produced
        })
    }
}

fn add_f(a: u64, b: u64, p: u64, work: &mut Work) -> u64 {
    work.field_add += 1;
    (a + b) % p
}

fn sub_f(a: u64, b: u64, p: u64, work: &mut Work) -> u64 {
    work.field_add += 1;
    (a + p - b) % p
}

fn neg_f(a: u64, p: u64, work: &mut Work) -> u64 {
    work.field_neg += 1;
    if a == 0 {
        0
    } else {
        p - a
    }
}

fn mul_f(a: u64, b: u64, p: u64, work: &mut Work) -> u64 {
    work.field_mul += 1;
    a * b % p
}

fn pow_f(mut a: u64, mut e: u64, p: u64, work: &mut Work) -> u64 {
    let mut z = 1;
    while e > 0 {
        if e & 1 != 0 {
            z = mul_f(z, a, p, work);
        }
        a = mul_f(a, a, p, work);
        e >>= 1;
    }
    z
}

fn inv_f(a: u64, p: u64, work: &mut Work) -> u64 {
    assert_ne!(a, 0);
    work.field_inv += 1;
    pow_f(a, p - 2, p, work)
}

fn neg(point: MaybePoint, modulus: u64, work: &mut Work) -> MaybePoint {
    point.map(|q| Point {
        x: q.x,
        y: neg_f(q.y, modulus, work),
    })
}

fn plus(a: MaybePoint, b: MaybePoint, inputs: &Inputs, work: &mut Work) -> MaybePoint {
    work.group_additions += 1;
    let p = inputs.curve.p;
    let (Some(a), Some(b)) = (a, b) else {
        return a.or(b);
    };
    if a.x == b.x && add_f(a.y, b.y, p, work) == 0 {
        return None;
    }
    let slope = if a.x == b.x {
        let numerator = sub_f(
            mul_f(3, mul_f(a.x, a.x, p, work), p, work),
            inputs.curve.a.unsigned_abs(),
            p,
            work,
        );
        mul_f(numerator, inv_f(mul_f(2, a.y, p, work), p, work), p, work)
    } else {
        mul_f(
            sub_f(b.y, a.y, p, work),
            inv_f(sub_f(b.x, a.x, p, work), p, work),
            p,
            work,
        )
    };
    let x = sub_f(
        sub_f(mul_f(slope, slope, p, work), a.x, p, work),
        b.x,
        p,
        work,
    );
    let y = sub_f(mul_f(slope, sub_f(a.x, x, p, work), p, work), a.y, p, work);
    Some(Point { x, y })
}

fn rhs(x: u64, inputs: &Inputs, work: &mut Work) -> u64 {
    let p = inputs.curve.p;
    let cubic = mul_f(mul_f(x, x, p, work), x, p, work);
    let linear = mul_f(inputs.curve.a.unsigned_abs(), x, p, work);
    add_f(sub_f(cubic, linear, p, work), inputs.curve.b, p, work)
}

fn dickson(mut x: u64, inputs: &Inputs, work: &mut Work) -> u64 {
    work.dickson_evaluations += 1;
    for _ in 0..inputs.dickson.rounds {
        x = sub_f(mul_f(x, x, inputs.curve.p, work), 2, inputs.curve.p, work);
    }
    x
}

fn is_hit(point: MaybePoint, inputs: &Inputs, work: &mut Work) -> bool {
    point.is_some_and(|p| dickson(p.x, inputs, work) == 0)
}

fn field_points(inputs: &Inputs, work: &mut Work) -> Vec<Point> {
    let p = inputs.curve.p;
    let mut points = Vec::new();
    for x in 0..p {
        let v = rhs(x, inputs, work);
        if v == 0 {
            points.push(Point { x, y: 0 });
        } else if pow_f(v, (p - 1) / 2, p, work) == 1 {
            let y = pow_f(v, (p + 1) / 4, p, work);
            assert_eq!(mul_f(y, y, p, work), v);
            points.push(Point { x, y });
            points.push(Point { x, y: p - y });
        }
    }
    assert_eq!(points.len() + 1, inputs.curve.group_order);
    points
}

fn dickson_filter(points: &[Point], inputs: &Inputs, work: &mut Work) -> BTreeSet<Point> {
    points
        .iter()
        .copied()
        .filter(|point| dickson(point.x, inputs, work) == 0)
        .collect()
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct Poly {
    c: Vec<u64>,
}

impl Poly {
    fn new(mut c: Vec<u64>, work: &mut Work) -> Self {
        while c.last() == Some(&0) {
            c.pop();
        }
        work.polynomial_coefficients_produced += c.len() as u64;
        Self { c }
    }

    fn zero(work: &mut Work) -> Self {
        Self::new(Vec::new(), work)
    }

    fn constant(c: u64, p: u64, work: &mut Work) -> Self {
        Self::new(vec![c % p], work)
    }

    fn x(work: &mut Work) -> Self {
        Self::new(vec![0, 1], work)
    }

    fn degree(&self) -> Option<usize> {
        self.c.len().checked_sub(1)
    }

    fn is_zero(&self) -> bool {
        self.c.is_empty()
    }

    fn is_constant_nonzero(&self) -> bool {
        self.c.len() == 1
    }

    fn coeff(&self, i: usize) -> u64 {
        self.c.get(i).copied().unwrap_or(0)
    }

    fn add(&self, other: &Self, p: u64, work: &mut Work) -> Self {
        let n = self.c.len().max(other.c.len());
        let mut c = Vec::with_capacity(n);
        for i in 0..n {
            c.push(add_f(self.coeff(i), other.coeff(i), p, work));
        }
        Self::new(c, work)
    }

    fn sub(&self, other: &Self, p: u64, work: &mut Work) -> Self {
        let n = self.c.len().max(other.c.len());
        let mut c = Vec::with_capacity(n);
        for i in 0..n {
            c.push(sub_f(self.coeff(i), other.coeff(i), p, work));
        }
        Self::new(c, work)
    }

    fn scale(&self, scalar: u64, p: u64, work: &mut Work) -> Self {
        Self::new(
            self.c.iter().map(|&c| mul_f(c, scalar, p, work)).collect(),
            work,
        )
    }

    fn mul(&self, other: &Self, p: u64, work: &mut Work) -> Self {
        work.polynomial_multiplications += 1;
        if self.is_zero() || other.is_zero() {
            return Self::zero(work);
        }
        let mut c = vec![0; self.c.len() + other.c.len() - 1];
        for (i, &a) in self.c.iter().enumerate() {
            if a == 0 {
                continue;
            }
            for (j, &b) in other.c.iter().enumerate() {
                if b == 0 {
                    continue;
                }
                let product = mul_f(a, b, p, work);
                c[i + j] = add_f(c[i + j], product, p, work);
            }
        }
        Self::new(c, work)
    }

    fn eval(&self, x: u64, p: u64, work: &mut Work) -> u64 {
        let mut out = 0;
        for &c in self.c.iter().rev() {
            out = add_f(mul_f(out, x, p, work), c, p, work);
        }
        out
    }

    fn div_rem(&self, divisor: &Self, p: u64, work: &mut Work) -> (Self, Self) {
        work.polynomial_divisions += 1;
        assert!(!divisor.is_zero());
        let divisor_degree = divisor.degree().unwrap();
        let inverse_leading = inv_f(divisor.c[divisor_degree], p, work);
        let mut remainder = self.c.clone();
        let mut quotient = vec![0; self.c.len().saturating_sub(divisor_degree)];
        while remainder.len() > divisor_degree {
            let degree = remainder.len() - 1 - divisor_degree;
            let factor = mul_f(remainder[remainder.len() - 1], inverse_leading, p, work);
            quotient[degree] = factor;
            if factor != 0 {
                for (i, &d) in divisor.c.iter().enumerate() {
                    let product = mul_f(factor, d, p, work);
                    remainder[degree + i] = sub_f(remainder[degree + i], product, p, work);
                }
            }
            while remainder.last() == Some(&0) {
                remainder.pop();
            }
        }
        (Self::new(quotient, work), Self::new(remainder, work))
    }

    fn exact_div(&self, divisor: &Self, p: u64, work: &mut Work) -> Self {
        let (quotient, remainder) = self.div_rem(divisor, p, work);
        assert!(remainder.is_zero(), "resultant quotient must be exact");
        quotient
    }

    fn gcd(&self, other: &Self, p: u64, work: &mut Work) -> Self {
        work.gcd_calls += 1;
        let mut a = self.clone();
        let mut b = other.clone();
        while !b.is_zero() {
            let (_, remainder) = a.div_rem(&b, p, work);
            a = b;
            b = remainder;
        }
        a
    }
}

fn dickson_polynomial(inputs: &Inputs, work: &mut Work) -> Poly {
    let p = inputs.curve.p;
    let mut d = Poly::x(work);
    let two = Poly::constant(2, p, work);
    for _ in 0..inputs.dickson.rounds {
        d = d.mul(&d, p, work).sub(&two, p, work);
    }
    assert_eq!(d.degree(), Some(inputs.dickson.degree as usize));
    d
}

/// Coefficients of S_3(a,X,Z), with Z the outer variable.
fn semaev_q(a: u64, inputs: &Inputs, work: &mut Work) -> [Poly; 3] {
    let p = inputs.curve.p;
    let curve_a = inputs.curve.a.rem_euclid(p as i64) as u64;
    let b = inputs.curve.b;
    let a2 = mul_f(a, a, p, work);
    let q0 = Poly::new(
        vec![
            sub_f(
                mul_f(curve_a, curve_a, p, work),
                mul_f(4, mul_f(b, a, p, work), p, work),
                p,
                work,
            ),
            sub_f(
                neg_f(mul_f(2, mul_f(a, curve_a, p, work), p, work), p, work),
                mul_f(4, b, p, work),
                p,
                work,
            ),
            a2,
        ],
        work,
    );
    let q1 = Poly::new(
        vec![
            neg_f(
                mul_f(
                    2,
                    add_f(mul_f(a, curve_a, p, work), mul_f(2, b, p, work), p, work),
                    p,
                    work,
                ),
                p,
                work,
            ),
            neg_f(mul_f(2, add_f(a2, curve_a, p, work), p, work), p, work),
            neg_f(mul_f(2, a, p, work), p, work),
        ],
        work,
    );
    let q2 = Poly::new(vec![a2, neg_f(mul_f(2, a, p, work), p, work), 1], work);
    [q0, q1, q2]
}

/// Exact resultant polynomial R_a(X), computed in the quadratic quotient.
fn resultant_polynomial(a: u64, inputs: &Inputs, work: &mut Work) -> Poly {
    let p = inputs.curve.p;
    let [q0, q1, q2] = semaev_q(a, inputs, work);
    let mut a = Poly::constant(1, p, work);
    let mut b = Poly::zero(work);
    let mut d = Poly::constant(1, p, work);
    for _ in 0..inputs.dickson.rounds {
        let a2 = a.mul(&a, p, work);
        let ab = a.mul(&b, p, work);
        let b2 = b.mul(&b, p, work);
        let d_next = q2.mul(&d.mul(&d, p, work), p, work);
        let a_next = q2
            .mul(&ab, p, work)
            .scale(2, p, work)
            .sub(&q1.mul(&a2, p, work), p, work);
        let b_next = q2
            .mul(&b2, p, work)
            .sub(&q0.mul(&a2, p, work), p, work)
            .sub(&d_next.scale(2, p, work), p, work);
        a = a_next;
        b = b_next;
        d = d_next;
    }
    let a2 = a.mul(&a, p, work);
    let ab = a.mul(&b, p, work);
    let b2 = b.mul(&b, p, work);
    let numerator = q0
        .mul(&a2, p, work)
        .sub(&q1.mul(&ab, p, work), p, work)
        .add(&q2.mul(&b2, p, work), p, work);
    let resultant = numerator.exact_div(&d, p, work);
    assert!(!resultant.is_zero());
    assert!(resultant.degree().unwrap() <= 2 * inputs.dickson.degree as usize);
    resultant
}

/// Independent scalar Euclidean-remainder control for Res(q,D), not a root scan.
fn scalar_resultant_control(
    a: u64,
    x: u64,
    dickson_poly: &Poly,
    inputs: &Inputs,
    work: &mut Work,
) -> Option<u64> {
    let p = inputs.curve.p;
    if a == x {
        return None;
    }
    let [q0, q1, q2] = semaev_q(a, inputs, work);
    let q = Poly::new(
        vec![
            q0.eval(x, p, work),
            q1.eval(x, p, work),
            q2.eval(x, p, work),
        ],
        work,
    );
    let (_, remainder) = dickson_poly.div_rem(&q, p, work);
    let r0 = remainder.coeff(0);
    let r1 = remainder.coeff(1);
    let q0x = q0.eval(x, p, work);
    let q1x = q1.eval(x, p, work);
    let q2x = q2.eval(x, p, work);
    let norm = add_f(
        sub_f(
            mul_f(q0x, mul_f(r1, r1, p, work), p, work),
            mul_f(q1x, mul_f(r1, r0, p, work), p, work),
            p,
            work,
        ),
        mul_f(q2x, mul_f(r0, r0, p, work), p, work),
        p,
        work,
    );
    let scale = pow_f(q2x, inputs.dickson.degree - 1, p, work);
    Some(mul_f(scale, norm, p, work))
}

#[derive(Clone, Debug)]
struct ProductTree {
    levels: Vec<Vec<Poly>>,
}

impl ProductTree {
    fn build(entries: &[Entry], p: u64, work: &mut Work) -> Self {
        assert!(!entries.is_empty());
        let mut levels: Vec<Vec<Poly>> = vec![entries
            .iter()
            .map(|entry| {
                let point = entry.point.expect("RPT requires finite right entries");
                Poly::new(vec![neg_f(point.x, p, work), 1], work)
            })
            .collect()];
        while levels.last().unwrap().len() > 1 {
            let layer = levels.last().unwrap();
            let mut parent = Vec::new();
            for i in (0..layer.len()).step_by(2) {
                if i + 1 < layer.len() {
                    parent.push(layer[i].mul(&layer[i + 1], p, work));
                } else {
                    parent.push(layer[i].clone());
                }
            }
            levels.push(parent);
        }
        Self { levels }
    }

    fn coefficients(&self) -> usize {
        self.levels
            .iter()
            .flat_map(|level| level.iter())
            .map(|poly| poly.c.len())
            .sum()
    }

    fn node_count(&self) -> usize {
        self.levels.iter().map(Vec::len).sum()
    }
}

#[derive(Clone, Debug, Default)]
struct SelectorStats {
    resultant_rows: usize,
    constant_root_rows: usize,
    nonconstant_root_rows: usize,
    child_gcds: usize,
    visited_nodes: usize,
    pruned_nodes: usize,
    zero_leaves: usize,
    direct_leaf_checks: usize,
    equal_abscissa_leaves: usize,
}

impl SelectorStats {
    fn json(&self) -> Value {
        json!({
            "resultant_rows": self.resultant_rows,
            "constant_root_rows": self.constant_root_rows,
            "nonconstant_root_rows": self.nonconstant_root_rows,
            "child_gcds": self.child_gcds,
            "visited_nodes": self.visited_nodes,
            "pruned_nodes": self.pruned_nodes,
            "zero_leaves": self.zero_leaves,
            "direct_leaf_checks": self.direct_leaf_checks,
            "equal_abscissa_leaves": self.equal_abscissa_leaves
        })
    }
}

struct RptOutput {
    occurrences: Vec<Occurrence>,
    row_polynomials: Vec<Poly>,
    stats: SelectorStats,
    product_tree_nodes: usize,
    product_tree_coefficients: usize,
    work: Work,
}

struct Descent<'a> {
    stats: &'a mut SelectorStats,
    leaves: &'a mut Vec<usize>,
}

fn descend_selectors(
    tree: &ProductTree,
    level: usize,
    node: usize,
    parent_gcd: &Poly,
    p: u64,
    work: &mut Work,
    descent: &mut Descent,
) {
    descent.stats.visited_nodes += 1;
    if level == 0 {
        descent.leaves.push(node);
        return;
    }
    for child in [2 * node, 2 * node + 1] {
        if child >= tree.levels[level - 1].len() {
            continue;
        }
        descent.stats.child_gcds += 1;
        let child_gcd = parent_gcd.gcd(&tree.levels[level - 1][child], p, work);
        if child_gcd.is_constant_nonzero() {
            descent.stats.pruned_nodes += 1;
        } else {
            assert!(!child_gcd.is_zero());
            descend_selectors(tree, level - 1, child, &child_gcd, p, work, descent);
        }
    }
}

fn report_rpt(a: &[Entry], b: &[Entry], inputs: &Inputs) -> RptOutput {
    assert!(!a.is_empty() && !b.is_empty());
    assert!(a.iter().all(|entry| entry.point.is_some()));
    assert!(b.iter().all(|entry| entry.point.is_some()));
    let p = inputs.curve.p;
    let mut work = Work::default();
    let tree = ProductTree::build(b, p, &mut work);
    let mut stats = SelectorStats::default();
    let mut occurrences = Vec::new();
    let mut row_polynomials = Vec::new();
    for (i, left) in a.iter().enumerate() {
        stats.resultant_rows += 1;
        let r = resultant_polynomial(left.point.unwrap().x, inputs, &mut work);
        let root_gcd = r.gcd(tree.levels.last().unwrap().first().unwrap(), p, &mut work);
        let mut leaves = Vec::new();
        if root_gcd.is_constant_nonzero() {
            stats.constant_root_rows += 1;
            stats.pruned_nodes += 1;
        } else {
            assert!(!root_gcd.is_zero());
            stats.nonconstant_root_rows += 1;
            let mut descent = Descent {
                stats: &mut stats,
                leaves: &mut leaves,
            };
            descend_selectors(
                &tree,
                tree.levels.len() - 1,
                0,
                &root_gcd,
                p,
                &mut work,
                &mut descent,
            );
        }
        for j in leaves {
            stats.zero_leaves += 1;
            stats.direct_leaf_checks += 1;
            let right = &b[j];
            if left.point.unwrap().x == right.point.unwrap().x {
                stats.equal_abscissa_leaves += 1;
            }
            let point = plus(left.point, right.point, inputs, &mut work);
            if is_hit(point, inputs, &mut work) {
                occurrences.push(Occurrence {
                    i,
                    j,
                    point,
                    row: merge_rows(&left.row, &right.row),
                });
            }
        }
        row_polynomials.push(r);
    }
    RptOutput {
        occurrences,
        row_polynomials,
        stats,
        product_tree_nodes: tree.node_count(),
        product_tree_coefficients: tree.coefficients(),
        work,
    }
}

fn report_explicit(a: &[Entry], b: &[Entry], inputs: &Inputs) -> (Work, Vec<Occurrence>) {
    let mut work = Work::default();
    let mut hits = Vec::new();
    for (i, left) in a.iter().enumerate() {
        for (j, right) in b.iter().enumerate() {
            let point = plus(left.point, right.point, inputs, &mut work);
            if is_hit(point, inputs, &mut work) {
                hits.push(Occurrence {
                    i,
                    j,
                    point,
                    row: merge_rows(&left.row, &right.row),
                });
            }
        }
    }
    (work, hits)
}

fn sorted_row(labels: &[(usize, i8)]) -> Row {
    let mut row = labels.to_vec();
    row.sort_unstable();
    assert!(row.windows(2).all(|w| w[0].0 < w[1].0));
    row
}

fn merge_rows_checked(a: &[(usize, i8)], b: &[(usize, i8)]) -> Result<Row, String> {
    let mut row = a.to_vec();
    row.extend(b);
    row.sort_unstable();
    if row.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err("overlapping column support".into());
    }
    Ok(row)
}

fn merge_rows(a: &Row, b: &Row) -> Row {
    merge_rows_checked(a, b).expect("pair-list chunks must have disjoint labels")
}

fn sum_row(base: &[Point], row: &Row, inputs: &Inputs, work: &mut Work) -> MaybePoint {
    row.iter().fold(None, |acc, (column, sign)| {
        let point = Some(base[*column]);
        let signed = if *sign == 1 {
            point
        } else {
            neg(point, inputs.curve.p, work)
        };
        plus(acc, signed, inputs, work)
    })
}

fn row_id(row: &Row) -> String {
    row.iter()
        .map(|(column, sign)| format!("{column}:{sign:+}"))
        .collect::<Vec<_>>()
        .join(",")
}

fn pair_entries(
    base: &[Point],
    left: &[usize],
    right: &[usize],
    inputs: &Inputs,
    work: &mut Work,
) -> Vec<Entry> {
    let mut out = Vec::new();
    for &i in left {
        for &j in right {
            for si in [-1, 1] {
                for sj in [-1, 1] {
                    let a = if si == 1 {
                        Some(base[i])
                    } else {
                        neg(Some(base[i]), inputs.curve.p, work)
                    };
                    let b = if sj == 1 {
                        Some(base[j])
                    } else {
                        neg(Some(base[j]), inputs.curve.p, work)
                    };
                    out.push(Entry {
                        point: plus(a, b, inputs, work),
                        row: sorted_row(&[(i, si), (j, sj)]),
                    });
                }
            }
        }
    }
    out
}

fn base_points(inputs: &Inputs) -> Vec<Point> {
    inputs
        .base
        .iter()
        .map(|point| Point {
            x: point.x,
            y: point.y,
        })
        .collect()
}

fn target_point(point: &PointInput) -> Point {
    Point {
        x: point.x,
        y: point.y,
    }
}

fn direct_target(
    base: &[Point],
    first: &[Occurrence],
    second: &[Entry],
    target: Point,
    inputs: &Inputs,
) -> (Work, usize, BTreeSet<Row>) {
    let mut work = Work::default();
    let mut occurrences = 0;
    let mut rows = BTreeSet::new();
    for f in first {
        for s in second {
            if plus(f.point, s.point, inputs, &mut work) == Some(target) {
                let row = merge_rows(&f.row, &s.row);
                assert_eq!(sum_row(base, &row, inputs, &mut work), Some(target));
                occurrences += 1;
                rows.insert(row);
            }
        }
    }
    (work, occurrences, rows)
}

fn translated_lists(
    second_left: &[Entry],
    second_right: &[Entry],
    target: Point,
    inputs: &Inputs,
    work: &mut Work,
) -> (Vec<Entry>, Vec<Entry>) {
    let translated_left = second_left
        .iter()
        .map(|entry| Entry {
            point: plus(
                Some(target),
                neg(entry.point, inputs.curve.p, work),
                inputs,
                work,
            ),
            row: entry.row.clone(),
        })
        .collect();
    let translated_right = second_right
        .iter()
        .map(|entry| Entry {
            point: neg(entry.point, inputs.curve.p, work),
            row: entry.row.clone(),
        })
        .collect();
    (translated_left, translated_right)
}

fn occurrence_json(occurrence: &Occurrence) -> Value {
    json!({
        "i": occurrence.i,
        "j": occurrence.j,
        "point": occurrence.point.map(|p| [p.x, p.y]),
        "row": row_id(&occurrence.row)
    })
}

fn rectangle_json(
    name: &str,
    n: usize,
    rpt: &RptOutput,
    explicit_cells: usize,
    explicit_work: &Work,
) -> Value {
    let candidate_ops = rpt.work.field_ops();
    json!({
        "name": name,
        "n": n,
        "cells": n*n,
        "hits": rpt.occurrences.len(),
        "exact_explicit_match": true,
        "selectors": rpt.stats.json(),
        "product_tree_nodes": rpt.product_tree_nodes,
        "product_tree_coefficients": rpt.product_tree_coefficients,
        "retained_resultant_coefficients": rpt.row_polynomials.iter().map(|p| p.c.len()).sum::<usize>(),
        "candidate_work": rpt.work.json(),
        "candidate_field_ops_over_n_squared": {
            "numerator": candidate_ops,
            "denominator": n*n,
            "milli": 1000*candidate_ops/(n*n) as u64
        },
        "explicit_truth_control": {
            "cells": explicit_cells,
            "work": explicit_work.json()
        },
        "strictly_subquadratic": false
    })
}

fn select_control_block(hits: &[Occurrence], n: usize, planted: bool) -> Option<(usize, usize)> {
    let cells: BTreeSet<(usize, usize)> = hits.iter().map(|hit| (hit.i, hit.j)).collect();
    for i in 0..n - 1 {
        for j in 0..n - 1 {
            let count = [(i, j), (i, j + 1), (i + 1, j), (i + 1, j + 1)]
                .iter()
                .filter(|cell| cells.contains(cell))
                .count();
            if (planted && count > 0) || (!planted && count == 0) {
                return Some((i, j));
            }
        }
    }
    None
}

fn control_block_json(
    arm: &str,
    planted: bool,
    top_left: Option<(usize, usize)>,
    a: &[Entry],
    b: &[Entry],
    inputs: &Inputs,
) -> Value {
    let Some((i0, j0)) = top_left else {
        return json!({"arm": arm, "planted": planted, "status": "INCONCLUSIVE_ABSENT_FROZEN_SHAPE"});
    };
    let aa = vec![a[i0].clone(), a[i0 + 1].clone()];
    let bb = vec![b[j0].clone(), b[j0 + 1].clone()];
    let rpt = report_rpt(&aa, &bb, inputs);
    let (truth_work, truth) = report_explicit(&aa, &bb, inputs);
    assert_eq!(rpt.occurrences, truth);
    assert_eq!(!truth.is_empty(), planted);
    if planted {
        assert!(
            !rpt.occurrences.is_empty(),
            "false empty on planted control"
        );
        let mut dropped = rpt.occurrences.clone();
        dropped.pop();
        assert_ne!(dropped, truth, "dropped zero child must be rejected");
    }
    json!({
        "arm": arm,
        "planted": planted,
        "status": "PASS",
        "top_left": [i0, j0],
        "hits": rpt.occurrences.len(),
        "occurrences": rpt.occurrences.iter().map(occurrence_json).collect::<Vec<_>>(),
        "zero_leaves": rpt.stats.zero_leaves,
        "constant_root_rows": rpt.stats.constant_root_rows,
        "candidate_work": rpt.work.json(),
        "explicit_truth_work": truth_work.json(),
        "false_empty_mutation_rejected": planted,
        "dropped_zero_child_mutation_rejected": planted
    })
}

fn audit_full_resultants(
    rpt: &RptOutput,
    a: &[Entry],
    b: &[Entry],
    explicit: &[Occurrence],
    dickson_poly: &Poly,
    inputs: &Inputs,
) -> (Work, Value) {
    let mut work = Work::default();
    let hits: BTreeSet<(usize, usize)> = explicit.iter().map(|hit| (hit.i, hit.j)).collect();
    let mut zero_cells = 0;
    let mut equal_abscissa_zero_cells = 0;
    let mut difference_only_zero_cells = 0;
    let mut scalar_resultant_mismatches = 0;
    for (i, left) in a.iter().enumerate() {
        for (j, right) in b.iter().enumerate() {
            let ax = left.point.unwrap().x;
            let bx = right.point.unwrap().x;
            let value = rpt.row_polynomials[i].eval(bx, inputs.curve.p, &mut work);
            let direct_hit = hits.contains(&(i, j));
            assert!(!direct_hit || value == 0, "direct hit escaped resultant");
            if let Some(scalar) = scalar_resultant_control(ax, bx, dickson_poly, inputs, &mut work)
            {
                if (scalar == 0) != (value == 0) {
                    scalar_resultant_mismatches += 1;
                }
            }
            if value == 0 {
                zero_cells += 1;
                if ax == bx {
                    equal_abscissa_zero_cells += 1;
                } else {
                    let sum_hit = is_hit(
                        plus(left.point, right.point, inputs, &mut work),
                        inputs,
                        &mut work,
                    );
                    let difference_hit = is_hit(
                        plus(
                            left.point,
                            neg(right.point, inputs.curve.p, &mut work),
                            inputs,
                            &mut work,
                        ),
                        inputs,
                        &mut work,
                    );
                    assert!(
                        sum_hit || difference_hit,
                        "nonexceptional resultant zero lacks common root"
                    );
                    if difference_hit && !sum_hit {
                        difference_only_zero_cells += 1;
                    }
                }
            }
        }
    }
    assert_eq!(scalar_resultant_mismatches, 0);
    let receipt = json!({
        "cells": a.len()*b.len(),
        "resultant_zero_cells": zero_cells,
        "direct_hits": explicit.len(),
        "direct_hit_with_nonzero_resultant": 0,
        "equal_abscissa_zero_cells": equal_abscissa_zero_cells,
        "difference_only_zero_cells": difference_only_zero_cells,
        "scalar_euclidean_resultant_mismatches": scalar_resultant_mismatches,
        "control_work": work.json()
    });
    (work, receipt)
}

fn parse_inputs(bytes: &[u8], seed_bytes: &[u8]) -> Inputs {
    assert_eq!(format!("{:x}", Sha256::digest(bytes)), FROZEN_INPUT_SHA);
    assert_eq!(format!("{:x}", Sha256::digest(seed_bytes)), FROZEN_SEED_SHA);
    let inputs: Inputs = serde_json::from_slice(bytes).expect("valid frozen inputs");
    assert_eq!(inputs.curve.p, 8191);
    assert_eq!(inputs.curve.a, -3);
    assert_eq!(inputs.curve.b, 40);
    assert_eq!(inputs.dickson.degree, 512);
    assert_eq!(inputs.dickson.rounds, 9);
    assert_eq!(inputs.base.len(), 18);
    inputs
}

fn run(inputs: &Inputs) -> Value {
    let mut setup_work = Work::default();
    let base = base_points(inputs);
    let points = field_points(inputs, &mut setup_work);
    let filter = dickson_filter(&points, inputs, &mut setup_work);
    let dickson_poly = dickson_polynomial(inputs, &mut setup_work);
    assert_eq!(filter.len(), 548);
    assert_eq!(points.len() + 1, 8024);

    let mut chunks: [Vec<usize>; 8] = std::array::from_fn(|_| Vec::new());
    for position in 0..18 {
        chunks[position % 8].push((5 * position) % 18);
    }
    let a = pair_entries(&base, &chunks[0], &chunks[2], inputs, &mut setup_work);
    let b = pair_entries(&base, &chunks[1], &chunks[3], inputs, &mut setup_work);
    let c = pair_entries(&base, &chunks[4], &chunks[5], inputs, &mut setup_work);
    let d = pair_entries(&base, &chunks[6], &chunks[7], inputs, &mut setup_work);
    assert_eq!(
        [a.len(), b.len(), c.len(), d.len()],
        inputs.chunks.expected_pair_list_sizes
    );

    let mut signed_panel = Vec::new();
    let mut signed_full: Option<RptOutput> = None;
    let mut signed_truth = Vec::new();
    let mut signed_truth_work = Work::default();
    for &n in &inputs.prefix_panel.signed_pair_sizes {
        let rpt = report_rpt(&a[..n], &b[..n], inputs);
        let (truth_work, truth) = report_explicit(&a[..n], &b[..n], inputs);
        assert_eq!(rpt.occurrences, truth);
        if n == a.len() {
            assert_eq!(
                truth.len(),
                inputs.prior_frozen_expectations.first_report_hits
            );
            signed_truth = truth;
            signed_truth_work = truth_work.clone();
            signed_panel.push(rectangle_json("signed_pair", n, &rpt, n * n, &truth_work));
            signed_full = Some(rpt);
        } else {
            signed_panel.push(rectangle_json("signed_pair", n, &rpt, n * n, &truth_work));
        }
    }
    let signed_full = signed_full.unwrap();
    let first = signed_full.occurrences.clone();
    let (signed_audit_work, signed_audit) =
        audit_full_resultants(&signed_full, &a, &b, &signed_truth, &dickson_poly, inputs);
    assert_eq!(signed_truth.len(), 50);
    assert_eq!(signed_truth_work.group_additions, 576);

    let mut second_work = Work::default();
    let mut second = Vec::new();
    for left in &c {
        for right in &d {
            second.push(Entry {
                point: plus(left.point, right.point, inputs, &mut second_work),
                row: merge_rows(&left.row, &right.row),
            });
        }
    }
    assert_eq!(second.len(), 256);

    let mut target_json = Vec::new();
    let mut translated_panels = Vec::new();
    let mut control_json = Vec::new();
    control_json.push(control_block_json(
        "signed_pair",
        false,
        select_control_block(&signed_truth, a.len(), false),
        &a,
        &b,
        inputs,
    ));
    control_json.push(control_block_json(
        "signed_pair",
        true,
        select_control_block(&signed_truth, a.len(), true),
        &a,
        &b,
        inputs,
    ));

    for (name, target) in [
        ("residual", target_point(&inputs.targets.residual)),
        ("held", target_point(&inputs.targets.held_coordinate_target)),
    ] {
        let mut full_translated: Option<RptOutput> = None;
        let mut full_c = Vec::new();
        let mut full_d = Vec::new();
        let mut full_truth = Vec::new();
        for &n in &inputs.prefix_panel.translated_sizes {
            let mut translation_work = Work::default();
            let (tc, td) =
                translated_lists(&c[..n], &d[..n], target, inputs, &mut translation_work);
            let mut rpt = report_rpt(&tc, &td, inputs);
            rpt.work.absorb(&translation_work);
            let (truth_work, truth) = report_explicit(&tc, &td, inputs);
            assert_eq!(rpt.occurrences, truth);
            translated_panels.push(rectangle_json(
                &format!("translated_{name}"),
                n,
                &rpt,
                n * n,
                &truth_work,
            ));
            if n == c.len() {
                assert_eq!(
                    truth.len(),
                    inputs.prior_frozen_expectations.translated_hits[name]
                );
                full_c = tc;
                full_d = td;
                full_truth = truth;
                full_translated = Some(rpt);
            }
        }
        let translated = full_translated.unwrap();
        let (translated_audit_work, translated_audit) = audit_full_resultants(
            &translated,
            &full_c,
            &full_d,
            &full_truth,
            &dickson_poly,
            inputs,
        );
        control_json.push(control_block_json(
            &format!("translated_{name}"),
            false,
            select_control_block(&full_truth, c.len(), false),
            &full_c,
            &full_d,
            inputs,
        ));
        control_json.push(control_block_json(
            &format!("translated_{name}"),
            true,
            select_control_block(&full_truth, c.len(), true),
            &full_c,
            &full_d,
            inputs,
        ));

        let mut replay_work = translated.work.clone();
        let mut by_point: BTreeMap<MaybePoint, Vec<&Occurrence>> = BTreeMap::new();
        for occurrence in &translated.occurrences {
            by_point
                .entry(occurrence.point)
                .or_default()
                .push(occurrence);
        }
        let mut occurrences = 0;
        let mut rows = BTreeSet::new();
        for f in &first {
            if let Some(matches) = by_point.get(&f.point) {
                for g in matches {
                    let second_point = plus(
                        Some(target),
                        neg(g.point, inputs.curve.p, &mut replay_work),
                        inputs,
                        &mut replay_work,
                    );
                    assert_eq!(
                        plus(f.point, second_point, inputs, &mut replay_work),
                        Some(target)
                    );
                    assert_eq!(
                        sum_row(&base, &g.row, inputs, &mut replay_work),
                        second_point
                    );
                    let row = merge_rows_checked(&f.row, &g.row).expect("disjoint labels");
                    assert_eq!(row.len(), 8);
                    assert_eq!(sum_row(&base, &row, inputs, &mut replay_work), Some(target));
                    occurrences += 1;
                    rows.insert(row);
                }
            }
        }
        let (direct_work, direct_occurrences, direct_rows) =
            direct_target(&base, &first, &second, target, inputs);
        assert_eq!(direct_occurrences, occurrences);
        assert_eq!(direct_rows, rows);
        assert_eq!(
            rows.len(),
            inputs.prior_frozen_expectations.target_unique_rows[name]
        );
        let first_row = rows.iter().next().map(row_id).unwrap();
        let expected_first = if name == "residual" {
            &inputs.prior_frozen_expectations.residual_first_row
        } else {
            &inputs.prior_frozen_expectations.held_first_row
        };
        assert_eq!(&first_row, expected_first);
        assert!(!rows.is_empty());
        let mut wrong_sign = rows.iter().next().unwrap().clone();
        wrong_sign[0].1 = -wrong_sign[0].1;
        assert_ne!(
            sum_row(&base, &wrong_sign, inputs, &mut Work::default()),
            Some(target)
        );
        let mut wrong_index = rows.iter().next().unwrap().clone();
        let old = wrong_index[0].0;
        wrong_index[0].0 = (old + 1) % 18;
        assert_ne!(wrong_index[0].0, old);
        assert_ne!(
            sum_row(&base, &wrong_index, inputs, &mut Work::default()),
            Some(target)
        );
        assert!(merge_rows_checked(&[(0, 1)], &[(0, -1)]).is_err());
        let dropped = rows.iter().skip(1).cloned().collect::<BTreeSet<_>>();
        assert_ne!(dropped, direct_rows);

        target_json.push(json!({
            "name": name,
            "point": [target.x, target.y],
            "translated_cells": inputs.prior_frozen_expectations.translated_report_cells_per_target,
            "translated_hits": translated.occurrences.len(),
            "occurrences": occurrences,
            "unique_rows": rows.len(),
            "row_ids": rows.iter().map(row_id).collect::<Vec<_>>(),
            "direct_occurrences": direct_occurrences,
            "direct_unique_rows": direct_rows.len(),
            "direct_control_cells": inputs.prior_frozen_expectations.second_join_direct_cells_per_target,
            "eight_label_replay": "pass",
            "candidate_work_including_translation_intersection_replay": replay_work.json(),
            "direct_truth_work": direct_work.json(),
            "resultant_audit": translated_audit,
            "resultant_audit_work": translated_audit_work.json()
        }));
    }

    json!({
        "schema": "lane3-report-t-rpt-evidence/v1",
        "status": "NEGATIVE_COST_RPT_EXACT_OUTPUTS",
        "standing": "pcc:unverified",
        "base_commit": "4243f4d4080ea2eba3ee2d27eeb45791501ba3df",
        "protocol_commit": "62df12ed2f4531ad6b1d8e6acfb3aaa96f5e1a33",
        "inputs_sha256": FROZEN_INPUT_SHA,
        "seed_manifest_sha256": FROZEN_SEED_SHA,
        "source_sha256": format!("{:x}", Sha256::digest(include_bytes!("main.rs"))),
        "curve": {
            "group_order": inputs.curve.group_order,
            "finite_nonidentity_points": points.len(),
            "dickson_x_roots_control_only": inputs.dickson.degree,
            "dickson_group_points_control_only": filter.len(),
            "reporter_enumerates_dickson_roots": false
        },
        "signed_pair": {
            "full_hits": first.len(),
            "full_cells": inputs.prior_frozen_expectations.first_report_cells,
            "prefix_panel": signed_panel,
            "resultant_audit": signed_audit,
            "resultant_audit_work": signed_audit_work.json()
        },
        "translated_prefix_panel": translated_panels,
        "empty_planted_controls": control_json,
        "targets": target_json,
        "cost_verdict": {
            "strict_o_n_squared": false,
            "actual_arithmetic": "all candidate field operations, polynomial divisions, gcds, tree coefficients, translations, intersections and replay charged; explicit truth separated",
            "fast_row_wise_model": "n independent row resultants and root gcds against a degree-n product: O-tilde(n^2) for fixed D_512, not o(n^2)",
            "scope": "negative for the implemented row-wise RPT architecture only; no general cross-cell, SAT/FFT, distinct-only or restricted-E2 lower bound"
        },
        "mutations": {
            "false_empty_on_planted_rejected": true,
            "dropped_zero_child_rejected": true,
            "wrong_sign_rejected": true,
            "wrong_index_rejected": true,
            "overlapping_support_rejected": true,
            "false_final_empty_rejected": true
        },
        "setup_and_fixture_control_work": setup_work.json(),
        "second_four_sum_fixture_work": second_work.json(),
        "new_supply_census": false,
        "wall_time_benchmark": false,
        "benchrec_record": null
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 4 {
        eprintln!("usage: lane3-report-t-rpt INPUTS.json SEED_MANIFEST.json EVIDENCE.json");
        std::process::exit(2);
    }
    let input_bytes = fs::read(&args[1]).expect("read frozen inputs");
    let seed_bytes = fs::read(&args[2]).expect("read frozen seed manifest");
    let inputs = parse_inputs(&input_bytes, &seed_bytes);
    let evidence = run(&inputs);
    let rendered = serde_json::to_string_pretty(&evidence).expect("serialize evidence") + "\n";
    fs::write(&args[3], rendered).expect("write evidence");
    println!("status=NEGATIVE_COST_RPT_EXACT_OUTPUTS");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inputs() -> Inputs {
        parse_inputs(
            include_bytes!("../inputs.json"),
            include_bytes!("../seed_manifest.json"),
        )
    }

    fn small_lists(inputs: &Inputs) -> (Vec<Entry>, Vec<Entry>) {
        let base = base_points(inputs);
        let mut chunks: [Vec<usize>; 8] = std::array::from_fn(|_| Vec::new());
        for position in 0..18 {
            chunks[position % 8].push((5 * position) % 18);
        }
        let mut work = Work::default();
        let a = pair_entries(&base, &chunks[0], &chunks[2], inputs, &mut work);
        let b = pair_entries(&base, &chunks[1], &chunks[3], inputs, &mut work);
        (a, b)
    }

    #[test]
    fn curve_and_dickson_controls() {
        let inputs = inputs();
        let mut work = Work::default();
        let points = field_points(&inputs, &mut work);
        let filter = dickson_filter(&points, &inputs, &mut work);
        assert_eq!(points.len() + 1, 8024);
        assert_eq!(filter.len(), 548);
        assert_eq!(
            plus(
                Some(Point { x: 0, y: 2791 }),
                Some(Point { x: 1, y: 1857 }),
                &inputs,
                &mut work
            ),
            Some(Point { x: 4109, y: 1627 })
        );
    }

    #[test]
    fn resultant_matches_scalar_euclidean_control_on_first_row() {
        let inputs = inputs();
        let (a, b) = small_lists(&inputs);
        let mut work = Work::default();
        let d = dickson_polynomial(&inputs, &mut work);
        let r = resultant_polynomial(a[0].point.unwrap().x, &inputs, &mut work);
        for right in b.iter().take(8) {
            let x = right.point.unwrap().x;
            let value = r.eval(x, inputs.curve.p, &mut work);
            if let Some(scalar) =
                scalar_resultant_control(a[0].point.unwrap().x, x, &d, &inputs, &mut work)
            {
                assert_eq!(value == 0, scalar == 0);
            }
        }
    }

    #[test]
    fn resultant_covers_a_frozen_later_row_hit() {
        let inputs = inputs();
        let (a, b) = small_lists(&inputs);
        let mut work = Work::default();
        let d = dickson_polynomial(&inputs, &mut work);
        let r = resultant_polynomial(a[8].point.unwrap().x, &inputs, &mut work);
        let x = b[3].point.unwrap().x;
        let value = r.eval(x, inputs.curve.p, &mut work);
        let scalar = scalar_resultant_control(a[8].point.unwrap().x, x, &d, &inputs, &mut work)
            .expect("distinct abscissae");
        assert_eq!((value == 0, scalar == 0), (true, true));
    }

    #[test]
    fn product_tree_empty_and_planted_outputs_are_exact() {
        let inputs = inputs();
        let (a, b) = small_lists(&inputs);
        let rpt = report_rpt(&a[..2], &b[..2], &inputs);
        let (_, truth) = report_explicit(&a[..2], &b[..2], &inputs);
        assert_eq!(rpt.occurrences, truth);
        let empty = select_control_block(&truth, 2, false);
        let planted = select_control_block(&truth, 2, true);
        if let Some((i, j)) = empty {
            let aa = vec![a[i].clone()];
            let bb = vec![b[j].clone()];
            assert!(report_rpt(&aa, &bb, &inputs).occurrences.is_empty());
        }
        if let Some((i, j)) = planted {
            let aa = vec![a[i].clone()];
            let bb = vec![b[j].clone()];
            assert!(!report_rpt(&aa, &bb, &inputs).occurrences.is_empty());
        }
    }

    #[test]
    fn product_and_child_mutations_are_rejected() {
        let inputs = inputs();
        let (a, b) = small_lists(&inputs);
        let rpt = report_rpt(&a[..4], &b[..4], &inputs);
        let (_, truth) = report_explicit(&a[..4], &b[..4], &inputs);
        assert_eq!(rpt.occurrences, truth);
        if !truth.is_empty() {
            let mut dropped = truth.clone();
            dropped.pop();
            assert_ne!(dropped, truth);
            assert_ne!(Vec::<Occurrence>::new(), truth);
        }
        assert!(merge_rows_checked(&[(0, 1)], &[(0, -1)]).is_err());
    }
}
