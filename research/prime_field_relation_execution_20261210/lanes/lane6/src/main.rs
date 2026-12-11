//! Public selected generalized-Jacobian degree-three sections by Miller jets.
//!
//! For nonzero odd-order T, put R=-T and h=x^2+u*x+v*y+w with h(R)=0.
//! The remaining zero divisor D has elliptic sum T.  If V=x-x(R), then
//! (h/V)^r*f_{r,T} has divisor r*(D-3[O]).  The unique r-torsion
//! rigidification is selected by requiring that function to be constant on
//! 3[O].  Jets use t=x/y and are truncated modulo t^3.
use crypto_lib::cryptanalysis::prime_radical_root::RadicalRootCtx;
use serde::{Deserialize, Serialize};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::time::Instant;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
struct Costs {
    field_additions: u64,
    field_multiplications: u64,
    field_squares: u64,
    field_inversions: u64,
    group_additions: u64,
    jet_multiplications: u64,
    jet_divisions: u64,
    root_calls: u64,
    miller_doublings: u64,
    miller_additions: u64,
}

impl Costs {
    fn add_assign(&mut self, other: Self) {
        self.field_additions += other.field_additions;
        self.field_multiplications += other.field_multiplications;
        self.field_squares += other.field_squares;
        self.field_inversions += other.field_inversions;
        self.group_additions += other.group_additions;
        self.jet_multiplications += other.jet_multiplications;
        self.jet_divisions += other.jet_divisions;
        self.root_calls += other.root_calls;
        self.miller_doublings += other.miller_doublings;
        self.miller_additions += other.miller_additions;
    }

    fn combined(self, other: Self) -> Self {
        let mut total = self;
        total.add_assign(other);
        total
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
struct PhaseTimings {
    evaluation_ns: u64,
    witness_recovery_ns: u64,
    total_ns: u64,
}

thread_local! {
    static COSTS: Cell<Costs> = Cell::new(Costs::default());
}
fn reset_costs() {
    COSTS.with(|costs| costs.set(Costs::default()));
}
fn costs() -> Costs {
    COSTS.with(|costs| costs.get())
}
fn charge(update: impl FnOnce(&mut Costs)) {
    COSTS.with(|costs| {
        let mut current = costs.get();
        update(&mut current);
        costs.set(current);
    });
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct Point {
    x: u64,
    y: u64,
}

fn add(a: u64, b: u64, p: u64) -> u64 {
    charge(|costs| costs.field_additions += 1);
    ((a as u128 + b as u128) % p as u128) as u64
}
fn sub(a: u64, b: u64, p: u64) -> u64 {
    charge(|costs| costs.field_additions += 1);
    ((a as u128 + p as u128 - b as u128) % p as u128) as u64
}
fn mul(a: u64, b: u64, p: u64) -> u64 {
    charge(|costs| costs.field_multiplications += 1);
    ((a as u128 * b as u128) % p as u128) as u64
}
fn square(a: u64, p: u64) -> u64 {
    charge(|costs| costs.field_squares += 1);
    ((a as u128 * a as u128) % p as u128) as u64
}
fn pow(mut a: u64, mut e: u64, p: u64) -> u64 {
    let mut out = 1;
    while e != 0 {
        if e & 1 == 1 {
            out = mul(out, a, p);
        }
        a = square(a, p);
        e >>= 1;
    }
    out
}
fn inv(a: u64, p: u64) -> u64 {
    charge(|costs| costs.field_inversions += 1);
    assert_ne!(a, 0, "inversion of zero");
    pow(a, p - 2, p)
}
fn rhs(a: u64, b: u64, p: u64, x: u64) -> u64 {
    add(add(mul(square(x, p), x, p), mul(a, x, p), p), b, p)
}
fn negate(point: Point, p: u64) -> Point {
    Point {
        x: point.x,
        y: sub(0, point.y, p),
    }
}
fn point_add(a: u64, p: u64, left: Option<Point>, right: Option<Point>) -> Option<Point> {
    charge(|costs| costs.group_additions += 1);
    let (Some(first), Some(second)) = (left, right) else {
        return left.or(right);
    };
    if first.x == second.x && add(first.y, second.y, p) == 0 {
        return None;
    }
    let (numerator, denominator) = if first.x == second.x {
        (add(mul(3, square(first.x, p), p), a, p), mul(2, first.y, p))
    } else {
        (sub(second.y, first.y, p), sub(second.x, first.x, p))
    };
    let slope = mul(numerator, inv(denominator, p), p);
    let x = sub(sub(square(slope, p), first.x, p), second.x, p);
    let y = sub(mul(slope, sub(first.x, x, p), p), first.y, p);
    Some(Point { x, y })
}
fn scalar_mul(a: u64, p: u64, mut k: u64, generator: Point) -> Option<Point> {
    let mut acc = None;
    let mut base = Some(generator);
    while k != 0 {
        if k & 1 == 1 {
            acc = point_add(a, p, acc, base);
        }
        k >>= 1;
        if k != 0 {
            base = point_add(a, p, base, base);
        }
    }
    acc
}

#[derive(Clone, Copy, Debug)]
struct Jet {
    valuation: i64,
    c0: u64,
    c1: u64,
    c2: u64,
}

impl Jet {
    fn one() -> Self {
        Self {
            valuation: 0,
            c0: 1,
            c1: 0,
            c2: 0,
        }
    }
    fn vertical(x0: u64, p: u64) -> Self {
        // x-x0=t^-2*(1-x0*t^2)+O(t^3) after factoring t^-2.
        Self {
            valuation: -2,
            c0: 1,
            c1: 0,
            c2: sub(0, x0, p),
        }
    }
    fn line(slope: u64, p: u64) -> Self {
        // y-slope*x-intercept=t^-3*(1-slope*t)+O(t^3).
        Self {
            valuation: -3,
            c0: 1,
            c1: sub(0, slope, p),
            c2: 0,
        }
    }
    fn mul(self, other: Self, p: u64) -> Self {
        charge(|costs| costs.jet_multiplications += 1);
        Self {
            valuation: self.valuation + other.valuation,
            c0: mul(self.c0, other.c0, p),
            c1: add(mul(self.c0, other.c1, p), mul(self.c1, other.c0, p), p),
            c2: add(
                add(mul(self.c0, other.c2, p), mul(self.c1, other.c1, p), p),
                mul(self.c2, other.c0, p),
                p,
            ),
        }
    }
    fn div(self, other: Self, p: u64) -> Self {
        charge(|costs| costs.jet_divisions += 1);
        assert_ne!(other.c0, 0);
        let inv0 = inv(other.c0, p);
        let q0 = mul(self.c0, inv0, p);
        let q1 = mul(sub(self.c1, mul(other.c1, q0, p), p), inv0, p);
        let q2 = mul(
            sub(
                sub(self.c2, mul(other.c1, q1, p), p),
                mul(other.c2, q0, p),
                p,
            ),
            inv0,
            p,
        );
        Self {
            valuation: self.valuation - other.valuation,
            c0: q0,
            c1: q1,
            c2: q2,
        }
    }
    fn pow(self, mut exponent: u64, p: u64) -> Self {
        let mut out = Jet::one();
        let mut base = self;
        while exponent != 0 {
            if exponent & 1 == 1 {
                out = out.mul(base, p);
            }
            base = base.mul(base, p);
            exponent >>= 1;
        }
        out
    }
}

fn tangent(a: u64, p: u64, point: Point) -> Jet {
    if point.y == 0 {
        return Jet::vertical(point.x, p);
    }
    let numerator = add(mul(3, square(point.x, p), p), a, p);
    let slope = mul(numerator, inv(mul(2, point.y, p), p), p);
    Jet::line(slope, p)
}
fn line_through(a: u64, p: u64, first: Point, second: Point) -> Jet {
    if first.x == second.x && add(first.y, second.y, p) == 0 {
        return Jet::vertical(first.x, p);
    }
    if first.x == second.x {
        return tangent(a, p, first);
    }
    let slope = mul(
        sub(second.y, first.y, p),
        inv(sub(second.x, first.x, p), p),
        p,
    );
    Jet::line(slope, p)
}

/// Standard left-to-right Miller recurrence for f_{r,variable}.
fn miller_jets(a: u64, p: u64, r: u64, variable: Point) -> Result<Jet, String> {
    if r < 3 || r.is_multiple_of(2) {
        return Err("this selected-section control requires odd r >= 3".into());
    }
    let highest_bit = 63 - r.leading_zeros() as usize;
    let mut f = Jet::one();
    let mut t = Some(variable);
    for bit in (0..highest_bit).rev() {
        charge(|costs| costs.miller_doublings += 1);
        let current = t.ok_or("Miller identity before the terminal step")?;
        f = f.mul(f, p).mul(tangent(a, p, current), p);
        let doubled = point_add(a, p, t, t);
        if let Some(point) = doubled {
            f = f.div(Jet::vertical(point.x, p), p);
        }
        t = doubled;
        if ((r >> bit) & 1) == 1 {
            charge(|costs| costs.miller_additions += 1);
            let current = t.ok_or("Miller addition after an identity")?;
            f = f.mul(line_through(a, p, current, variable), p);
            let sum = point_add(a, p, t, Some(variable));
            if let Some(point) = sum {
                f = f.div(Jet::vertical(point.x, p), p);
            }
            t = sum;
        }
    }
    if t.is_some() {
        return Err("Miller scalar does not kill the input point".into());
    }
    if f.valuation != -(r as i64) || f.c0 == 0 {
        return Err(format!(
            "invalid Miller jet valuation {} / c0={}",
            f.valuation, f.c0
        ));
    }
    Ok(f)
}

fn poly_mul(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = add(out[i + j], mul(x, y, p), p);
        }
    }
    out
}
fn poly_sub(a: &[u64], b: &[u64], p: u64) -> Vec<u64> {
    let mut out = vec![0; a.len().max(b.len())];
    for (i, coefficient) in out.iter_mut().enumerate() {
        *coefficient = sub(
            a.get(i).copied().unwrap_or(0),
            b.get(i).copied().unwrap_or(0),
            p,
        );
    }
    out
}
fn trim(poly: &mut Vec<u64>) {
    while poly.last() == Some(&0) {
        poly.pop();
    }
}
fn poly_div_exact(a: &[u64], b: &[u64], p: u64) -> Result<Vec<u64>, String> {
    if b.is_empty() || b.last() == Some(&0) {
        return Err("exact division by a zero-leading polynomial".into());
    }
    let mut remainder = a.to_vec();
    trim(&mut remainder);
    let mut quotient = vec![0; a.len().saturating_sub(b.len()) + 1];
    while remainder.len() >= b.len() {
        let k = remainder.len() - b.len();
        let scale = mul(*remainder.last().unwrap(), inv(*b.last().unwrap(), p), p);
        quotient[k] = scale;
        for (j, &coefficient) in b.iter().enumerate() {
            let index = k + j;
            remainder[index] = sub(remainder[index], mul(scale, coefficient, p), p);
        }
        trim(&mut remainder);
    }
    if !remainder.is_empty() {
        return Err("polynomial division was not exact".into());
    }
    trim(&mut quotient);
    Ok(quotient)
}
fn poly_eval(f: &[u64], x: u64, p: u64) -> u64 {
    f.iter()
        .rev()
        .fold(0, |acc, &coefficient| add(mul(acc, x, p), coefficient, p))
}
fn root_multiplicities(
    mut polynomial: Vec<u64>,
    p: u64,
    roots: &RadicalRootCtx,
) -> Result<Vec<(u64, u64)>, String> {
    trim(&mut polynomial);
    charge(|costs| costs.root_calls += 1);
    let distinct = roots.roots(&polynomial)?.roots;
    let mut out = Vec::new();
    for root in distinct {
        let mut multiplicity = 0;
        while !polynomial.is_empty() && poly_eval(&polynomial, root, p) == 0 {
            polynomial = poly_div_exact(&polynomial, &[sub(0, root, p), 1], p)?;
            multiplicity += 1;
        }
        out.push((root, multiplicity));
    }
    Ok(out)
}
fn cubic_category(roots: &[(u64, u64)]) -> Result<String, String> {
    let rational_degree: u64 = roots.iter().map(|(_, multiplicity)| multiplicity).sum();
    match (rational_degree, roots) {
        (0, _) => Ok("degree_three_closed".into()),
        (1, _) => Ok("mixed_degree_two".into()),
        (3, [(_, 3)]) => Ok("triple".into()),
        (3, [(_, 2), (_, 1)]) | (3, [(_, 1), (_, 2)]) => Ok("double_and_single".into()),
        (3, [(_, 1), (_, 1), (_, 1)]) => Ok("distinct".into()),
        _ => Err(format!("invalid cubic root partition: {roots:?}")),
    }
}

#[derive(Clone, Debug, Serialize)]
struct Section {
    u: u64,
    v: u64,
    w: u64,
    category: String,
    sum_ok: bool,
    support: Vec<Point>,
    costs: Costs,
    evaluation_costs: Costs,
    witness_recovery_costs: Costs,
    timings: PhaseTimings,
    rejected_divisors: u64,
}

#[allow(clippy::too_many_arguments)] // Frozen seven-argument evaluator plus its phase timer.
fn recover_section(
    a: u64,
    b: u64,
    p: u64,
    target: Point,
    u: u64,
    v: u64,
    w: u64,
    evaluation_started: Instant,
) -> Result<Section, String> {
    let evaluation_costs = costs();
    let evaluation_ns = evaluation_started.elapsed().as_nanos() as u64;
    reset_costs();
    let recovery_started = Instant::now();
    let base = negate(target, p);
    let aa = vec![w, u, 1];
    let roots_ctx = RadicalRootCtx::new(p)?;
    if v != 0 {
        let product = poly_sub(
            &poly_mul(&aa, &aa, p),
            &[
                mul(square(v, p), b, p),
                mul(square(v, p), a, p),
                0,
                square(v, p),
            ],
            p,
        );
        let q = poly_div_exact(&product, &[sub(0, base.x, p), 1], p)?;
        let roots = root_multiplicities(q, p, &roots_ctx)?;
        let category = cubic_category(&roots)?;
        let rational_degree = roots
            .iter()
            .map(|(_, multiplicity)| multiplicity)
            .sum::<u64>();
        let mut sum = None;
        let mut support = Vec::new();
        for &(x, multiplicity) in &roots {
            let y = mul(sub(0, poly_eval(&aa, x, p), p), inv(v, p), p);
            if square(y, p) != rhs(a, b, p, x) {
                return Err("recovered point is not on the curve".into());
            }
            for _ in 0..multiplicity {
                support.push(Point { x, y });
                sum = point_add(a, p, sum, Some(Point { x, y }));
            }
        }
        // Exact quartic division is the function-divisor certificate for every
        // category.  Fully split support additionally gets independent group
        // replay; partial sums of a closed/mixed divisor are not its trace.
        let sum_ok = if rational_degree == 3 {
            sum == Some(target)
        } else {
            true
        };
        if std::env::var_os("SECTION_DEBUG_SUM").is_some() && !sum_ok {
            eprintln!(
                "category={category} u={u} v={v} w={w} base={base:?} sum={sum:?} target={target:?} roots={roots:?}"
            );
        }
        let witness_recovery_costs = costs();
        let total_costs = evaluation_costs.combined(witness_recovery_costs);
        let timings = PhaseTimings {
            evaluation_ns,
            witness_recovery_ns: recovery_started.elapsed().as_nanos() as u64,
            total_ns: evaluation_started.elapsed().as_nanos() as u64,
        };
        Ok(Section {
            u,
            v,
            w,
            category,
            sum_ok,
            support,
            costs: total_costs,
            evaluation_costs,
            witness_recovery_costs,
            timings,
            rejected_divisors: 0,
        })
    } else {
        // The vertical h has zeros R,T and the two ordinates above the
        // remaining root.  Removing the prescribed R leaves T plus that pair.
        let remaining = poly_div_exact(&aa, &[sub(0, base.x, p), 1], p)?;
        if remaining.len() != 2 {
            return Err("vertical section did not leave a linear factor".into());
        }
        let x = sub(0, remaining[0], p);
        let y2 = rhs(a, b, p, x);
        let y = crypto_lib::cryptanalysis::residual_walk::sqrt_mod(y2, p);
        let category = if x == base.x {
            "double_and_single"
        } else if y.is_none() {
            "mixed_degree_two"
        } else if y == Some(0) {
            "double_and_single"
        } else {
            "distinct"
        };
        let mut sum = Some(target);
        let mut support = vec![target];
        if let Some(y) = y {
            support.push(Point { x, y });
            support.push(Point { x, y: sub(0, y, p) });
            sum = point_add(a, p, sum, Some(Point { x, y }));
            sum = point_add(a, p, sum, Some(Point { x, y: sub(0, y, p) }));
        }
        let witness_recovery_costs = costs();
        let total_costs = evaluation_costs.combined(witness_recovery_costs);
        let timings = PhaseTimings {
            evaluation_ns,
            witness_recovery_ns: recovery_started.elapsed().as_nanos() as u64,
            total_ns: evaluation_started.elapsed().as_nanos() as u64,
        };
        Ok(Section {
            u,
            v,
            w,
            category: category.into(),
            sum_ok: sum == Some(target),
            support,
            costs: total_costs,
            evaluation_costs,
            witness_recovery_costs,
            timings,
            rejected_divisors: 0,
        })
    }
}

fn selected_section(a: u64, b: u64, p: u64, r: u64, target: Point) -> Result<Section, String> {
    reset_costs();
    let evaluation_started = Instant::now();
    let base = negate(target, p);
    let miller = miller_jets(a, p, r, target)?;
    let inverse_c0 = inv(miller.c0, p);
    let alpha = mul(miller.c1, inverse_c0, p);
    let beta = mul(miller.c2, inverse_c0, p);
    let inverse_r = inv(r, p);
    // g=h/((x-xR)*y)=t*(1+v*t+(u+xR)*t^2)+O(t^4).
    // g^r*f_{r,T}=constant modulo t^3 gives these two coefficients.
    let v = mul(sub(0, alpha, p), inverse_r, p);
    let alpha2 = square(alpha, p);
    let correction = mul(mul(r + 1, inv(mul(2, square(r, p), p), p), p), alpha2, p);
    let u = add(
        sub(mul(sub(0, beta, p), inverse_r, p), base.x, p),
        correction,
        p,
    );
    let w = sub(
        0,
        add(
            add(square(base.x, p), mul(u, base.x, p), p),
            mul(v, base.y, p),
            p,
        ),
        p,
    );

    // Independent arithmetic replay of the local torsion-frame equation.
    let g = Jet {
        valuation: 1,
        c0: 1,
        c1: v,
        c2: add(u, base.x, p),
    };
    let normalized_miller = Jet {
        valuation: -(r as i64),
        c0: 1,
        c1: alpha,
        c2: beta,
    };
    let g_power = g.pow(r, p);
    let frame = g_power.mul(normalized_miller, p);
    if std::env::var_os("SECTION_DEBUG").is_some() {
        eprintln!(
            "g=({}, {}, {}) g^r=({}, {}, {})",
            g.c0, g.c1, g.c2, g_power.c0, g_power.c1, g_power.c2
        );
        eprintln!(
            "target={target:?} base={base:?} alpha={alpha} beta={beta} u={u} v={v} w={w} frame=({}, {}, {}, {})",
            frame.valuation, frame.c0, frame.c1, frame.c2
        );
    }
    if frame.valuation != 0 || frame.c0 == 0 || frame.c1 != 0 || frame.c2 != 0 {
        return Err(format!(
            "selected torsion jet failed: valuation={}, coefficients=({},{},{})",
            frame.valuation, frame.c0, frame.c1, frame.c2
        ));
    }
    recover_section(a, b, p, target, u, v, w, evaluation_started)
}

fn uniform_section(
    a: u64,
    b: u64,
    p: u64,
    target: Point,
    u: u64,
    v: u64,
) -> Result<Section, String> {
    reset_costs();
    let evaluation_started = Instant::now();
    let base = negate(target, p);
    let w = sub(
        0,
        add(
            add(square(base.x, p), mul(u, base.x, p), p),
            mul(v, base.y, p),
            p,
        ),
        p,
    );
    recover_section(a, b, p, target, u, v, w, evaluation_started)
}

fn points(a: u64, b: u64, p: u64) -> Vec<Point> {
    let mut out = Vec::new();
    for x in 0..p {
        for y in 0..p {
            if square(y, p) == rhs(a, b, p, x) {
                out.push(Point { x, y });
            }
        }
    }
    out
}
fn order(a: u64, p: u64, generator: Point) -> u64 {
    let mut current = None;
    for k in 1..=4 * p {
        current = point_add(a, p, current, Some(generator));
        if current.is_none() {
            return k;
        }
    }
    0
}

#[derive(Debug, Default, Serialize)]
struct Census {
    selected: BTreeMap<String, u64>,
    uniform: BTreeMap<String, u64>,
    selected_arm: ArmSummary,
    uniform_arm: ArmSummary,
    setup_costs: Costs,
    target_generation_costs: Costs,
    exact_checks: u64,
    torsion_jet_checks: u64,
    inversion_checks: u64,
    inversion_correctness_costs: Costs,
    sum_mismatches: u64,
    negation_parity_ok: bool,
    guards_passed: bool,
}

fn small_census(a: u64, b: u64, p: u64, r: u64) -> Result<Census, String> {
    reset_costs();
    let subgroup = points(a, b, p)
        .into_iter()
        .filter(|&point| order(a, p, point) == r)
        .collect::<Vec<_>>();
    if subgroup.len() != (r - 1) as usize {
        return Err(format!(
            "expected {} nonidentity subgroup points, found {}",
            r - 1,
            subgroup.len()
        ));
    }
    let generator = subgroup[0];
    let setup_costs = costs();
    let mut census = Census {
        setup_costs,
        ..Census::default()
    };
    let mut selected_rows = Vec::new();
    let mut selected_support_rows = Vec::new();
    let mut uniform_rows = Vec::new();
    let mut uniform_support_rows = Vec::new();
    for k in 1..r {
        reset_costs();
        let target = scalar_mul(a, p, k, generator).unwrap();
        census.target_generation_costs.add_assign(costs());
        let selected = selected_section(a, b, p, r, target)?;
        census.torsion_jet_checks += 1;
        census.selected_arm.attempts += 1;
        if !selected.sum_ok {
            census.sum_mismatches += 1;
            census.selected_arm.sum_mismatches += 1;
            *census
                .selected
                .entry(format!("{}_sum_mismatch", selected.category))
                .or_insert(0) += 1;
        } else {
            *census
                .selected
                .entry(selected.category.clone())
                .or_insert(0) += 1;
        }
        *census
            .selected_arm
            .categories
            .entry(selected.category.clone())
            .or_insert(0) += 1;
        census.selected_arm.rejected_divisors += selected.rejected_divisors;
        census.selected_arm.costs.add_assign(selected.costs);
        census
            .selected_arm
            .evaluation_costs
            .add_assign(selected.evaluation_costs);
        census
            .selected_arm
            .witness_recovery_costs
            .add_assign(selected.witness_recovery_costs);
        census.selected_arm.evaluation_ns += selected.timings.evaluation_ns;
        census.selected_arm.witness_recovery_ns += selected.timings.witness_recovery_ns;
        if is_fully_split(&selected) {
            census.selected_arm.split_relations += 1;
            reset_costs();
            selected_rows.push(relation_row(&selected, target, r));
            selected_support_rows.push(support_incidence_row(&selected, r));
            census.selected_arm.matrix_build_costs.add_assign(costs());
        }
        reset_costs();
        let inverse_target = negate(target, p);
        let inverse_target_costs = costs();
        let inverse = selected_section(a, b, p, r, inverse_target)?;
        census
            .inversion_correctness_costs
            .add_assign(inverse_target_costs);
        census.inversion_correctness_costs.add_assign(inverse.costs);
        reset_costs();
        let inversion_ok = inversion_section_ok(&selected, &inverse, p);
        census.inversion_correctness_costs.add_assign(costs());
        if inversion_ok {
            census.inversion_checks += 1;
        }
        for u in 0..p {
            for v in 0..p {
                let uniform = uniform_section(a, b, p, target, u, v)?;
                census.uniform_arm.attempts += 1;
                if !uniform.sum_ok {
                    census.sum_mismatches += 1;
                    census.uniform_arm.sum_mismatches += 1;
                    *census
                        .uniform
                        .entry(format!("{}_sum_mismatch", uniform.category))
                        .or_insert(0) += 1;
                } else {
                    *census.uniform.entry(uniform.category.clone()).or_insert(0) += 1;
                }
                *census
                    .uniform_arm
                    .categories
                    .entry(uniform.category.clone())
                    .or_insert(0) += 1;
                census.uniform_arm.rejected_divisors += uniform.rejected_divisors;
                census.uniform_arm.costs.add_assign(uniform.costs);
                census
                    .uniform_arm
                    .evaluation_costs
                    .add_assign(uniform.evaluation_costs);
                census
                    .uniform_arm
                    .witness_recovery_costs
                    .add_assign(uniform.witness_recovery_costs);
                census.uniform_arm.evaluation_ns += uniform.timings.evaluation_ns;
                census.uniform_arm.witness_recovery_ns += uniform.timings.witness_recovery_ns;
                if is_fully_split(&uniform) {
                    census.uniform_arm.split_relations += 1;
                    reset_costs();
                    uniform_rows.push(relation_row(&uniform, target, r));
                    uniform_support_rows.push(support_incidence_row(&uniform, r));
                    census.uniform_arm.matrix_build_costs.add_assign(costs());
                }
            }
        }
        census.exact_checks += 1;
    }
    let selected_targeted = sparse_rank(selected_rows, r);
    let selected_support = sparse_rank(selected_support_rows, r);
    census.selected_arm.independent_rank = selected_targeted.rank;
    census.selected_arm.relation_columns = selected_targeted.columns;
    census.selected_arm.support_incidence_rank = selected_support.rank;
    census.selected_arm.support_columns = selected_support.columns;
    census.selected_arm.linear_algebra_costs =
        selected_targeted.costs.combined(selected_support.costs);
    census.selected_arm.linear_algebra_ns =
        selected_targeted.elapsed_ns + selected_support.elapsed_ns;
    let uniform_targeted = sparse_rank(uniform_rows, r);
    let uniform_support = sparse_rank(uniform_support_rows, r);
    census.uniform_arm.independent_rank = uniform_targeted.rank;
    census.uniform_arm.relation_columns = uniform_targeted.columns;
    census.uniform_arm.support_incidence_rank = uniform_support.rank;
    census.uniform_arm.support_columns = uniform_support.columns;
    census.uniform_arm.linear_algebra_costs =
        uniform_targeted.costs.combined(uniform_support.costs);
    census.uniform_arm.linear_algebra_ns = uniform_targeted.elapsed_ns + uniform_support.elapsed_ns;
    census.negation_parity_ok = census
        .selected
        .values()
        .chain(census.uniform.values())
        .all(|count| count % 2 == 0);
    census.guards_passed = census.sum_mismatches == 0
        && census.torsion_jet_checks == (r - 1)
        && census.inversion_checks == (r - 1)
        && census.negation_parity_ok
        && census.selected_arm.independent_rank <= census.selected_arm.split_relations as usize
        && census.uniform_arm.independent_rank <= census.uniform_arm.split_relations as usize
        && census.selected_arm.costs
            == census
                .selected_arm
                .evaluation_costs
                .combined(census.selected_arm.witness_recovery_costs)
        && census.uniform_arm.costs
            == census
                .uniform_arm
                .evaluation_costs
                .combined(census.uniform_arm.witness_recovery_costs);
    Ok(census)
}

#[derive(Debug, Serialize)]
struct SmallReports {
    schema: &'static str,
    status: &'static str,
    claim_status: &'static str,
    order_seven: Census,
    order_three_subgroup: Census,
}

fn development_report() -> Result<SmallReports, String> {
    Ok(SmallReports {
        schema: "prime-field-relation-lane6-small/v1",
        status: "exact-exhaustive-control-unvalidated",
        claim_status: "pcc:unverified",
        order_seven: small_census(2, 1, 5, 7)?,
        order_three_subgroup: small_census(0, 1, 5, 3)?,
    })
}

#[derive(Clone, Debug)]
struct Fixture {
    name: &'static str,
    p: u64,
    a: u64,
    b: u64,
    group_order: u64,
    subgroup_order: u64,
}

fn find_generator(fixture: &Fixture) -> Result<(Point, Costs), String> {
    if !fixture.group_order.is_multiple_of(fixture.subgroup_order) {
        return Err("fixture subgroup does not divide the group order".into());
    }
    reset_costs();
    let cofactor = fixture.group_order / fixture.subgroup_order;
    for x in 0..fixture.p {
        let y2 = rhs(fixture.a, fixture.b, fixture.p, x);
        let Some(y) = crypto_lib::cryptanalysis::residual_walk::sqrt_mod(y2, fixture.p) else {
            continue;
        };
        let point = Point { x, y };
        let generator = scalar_mul(fixture.a, fixture.p, cofactor, point);
        if let Some(generator) = generator {
            if scalar_mul(fixture.a, fixture.p, fixture.subgroup_order, generator).is_none() {
                return Ok((generator, costs()));
            }
        }
    }
    Err("no public subgroup generator found".into())
}

#[derive(Debug, Deserialize)]
struct DerivedSeed {
    lane: u8,
    split: u8,
    replicate: u16,
    case: u32,
    stream: u16,
    seed_u64: u64,
}

#[derive(Debug, Default)]
struct CaseSeeds {
    target: Option<u64>,
    uniform: Option<u64>,
    randomized: Option<u64>,
}

fn load_cases(path: &str, limit: Option<usize>) -> Result<Vec<(u8, u16, u32, CaseSeeds)>, String> {
    let input = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
    let seeds: Vec<DerivedSeed> =
        serde_json::from_str(&input).map_err(|error| error.to_string())?;
    let mut cases: BTreeMap<(u8, u16, u32), CaseSeeds> = BTreeMap::new();
    let mut logical_ids = std::collections::BTreeSet::new();
    let mut seed_values = std::collections::BTreeSet::new();
    for seed in seeds {
        if seed.lane != 5 || !(2..=4).contains(&seed.stream) {
            continue;
        }
        if !logical_ids.insert((
            seed.lane,
            seed.split,
            seed.replicate,
            seed.case,
            seed.stream,
        )) {
            return Err("duplicate selected-section logical seed identity".into());
        }
        if !seed_values.insert(seed.seed_u64) {
            return Err("duplicate seed value across distinct logical streams".into());
        }
        let entry = cases
            .entry((seed.split, seed.replicate, seed.case))
            .or_default();
        match seed.stream {
            2 => entry.target = Some(seed.seed_u64),
            3 => entry.uniform = Some(seed.seed_u64),
            4 => entry.randomized = Some(seed.seed_u64),
            _ => unreachable!(),
        }
    }
    let mut out = cases
        .into_iter()
        .map(|((split, replicate, case), seeds)| (split, replicate, case, seeds))
        .collect::<Vec<_>>();
    if let Some(limit) = limit {
        out.truncate(limit);
    }
    for (_, _, _, seeds) in &out {
        if seeds.target.is_none() || seeds.uniform.is_none() || seeds.randomized.is_none() {
            return Err("incomplete selected-section logical seed row".into());
        }
    }
    if limit.is_none() {
        let development = out.iter().filter(|(split, _, _, _)| *split == 0).count();
        let holdout = out.iter().filter(|(split, _, _, _)| *split == 1).count();
        let replay = out.iter().filter(|(split, _, _, _)| *split == 2).count();
        // Pre-outcome lane-6 amendment: the source config's 64/32 values are
        // per replicate.  The frozen file carries development replicates 1..3,
        // holdout replicates 101..102 and one replay case.
        if development != 3 * 64 || holdout != 2 * 32 || replay != 1 {
            return Err(format!(
                "frozen S59 cohort mismatch: development={development}, holdout={holdout}, replay={replay}"
            ));
        }
    }
    Ok(out)
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e3779b97f4a7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}
fn uniform_uv(seed: u64, p: u64) -> (u64, u64) {
    let mut state = seed;
    (splitmix64(&mut state) % p, splitmix64(&mut state) % p)
}

#[derive(Clone, Debug, Serialize)]
struct CaseReport {
    split: String,
    replicate: u16,
    case: u32,
    target: Point,
    target_generation_costs: Costs,
    target_generation_ns: u64,
    arms: BTreeMap<String, Section>,
    aa_exact: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
struct ArmSummary {
    attempts: u64,
    categories: BTreeMap<String, u64>,
    sum_mismatches: u64,
    split_relations: u64,
    independent_rank: usize,
    relation_columns: usize,
    support_incidence_rank: usize,
    support_columns: usize,
    rejected_divisors: u64,
    costs: Costs,
    evaluation_costs: Costs,
    witness_recovery_costs: Costs,
    matrix_build_costs: Costs,
    linear_algebra_costs: Costs,
    evaluation_ns: u64,
    witness_recovery_ns: u64,
    linear_algebra_ns: u64,
}

#[derive(Debug, Serialize)]
struct FixtureReport {
    fixture: String,
    p: u64,
    a: u64,
    b: u64,
    group_order: u64,
    subgroup_order: u64,
    generator: Point,
    setup_costs: Costs,
    setup_ns: u64,
    unpriced_work: String,
    cases: Vec<CaseReport>,
    arms: BTreeMap<String, ArmSummary>,
    inversion_checks: u64,
    inversion_failures: u64,
    inversion_correctness_costs: Costs,
    split_population: BTreeMap<String, u64>,
    split_closed_under_negation: BTreeMap<String, bool>,
    negation_pairs: BTreeMap<String, u64>,
    guards_passed: bool,
}

fn split_name(split: u8) -> Result<&'static str, String> {
    match split {
        0 => Ok("development"),
        1 => Ok("holdout"),
        2 => Ok("replay"),
        _ => Err("unknown selected-section split".into()),
    }
}

fn is_fully_split(section: &Section) -> bool {
    matches!(
        section.category.as_str(),
        "distinct" | "double_and_single" | "triple"
    ) && section.support.len() == 3
}

fn relation_row(section: &Section, target: Point, r: u64) -> BTreeMap<Point, u64> {
    let mut row = BTreeMap::new();
    for point in &section.support {
        let entry = row.entry(*point).or_insert(0);
        *entry = add(*entry, 1, r);
    }
    let entry = row.entry(target).or_insert(0);
    *entry = add(*entry, r - 1, r);
    row.retain(|_, coefficient| *coefficient != 0);
    row
}

fn support_incidence_row(section: &Section, r: u64) -> BTreeMap<Point, u64> {
    let mut row = BTreeMap::new();
    for point in &section.support {
        let entry = row.entry(*point).or_insert(0);
        *entry = add(*entry, 1, r);
    }
    row.retain(|_, coefficient| *coefficient != 0);
    row
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
struct RankReport {
    rank: usize,
    columns: usize,
    costs: Costs,
    elapsed_ns: u64,
}

fn sparse_rank(mut rows: Vec<BTreeMap<Point, u64>>, r: u64) -> RankReport {
    reset_costs();
    let started = Instant::now();
    let columns = rows
        .iter()
        .flat_map(|row| row.keys().copied())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    let mut basis: BTreeMap<Point, BTreeMap<Point, u64>> = BTreeMap::new();
    for row in rows.drain(..) {
        let mut row = row;
        while let Some((&pivot, &coefficient)) =
            row.iter().find(|(_, coefficient)| **coefficient != 0)
        {
            let Some(existing) = basis.get(&pivot).cloned() else {
                let inverse = inv(coefficient, r);
                for value in row.values_mut() {
                    *value = mul(*value, inverse, r);
                }
                basis.insert(pivot, row);
                break;
            };
            for (column, value) in existing {
                let entry = row.entry(column).or_insert(0);
                *entry = sub(*entry, mul(coefficient, value, r), r);
            }
            row.retain(|_, value| *value != 0);
        }
    }
    RankReport {
        rank: basis.len(),
        columns,
        costs: costs(),
        elapsed_ns: started.elapsed().as_nanos() as u64,
    }
}

fn inversion_section_ok(selected: &Section, inverse: &Section, p: u64) -> bool {
    let mut expected_support = selected
        .support
        .iter()
        .map(|point| negate(*point, p))
        .collect::<Vec<_>>();
    expected_support.sort();
    let mut actual_support = inverse.support.clone();
    actual_support.sort();
    selected.u == inverse.u
        && selected.v == sub(0, inverse.v, p)
        && selected.w == inverse.w
        && selected.category == inverse.category
        && selected.sum_ok == inverse.sum_ok
        && selected.support.len() == inverse.support.len()
        && expected_support == actual_support
}

fn same_section(left: &Section, right: &Section) -> bool {
    left.u == right.u
        && left.v == right.v
        && left.w == right.w
        && left.category == right.category
        && left.sum_ok == right.sum_ok
        && left.support == right.support
        && left.costs == right.costs
        && left.evaluation_costs == right.evaluation_costs
        && left.witness_recovery_costs == right.witness_recovery_costs
        && left.rejected_divisors == right.rejected_divisors
}

fn run_fixture(
    fixture: Fixture,
    cases: &[(u8, u16, u32, CaseSeeds)],
) -> Result<FixtureReport, String> {
    let setup_started = Instant::now();
    let (generator, setup_costs) = find_generator(&fixture)?;
    let setup_ns = setup_started.elapsed().as_nanos() as u64;
    let mut reports = Vec::new();
    let mut summaries: BTreeMap<String, ArmSummary> = BTreeMap::new();
    let mut relation_rows: BTreeMap<String, Vec<BTreeMap<Point, u64>>> = BTreeMap::new();
    let mut support_rows: BTreeMap<String, Vec<BTreeMap<Point, u64>>> = BTreeMap::new();
    let mut inversion_checks = 0;
    let mut inversion_failures = 0;
    let mut inversion_correctness_costs = Costs::default();
    for (split, replicate, case, seeds) in cases {
        let scalar = 1 + seeds.target.unwrap() % (fixture.subgroup_order - 1);
        reset_costs();
        let target_started = Instant::now();
        let target = scalar_mul(fixture.a, fixture.p, scalar, generator)
            .ok_or("target stream selected the identity")?;
        let target_generation_costs = costs();
        let target_generation_ns = target_started.elapsed().as_nanos() as u64;
        let (uniform_u, uniform_v) = uniform_uv(seeds.uniform.unwrap(), fixture.p);
        let (random_u, random_v) = uniform_uv(seeds.randomized.unwrap(), fixture.p);
        let selected = selected_section(
            fixture.a,
            fixture.b,
            fixture.p,
            fixture.subgroup_order,
            target,
        )?;
        reset_costs();
        let inverse_target = negate(target, fixture.p);
        let inverse_target_costs = costs();
        let inverse_selected = selected_section(
            fixture.a,
            fixture.b,
            fixture.p,
            fixture.subgroup_order,
            inverse_target,
        )?;
        inversion_correctness_costs.add_assign(inverse_target_costs);
        inversion_correctness_costs.add_assign(inverse_selected.costs);
        reset_costs();
        let inversion_ok = inversion_section_ok(&selected, &inverse_selected, fixture.p);
        inversion_correctness_costs.add_assign(costs());
        if inversion_ok {
            inversion_checks += 1;
        } else {
            inversion_failures += 1;
        }
        let uniform = uniform_section(
            fixture.a, fixture.b, fixture.p, target, uniform_u, uniform_v,
        )?;
        let randomized =
            uniform_section(fixture.a, fixture.b, fixture.p, target, random_u, random_v)?;
        let uniform_aa = uniform_section(
            fixture.a, fixture.b, fixture.p, target, uniform_u, uniform_v,
        )?;
        let aa_exact = same_section(&uniform, &uniform_aa);
        let arms = BTreeMap::from([
            ("selected".to_string(), selected),
            ("uniform_full_fiber".to_string(), uniform),
            ("randomized_section".to_string(), randomized),
            ("uniform_aa".to_string(), uniform_aa),
        ]);
        let split_label = split_name(*split)?;
        for (arm, section) in &arms {
            let key = format!("{split_label}/r{replicate}/{arm}");
            let summary = summaries.entry(key.clone()).or_default();
            summary.attempts += 1;
            *summary
                .categories
                .entry(section.category.clone())
                .or_insert(0) += 1;
            summary.sum_mismatches += u64::from(!section.sum_ok);
            summary.rejected_divisors += section.rejected_divisors;
            summary.costs.add_assign(section.costs);
            summary
                .evaluation_costs
                .add_assign(section.evaluation_costs);
            summary
                .witness_recovery_costs
                .add_assign(section.witness_recovery_costs);
            summary.evaluation_ns += section.timings.evaluation_ns;
            summary.witness_recovery_ns += section.timings.witness_recovery_ns;
            if is_fully_split(section) {
                summary.split_relations += 1;
                reset_costs();
                let targeted = relation_row(section, target, fixture.subgroup_order);
                let support = support_incidence_row(section, fixture.subgroup_order);
                summary.matrix_build_costs.add_assign(costs());
                relation_rows.entry(key.clone()).or_default().push(targeted);
                support_rows.entry(key).or_default().push(support);
            }
        }
        reports.push(CaseReport {
            split: split_label.into(),
            replicate: *replicate,
            case: *case,
            target,
            target_generation_costs,
            target_generation_ns,
            arms,
            aa_exact,
        });
    }
    for (key, summary) in &mut summaries {
        let targeted = sparse_rank(
            relation_rows.remove(key).unwrap_or_default(),
            fixture.subgroup_order,
        );
        let support = sparse_rank(
            support_rows.remove(key).unwrap_or_default(),
            fixture.subgroup_order,
        );
        summary.independent_rank = targeted.rank;
        summary.relation_columns = targeted.columns;
        summary.support_incidence_rank = support.rank;
        summary.support_columns = support.columns;
        summary.linear_algebra_costs = targeted.costs.combined(support.costs);
        summary.linear_algebra_ns = targeted.elapsed_ns + support.elapsed_ns;
    }
    let split_population = reports.iter().fold(BTreeMap::new(), |mut counts, case| {
        *counts
            .entry(format!("{}/r{}", case.split, case.replicate))
            .or_insert(0) += 1;
        counts
    });
    let mut split_closed_under_negation = BTreeMap::new();
    let mut negation_pairs = BTreeMap::new();
    for split in split_population.keys() {
        let targets = reports
            .iter()
            .filter(|case| format!("{}/r{}", case.split, case.replicate) == *split)
            .map(|case| case.target)
            .collect::<Vec<_>>();
        let closed = targets.iter().all(|target| {
            targets
                .iter()
                .any(|other| other == &negate(*target, fixture.p))
        });
        let pairs = targets
            .iter()
            .enumerate()
            .filter(|(index, target)| {
                targets[..*index]
                    .iter()
                    .any(|other| other == &negate(**target, fixture.p))
            })
            .count() as u64;
        split_closed_under_negation.insert(split.clone(), closed);
        negation_pairs.insert(split.clone(), pairs);
    }
    let guards_passed = reports.iter().all(|case| case.aa_exact)
        && inversion_failures == 0
        && inversion_checks == reports.len() as u64
        && summaries.values().all(|summary| {
            summary.sum_mismatches == 0
                && summary.independent_rank <= summary.split_relations as usize
                && summary.support_incidence_rank <= summary.split_relations as usize
                && summary.costs
                    == summary
                        .evaluation_costs
                        .combined(summary.witness_recovery_costs)
        });
    Ok(FixtureReport {
        fixture: fixture.name.into(),
        p: fixture.p,
        a: fixture.a,
        b: fixture.b,
        group_order: fixture.group_order,
        subgroup_order: fixture.subgroup_order,
        generator,
        setup_costs,
        setup_ns,
        unpriced_work: "RadicalRootCtx and residual_walk::sqrt_mod internal field/native operations are not emitted by their APIs; root_calls and phase wall times include every call, but operation-count totals remain outer-operation lower bounds. Seed derivation and process launch are not charged. Wall time is a non-scientific diagnostic.".into(),
        cases: reports,
        arms: summaries,
        inversion_checks,
        inversion_failures,
        inversion_correctness_costs,
        split_population,
        split_closed_under_negation,
        negation_pairs,
        guards_passed,
    })
}

#[derive(Debug, Serialize)]
struct S59Report {
    schema: &'static str,
    status: &'static str,
    claim_status: &'static str,
    seed_file: String,
    fixtures: Vec<FixtureReport>,
}

fn s59_report(seed_file: &str, limit: Option<usize>) -> Result<S59Report, String> {
    let cases = load_cases(seed_file, limit)?;
    let p = 288230445959117953;
    let fixtures = vec![
        Fixture {
            name: "Rosetta",
            p,
            a: p - 3,
            b: 11,
            group_order: 288230445966535312,
            subgroup_order: 263904811,
        },
        Fixture {
            name: "Archived F4",
            p,
            a: 112459185902291534,
            b: 225627685978838802,
            group_order: 288230445453696349,
            subgroup_order: 313634869916971,
        },
    ];
    let mut reports = Vec::new();
    for fixture in fixtures {
        reports.push(run_fixture(fixture, &cases)?);
    }
    Ok(S59Report {
        schema: "prime-lead-selected-section-s59/v1",
        status: if limit.is_some() {
            "development-smoke-not-an-experiment"
        } else {
            "native-panel-output-unvalidated"
        },
        claim_status: "pcc:unverified",
        seed_file: seed_file.into(),
        fixtures: reports,
    })
}

fn write_json<T: Serialize>(output: &str, report: &T) -> Result<(), String> {
    std::fs::write(
        output,
        serde_json::to_string_pretty(report).map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())?;
    println!("wrote {output}");
    Ok(())
}

fn main() -> Result<(), String> {
    let args = std::env::args().collect::<Vec<_>>();
    if args.get(1).map(String::as_str) == Some("--s59") {
        let seed_file = args
            .get(2)
            .ok_or("usage: --s59 DERIVED_SEEDS OUTPUT [CASE_LIMIT]")?;
        let output = args
            .get(3)
            .ok_or("usage: --s59 DERIVED_SEEDS OUTPUT [CASE_LIMIT]")?;
        let limit = args
            .get(4)
            .map(|value| value.parse::<usize>().map_err(|error| error.to_string()))
            .transpose()?;
        let report = s59_report(seed_file, limit)?;
        write_json(output, &report)?;
        if report.fixtures.iter().any(|fixture| !fixture.guards_passed) {
            return Err("an S59 selected-section guard failed".into());
        }
        return Ok(());
    }
    let output = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| "section-report.json".into());
    let report = development_report()?;
    write_json(&output, &report)?;
    if !report.order_seven.guards_passed || !report.order_three_subgroup.guards_passed {
        return Err("a selected-section development guard failed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_f5_selected_and_uniform_controls() {
        let report = development_report().unwrap();
        assert!(
            report.order_seven.guards_passed,
            "{:#?}",
            report.order_seven
        );
        assert!(
            report.order_three_subgroup.guards_passed,
            "{:#?}",
            report.order_three_subgroup
        );
        assert_eq!(report.order_seven.exact_checks, 6);
        assert_eq!(report.order_three_subgroup.exact_checks, 2);
        assert_eq!(report.order_seven.uniform.values().sum::<u64>(), 6 * 25);
        assert_eq!(
            report.order_three_subgroup.uniform.values().sum::<u64>(),
            2 * 25
        );
        for (category, expected) in [
            ("distinct", 18),
            ("double_and_single", 24),
            ("triple", 6),
            ("mixed_degree_two", 72),
            ("degree_three_closed", 30),
        ] {
            assert_eq!(
                report.order_seven.uniform.get(category),
                Some(&expected),
                "seven-point uniform census mismatch for {category}"
            );
        }
        for (category, expected) in [
            ("double_and_single", 2),
            ("triple", 2),
            ("mixed_degree_two", 2),
        ] {
            assert_eq!(
                report.order_seven.selected.get(category),
                Some(&expected),
                "seven-point selected census mismatch for {category}"
            );
        }
        assert_eq!(
            report
                .order_three_subgroup
                .selected
                .get("double_and_single"),
            Some(&2)
        );
        assert_eq!(report.order_seven.selected_arm.split_relations, 4);
        assert_eq!(report.order_seven.uniform_arm.split_relations, 48);
        assert!(report.order_seven.negation_parity_ok);
        assert!(report.order_three_subgroup.negation_parity_ok);
        assert!(
            report
                .order_seven
                .selected_arm
                .evaluation_costs
                .miller_doublings
                > 0
        );
        assert_eq!(
            report
                .order_seven
                .uniform_arm
                .evaluation_costs
                .miller_doublings,
            0
        );
    }
}
