//! Controlled prime-field presentation comparison for the 2026-12-10 lane-2 study.
//!
//! The mathematical systems, exact public recovery and cone replay use the existing
//! `p256_cuberoot_refutation_cone_ic` implementation.  The direct group reference is
//! independent of every polynomial solver.  No planted target contributes to a panel.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use super::p256_cuberoot_refutation_cone_ic as base;
use base::{
    compile_minimal_refutation_cone, learn_raw_f4_trace_2pt_with_ops, replay_compiled_slp,
    ConeReplayWorkspace, FormulationKind, Fp64Field, MPoly, MinimalConeSLP, ParamMPoly, ParamPoly,
    ParametricSystem, ReplayVerdict, SplitMix64, VarRole, WF4Config,
};

const STUDY: &str = "prime-field-relation-lane-2-20261210-v1";
const INV_COST: u64 = 32;
const TRAINING_TARGETS: usize = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct FieldOps {
    pub adds: u64,
    pub muls: u64,
    pub inversions: u64,
    pub hash_calls: u64,
    pub group_calls: u64,
    pub group_doubles: u64,
    pub primality_trial_divisions: u64,
}

impl FieldOps {
    fn add_assign(&mut self, other: &Self) {
        self.adds += other.adds;
        self.muls += other.muls;
        self.inversions += other.inversions;
        self.hash_calls += other.hash_calls;
        self.group_calls += other.group_calls;
        self.group_doubles += other.group_doubles;
        self.primality_trial_divisions += other.primality_trial_divisions;
    }

    fn charged(&self) -> u64 {
        self.adds + self.muls + INV_COST * self.inversions
    }
}

#[derive(Clone, Debug)]
struct CountField {
    p: u64,
    ops: FieldOps,
}

impl CountField {
    fn new(p: u64) -> Self {
        Self {
            p,
            ops: FieldOps::default(),
        }
    }
    fn add(&mut self, a: u64, b: u64) -> u64 {
        self.ops.adds += 1;
        base::addm(a, b, self.p)
    }
    fn sub(&mut self, a: u64, b: u64) -> u64 {
        self.ops.adds += 1;
        base::subm(a, b, self.p)
    }
    fn mul(&mut self, a: u64, b: u64) -> u64 {
        self.ops.muls += 1;
        base::mulm(a, b, self.p)
    }
    fn inv(&mut self, a: u64) -> u64 {
        assert_ne!(a, 0, "public toy inversion of zero");
        self.ops.inversions += 1;
        base::invm(a, self.p)
    }
    fn eval(&mut self, coefficients: &[u64], x: u64) -> u64 {
        coefficients.iter().rev().fold(0, |acc, &c| {
            let product = self.mul(acc, x);
            self.add(product, c)
        })
    }
    fn rhs(&mut self, curve: &ToyCurve, x: u64) -> u64 {
        let square = self.mul(x, x);
        let cube = self.mul(square, x);
        let ax = self.mul(curve.a, x);
        let sum = self.add(cube, ax);
        self.add(sum, curve.b)
    }
    fn prime(&mut self, n: u64) -> bool {
        if n < 2 {
            return false;
        }
        let mut d = 2;
        while d * d <= n {
            self.ops.primality_trial_divisions += 1;
            if n.is_multiple_of(d) {
                return false;
            }
            d += 1;
        }
        true
    }
    fn point_add(
        &mut self,
        curve: &ToyCurve,
        left: Option<base::AffinePt>,
        right: Option<base::AffinePt>,
    ) -> Option<base::AffinePt> {
        self.ops.group_calls += 1;
        let (Some(p), Some(q)) = (left, right) else {
            return left.or(right);
        };
        if p.infinity {
            return Some(q);
        }
        if q.infinity {
            return Some(p);
        }
        if p.x == q.x && self.add(p.y, q.y) == 0 {
            return Some(base::AffinePt::INFINITY);
        }
        let (num, den) = if p.x == q.x {
            self.ops.group_doubles += 1;
            let xx = self.mul(p.x, p.x);
            let triple = self.mul(3, xx);
            (self.add(triple, curve.a), self.mul(2, p.y))
        } else {
            (self.sub(q.y, p.y), self.sub(q.x, p.x))
        };
        let inverse = self.inv(den);
        let slope = self.mul(num, inverse);
        let square = self.mul(slope, slope);
        let rx = self.sub(square, p.x);
        let rx = self.sub(rx, q.x);
        let delta = self.sub(p.x, rx);
        let line = self.mul(slope, delta);
        let ry = self.sub(line, p.y);
        Some(base::AffinePt::new(rx, ry))
    }
    fn point_sum(&mut self, curve: &ToyCurve, pts: &[base::AffinePt]) -> base::AffinePt {
        pts.iter().fold(base::AffinePt::INFINITY, |acc, &pt| {
            self.point_add(curve, Some(acc), Some(pt))
                .unwrap_or(base::AffinePt::INFINITY)
        })
    }
}

#[derive(Clone, Debug)]
pub struct ToyCurve {
    pub p: u64,
    pub a: u64,
    pub b: u64,
    pub order: u64,
    pub generator: base::AffinePt,
    pub points: Vec<base::AffinePt>,
    pub slug: String,
}

impl ToyCurve {
    fn rhs(&self, x: u64) -> u64 {
        base::addm(
            base::mulm(
                base::addm(base::mulm(x, x, self.p), self.a, self.p),
                x,
                self.p,
            ),
            self.b,
            self.p,
        )
    }
    fn lift(&self, x: u64) -> Option<base::AffinePt> {
        base::sqrtm(self.rhs(x), self.p).map(|y| base::AffinePt::new(x, y))
    }
    fn neg(&self, pt: base::AffinePt) -> base::AffinePt {
        if pt.infinity {
            pt
        } else {
            base::AffinePt::new(pt.x, base::negm(pt.y, self.p))
        }
    }
    #[cfg(test)]
    fn add(&self, left: base::AffinePt, right: base::AffinePt) -> base::AffinePt {
        if left.infinity {
            return right;
        }
        if right.infinity {
            return left;
        }
        if left.x == right.x {
            if left.y != right.y {
                return base::AffinePt::INFINITY;
            }
            if left.y == 0 {
                return base::AffinePt::INFINITY;
            }
        }
        let (num, den) = if left.x == right.x {
            (
                base::addm(
                    base::mulm(3, base::mulm(left.x, left.x, self.p), self.p),
                    self.a,
                    self.p,
                ),
                base::addm(left.y, left.y, self.p),
            )
        } else {
            (
                base::subm(right.y, left.y, self.p),
                base::subm(right.x, left.x, self.p),
            )
        };
        let slope = base::mulm(num, base::invm(den, self.p), self.p);
        let x = base::subm(
            base::subm(base::mulm(slope, slope, self.p), left.x, self.p),
            right.x,
            self.p,
        );
        let y = base::subm(
            base::mulm(slope, base::subm(left.x, x, self.p), self.p),
            left.y,
            self.p,
        );
        base::AffinePt::new(x, y)
    }
    #[cfg(test)]
    fn sum(&self, pts: &[base::AffinePt]) -> base::AffinePt {
        pts.iter()
            .fold(base::AffinePt::INFINITY, |acc, &pt| self.add(acc, pt))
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

fn word(bytes: &[u8]) -> u64 {
    u64::from_be_bytes(bytes[..8].try_into().expect("eight digest bytes"))
}

fn curve_points(field: &mut CountField, a: u64, b: u64) -> Vec<base::AffinePt> {
    let p = field.p;
    let mut roots = vec![Vec::new(); p as usize];
    for y in 0..p {
        let square = field.mul(y, y);
        roots[square as usize].push(y);
    }
    let mut points = Vec::new();
    for x in 0..p {
        let value = field.rhs(
            &ToyCurve {
                p,
                a,
                b,
                order: 0,
                generator: base::AffinePt::INFINITY,
                points: Vec::new(),
                slug: String::new(),
            },
            x,
        );
        for &y in &roots[value as usize] {
            points.push(base::AffinePt::new(x, y));
        }
    }
    points
}

fn identify_curve(
    field: &mut CountField,
    a: u64,
    b: u64,
    order: u64,
    points: Vec<base::AffinePt>,
) -> ToyCurve {
    let p = field.p;
    let model = json!({"a":a.to_string(),"b":b.to_string(),"field":format!("fp-{p}"),"form":"y^2=x^3+a*x+b","p":p.to_string(),"v":"1"});
    field.ops.hash_calls += 1;
    let hash = digest(&serde_json::to_vec(&model).expect("curve model"));
    let trace = p as i64 + 1 - order as i64;
    let t = if trace < 0 {
        format!("tm{}", -trace)
    } else {
        format!("t{trace}")
    };
    let bits = 64 - p.leading_zeros();
    ToyCurve {
        p,
        a,
        b,
        order,
        generator: points[0],
        points,
        slug: format!("icv1-fp{bits}-{t}-{}", &hash[..8]),
    }
}

fn select_curve(p: u64) -> Result<(ToyCurve, FieldOps, u64), String> {
    let mut field = CountField::new(p);
    for attempt in 0..256u64 {
        let h = hash_words("secant-graph-ladder/v1/curve", &[315, p, attempt]);
        field.ops.hash_calls += 1;
        let a = 1 + word(&h[..8]) % (p - 1);
        let b = 1 + word(&h[8..16]) % (p - 1);
        let aa = field.mul(a, a);
        let aaa = field.mul(aa, a);
        let a4 = field.mul(4, aaa);
        let bb = field.mul(b, b);
        let b27 = field.mul(27, bb);
        let disc = field.add(a4, b27);
        if disc == 0 {
            continue;
        }
        let points = curve_points(&mut field, a, b);
        let order = points.len() as u64 + 1;
        if !field.prime(order) || order == p || order < 23 {
            continue;
        }
        let curve = identify_curve(&mut field, a, b, order, points);
        let aa = field.mul(a, a);
        let aaa = field.mul(aa, a);
        let a4 = field.mul(4, aaa);
        let inv = field.inv(disc);
        let j_numerator = field.mul(1728, a4);
        let j = field.mul(j_numerator, inv);
        if j == 0 || j == 1728 % p {
            continue;
        }
        return Ok((curve, field.ops, attempt + 1));
    }
    Err(format!("curve attempt cap on F_{p}"))
}

fn fixed_f17() -> ToyCurve {
    let mut field = CountField::new(17);
    let points = curve_points(&mut field, 2, 2);
    identify_curve(&mut field, 2, 2, 19, points)
}

fn trim(mut poly: Vec<u64>) -> Vec<u64> {
    while poly.last() == Some(&0) {
        poly.pop();
    }
    poly
}

fn univariate_product(field: &mut CountField, a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &c) in a.iter().enumerate() {
        for (j, &d) in b.iter().enumerate() {
            let product = field.mul(c, d);
            out[i + j] = field.add(out[i + j], product);
        }
    }
    trim(out)
}

fn membership(field: &mut CountField, roots: &[u64]) -> Vec<u64> {
    roots.iter().fold(vec![1], |poly, &x| {
        let neg = field.sub(0, x);
        univariate_product(field, &poly, &[neg, 1])
    })
}

fn interpolate(field: &mut CountField, points: &[base::AffinePt]) -> Result<Vec<u64>, String> {
    if points.is_empty() {
        return Err("empty interpolation".into());
    }
    let mut xs = BTreeSet::new();
    if points.iter().any(|pt| !xs.insert(pt.x)) {
        return Err("duplicate interpolation abscissa".into());
    }
    let mut out = vec![0; points.len()];
    for (i, left) in points.iter().enumerate() {
        let mut basis = vec![1];
        let mut denominator = 1;
        for right in points
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(_, pt)| pt)
        {
            let neg = field.sub(0, right.x);
            basis = univariate_product(field, &basis, &[neg, 1]);
            let diff = field.sub(left.x, right.x);
            denominator = field.mul(denominator, diff);
        }
        let inverse = field.inv(denominator);
        let scale = field.mul(left.y, inverse);
        for (j, c) in basis.into_iter().enumerate() {
            let value = field.mul(c, scale);
            out[j] = field.add(out[j], value);
        }
    }
    Ok(trim(out))
}

fn abscissae(curve: &ToyCurve) -> Vec<u64> {
    curve
        .points
        .iter()
        .map(|pt| pt.x)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn low_ordinate(curve: &ToyCurve, x: u64) -> u64 {
    curve
        .points
        .iter()
        .find(|pt| pt.x == x)
        .expect("source point")
        .y
}

fn propose(
    field: &mut CountField,
    curve: &ToyCurve,
    d: usize,
    attempt: u64,
) -> (Vec<u64>, Vec<base::AffinePt>) {
    let mut order: Vec<_> = abscissae(curve)
        .into_iter()
        .map(|x| {
            let h = hash_words(
                "secant-graph-ladder/v1/forced",
                &[315, curve.p, curve.a, curve.b, d as u64, attempt, x],
            );
            field.ops.hash_calls += 1;
            (h, x)
        })
        .collect();
    order.sort_unstable();
    let forced: Vec<_> = order
        .into_iter()
        .take(d + 1)
        .map(|(hash, x)| {
            let y = low_ordinate(curve, x);
            base::AffinePt::new(x, if hash[31] & 1 == 0 { y } else { curve.p - y })
        })
        .collect();
    let h = interpolate(field, &forced).expect("distinct interpolation nodes");
    (h, forced)
}

#[derive(Clone, Debug)]
pub struct Fixture {
    pub curve: ToyCurve,
    pub base_name: String,
    pub d: usize,
    pub h: Vec<u64>,
    pub xs: Vec<u64>,
    pub member: Vec<u64>,
    pub complete_graph: bool,
    pub graph_attempts: u64,
    pub construction_ops: FieldOps,
}

impl Fixture {
    pub fn cell_key(&self, m: usize) -> String {
        format!(
            "p={},d={},m={},base={}",
            self.curve.p, self.d, m, self.base_name
        )
    }
    pub fn signed_points(&self) -> Vec<base::AffinePt> {
        let mut out = Vec::new();
        for &x in &self.xs {
            let y = base::sqrtm(self.curve.rhs(x), self.curve.p).expect("fixture abscissa lifts");
            out.push(base::AffinePt::new(x, y));
            if y != 0 {
                out.push(base::AffinePt::new(x, self.curve.p - y));
            }
        }
        out
    }
    pub fn canonical_lifts(&self) -> Vec<base::AffinePt> {
        self.xs
            .iter()
            .map(|&x| self.curve.lift(x).expect("canonical fixture lift"))
            .collect()
    }
}

fn make_fixture(
    curve: ToyCurve,
    base_name: &str,
    d: usize,
    h: Vec<u64>,
    xs: Vec<u64>,
    complete_graph: bool,
    graph_attempts: u64,
    construction_ops: FieldOps,
) -> Fixture {
    let mut field = CountField::new(curve.p);
    let member = membership(&mut field, &xs);
    let mut ops = construction_ops;
    ops.add_assign(&field.ops);
    Fixture {
        curve,
        base_name: base_name.into(),
        d,
        h,
        xs,
        member,
        complete_graph,
        graph_attempts,
        construction_ops: ops,
    }
}

fn graph_fixture(curve: ToyCurve, d: usize, curve_ops: FieldOps) -> Result<Fixture, String> {
    let mut field = CountField::new(curve.p);
    field.ops = curve_ops;
    let mut seen = BTreeSet::new();
    for attempt in 0..512u64 {
        let (h, _) = propose(&mut field, &curve, d, attempt);
        if h.len().saturating_sub(1) != d || !seen.insert(h.clone()) {
            continue;
        }
        let roots: Vec<u64> = (0..curve.p)
            .filter(|&x| {
                let y = field.eval(&h, x);
                let yy = field.mul(y, y);
                let right = field.rhs(&curve, x);
                yy == right
            })
            .collect();
        if roots.len() != 2 * d {
            continue;
        }
        let mut norm = univariate_product(&mut field, &h, &h);
        for (i, c) in [curve.b, curve.a, 0, 1].into_iter().enumerate() {
            norm[i] = field.sub(norm[i], c);
        }
        let mut expected = membership(&mut field, &roots);
        let leading = *h.last().unwrap();
        let scale = field.mul(leading, leading);
        for c in &mut expected {
            *c = field.mul(*c, scale);
        }
        if trim(norm) != trim(expected) {
            return Err("graph factorization identity failed".into());
        }
        return Ok(make_fixture(
            curve,
            "candidate",
            d,
            h,
            roots,
            true,
            attempt + 1,
            field.ops,
        ));
    }
    Err(format!("graph attempt cap on F_{} d={d}", curve.p))
}

fn thin_cone_fixture() -> Fixture {
    make_fixture(
        fixed_f17(),
        "thin-membership-diagnostic",
        1,
        vec![8, 2],
        vec![5, 6],
        false,
        1,
        FieldOps::default(),
    )
}

fn f17_fixtures() -> Vec<Fixture> {
    let curve = fixed_f17();
    let candidate = make_fixture(
        curve.clone(),
        "candidate",
        2,
        vec![9, 9, 4],
        vec![5, 6, 10, 16],
        true,
        1,
        FieldOps::default(),
    );
    let control = make_fixture(
        curve,
        "matched-nongraph",
        2,
        vec![6, 7, 6, 8],
        vec![0, 5, 6, 10],
        false,
        1,
        FieldOps::default(),
    );
    vec![candidate, control]
}

pub fn frozen_fixtures() -> Result<Vec<Fixture>, String> {
    let mut out = f17_fixtures();
    for p in [83, 101, 127] {
        let (curve, curve_ops, _) = select_curve(p)?;
        for d in [3, 4, 5] {
            out.push(graph_fixture(curve.clone(), d, curve_ops.clone())?);
        }
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum MergeTree {
    Leaf(usize),
    Node {
        id: Option<usize>,
        left: Box<MergeTree>,
        right: Box<MergeTree>,
    },
}

fn leaf(index: usize) -> MergeTree {
    MergeTree::Leaf(index)
}
fn node(left: MergeTree, right: MergeTree) -> MergeTree {
    MergeTree::Node {
        id: None,
        left: Box::new(left),
        right: Box::new(right),
    }
}
fn left_comb(m: usize) -> MergeTree {
    assert!(m >= 2);
    let mut tree = node(leaf(0), leaf(1));
    for i in 2..m {
        tree = node(tree, leaf(i));
    }
    tree
}
fn balanced_tree(m: usize) -> MergeTree {
    fn build(indices: &[usize]) -> MergeTree {
        if indices.len() == 1 {
            return leaf(indices[0]);
        }
        let mid = indices.len().div_ceil(2);
        node(build(&indices[..mid]), build(&indices[mid..]))
    }
    build(&(0..m).collect::<Vec<_>>())
}
fn all_trees(m: usize) -> Vec<MergeTree> {
    fn build(indices: &[usize]) -> Vec<MergeTree> {
        if indices.len() == 1 {
            return vec![leaf(indices[0])];
        }
        let mut out = Vec::new();
        for cut in 1..indices.len() {
            for left in build(&indices[..cut]) {
                for right in build(&indices[cut..]) {
                    out.push(node(left.clone(), right.clone()));
                }
            }
        }
        out
    }
    build(&(0..m).collect::<Vec<_>>())
}

#[derive(Clone, Debug)]
struct Presentation {
    name: String,
    tree: MergeTree,
    root_slope: bool,
    secant_graph: bool,
}

fn candidates(fixture: &Fixture, m: usize) -> Vec<Presentation> {
    if m == 2 {
        return vec![
            Presentation {
                name: "dense-membership-s3".into(),
                tree: left_comb(2),
                root_slope: false,
                secant_graph: false,
            },
            Presentation {
                name: "split-graph-secant-rootslope".into(),
                tree: left_comb(2),
                root_slope: true,
                secant_graph: true,
            },
        ];
    }
    let _ = fixture;
    let mut out = vec![Presentation {
        name: "raw-chain-s3".into(),
        tree: left_comb(m),
        root_slope: false,
        secant_graph: false,
    }];
    for (index, tree) in all_trees(m).into_iter().enumerate() {
        out.push(Presentation {
            name: format!("rootslope-tree-{index}"),
            tree,
            root_slope: true,
            secant_graph: false,
        });
    }
    out
}

fn incumbent(m: usize) -> Presentation {
    candidates(&f17_fixtures()[0], m).remove(0)
}
fn balanced(fixture: &Fixture, m: usize) -> Presentation {
    if m == 2 {
        return candidates(fixture, 2).remove(1);
    }
    Presentation {
        name: "balanced-rootslope".into(),
        tree: balanced_tree(m),
        root_slope: true,
        secant_graph: false,
    }
}

fn layout(tree: &mut MergeTree, is_root: bool, next: &mut usize, names: &mut Vec<String>) {
    if let MergeTree::Node { id, left, right } = tree {
        if !is_root {
            *id = Some(*next);
            names.push(format!("u{}", *next));
            *next += 1;
        }
        layout(left, false, next, names);
        layout(right, false, next, names);
    }
}

fn param_const(n: usize, value: u64, fld: &Fp64Field) -> ParamMPoly<u64> {
    ParamMPoly::constant(n, value, fld)
}

fn param_semaev_s3(
    x1: &ParamMPoly<u64>,
    x2: &ParamMPoly<u64>,
    x3: &ParamMPoly<u64>,
    a: u64,
    b: u64,
    w: &[u64; 4],
    fld: &Fp64Field,
) -> ParamMPoly<u64> {
    let n = x1.n;
    let d = x1.sub(x2, fld);
    let t1 = d.mul(&d, w, fld).mul(x3, w, fld).mul(x3, w, fld);
    let s = x1.add(x2, fld);
    let pr = x1.mul(x2, w, fld);
    let inner = s
        .mul(&pr.add(&param_const(n, a, fld), fld), w, fld)
        .add(&param_const(n, base::mulm(2, b, fld.p), fld), fld);
    let t2 = inner.mul(x3, w, fld).scale_const(fld.p - 2, fld);
    let q = pr.sub(&param_const(n, a, fld), fld);
    let t3 = q
        .mul(&q, w, fld)
        .sub(&s.scale_const(base::mulm(4, b, fld.p), fld), fld);
    t1.add(&t2, fld).add(&t3, fld)
}

fn param_membership(member: &[u64], n: usize, index: usize, fld: &Fp64Field) -> ParamMPoly<u64> {
    let mut out = ParamMPoly::zero(n);
    let x = ParamMPoly::var(n, index, fld);
    let w = [0, 0, 0, 1];
    for &coefficient in member.iter().rev() {
        out = out
            .mul(&x, &w, fld)
            .add(&param_const(n, coefficient, fld), fld);
    }
    out
}

fn build_param(
    fixture: &Fixture,
    presentation: &Presentation,
    signs: [i8; 2],
    target_count: usize,
) -> ParametricSystem<Fp64Field> {
    build_param_with_beta(fixture, presentation, signs, target_count, 0)
}

fn build_param_with_beta(
    fixture: &Fixture,
    presentation: &Presentation,
    signs: [i8; 2],
    target_count: usize,
    beta: u64,
) -> ParametricSystem<Fp64Field> {
    let p = fixture.curve.p;
    let fld = Fp64Field::new(p);
    let m = target_count;
    let n_vars = m + (m - 2) + usize::from(presentation.root_slope);
    let beta2 = base::mulm(beta, beta, p);
    let beta3 = base::mulm(beta2, beta, p);
    let w_cubic = [
        base::addm(
            base::addm(beta3, base::mulm(fixture.curve.a, beta, p), p),
            fixture.curve.b,
            p,
        ),
        base::addm(base::mulm(3, beta2, p), fixture.curve.a, p),
        base::mulm(3, beta, p),
        1,
    ];
    let mut tree = presentation.tree.clone();
    let mut internal_names = Vec::new();
    let mut next = m;
    layout(&mut tree, true, &mut next, &mut internal_names);
    let mut names: Vec<String> = (0..m).map(|i| format!("x{i}")).collect();
    names.extend(internal_names);
    if presentation.root_slope {
        names.push("lambda".into());
    }

    let mut eqs = Vec::new();
    if !presentation.secant_graph || !fixture.complete_graph {
        for i in 0..m {
            eqs.push(param_membership(&fixture.member, n_vars, i, &fld));
        }
    }

    let xr_pp = ParamPoly::xr(1, beta, &fld);
    let yr_pp = ParamPoly::yr(&fld);
    let xr = ParamMPoly::from_param(n_vars, xr_pp.clone());
    let yr = ParamMPoly::from_param(n_vars, yr_pp.clone());

    fn emit(
        tree: &MergeTree,
        is_root: bool,
        n_vars: usize,
        root_slope: bool,
        xr: &ParamMPoly<u64>,
        _yr: &ParamMPoly<u64>,
        a: u64,
        b: u64,
        w: &[u64; 4],
        fld: &Fp64Field,
        eqs: &mut Vec<ParamMPoly<u64>>,
    ) -> ParamMPoly<u64> {
        match tree {
            MergeTree::Leaf(index) => ParamMPoly::var(n_vars, *index, fld),
            MergeTree::Node { id, left, right } => {
                let left_value = emit(left, false, n_vars, root_slope, xr, _yr, a, b, w, fld, eqs);
                let right_value =
                    emit(right, false, n_vars, root_slope, xr, _yr, a, b, w, fld, eqs);
                if is_root && root_slope {
                    let lambda = ParamMPoly::var(n_vars, n_vars - 1, fld);
                    let tilde_l = left_value.sub(xr, fld);
                    let tilde_r = right_value.sub(xr, fld);
                    let q1 = tilde_l
                        .add(&tilde_r, fld)
                        .sub(&lambda.mul(&lambda, w, fld), fld)
                        .add(&xr.scale_const(3, fld), fld);
                    let a4 = xr
                        .mul(xr, w, fld)
                        .scale_const(3, fld)
                        .add(&param_const(n_vars, a, fld), fld);
                    let q2 = tilde_l
                        .mul(&tilde_r, w, fld)
                        .sub(
                            &lambda.scale_param(&ParamPoly::yr(fld).scale(2, fld), w, fld),
                            fld,
                        )
                        .sub(&a4, fld);
                    eqs.push(q1);
                    eqs.push(q2);
                    ParamMPoly::zero(n_vars)
                } else if is_root {
                    eqs.push(param_semaev_s3(&left_value, &right_value, xr, a, b, w, fld));
                    ParamMPoly::zero(n_vars)
                } else {
                    let variable = ParamMPoly::var(n_vars, id.expect("internal layout"), fld);
                    eqs.push(param_semaev_s3(
                        &left_value,
                        &right_value,
                        &variable,
                        a,
                        b,
                        w,
                        fld,
                    ));
                    variable
                }
            }
        }
    }

    let _ = emit(
        &tree,
        true,
        n_vars,
        presentation.root_slope,
        &xr,
        &yr,
        fixture.curve.a,
        fixture.curve.b,
        &w_cubic,
        &fld,
        &mut eqs,
    );

    if presentation.secant_graph {
        let lambda = ParamMPoly::var(n_vars, n_vars - 1, &fld);
        for (slot, sign) in signs.into_iter().enumerate() {
            let x = ParamMPoly::var(n_vars, slot, &fld);
            let mut h_value = ParamMPoly::zero(n_vars);
            for &coefficient in fixture.h.iter().rev() {
                h_value = h_value
                    .mul(&x, &w_cubic, &fld)
                    .add(&param_const(n_vars, coefficient, &fld), &fld);
            }
            if sign < 0 {
                h_value = h_value.scale_const(p - 1, &fld);
            }
            let line = lambda.mul(&x.sub(&xr, &fld), &w_cubic, &fld);
            eqs.push(h_value.sub(&line, &fld).add(&yr, &fld));
        }
    }

    let max_z_deg = eqs
        .iter()
        .flat_map(|f| f.terms.values().map(ParamPoly::max_z_deg))
        .max()
        .unwrap_or(0);
    ParametricSystem {
        fld,
        curve_a: fixture.curve.a,
        curve_b: fixture.curve.b,
        alpha: 1,
        alpha_inv: 1,
        beta,
        c_top: 0,
        w_cubic,
        m,
        t: fixture.d,
        formulation: FormulationKind::DicksonT2RRUnweighted,
        n_vars,
        var_names: names,
        var_roles: vec![VarRole::BalInternalU(0); n_vars],
        weights: vec![1; n_vars],
        c_var_indices: Vec::new(),
        bal_z0_indices: Vec::new(),
        eqs,
        max_z_deg,
    }
}

fn instantiate(param: &ParametricSystem<Fp64Field>, target: base::AffinePt) -> (Vec<MPoly>, u64) {
    let mut ops = 0;
    let raw = param.instantiate_at_target(target.x, target.y, &mut ops);
    let eqs = raw
        .into_iter()
        .map(|terms| {
            let mut poly = MPoly::zero(param.n_vars);
            for (exponents, coefficient) in terms {
                poly.terms.insert(exponents, coefficient);
            }
            poly
        })
        .filter(|poly| !poly.is_zero())
        .collect();
    (eqs, ops)
}

#[derive(Clone, Debug)]
struct NumericalSystem {
    param: ParametricSystem<Fp64Field>,
    eqs: Vec<MPoly>,
    build_ops: u64,
}

fn numerical_systems(
    fixture: &Fixture,
    presentation: &Presentation,
    target: base::AffinePt,
) -> Vec<NumericalSystem> {
    let branches: Vec<[i8; 2]> = if presentation.secant_graph {
        vec![[1, 1], [1, -1], [-1, 1], [-1, -1]]
    } else {
        vec![[1, 1]]
    };
    branches
        .into_iter()
        .map(|signs| {
            let param = build_param(
                fixture,
                presentation,
                signs,
                presentation_arity(presentation),
            );
            let (eqs, build_ops) = instantiate(&param, target);
            NumericalSystem {
                param,
                eqs,
                build_ops,
            }
        })
        .collect()
}

fn presentation_arity(presentation: &Presentation) -> usize {
    fn leaves(tree: &MergeTree) -> usize {
        match tree {
            MergeTree::Leaf(_) => 1,
            MergeTree::Node { left, right, .. } => leaves(left) + leaves(right),
        }
    }
    leaves(&presentation.tree)
}

fn eval_mpoly_counted(poly: &MPoly, values: &[u64], field: &mut CountField) -> u64 {
    let mut acc = 0;
    for (exponents, &coefficient) in &poly.terms {
        let mut term = coefficient;
        for (index, &exponent) in exponents.iter().enumerate() {
            for _ in 0..exponent {
                term = field.mul(term, values[index]);
            }
        }
        acc = field.add(acc, term);
    }
    acc
}

fn root_slope_lambda(
    field: &mut CountField,
    left: base::AffinePt,
    right: base::AffinePt,
    target: base::AffinePt,
    a: u64,
) -> u64 {
    let ul = field.sub(left.x, target.x);
    let ur = field.sub(right.x, target.x);
    let r2 = field.mul(target.x, target.x);
    let triple = field.mul(3, r2);
    let a4 = field.add(triple, a);
    let product = field.mul(ul, ur);
    let numerator = field.sub(product, a4);
    let denominator = field.mul(2, target.y);
    let inverse = field.inv(denominator);
    field.mul(numerator, inverse)
}

fn assignment_for_tuple(
    fixture: &Fixture,
    presentation: &Presentation,
    target: base::AffinePt,
    pts: &[base::AffinePt],
    field: &mut CountField,
) -> Result<Vec<u64>, String> {
    let m = pts.len();
    let mut assignment = vec![0; m + (m - 2) + usize::from(presentation.root_slope)];
    let mut tree = presentation.tree.clone();
    let mut internal_names = Vec::new();
    let mut next_internal = m;
    layout(&mut tree, true, &mut next_internal, &mut internal_names);
    for (i, pt) in pts.iter().enumerate() {
        assignment[i] = pt.x;
    }
    fn visit_curve(
        tree: &MergeTree,
        is_root: bool,
        root_slope: bool,
        pts: &[base::AffinePt],
        curve: &ToyCurve,
        target: base::AffinePt,
        assignment: &mut [u64],
        field: &mut CountField,
    ) -> Result<base::AffinePt, String> {
        match tree {
            MergeTree::Leaf(index) => Ok(pts[*index]),
            MergeTree::Node { id, left, right } => {
                let left_value = visit_curve(
                    left, false, root_slope, pts, curve, target, assignment, field,
                )?;
                let right_value = visit_curve(
                    right, false, root_slope, pts, curve, target, assignment, field,
                )?;
                let sum = field
                    .point_add(curve, Some(left_value), Some(right_value))
                    .unwrap_or(base::AffinePt::INFINITY);
                if sum.infinity && !is_root {
                    return Err("exceptional internal identity".into());
                }
                if is_root && root_slope {
                    let index = assignment.len() - 1;
                    assignment[index] =
                        root_slope_lambda(field, left_value, right_value, target, curve.a);
                } else if !is_root {
                    assignment[id.expect("internal id")] = sum.x;
                }
                Ok(sum)
            }
        }
    }
    let _ = visit_curve(
        &tree,
        true,
        presentation.root_slope,
        pts,
        &fixture.curve,
        target,
        &mut assignment,
        field,
    )?;
    Ok(assignment)
}

#[derive(Clone, Debug, Default, Serialize)]
struct MatrixStats {
    f4_queries: u64,
    f4_inconsistent: u64,
    f4_sat: u64,
    f4_timeouts: u64,
    f4_capped: u64,
    macaulay_rows: u64,
    peak_rows: u64,
    peak_cols: u64,
    max_degree: u32,
    field_ops: u64,
    inversions: u64,
    build_ops: u64,
}

impl MatrixStats {
    fn charged(&self) -> u64 {
        self.field_ops + INV_COST * self.inversions + self.build_ops
    }
}

#[derive(Clone, Debug, Default, Serialize)]
struct ScanStats {
    x_candidates: u64,
    sign_candidates: u64,
    exceptional_candidates: u64,
    polynomial_zero_candidates: u64,
    wrong_target_fibers: u64,
    invalid_fibers: u64,
    witnesses: u64,
    duplicate_witnesses: u64,
    build_ops: u64,
    ops: FieldOps,
}

#[derive(Clone, Debug, Default, Serialize)]
struct RankStats {
    rank: usize,
    duplicate_rows: u64,
    ops: FieldOps,
}

#[derive(Clone, Debug)]
struct RankTracker {
    modulus: u64,
    pivots: BTreeMap<usize, Vec<(usize, u64)>>,
    stats: RankStats,
}

impl RankTracker {
    fn new(modulus: u64) -> Self {
        Self {
            modulus,
            pivots: BTreeMap::new(),
            stats: RankStats::default(),
        }
    }
    fn insert(&mut self, row: &[(usize, u64)]) {
        let mut field = CountField::new(self.modulus);
        let mut work: BTreeMap<usize, u64> = row.iter().copied().collect();
        loop {
            work.retain(|_, value| *value != 0);
            let Some(&lead) = work.keys().next() else {
                self.stats.duplicate_rows += 1;
                self.stats.ops.add_assign(&field.ops);
                return;
            };
            if let Some(pivot) = self.pivots.get(&lead).cloned() {
                let factor = work[&lead];
                for (column, value) in pivot {
                    let current = work.get(&column).copied().unwrap_or(0);
                    let product = field.mul(factor, value);
                    let next = field.sub(current, product);
                    if next == 0 {
                        work.remove(&column);
                    } else {
                        work.insert(column, next);
                    }
                }
            } else {
                let inverse = field.inv(work[&lead]);
                let normalized: Vec<(usize, u64)> = work
                    .into_iter()
                    .map(|(column, value)| (column, field.mul(value, inverse)))
                    .collect();
                self.pivots.insert(lead, normalized);
                self.stats.rank += 1;
                self.stats.ops.add_assign(&field.ops);
                return;
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
struct TargetOutcome {
    witnesses: BTreeSet<Vec<usize>>,
    exceptional: BTreeSet<Vec<usize>>,
    matrix: MatrixStats,
    scan: ScanStats,
    replay_queries: u64,
    replay_certified_unsat: u64,
    replay_fallbacks: u64,
    replay_ops: u64,
    replay_inversions: u64,
    replay_false_negatives: u64,
    false_negatives: u64,
    exact_scan_fallbacks: u64,
    wall_ms: f64,
}

fn recovered_union(item: &TargetOutcome) -> BTreeSet<Vec<usize>> {
    item.witnesses.union(&item.exceptional).cloned().collect()
}

fn relation_row(
    fixture: &Fixture,
    tuple: &[usize],
    signed: &[base::AffinePt],
) -> Vec<(usize, u64)> {
    let canonical = fixture.canonical_lifts();
    let mut row = BTreeMap::new();
    for (&x_index, pt) in tuple.iter().zip(signed) {
        let coefficient = if pt.y == canonical[x_index].y {
            1
        } else {
            fixture.curve.order - 1
        };
        let entry = row.entry(x_index).or_insert(0);
        *entry = base::addm(*entry, coefficient, fixture.curve.order);
    }
    row.into_iter().filter(|&(_, value)| value != 0).collect()
}

fn tuple_from_indices(fixture: &Fixture, x_indices: &[usize], signs: usize) -> Vec<base::AffinePt> {
    x_indices
        .iter()
        .enumerate()
        .map(|(i, &x_index)| {
            let canonical = fixture
                .curve
                .lift(fixture.xs[x_index])
                .expect("fixture lift");
            if (signs >> i) & 1 == 0 {
                canonical
            } else {
                fixture.curve.neg(canonical)
            }
        })
        .collect()
}

fn decode_x_indices(mut encoded: usize, m: usize, b: usize) -> Vec<usize> {
    let mut out = vec![0; m];
    for slot in out.iter_mut().rev() {
        *slot = encoded % b;
        encoded /= b;
    }
    out
}

fn exact_scan(
    fixture: &Fixture,
    presentation: &Presentation,
    target: base::AffinePt,
    group_only: bool,
) -> (BTreeSet<Vec<usize>>, BTreeSet<Vec<usize>>, ScanStats) {
    let m = presentation_arity(presentation);
    let b = fixture.xs.len();
    let x_total = b.pow(m as u32);
    let sign_total = 1usize << m;
    let mut stats = ScanStats::default();
    let mut witnesses = BTreeSet::new();
    let mut exceptional = BTreeSet::new();
    let mut field = CountField::new(fixture.curve.p);
    let numerical = if group_only {
        Vec::new()
    } else {
        numerical_systems(fixture, presentation, target)
    };
    stats.build_ops = numerical.iter().map(|system| system.build_ops).sum();
    for encoded in 0..x_total {
        stats.x_candidates += 1;
        let x_indices = decode_x_indices(encoded, m, b);
        for sign_mask in 0..sign_total {
            stats.sign_candidates += 1;
            let pts = tuple_from_indices(fixture, &x_indices, sign_mask);
            let tuple_key = x_indices
                .iter()
                .enumerate()
                .map(|(i, &x)| 2 * x + ((sign_mask >> i) & 1))
                .collect::<Vec<_>>();
            // Charge every independent group-replay addition, including the identity fold.
            let full_sum = field.point_sum(&fixture.curve, &pts);
            if group_only {
                if full_sum == target {
                    witnesses.insert(tuple_key);
                }
                continue;
            }
            let mut field_for_assignment = CountField::new(fixture.curve.p);
            let assignment = assignment_for_tuple(
                fixture,
                presentation,
                target,
                &pts,
                &mut field_for_assignment,
            );
            field.ops.add_assign(&field_for_assignment.ops);
            let Ok(assignment) = assignment else {
                stats.exceptional_candidates += 1;
                if full_sum == target {
                    exceptional.insert(tuple_key);
                }
                continue;
            };
            for system in &numerical {
                let branch_zero = system
                    .eqs
                    .iter()
                    .all(|poly| eval_mpoly_counted(poly, &assignment, &mut field) == 0);
                if branch_zero {
                    stats.polynomial_zero_candidates += 1;
                    if full_sum == target {
                        if !witnesses.insert(tuple_key.clone()) {
                            stats.duplicate_witnesses += 1;
                        }
                    } else if full_sum == fixture.curve.neg(target) {
                        stats.wrong_target_fibers += 1;
                    } else {
                        stats.invalid_fibers += 1;
                    }
                    break;
                }
            }
        }
    }
    stats.witnesses = witnesses.len() as u64;
    stats.ops = field.ops;
    (witnesses, exceptional, stats)
}

fn direct_reference(
    fixture: &Fixture,
    m: usize,
) -> (
    BTreeMap<base::AffinePt, BTreeSet<Vec<usize>>>,
    BTreeSet<Vec<usize>>,
    FieldOps,
) {
    let b = fixture.xs.len();
    let x_total = b.pow(m as u32);
    let sign_total = 1usize << m;
    let mut reference: BTreeMap<base::AffinePt, BTreeSet<Vec<usize>>> = BTreeMap::new();
    let mut identity = BTreeSet::new();
    let mut field = CountField::new(fixture.curve.p);
    for encoded in 0..x_total {
        let x_indices = decode_x_indices(encoded, m, b);
        for sign_mask in 0..sign_total {
            let pts = tuple_from_indices(fixture, &x_indices, sign_mask);
            let tuple_key = x_indices
                .iter()
                .enumerate()
                .map(|(i, &x)| 2 * x + ((sign_mask >> i) & 1))
                .collect::<Vec<_>>();
            let sum = pts.iter().fold(base::AffinePt::INFINITY, |acc, &pt| {
                field
                    .point_add(&fixture.curve, Some(acc), Some(pt))
                    .unwrap_or(base::AffinePt::INFINITY)
            });
            if sum.infinity {
                identity.insert(tuple_key);
            } else {
                reference.entry(sum).or_default().insert(tuple_key);
            }
        }
    }
    (reference, identity, field.ops)
}

fn reference_rank(
    fixture: &Fixture,
    reference: &BTreeMap<base::AffinePt, BTreeSet<Vec<usize>>>,
) -> RankTracker {
    let mut rank = RankTracker::new(fixture.curve.order);
    for rows in reference.values() {
        for tuple in rows {
            let signed: Vec<base::AffinePt> = tuple
                .iter()
                .map(|&key| {
                    let canonical = fixture
                        .curve
                        .lift(fixture.xs[key / 2])
                        .expect("reference lift");
                    if key & 1 == 0 {
                        canonical
                    } else {
                        fixture.curve.neg(canonical)
                    }
                })
                .collect();
            let x_indices: Vec<usize> = tuple.iter().map(|key| key / 2).collect();
            let row = relation_row(fixture, &x_indices, &signed);
            rank.insert(&row);
        }
    }
    rank
}

fn panel_reference_rank(
    fixture: &Fixture,
    targets: &[base::AffinePt],
    reference: &BTreeMap<base::AffinePt, BTreeSet<Vec<usize>>>,
) -> RankTracker {
    let selected: BTreeMap<base::AffinePt, BTreeSet<Vec<usize>>> = targets
        .iter()
        .filter_map(|&target| reference.get(&target).map(|rows| (target, rows.clone())))
        .collect();
    reference_rank(fixture, &selected)
}

fn cold_filter(
    fixture: &Fixture,
    presentation: &Presentation,
    target: base::AffinePt,
    cfg: &WF4Config,
) -> (bool, MatrixStats) {
    let systems = numerical_systems(fixture, presentation, target);
    let mut stats = MatrixStats::default();
    let mut all_inconsistent = true;
    for system in systems {
        stats.f4_queries += 1;
        stats.build_ops += system.build_ops;
        let result = base::wf4_solve_gb(&system.eqs, &system.param.weights, fixture.curve.p, cfg);
        stats.macaulay_rows += result.metrics.total_macaulay_rows as u64;
        stats.peak_rows = stats.peak_rows.max(result.metrics.max_rows as u64);
        stats.peak_cols = stats.peak_cols.max(result.metrics.max_cols as u64);
        stats.max_degree = stats.max_degree.max(result.metrics.degree_reached_weighted);
        stats.field_ops += result.metrics.field_ops;
        stats.inversions += result.metrics.inv_count;
        if result.metrics.timed_out {
            stats.f4_timeouts += 1;
        }
        if result.metrics.capped {
            stats.f4_capped += 1;
        }
        if result.metrics.inconsistent {
            stats.f4_inconsistent += 1;
        } else {
            stats.f4_sat += 1;
            all_inconsistent = false;
        }
    }
    (all_inconsistent, stats)
}

fn run_cold_target(
    fixture: &Fixture,
    presentation: &Presentation,
    target: base::AffinePt,
    expected: Option<&BTreeSet<Vec<usize>>>,
    cfg: &WF4Config,
) -> TargetOutcome {
    let started = Instant::now();
    let mut outcome = TargetOutcome::default();
    let (certified_unsat, matrix) = cold_filter(fixture, presentation, target, cfg);
    outcome.matrix = matrix;
    let needs_scan = !certified_unsat || expected.is_some_and(|rows| !rows.is_empty());
    if certified_unsat && expected.is_some_and(|rows| !rows.is_empty()) {
        outcome.false_negatives += 1;
        outcome.exact_scan_fallbacks += 1;
    }
    if needs_scan {
        let (witnesses, exceptional, scan) = exact_scan(fixture, presentation, target, false);
        outcome.witnesses = witnesses;
        outcome.exceptional = exceptional;
        outcome.scan = scan;
    }
    outcome.wall_ms = started.elapsed().as_secs_f64() * 1e3;
    outcome
}

fn run_direct_target(fixture: &Fixture, m: usize, target: base::AffinePt) -> TargetOutcome {
    let started = Instant::now();
    let presentation = incumbent(m);
    let (witnesses, exceptional, scan) = exact_scan(fixture, &presentation, target, true);
    TargetOutcome {
        witnesses,
        exceptional,
        scan,
        wall_ms: started.elapsed().as_secs_f64() * 1e3,
        ..TargetOutcome::default()
    }
}

fn merge_outcome(
    total: &mut TargetOutcome,
    item: TargetOutcome,
    fixture: &Fixture,
    rank: &mut RankTracker,
) {
    total.matrix.f4_queries += item.matrix.f4_queries;
    total.matrix.f4_inconsistent += item.matrix.f4_inconsistent;
    total.matrix.f4_sat += item.matrix.f4_sat;
    total.matrix.f4_timeouts += item.matrix.f4_timeouts;
    total.matrix.f4_capped += item.matrix.f4_capped;
    total.matrix.macaulay_rows += item.matrix.macaulay_rows;
    total.matrix.peak_rows = total.matrix.peak_rows.max(item.matrix.peak_rows);
    total.matrix.peak_cols = total.matrix.peak_cols.max(item.matrix.peak_cols);
    total.matrix.max_degree = total.matrix.max_degree.max(item.matrix.max_degree);
    total.matrix.field_ops += item.matrix.field_ops;
    total.matrix.inversions += item.matrix.inversions;
    total.matrix.build_ops += item.matrix.build_ops;
    total.scan.x_candidates += item.scan.x_candidates;
    total.scan.sign_candidates += item.scan.sign_candidates;
    total.scan.exceptional_candidates += item.scan.exceptional_candidates;
    total.scan.polynomial_zero_candidates += item.scan.polynomial_zero_candidates;
    total.scan.wrong_target_fibers += item.scan.wrong_target_fibers;
    total.scan.invalid_fibers += item.scan.invalid_fibers;
    total.scan.witnesses += item.scan.witnesses;
    total.scan.duplicate_witnesses += item.scan.duplicate_witnesses;
    total.scan.build_ops += item.scan.build_ops;
    total.scan.ops.add_assign(&item.scan.ops);
    total.replay_queries += item.replay_queries;
    total.replay_certified_unsat += item.replay_certified_unsat;
    total.replay_fallbacks += item.replay_fallbacks;
    total.replay_ops += item.replay_ops;
    total.replay_inversions += item.replay_inversions;
    total.replay_false_negatives += item.replay_false_negatives;
    total.false_negatives += item.false_negatives;
    total.exact_scan_fallbacks += item.exact_scan_fallbacks;
    total.wall_ms += item.wall_ms;
    for tuple in item.witnesses.iter().chain(item.exceptional.iter()) {
        let signed: Vec<base::AffinePt> = tuple
            .iter()
            .map(|&key| {
                let x_index = key / 2;
                let canonical = fixture.curve.lift(fixture.xs[x_index]).expect("lift");
                if key & 1 == 0 {
                    canonical
                } else {
                    fixture.curve.neg(canonical)
                }
            })
            .collect();
        let x_indices: Vec<usize> = tuple.iter().map(|key| key / 2).collect();
        let row = relation_row(fixture, &x_indices, &signed);
        rank.insert(&row);
    }
    total.witnesses.extend(item.witnesses);
    total.exceptional.extend(item.exceptional);
}

fn outcome_charged(outcome: &TargetOutcome, rank: &RankStats) -> u64 {
    outcome.matrix.charged()
        + outcome.scan.build_ops
        + outcome.scan.ops.charged()
        + outcome.replay_ops
        + INV_COST * outcome.replay_inversions
        + rank.ops.charged()
}

#[derive(Clone, Debug, Serialize)]
struct TargetRow {
    cell: String,
    arm: String,
    presentation: String,
    replicate: usize,
    target: [u64; 2],
    expected_witnesses: usize,
    recovered_witnesses: usize,
    exceptional_witnesses: usize,
    missing_witnesses: usize,
    unexpected_witnesses: usize,
    replay_false_negatives: u64,
    false_negatives: u64,
    exact_scan_fallbacks: u64,
    f4_inconsistent: u64,
    f4_sat: u64,
    f4_timeouts: u64,
    f4_capped: u64,
    x_candidates: u64,
    sign_candidates: u64,
    polynomial_zero_candidates: u64,
    wrong_target_fibers: u64,
    invalid_fibers: u64,
    charged_muladd_equiv: u64,
    wall_ms: f64,
}

#[derive(Clone, Debug, Default, Serialize)]
struct ArmSummary {
    cell: String,
    arm: String,
    presentation: String,
    replicate: usize,
    unique_targets: usize,
    training_queries: u64,
    evaluation_queries: u64,
    matrix: MatrixStats,
    scan: ScanStats,
    rank: RankStats,
    expected_rank: usize,
    replay_queries: u64,
    replay_certified_unsat: u64,
    replay_fallbacks: u64,
    replay_ops: u64,
    replay_inversions: u64,
    replay_false_negatives: u64,
    cone_learn_ops: u64,
    cone_learn_inversions: u64,
    cone_learning_attempts: u64,
    cone_beta: u64,
    cone_failure_counts: BTreeMap<String, u64>,
    cone_status: String,
    false_negatives: u64,
    exact_scan_fallbacks: u64,
    expected_witnesses: u64,
    recovered_witnesses: u64,
    exceptional_witnesses: u64,
    missing_witnesses: u64,
    unexpected_witnesses: u64,
    charged_muladd_equiv: u64,
    wall_ms: f64,
    audit_wall_ms: f64,
}

fn summarize(
    cell: &str,
    arm: &str,
    presentation: &str,
    replicate: usize,
    targets: &[base::AffinePt],
    expected: &BTreeMap<base::AffinePt, BTreeSet<Vec<usize>>>,
    total: &TargetOutcome,
    rank: RankTracker,
    training_queries: u64,
    evaluation_queries: u64,
    started: Instant,
) -> (ArmSummary, Vec<TargetRow>) {
    let mut summary = ArmSummary {
        cell: cell.into(),
        arm: arm.into(),
        presentation: presentation.into(),
        replicate,
        unique_targets: targets.len(),
        training_queries,
        evaluation_queries,
        matrix: total.matrix.clone(),
        scan: total.scan.clone(),
        rank: rank.stats.clone(),
        replay_queries: total.replay_queries,
        replay_certified_unsat: total.replay_certified_unsat,
        replay_fallbacks: total.replay_fallbacks,
        replay_ops: total.replay_ops,
        replay_inversions: total.replay_inversions,
        replay_false_negatives: total.replay_false_negatives,
        cone_status: String::new(),
        false_negatives: total.false_negatives,
        exact_scan_fallbacks: total.exact_scan_fallbacks,
        wall_ms: started.elapsed().as_secs_f64() * 1e3,
        ..ArmSummary::default()
    };
    let mut rows = Vec::new();
    for &target in targets {
        let expected_rows = expected.get(&target).cloned().unwrap_or_default();
        let expected_count = expected_rows.len() as u64;
        summary.expected_witnesses += expected_count;
        // Per-target recovery is filled by the caller's target rows; aggregate parity is checked below.
        rows.push(TargetRow {
            cell: cell.into(),
            arm: arm.into(),
            presentation: presentation.into(),
            replicate,
            target: [target.x, target.y],
            expected_witnesses: expected_count as usize,
            recovered_witnesses: 0,
            exceptional_witnesses: 0,
            missing_witnesses: 0,
            unexpected_witnesses: 0,
            replay_false_negatives: 0,
            false_negatives: 0,
            exact_scan_fallbacks: 0,
            f4_inconsistent: 0,
            f4_sat: 0,
            f4_timeouts: 0,
            f4_capped: 0,
            x_candidates: 0,
            sign_candidates: 0,
            polynomial_zero_candidates: 0,
            wrong_target_fibers: 0,
            invalid_fibers: 0,
            charged_muladd_equiv: 0,
            wall_ms: 0.0,
        });
    }
    summary.charged_muladd_equiv = outcome_charged(total, &rank.stats);
    (summary, rows)
}

fn cfg() -> WF4Config {
    WF4Config {
        max_wdegree: 10_000_000,
        max_cols_cap: 200_000,
        max_nnz_cap: 20_000_000,
        budget: Some(Duration::from_secs(2)),
    }
}

fn run_standard_arm(
    fixture: &Fixture,
    m: usize,
    arm: &str,
    presentation: &Presentation,
    replicate: usize,
    targets: &[base::AffinePt],
    reference: &BTreeMap<base::AffinePt, BTreeSet<Vec<usize>>>,
) -> (ArmSummary, Vec<TargetRow>) {
    let started = Instant::now();
    let mut total = TargetOutcome::default();
    let mut rank = RankTracker::new(fixture.curve.order);
    let mut rows = Vec::new();
    for &target in targets {
        let expected_rows = reference.get(&target).cloned().unwrap_or_default();
        let item = run_cold_target(fixture, presentation, target, Some(&expected_rows), &cfg());
        let recovered = recovered_union(&item);
        let row = TargetRow {
            cell: fixture.cell_key(m),
            arm: arm.into(),
            presentation: presentation.name.clone(),
            replicate,
            target: [target.x, target.y],
            expected_witnesses: expected_rows.len(),
            recovered_witnesses: recovered.len(),
            exceptional_witnesses: item.exceptional.len(),
            missing_witnesses: expected_rows.difference(&recovered).count(),
            unexpected_witnesses: recovered.difference(&expected_rows).count(),
            replay_false_negatives: item.replay_false_negatives,
            false_negatives: item.false_negatives,
            exact_scan_fallbacks: item.exact_scan_fallbacks,
            f4_inconsistent: item.matrix.f4_inconsistent,
            f4_sat: item.matrix.f4_sat,
            f4_timeouts: item.matrix.f4_timeouts,
            f4_capped: item.matrix.f4_capped,
            x_candidates: item.scan.x_candidates,
            sign_candidates: item.scan.sign_candidates,
            polynomial_zero_candidates: item.scan.polynomial_zero_candidates,
            wrong_target_fibers: item.scan.wrong_target_fibers,
            invalid_fibers: item.scan.invalid_fibers,
            charged_muladd_equiv: outcome_charged(&item, &RankStats::default()),
            wall_ms: item.wall_ms,
        };
        rows.push(row);
        merge_outcome(&mut total, item, fixture, &mut rank);
    }
    let (mut summary, _) = summarize(
        &fixture.cell_key(m),
        arm,
        &presentation.name,
        replicate,
        targets,
        reference,
        &total,
        rank,
        0,
        targets.len() as u64,
        started,
    );
    summary.expected_witnesses = targets
        .iter()
        .map(|target| reference.get(target).map_or(0, BTreeSet::len))
        .sum::<usize>() as u64;
    summary.expected_rank = panel_reference_rank(fixture, targets, reference).stats.rank;
    summary.recovered_witnesses = recovered_union(&total).len() as u64;
    summary.exceptional_witnesses = total.exceptional.len() as u64;
    summary.missing_witnesses = rows.iter().map(|row| row.missing_witnesses as u64).sum();
    summary.unexpected_witnesses = rows.iter().map(|row| row.unexpected_witnesses as u64).sum();
    (summary, rows)
}

fn run_direct_arm(
    fixture: &Fixture,
    m: usize,
    replicate: usize,
    targets: &[base::AffinePt],
    reference: &BTreeMap<base::AffinePt, BTreeSet<Vec<usize>>>,
) -> (ArmSummary, Vec<TargetRow>) {
    let started = Instant::now();
    let mut total = TargetOutcome::default();
    let mut rank = RankTracker::new(fixture.curve.order);
    let mut rows = Vec::new();
    for &target in targets {
        let expected_rows = reference.get(&target).cloned().unwrap_or_default();
        let item = run_direct_target(fixture, m, target);
        let recovered = recovered_union(&item);
        rows.push(TargetRow {
            cell: fixture.cell_key(m),
            arm: "direct-public-scan".into(),
            presentation: "group-only".into(),
            replicate,
            target: [target.x, target.y],
            expected_witnesses: expected_rows.len(),
            recovered_witnesses: recovered.len(),
            exceptional_witnesses: 0,
            missing_witnesses: expected_rows.difference(&recovered).count(),
            unexpected_witnesses: recovered.difference(&expected_rows).count(),
            replay_false_negatives: 0,
            false_negatives: 0,
            exact_scan_fallbacks: 0,
            f4_inconsistent: 0,
            f4_sat: 0,
            f4_timeouts: 0,
            f4_capped: 0,
            x_candidates: item.scan.x_candidates,
            sign_candidates: item.scan.sign_candidates,
            polynomial_zero_candidates: 0,
            wrong_target_fibers: 0,
            invalid_fibers: 0,
            charged_muladd_equiv: outcome_charged(&item, &RankStats::default()),
            wall_ms: item.wall_ms,
        });
        merge_outcome(&mut total, item, fixture, &mut rank);
    }
    let (mut summary, _) = summarize(
        &fixture.cell_key(m),
        "direct-public-scan",
        "group-only",
        replicate,
        targets,
        reference,
        &total,
        rank,
        0,
        targets.len() as u64,
        started,
    );
    summary.expected_witnesses = targets
        .iter()
        .map(|target| reference.get(target).map_or(0, BTreeSet::len))
        .sum::<usize>() as u64;
    summary.expected_rank = panel_reference_rank(fixture, targets, reference).stats.rank;
    summary.recovered_witnesses = recovered_union(&total).len() as u64;
    summary.missing_witnesses = rows.iter().map(|row| row.missing_witnesses as u64).sum();
    summary.unexpected_witnesses = rows.iter().map(|row| row.unexpected_witnesses as u64).sum();
    (summary, rows)
}

fn derived_seed(stream: &str, replicate: usize, cell: &str) -> u64 {
    let mut hash = Sha256::new();
    hash.update(STUDY.as_bytes());
    hash.update([0]);
    hash.update(stream.as_bytes());
    hash.update([0]);
    hash.update((replicate as u32).to_be_bytes());
    hash.update(cell.as_bytes());
    let digest = hash.finalize();
    let cell_hash = Sha256::digest(cell.as_bytes());
    u64::from_be_bytes(digest[..8].try_into().unwrap())
        ^ u64::from_be_bytes(cell_hash[..8].try_into().unwrap())
}

fn run_gag_arm(
    fixture: &Fixture,
    m: usize,
    replicate: usize,
    targets: &[base::AffinePt],
    reference: &BTreeMap<base::AffinePt, BTreeSet<Vec<usize>>>,
    cone: bool,
) -> (ArmSummary, Vec<TargetRow>) {
    let started = Instant::now();
    let cell = fixture.cell_key(m);
    let training: Vec<base::AffinePt> = targets.iter().take(TRAINING_TARGETS).copied().collect();
    let evaluation: Vec<base::AffinePt> = targets.iter().skip(TRAINING_TARGETS).copied().collect();
    let candidates = candidates(fixture, m);
    let mut best: Option<(u64, usize, RankTracker)> = None;
    let mut planning_queries = 0;
    let mut total = TargetOutcome::default();
    let mut planning_rank = RankTracker::new(fixture.curve.order);
    let mut rows = Vec::new();
    for (index, presentation) in candidates.iter().enumerate() {
        let mut candidate_total = TargetOutcome::default();
        let mut candidate_rank = RankTracker::new(fixture.curve.order);
        let mut candidate_rows = Vec::new();
        for &target in &training {
            let expected_rows = reference.get(&target).cloned().unwrap_or_default();
            let item = run_cold_target(fixture, presentation, target, Some(&expected_rows), &cfg());
            planning_queries += 1;
            let recovered = recovered_union(&item);
            candidate_rows.push(TargetRow {
                cell: cell.clone(),
                arm: if cone {
                    "cone-replay-plan".into()
                } else {
                    "gag-selected-plan".into()
                },
                presentation: presentation.name.clone(),
                replicate,
                target: [target.x, target.y],
                expected_witnesses: expected_rows.len(),
                recovered_witnesses: recovered.len(),
                exceptional_witnesses: item.exceptional.len(),
                missing_witnesses: expected_rows.difference(&recovered).count(),
                unexpected_witnesses: recovered.difference(&expected_rows).count(),
                replay_false_negatives: item.replay_false_negatives,
                false_negatives: item.false_negatives,
                exact_scan_fallbacks: item.exact_scan_fallbacks,
                f4_inconsistent: item.matrix.f4_inconsistent,
                f4_sat: item.matrix.f4_sat,
                f4_timeouts: item.matrix.f4_timeouts,
                f4_capped: item.matrix.f4_capped,
                x_candidates: item.scan.x_candidates,
                sign_candidates: item.scan.sign_candidates,
                polynomial_zero_candidates: item.scan.polynomial_zero_candidates,
                wrong_target_fibers: item.scan.wrong_target_fibers,
                invalid_fibers: item.scan.invalid_fibers,
                charged_muladd_equiv: outcome_charged(&item, &RankStats::default()),
                wall_ms: item.wall_ms,
            });
            merge_outcome(&mut candidate_total, item, fixture, &mut candidate_rank);
        }
        let charged = outcome_charged(&candidate_total, &candidate_rank.stats);
        let semantic_ok = candidate_rows
            .iter()
            .all(|row| row.missing_witnesses == 0 && row.unexpected_witnesses == 0);
        merge_outcome(
            &mut total,
            candidate_total.clone(),
            fixture,
            &mut planning_rank,
        );
        rows.extend(candidate_rows);
        if semantic_ok
            && best
                .as_ref()
                .is_none_or(|(best_cost, _, _)| charged < *best_cost)
        {
            best = Some((charged, index, candidate_rank));
        }
    }
    let (selected, mut rank, selection_status) = match best {
        Some((_, index, rank)) => (index, rank, "selected"),
        None => (
            0,
            RankTracker::new(fixture.curve.order),
            "no-semantically-valid-candidate",
        ),
    };
    let planning_extra_rank_ops = planning_rank
        .stats
        .ops
        .charged()
        .saturating_sub(rank.stats.ops.charged());
    let presentation = &candidates[selected];
    let arm = if cone { "cone-replay" } else { "gag-selected" };
    let mut cone_status = selection_status.to_string();
    let mut cone_learn_ops = 0;
    let mut cone_learn_inversions = 0;
    let mut cone_learning_attempts = 0;
    let mut cone_beta = 0;
    let mut cone_failure_counts = BTreeMap::new();
    let mut cone_state: Option<Vec<(MinimalConeSLP<Fp64Field>, ConeReplayWorkspace<Fp64Field>)>> =
        None;

    if cone && selection_status == "selected" {
        cone_status = "no-unsat-training-pair".into();
        let mut unsat_targets = Vec::new();
        // A complete cold learning panel is intentional and charged. It selects only generic UNSAT traces.
        for &target in targets {
            let expected_rows = reference.get(&target).cloned().unwrap_or_default();
            let item = run_cold_target(fixture, presentation, target, Some(&expected_rows), &cfg());
            cone_learning_attempts += 1;
            let unsat = item.matrix.f4_queries > 0
                && item.matrix.f4_inconsistent == item.matrix.f4_queries
                && expected_rows.is_empty();
            if unsat && unsat_targets.len() < 8 {
                unsat_targets.push(target);
            }
            let recovered = recovered_union(&item);
            rows.push(TargetRow {
                cell: cell.clone(),
                arm: "cone-learn-scan".into(),
                presentation: presentation.name.clone(),
                replicate,
                target: [target.x, target.y],
                expected_witnesses: expected_rows.len(),
                recovered_witnesses: recovered.len(),
                exceptional_witnesses: item.exceptional.len(),
                missing_witnesses: expected_rows.difference(&recovered).count(),
                unexpected_witnesses: recovered.difference(&expected_rows).count(),
                replay_false_negatives: item.replay_false_negatives,
                false_negatives: item.false_negatives,
                exact_scan_fallbacks: item.exact_scan_fallbacks,
                f4_inconsistent: item.matrix.f4_inconsistent,
                f4_sat: item.matrix.f4_sat,
                f4_timeouts: item.matrix.f4_timeouts,
                f4_capped: item.matrix.f4_capped,
                x_candidates: item.scan.x_candidates,
                sign_candidates: item.scan.sign_candidates,
                polynomial_zero_candidates: item.scan.polynomial_zero_candidates,
                wrong_target_fibers: item.scan.wrong_target_fibers,
                invalid_fibers: item.scan.invalid_fibers,
                charged_muladd_equiv: outcome_charged(&item, &RankStats::default()),
                wall_ms: item.wall_ms,
            });
            merge_outcome(&mut total, item, fixture, &mut rank);
        }
        'learn: for beta in 0..fixture.curve.p {
            for i in 0..unsat_targets.len() {
                for j in i + 1..unsat_targets.len() {
                    let branches: Vec<[i8; 2]> = if presentation.secant_graph {
                        vec![[1, 1], [1, -1], [-1, 1], [-1, -1]]
                    } else {
                        vec![[1, 1]]
                    };
                    let mut compiled = Vec::new();
                    let mut pair_ok = true;
                    for signs in branches {
                        let param = build_param_with_beta(fixture, presentation, signs, m, beta);
                        cone_learning_attempts += 1;
                        match learn_raw_f4_trace_2pt_with_ops(
                            &param,
                            unsat_targets[i].x,
                            unsat_targets[i].y,
                            unsat_targets[j].x,
                            unsat_targets[j].y,
                            &cfg(),
                        ) {
                            Ok(raw) => {
                                cone_learn_ops += raw.learn_field_ops;
                                cone_learn_inversions += raw.learn_inv_count;
                                let slp = compile_minimal_refutation_cone(&raw);
                                let workspace = ConeReplayWorkspace::for_slp(&slp);
                                compiled.push((slp, workspace));
                            }
                            Err((failure, spent)) => {
                                cone_learn_ops += spent;
                                *cone_failure_counts
                                    .entry(format!("{failure:?}"))
                                    .or_insert(0) += 1;
                                pair_ok = false;
                                break;
                            }
                        }
                    }
                    if pair_ok {
                        cone_state = Some(compiled);
                        cone_beta = beta;
                        cone_status = "learned-two-point".into();
                        break 'learn;
                    }
                }
            }
        }
        if cone_state.is_none() && !unsat_targets.is_empty() {
            cone_status = "no-generic-refutation-trace".into();
        }
    }

    for &target in &evaluation {
        let expected_rows = reference.get(&target).cloned().unwrap_or_default();
        let item = match cone_state.as_mut() {
            Some(cone_state) if cone => {
                let started_target = Instant::now();
                let mut out = TargetOutcome::default();
                let mut certified = true;
                for (slp, workspace) in cone_state.iter_mut() {
                    let (verdict, cost) = replay_compiled_slp(slp, workspace, target.x, target.y);
                    out.replay_queries += 1;
                    out.replay_ops += cost.total_ops();
                    out.replay_inversions += cost.inv_count;
                    if !matches!(verdict, ReplayVerdict::CertifiedUnsat { .. }) {
                        certified = false;
                        break;
                    }
                }
                if certified {
                    out.replay_certified_unsat = 1;
                } else {
                    out.replay_fallbacks = 1;
                }
                if !certified || !expected_rows.is_empty() {
                    if certified {
                        out.replay_false_negatives = 1;
                        out.exact_scan_fallbacks = 1;
                    }
                    let cold = run_cold_target(
                        fixture,
                        presentation,
                        target,
                        Some(&expected_rows),
                        &cfg(),
                    );
                    let mut rank_scratch = RankTracker::new(fixture.curve.order);
                    merge_outcome(&mut out, cold, fixture, &mut rank_scratch);
                }
                out.wall_ms = started_target.elapsed().as_secs_f64() * 1e3;
                out
            }
            _ => {
                let mut out =
                    run_cold_target(fixture, presentation, target, Some(&expected_rows), &cfg());
                if cone {
                    out.replay_queries = 1;
                    out.replay_fallbacks = 1;
                }
                out
            }
        };
        let recovered = recovered_union(&item);
        rows.push(TargetRow {
            cell: cell.clone(),
            arm: arm.into(),
            presentation: presentation.name.clone(),
            replicate,
            target: [target.x, target.y],
            expected_witnesses: expected_rows.len(),
            recovered_witnesses: recovered.len(),
            exceptional_witnesses: item.exceptional.len(),
            missing_witnesses: expected_rows.difference(&recovered).count(),
            unexpected_witnesses: recovered.difference(&expected_rows).count(),
            replay_false_negatives: item.replay_false_negatives,
            false_negatives: item.false_negatives,
            exact_scan_fallbacks: item.exact_scan_fallbacks,
            f4_inconsistent: item.matrix.f4_inconsistent,
            f4_sat: item.matrix.f4_sat,
            f4_timeouts: item.matrix.f4_timeouts,
            f4_capped: item.matrix.f4_capped,
            x_candidates: item.scan.x_candidates,
            sign_candidates: item.scan.sign_candidates,
            polynomial_zero_candidates: item.scan.polynomial_zero_candidates,
            wrong_target_fibers: item.scan.wrong_target_fibers,
            invalid_fibers: item.scan.invalid_fibers,
            charged_muladd_equiv: outcome_charged(&item, &RankStats::default()),
            wall_ms: item.wall_ms,
        });
        merge_outcome(&mut total, item, fixture, &mut rank);
    }
    let (mut summary, _) = summarize(
        &cell,
        arm,
        &presentation.name,
        replicate,
        targets,
        reference,
        &total,
        rank,
        planning_queries + cone_learning_attempts,
        evaluation.len() as u64,
        started,
    );
    summary.cone_status = cone_status;
    summary.cone_learn_ops = cone_learn_ops;
    summary.cone_learn_inversions = cone_learn_inversions;
    summary.cone_learning_attempts = cone_learning_attempts;
    summary.cone_beta = cone_beta;
    summary.cone_failure_counts = cone_failure_counts;
    summary.expected_witnesses = targets
        .iter()
        .map(|target| reference.get(target).map_or(0, BTreeSet::len))
        .sum::<usize>() as u64;
    summary.expected_rank = panel_reference_rank(fixture, targets, reference).stats.rank;
    summary.recovered_witnesses = recovered_union(&total).len() as u64;
    summary.exceptional_witnesses = total.exceptional.len() as u64;
    summary.missing_witnesses = rows.iter().map(|row| row.missing_witnesses as u64).sum();
    summary.unexpected_witnesses = rows.iter().map(|row| row.unexpected_witnesses as u64).sum();
    summary.charged_muladd_equiv +=
        planning_extra_rank_ops + cone_learn_ops + INV_COST * cone_learn_inversions;
    (summary, rows)
}

fn write_jsonl<T: Serialize>(path: &Path, rows: &[T]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let mut chunks: Vec<Vec<Vec<u8>>> = vec![Vec::new()];
    let mut bytes = 0usize;
    for row in rows {
        let mut encoded = serde_json::to_vec(row).map_err(|e| e.to_string())?;
        encoded.push(b'\n');
        if bytes > 0 && bytes + encoded.len() > 48 * 1024 {
            chunks.push(Vec::new());
            bytes = 0;
        }
        bytes += encoded.len();
        chunks.last_mut().expect("one chunk").push(encoded);
    }
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or("invalid raw path")?;
    let parent = path.parent().ok_or("raw path has no parent")?;
    let chunk_count = chunks.len();
    for (index, chunk) in chunks.into_iter().enumerate() {
        let destination = if chunk_count == 1 {
            path.to_path_buf()
        } else {
            parent.join(format!("{stem}-part-{:04}.jsonl", index + 1))
        };
        let mut file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(destination)
            .map_err(|e| e.to_string())?;
        for encoded in chunk {
            file.write_all(&encoded).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn write_censored_panel(
    out_dir: &Path,
    replicates: usize,
    only: Option<&str>,
    summaries: &[ArmSummary],
    fixture_receipts: &[Value],
    started: Instant,
    censored: &str,
) -> Result<(), String> {
    write_jsonl(&out_dir.join("summary.jsonl"), summaries)?;
    let disk_result = json!({
        "schema": "prime-field-relation-lane2-result/v1", "study_id": STUDY,
        "status": "censored", "censored": censored,
        "replicates": replicates, "only": only, "summary_count": summaries.len(),
        "summary_files": ["summary.jsonl", "summary-part-*.jsonl"],
        "fixture_receipts": fixture_receipts, "wall_s": started.elapsed().as_secs_f64(),
        "pcc": "unverified", "wall_tier": "L0-exploratory",
    });
    fs::write(
        out_dir.join("result.json"),
        serde_json::to_vec_pretty(&disk_result).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn run_panel(out_dir: &Path, replicates: usize, only: Option<&str>) -> Result<Value, String> {
    let started = Instant::now();
    fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let fixtures = frozen_fixtures()?;
    let mut summaries = Vec::new();
    let mut fixture_receipts = Vec::new();
    for fixture in &fixtures {
        if only.is_some_and(|key| !fixture.cell_key(2).contains(key)) {
            continue;
        }
        let fixture_json = json!({
            "cell": fixture.cell_key(2), "slug": fixture.curve.slug, "p": fixture.curve.p,
            "a": fixture.curve.a, "b": fixture.curve.b, "order": fixture.curve.order,
            "d": fixture.d, "h": fixture.h, "xs": fixture.xs, "member": fixture.member,
            "graph_attempts": fixture.graph_attempts, "construction_ops": fixture.construction_ops,
        });
        fixture_receipts.push(json!({"cell":fixture.cell_key(2),"sha256":digest(&serde_json::to_vec(&fixture_json).unwrap()),"fixture":fixture_json}));
        for m in [2, 3, 4] {
            let (reference, identity, reference_ops) = direct_reference(fixture, m);
            let reference_rank_stats = reference_rank(fixture, &reference);
            let reference_rows = reference.values().map(BTreeSet::len).sum::<usize>();
            for replicate in 0..replicates {
                if replicate > 0 && fixture.curve.p != 17 && fixture.d > 3 {
                    continue;
                }
                let panel_targets: Vec<base::AffinePt> =
                    fixture.curve.points.iter().take(8).copied().collect();
                let cell = fixture.cell_key(m);
                let candidates = candidates(fixture, m);
                let random_index =
                    (SplitMix64::new(derived_seed("random-presentation", replicate, &cell))
                        .next_u64() as usize)
                        % candidates.len();
                let arms = [
                    ("incumbent", 0usize),
                    ("balanced-rootslope", 1),
                    ("gag-selected", 2),
                    ("cone-replay", 3),
                    ("random-presentation", 4),
                    ("direct-public-scan", 5),
                ];
                for (_, arm_index) in arms {
                    if started.elapsed() > Duration::from_secs(1200) {
                        let censored = format!(
                            "20-minute outer cap exceeded at {cell} replicate {replicate} arm {arm_index}\n"
                        );
                        fs::write(out_dir.join("CENSORED.txt"), &censored)
                            .map_err(|e| e.to_string())?;
                        write_censored_panel(
                            out_dir,
                            replicates,
                            only,
                            &summaries,
                            &fixture_receipts,
                            started,
                            &censored,
                        )?;
                        return Err("20-minute outer panel cap exceeded".into());
                    }
                    match arm_index {
                        0 => {
                            let (summary, rows) = run_standard_arm(
                                fixture,
                                m,
                                "incumbent",
                                &incumbent(m),
                                replicate,
                                &panel_targets,
                                &reference,
                            );
                            write_jsonl(
                                &out_dir
                                    .join("raw")
                                    .join(format!("{cell}-r{replicate}-incumbent.jsonl")),
                                &rows,
                            )?;
                            summaries.push(summary);
                        }
                        1 => {
                            let (summary, rows) = run_standard_arm(
                                fixture,
                                m,
                                "balanced-rootslope",
                                &balanced(fixture, m),
                                replicate,
                                &panel_targets,
                                &reference,
                            );
                            write_jsonl(
                                &out_dir
                                    .join("raw")
                                    .join(format!("{cell}-r{replicate}-balanced.jsonl")),
                                &rows,
                            )?;
                            summaries.push(summary);
                        }
                        2 => {
                            let (summary, rows) = run_gag_arm(
                                fixture,
                                m,
                                replicate,
                                &panel_targets,
                                &reference,
                                false,
                            );
                            write_jsonl(
                                &out_dir
                                    .join("raw")
                                    .join(format!("{cell}-r{replicate}-gag.jsonl")),
                                &rows,
                            )?;
                            summaries.push(summary);
                        }
                        3 => {
                            let (summary, rows) = run_gag_arm(
                                fixture,
                                m,
                                replicate,
                                &panel_targets,
                                &reference,
                                true,
                            );
                            write_jsonl(
                                &out_dir
                                    .join("raw")
                                    .join(format!("{cell}-r{replicate}-cone.jsonl")),
                                &rows,
                            )?;
                            summaries.push(summary);
                        }
                        4 => {
                            let presentation = &candidates[random_index];
                            let (summary, rows) = run_standard_arm(
                                fixture,
                                m,
                                "random-presentation",
                                presentation,
                                replicate,
                                &panel_targets,
                                &reference,
                            );
                            write_jsonl(
                                &out_dir
                                    .join("raw")
                                    .join(format!("{cell}-r{replicate}-random.jsonl")),
                                &rows,
                            )?;
                            summaries.push(summary);
                        }
                        5 => {
                            let (summary, rows) =
                                run_direct_arm(fixture, m, replicate, &panel_targets, &reference);
                            write_jsonl(
                                &out_dir
                                    .join("raw")
                                    .join(format!("{cell}-r{replicate}-direct.jsonl")),
                                &rows,
                            )?;
                            summaries.push(summary);
                        }
                        _ => unreachable!(),
                    }
                }
            }
            fixture_receipts.push(json!({"cell":fixture.cell_key(m),"reference_witnesses":reference_rows,"identity_witnesses":identity.len(),"reference_ops":reference_ops,"reference_rank":reference_rank_stats.stats.rank,"reference_rank_ops":reference_rank_stats.stats.ops}));
        }
    }
    if only.is_none() {
        let diagnostic = thin_cone_fixture();
        let (reference, _, _) = direct_reference(&diagnostic, 2);
        let (summary, rows) = run_gag_arm(
            &diagnostic,
            2,
            0,
            &diagnostic.curve.points,
            &reference,
            true,
        );
        write_jsonl(&out_dir.join("raw").join("cone-diagnostic.jsonl"), &rows)?;
        summaries.push(summary);
    }
    write_jsonl(&out_dir.join("summary.jsonl"), &summaries)?;
    let result = json!({
        "schema": "prime-field-relation-lane2-result/v1", "study_id": STUDY,
        "replicates": replicates, "only": only, "summaries": summaries.clone(),
        "fixture_receipts": fixture_receipts.clone(), "wall_s": started.elapsed().as_secs_f64(),
        "pcc": "unverified", "wall_tier": "L0-exploratory",
    });
    let disk_result = json!({
        "schema": "prime-field-relation-lane2-result/v1", "study_id": STUDY,
        "replicates": replicates, "only": only, "summary_count": summaries.len(),
        "summary_files": ["summary.jsonl", "summary-part-*.jsonl"],
        "fixture_receipts": fixture_receipts, "wall_s": started.elapsed().as_secs_f64(),
        "pcc": "unverified", "wall_tier": "L0-exploratory",
    });
    fs::write(
        out_dir.join("result.json"),
        serde_json::to_vec_pretty(&disk_result).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn f17_and_ladder_identity_match_source_records() {
        let f17 = f17_fixtures();
        assert_eq!(f17[0].curve.slug, "icv1-fp5-tm1-a77cc6af");
        assert_eq!(f17[0].curve.points.len(), 18);
        assert_eq!(f17[0].member, vec![6, 10, 0, 14, 1]);
        let fixtures = frozen_fixtures().expect("fixtures");
        let expected = [
            (83, "icv1-fp7-t5-de12415d", [1, 4, 23]),
            (101, "icv1-fp7-t5-b172aa85", [3, 10, 260]),
            (127, "icv1-fp7-tm11-1cabae54", [1, 2, 62]),
        ];
        for (p, slug, attempts) in expected {
            for (index, d) in [3, 4, 5].into_iter().enumerate() {
                let fixture = fixtures
                    .iter()
                    .find(|f| f.curve.p == p && f.d == d)
                    .unwrap();
                assert_eq!(fixture.curve.slug, slug);
                assert_eq!(fixture.graph_attempts, attempts[index]);
                assert_eq!(fixture.xs.len(), 2 * d);
            }
        }
    }

    #[test]
    fn exhaustive_f17_semantic_bridge_and_direct_parity() {
        for fixture in f17_fixtures() {
            for m in [2, 3] {
                let (reference, _, _) = direct_reference(&fixture, m);
                for presentation in candidates(&fixture, m) {
                    for (&target, expected) in &reference {
                        let (witnesses, exceptional, _) =
                            exact_scan(&fixture, &presentation, target, false);
                        let recovered: BTreeSet<_> =
                            witnesses.union(&exceptional).cloned().collect();
                        assert_eq!(&recovered, expected, "{} m={m} {}", presentation.name, m);
                        for tuple in expected {
                            let pts: Vec<_> = tuple
                                .iter()
                                .map(|&key| {
                                    let canonical =
                                        fixture.curve.lift(fixture.xs[key / 2]).unwrap();
                                    if key & 1 == 0 {
                                        canonical
                                    } else {
                                        fixture.curve.neg(canonical)
                                    }
                                })
                                .collect();
                            let mut field = CountField::new(fixture.curve.p);
                            if let Ok(assignment) = assignment_for_tuple(
                                &fixture,
                                &presentation,
                                target,
                                &pts,
                                &mut field,
                            ) {
                                assert!(numerical_systems(&fixture, &presentation, target)
                                    .iter()
                                    .any(|system| {
                                        system.eqs.iter().all(|poly| {
                                            eval_mpoly_counted(poly, &assignment, &mut field) == 0
                                        })
                                    }));
                            } else {
                                assert!(exceptional.contains(tuple));
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn all_m4_trees_accept_a_natural_witness() {
        let fixture = f17_fixtures().remove(0);
        let (reference, _, _) = direct_reference(&fixture, 4);
        let (&target, expected) = reference.iter().find(|(_, rows)| !rows.is_empty()).unwrap();
        let tuple = expected.iter().next().unwrap();
        let pts: Vec<_> = tuple
            .iter()
            .map(|&key| {
                let canonical = fixture.curve.lift(fixture.xs[key / 2]).unwrap();
                if key & 1 == 0 {
                    canonical
                } else {
                    fixture.curve.neg(canonical)
                }
            })
            .collect();
        for presentation in candidates(&fixture, 4) {
            let mut field = CountField::new(fixture.curve.p);
            if let Ok(assignment) =
                assignment_for_tuple(&fixture, &presentation, target, &pts, &mut field)
            {
                assert!(
                    numerical_systems(&fixture, &presentation, target)
                        .iter()
                        .any(|system| {
                            system
                                .eqs
                                .iter()
                                .all(|poly| eval_mpoly_counted(poly, &assignment, &mut field) == 0)
                        }),
                    "{}",
                    presentation.name
                );
            }
        }
    }

    #[test]
    fn direct_scan_matches_group_reference() {
        let fixture = f17_fixtures().remove(0);
        let (reference, _, _) = direct_reference(&fixture, 2);
        for (&target, expected) in &reference {
            let item = run_direct_target(&fixture, 2, target);
            assert_eq!(&item.witnesses, expected);
        }
    }

    #[test]
    fn direct_scan_charges_every_group_replay_addition_exactly() {
        let fixture = f17_fixtures().remove(0);
        let target = fixture.curve.points[0];
        assert_eq!([target.x, target.y], [0, 6]);
        let (reference, _, reference_ops) = direct_reference(&fixture, 2);
        let item = run_direct_target(&fixture, 2, target);

        assert_eq!(item.scan.x_candidates, 16);
        assert_eq!(item.scan.sign_candidates, 64);
        assert_eq!(item.scan.witnesses, 3);
        assert_eq!(&item.witnesses, &reference[&target]);
        assert!(item.exceptional.is_empty());
        assert_eq!(item.scan.ops, reference_ops);
        assert_eq!(
            item.scan.ops,
            FieldOps {
                adds: 344,
                muls: 192,
                inversions: 56,
                hash_calls: 0,
                group_calls: 128,
                group_doubles: 8,
                primality_trial_divisions: 0,
            }
        );
        assert_eq!(item.scan.ops.charged(), 2_328);
        assert_eq!(outcome_charged(&item, &RankStats::default()), 2_328);

        // Retain the original uncounted arithmetic only as a test oracle. Every
        // production full sum above uses CountField::point_sum instead.
        for encoded in 0..fixture.xs.len().pow(2) {
            let x_indices = decode_x_indices(encoded, 2, fixture.xs.len());
            for sign_mask in 0..4 {
                let pts = tuple_from_indices(&fixture, &x_indices, sign_mask);
                let mut field = CountField::new(fixture.curve.p);
                assert_eq!(
                    field.point_sum(&fixture.curve, &pts),
                    fixture.curve.sum(&pts)
                );
                assert_eq!(field.ops.group_calls, 2);
            }
        }
    }

    #[test]
    fn cone_replay_certifies_misses_and_falls_back_on_sat() {
        let fixture = thin_cone_fixture();
        let (reference, _, _) = direct_reference(&fixture, 2);
        let (summary, rows) = run_gag_arm(&fixture, 2, 0, &fixture.curve.points, &reference, true);
        if summary.replay_false_negatives != 0 {
            println!("summary: {summary:?}");
            for row in rows.iter().filter(|row| row.false_negatives > 0) {
                println!("false-negative row: {row:?}");
            }
        }
        assert_eq!(summary.cone_status, "learned-two-point");
        assert_eq!(summary.replay_false_negatives, 0);
        assert_eq!(summary.missing_witnesses, 0);
        assert_eq!(summary.unexpected_witnesses, 0);
        assert!(summary.replay_certified_unsat > 0);
        assert!(summary.replay_fallbacks > 0);
        assert_eq!(summary.recovered_witnesses, summary.expected_witnesses);
        assert!(rows
            .iter()
            .all(|row| row.missing_witnesses == 0 && row.unexpected_witnesses == 0));
    }

    #[test]
    fn nongraph_control_without_generic_trace_uses_exact_fallback() {
        let fixture = f17_fixtures().remove(1);
        let (reference, _, _) = direct_reference(&fixture, 2);
        let (summary, rows) = run_gag_arm(&fixture, 2, 0, &fixture.curve.points, &reference, true);
        assert_eq!(summary.cone_status, "no-generic-refutation-trace");
        assert!(summary
            .cone_failure_counts
            .contains_key("NonGenericTrainingTarget"));
        assert_eq!(summary.false_negatives, 0);
        assert_eq!(summary.missing_witnesses, 0);
        assert_eq!(summary.unexpected_witnesses, 0);
        assert_eq!(summary.recovered_witnesses, summary.expected_witnesses);
        assert!(rows.iter().all(|row| row.missing_witnesses == 0));
    }

    #[test]
    fn semaev_instantiation_matches_existing_formula() {
        let fixture = f17_fixtures().remove(0);
        let presentation = incumbent(2);
        let target = fixture.curve.points[3];
        let param = build_param(&fixture, &presentation, [1, 1], 2);
        let (ours, _) = instantiate(&param, target);
        let x = MPoly::var(2, 0);
        let z = MPoly::var(2, 1);
        let r = MPoly::constant(2, target.x, fixture.curve.p);
        let expected = base::semaev_s3(
            &x,
            &z,
            &r,
            fixture.curve.a,
            fixture.curve.b,
            fixture.curve.p,
        );
        assert_eq!(ours.last().unwrap(), &expected);
    }

    #[test]
    fn mutation_is_detected() {
        let fixture = f17_fixtures().remove(0);
        let (reference, _, _) = direct_reference(&fixture, 2);
        let (&target, expected) = reference.iter().find(|(_, rows)| !rows.is_empty()).unwrap();
        let (mut witnesses, _, _) = exact_scan(&fixture, &incumbent(2), target, false);
        witnesses.pop_first();
        assert_ne!(&witnesses, expected);
    }
}
