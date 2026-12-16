//! Exact rational enclosures for phase and Gaussian primitives. This small
//! oracle checks elementary-function accuracy independently of f64 doubling.
use num_bigint::{BigInt, BigUint};
use num_rational::BigRational as Rational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::collections::BTreeMap;

fn integer(n: i64) -> Rational {
    Rational::from_integer(n.into())
}

fn error(bits: u32) -> Rational {
    Rational::new(BigInt::one(), BigInt::one() << bits)
}

#[derive(Clone, Debug)]
struct Interval {
    lo: Rational,
    hi: Rational,
}

impl Interval {
    fn new(a: Rational, b: Rational) -> Self {
        if a <= b {
            Self { lo: a, hi: b }
        } else {
            Self { lo: b, hi: a }
        }
    }

    fn width(&self) -> Rational {
        &self.hi - &self.lo
    }

    fn add(&self, rhs: &Self) -> Self {
        Self {
            lo: &self.lo + &rhs.lo,
            hi: &self.hi + &rhs.hi,
        }
    }

    fn neg(&self) -> Self {
        Self {
            lo: -&self.hi,
            hi: -&self.lo,
        }
    }

    fn scale(&self, q: &Rational) -> Self {
        Self::new(&self.lo * q, &self.hi * q)
    }

    fn multiply(&self, rhs: &Self) -> Self {
        let values = [
            &self.lo * &rhs.lo,
            &self.lo * &rhs.hi,
            &self.hi * &rhs.lo,
            &self.hi * &rhs.hi,
        ];
        Self {
            lo: values.iter().min().unwrap().clone(),
            hi: values.iter().max().unwrap().clone(),
        }
    }

    fn outward(&self, bits: u32) -> Self {
        let epsilon = error(bits);
        Self {
            lo: (&self.lo / &epsilon).floor() * &epsilon,
            hi: (&self.hi / &epsilon).ceil() * epsilon,
        }
    }

    fn reciprocal_positive(&self, bits: u32) -> Option<Self> {
        (self.lo > Rational::zero()).then(|| {
            Self {
                lo: self.hi.recip(),
                hi: self.lo.recip(),
            }
            .outward(bits)
        })
    }

    fn sqrt_positive(&self, bits: u32) -> Option<Self> {
        if self.lo < Rational::zero() {
            return None;
        }
        let spacing = error(bits);
        let lower = |x: &Rational| {
            let square = (x / (&spacing * &spacing))
                .floor()
                .to_integer()
                .to_biguint()
                .unwrap();
            Rational::from_integer(BigInt::from(square.sqrt())) * &spacing
        };
        Some(Self {
            lo: lower(&self.lo),
            hi: lower(&self.hi) + spacing,
        })
    }

    fn contains(&self, q: &Rational) -> bool {
        self.lo <= *q && *q <= self.hi
    }
}

fn atan_reciprocal(n: i64, bits: u32) -> Interval {
    let x = integer(n).recip();
    let x2 = &x * &x;
    let mut power = x;
    let mut sum = Rational::zero();
    for j in 0.. {
        let next = &power / integer(2 * j + 1);
        if next.abs() <= error(bits) {
            return Interval::new(sum.clone(), sum + next);
        }
        sum += next;
        power *= -&x2;
    }
    unreachable!()
}

fn pi(bits: u32) -> Interval {
    atan_reciprocal(5, bits + 6)
        .scale(&integer(16))
        .add(&atan_reciprocal(239, bits + 6).scale(&integer(-4)))
        .outward(bits + 8)
}

/// Taylor series at 0 ≤ x ≤ 1, enclosed by consecutive partial sums.
fn exp_small(x: &Rational, bits: u32) -> Interval {
    let mut sum = Rational::one();
    let mut term = Rational::one();
    for j in 1.. {
        term *= -x / integer(j);
        if term.abs() <= error(bits) {
            return Interval::new(sum.clone(), sum + term);
        }
        sum += &term;
    }
    unreachable!()
}

fn exp_negative(x: &Rational, bits: u32) -> Interval {
    assert!(!x.is_negative());
    if x >= &integer(i64::from(bits) + 2) {
        return Interval::new(Rational::zero(), error(bits + 2));
    }
    let mut units = x.clone();
    let mut squarings = 0;
    while units > Rational::one() {
        units /= integer(2);
        squarings += 1;
    }
    let work = bits + squarings + 8;
    let mut enclosure = exp_small(&units, work).outward(work);
    for _ in 0..squarings {
        enclosure = enclosure.multiply(&enclosure).outward(work);
    }
    enclosure
}

fn gaussian(q: &Rational, bits: u32) -> Interval {
    assert!(!q.is_negative());
    if q >= &integer(i64::from(bits) + 2) {
        return Interval::new(Rational::zero(), error(bits + 2));
    }
    let x = pi(bits + bits.max(1).ilog2() + 8)
        .scale(q)
        .outward(bits + 12);
    Interval {
        lo: exp_negative(&x.hi, bits + 3).lo,
        hi: exp_negative(&x.lo, bits + 3).hi,
    }
}

fn trig_series(x: &Rational, cosine: bool, bits: u32) -> Interval {
    let mut term = if cosine { Rational::one() } else { x.clone() };
    let negative_square = -x * x;
    let mut sum = Rational::zero();
    let mut n = if cosine { 0 } else { 1 };
    loop {
        if term.abs() <= error(bits) {
            return Interval::new(sum.clone(), sum + term);
        }
        sum += &term;
        term *= &negative_square / integer((n + 1) * (n + 2));
        n += 2;
    }
}

/// Enclose e^(2π i t) by reducing the phase to a nearest quarter turn.
fn phase(turns: &Rational, bits: u32) -> (Interval, Interval) {
    let quarter = (turns * integer(4) + integer(2).recip()).floor();
    let angle = pi(bits + 8)
        .scale(&(turns * integer(2) - &quarter / integer(2)))
        .outward(bits + 8);
    let sin = Interval {
        lo: trig_series(&angle.lo, false, bits + 4).lo,
        hi: trig_series(&angle.hi, false, bits + 4).hi,
    };
    let min_abs = if angle.contains(&Rational::zero()) {
        Rational::zero()
    } else {
        angle.lo.abs().min(angle.hi.abs())
    };
    let max_abs = angle.lo.abs().max(angle.hi.abs());
    let cos = Interval {
        lo: trig_series(&max_abs, true, bits + 4).lo,
        hi: trig_series(&min_abs, true, bits + 4).hi,
    };
    let quadrant = ((quarter.to_integer() % 4i64 + 4i64) % 4i64)
        .to_u8()
        .unwrap();
    match quadrant {
        0 => (cos, sin),
        1 => (sin.neg(), cos),
        2 => (cos.neg(), sin.neg()),
        _ => (sin, cos.neg()),
    }
}

/// Independent rank-one Gaussian sum with a rational error enclosure. The
/// bound is deliberately conservative and only serves small reference cases.
fn gaussian_sum_1d(
    metric: &Rational,
    center: &Rational,
    quadratic: &Rational,
    linear: &Rational,
    constant: &Rational,
    bits: u32,
) -> Option<(Interval, Interval)> {
    if metric <= &Rational::zero() {
        return None;
    }
    let radius = metric.recip().ceil().to_u32()?.max(bits.checked_add(5)?);
    if radius > 2_048 {
        return None;
    }
    let extra = (2 * radius + 1).ilog2() + 8;
    let work = bits.checked_add(extra)?;
    let (mut real, mut imag) = (
        Interval::new(Rational::zero(), Rational::zero()),
        Interval::new(Rational::zero(), Rational::zero()),
    );
    let floor = center.floor();
    for relative in -i64::from(radius)..=i64::from(radius) {
        let z = &floor + integer(relative);
        let displacement = &z - center;
        let norm = metric * &displacement * &displacement;
        if norm >= integer(i64::from(work) + 2) {
            // The phase has modulus one, so either component is this small.
            let omitted = Interval::new(-error(work + 2), error(work + 2));
            real = real.add(&omitted);
            imag = imag.add(&omitted);
            continue;
        }
        let amplitude = gaussian(&norm, work);
        let turns = quadratic * &z * &z + linear * z + constant;
        let (cos, sin) = phase(&turns, work);
        real = real.add(&amplitude.multiply(&cos)).outward(work);
        imag = imag.add(&amplitude.multiply(&sin)).outward(work);
    }
    // In the omitted tails |z-center| >= radius. Since metric*radius >= 1,
    // exp(-π metric d²) <= 2^(-floor(d)), and each side contributes a series
    // bounded by 2^(1-radius).
    let tail = error(radius - 2);
    let tail = Interval::new(-&tail, tail);
    Some((real.add(&tail), imag.add(&tail)))
}

#[derive(Clone)]
struct PhaseInterval(Interval, Interval);

impl PhaseInterval {
    fn zero() -> Self {
        let z = Interval::new(Rational::zero(), Rational::zero());
        Self(z.clone(), z)
    }
    fn add(&self, other: &Self) -> Self {
        Self(self.0.add(&other.0), self.1.add(&other.1))
    }
    fn multiply(&self, other: &Self) -> Self {
        Self(
            self.0
                .multiply(&other.0)
                .add(&self.1.multiply(&other.1).neg()),
            self.0.multiply(&other.1).add(&self.1.multiply(&other.0)),
        )
    }
    fn scale(&self, by: &Interval) -> Self {
        Self(self.0.multiply(by), self.1.multiply(by))
    }
    fn outward(&self, bits: u32) -> Self {
        Self(self.0.outward(bits), self.1.outward(bits))
    }
}

#[derive(Clone)]
struct State {
    minimum: Rational,
    mass: Interval,
    phased: PhaseInterval,
}

/// Exact lower eigenvalue bound from an LDL decomposition and the trace.
fn metric_lower_bound(metric: &[Vec<Rational>]) -> Option<Rational> {
    let rank = metric.len();
    if rank == 0 || rank > 8 || metric.iter().any(|row| row.len() != rank) {
        return None;
    }
    let mut reduced = metric.to_vec();
    let mut determinant = Rational::one();
    let mut trace = Rational::zero();
    for i in 0..rank {
        trace += &metric[i][i];
        if (0..i).any(|j| metric[i][j] != metric[j][i]) {
            return None;
        }
        let pivot = reduced[i][i].clone();
        if !pivot.is_positive() {
            return None;
        }
        determinant *= &pivot;
        for j in i + 1..rank {
            for k in i + 1..rank {
                let update = &reduced[j][i] * &reduced[i][k] / &pivot;
                reduced[j][k] -= update;
            }
        }
    }
    Some(determinant / (1..rank).fold(Rational::one(), |power, _| power * &trace))
}

fn exact_metric(metric: &[Vec<Rational>], point: &[Rational]) -> Rational {
    metric
        .iter()
        .zip(point)
        .map(|(row, x)| x * row.iter().zip(point).map(|(a, y)| a * y).sum::<Rational>())
        .sum()
}

/// Exact closest-vector enumeration for the small rational oracle. The
/// completed-square decomposition prunes candidates in descending order.
fn nearest_points(
    metric: &[Vec<Rational>],
    translate: &[Rational],
    _lower: &Rational,
) -> Option<(Rational, Vec<Vec<Rational>>)> {
    struct Search<'a> {
        reduction: Vec<Vec<Rational>>,
        shift: &'a [Rational],
        coordinates: Vec<Rational>,
        best: Rational,
        points: Vec<Vec<Rational>>,
        budget: usize,
    }
    impl Search<'_> {
        fn visit(&mut self, remaining: usize, partial: &Rational) -> Option<()> {
            if partial > &self.best {
                return Some(());
            }
            if remaining == 0 {
                if partial < &self.best {
                    self.best = partial.clone();
                    self.points.clear();
                }
                self.points.push(self.coordinates.clone());
                return Some(());
            }
            let i = remaining - 1;
            let combined: Rational = self.reduction[i][i + 1..]
                .iter()
                .zip(&self.coordinates[i + 1..])
                .map(|(a, x)| a * x)
                .sum();
            let diagonal = self.reduction[i][i].clone();
            let offset = &self.shift[i] + &combined;
            let radius_squared = ((&self.best - partial) / &diagonal)
                .ceil()
                .to_integer()
                .to_biguint()?;
            let radius = radius_squared.sqrt().to_i64()?.checked_add(1)?;
            let central = (-&offset).floor().to_integer();
            for n in -radius..=radius + 1 {
                self.budget = self.budget.checked_sub(1)?;
                let coefficient = Rational::from_integer(&central + n);
                let centered = &coefficient + &offset;
                let cost = &diagonal * &centered * centered;
                self.coordinates[i] = coefficient + &self.shift[i];
                self.visit(i, &(partial + cost))?;
            }
            Some(())
        }
    }

    let dimension = metric.len();
    let mut reduction = metric.to_vec();
    for i in 0..dimension {
        let divisor = reduction[i][i].clone();
        for j in i + 1..dimension {
            for k in i + 1..dimension {
                let correction = &reduction[j][i] * &reduction[i][k] / &divisor;
                reduction[j][k] -= correction;
            }
        }
        for k in i + 1..dimension {
            reduction[i][k] /= &divisor;
        }
    }
    let rounded: Vec<_> = translate
        .iter()
        .map(|x| x - (x + integer(2).recip()).floor())
        .collect();
    let mut search = Search {
        reduction,
        shift: translate,
        coordinates: rounded.clone(),
        best: exact_metric(metric, &rounded),
        points: Vec::new(),
        budget: 100_000,
    };
    search.visit(dimension, &Rational::zero())?;
    Some((search.best, search.points))
}

/// Certified linear-phase doubling for a rational metric on the integer
/// lattice. This version uses bounded exhaustive nearest-point initialization.
fn double_lattice(
    metric: &[Vec<Rational>],
    shift: &[Rational],
    frequency: &[Rational],
    bits: u32,
) -> Option<PhaseInterval> {
    let lower = metric_lower_bound(metric)?;
    let rank = metric.len();
    if shift.len() != rank || frequency.len() != rank {
        return None;
    }
    let work = bits.checked_add(96)?;
    let gram_denominator = metric
        .iter()
        .flatten()
        .map(|q| q.denom())
        .product::<BigInt>();
    let shift_denominator = shift.iter().map(|q| q.denom()).product::<BigInt>() * 2u8;
    let denominator = gram_denominator * shift_denominator.pow(2);
    let mass_bound = BigInt::from(10u8).pow(rank as u32)
        * (1..=rank).map(BigInt::from).product::<BigInt>()
        * (&denominator + 1u8).pow(rank as u32 + 1);
    let threshold = &denominator * BigInt::from(work as u64 + mass_bound.bits() + 16);
    let levels = u32::try_from(threshold.bits() + 1).ok()?;
    let tail = Interval::new(Rational::zero(), error(work + 2));
    let complex_tail = Interval::new(-error(work + 2), error(work + 2));
    let with_tail = PhaseInterval(complex_tail.clone(), complex_tail);
    let classes = 1usize << rank;
    let mut table: [Vec<State>; 2] = [Vec::new(), Vec::new()];
    for (h, row) in table.iter_mut().enumerate() {
        for mask in 0..classes {
            let translate: Vec<_> = shift
                .iter()
                .enumerate()
                .map(|(i, x)| {
                    Rational::new(BigInt::from((mask >> i) & 1), 2u8.into())
                        + if h == 0 { Rational::zero() } else { x.clone() }
                })
                .collect();
            let (minimum, closest) = nearest_points(metric, &translate, &lower)?;
            let mut phased = PhaseInterval::zero();
            for point in &closest {
                let turns = point
                    .iter()
                    .zip(frequency)
                    .map(|(x, u)| x * u)
                    .sum::<Rational>();
                let (re, im) = phase(&turns, work + 4);
                phased = phased.add(&PhaseInterval(re, im));
            }
            let count = integer(closest.len().try_into().ok()?);
            row.push(State {
                minimum,
                mass: tail.add(&Interval::new(count.clone(), count)),
                phased: phased.add(&with_tail),
            });
        }
    }

    let mut weights = BTreeMap::new();
    for level in (0..levels).rev() {
        let multiplier = Rational::from_integer(BigInt::one() << (level + 1));
        let mut next = table.clone();
        for h in 0..2 {
            for a in 0..classes {
                let current = &table[h][a];
                let mut mass_square = Interval::new(Rational::zero(), Rational::zero());
                let mut mixed = PhaseInterval::zero();
                for b in 0..classes {
                    let u = &table[h][a ^ b];
                    let v = &table[0][b];
                    let exponent = (&u.minimum + &v.minimum - &current.minimum) * &multiplier;
                    if exponent.is_negative() {
                        return None;
                    }
                    let weight = weights
                        .entry(exponent)
                        .or_insert_with_key(|q| gaussian(q, work + 4));
                    mass_square = mass_square.add(&weight.multiply(&u.mass.multiply(&v.mass)));
                    mixed = mixed.add(&u.phased.multiply(&v.phased).scale(weight));
                }
                let mass = mass_square.sqrt_positive(work)?;
                let reciprocal = mass.reciprocal_positive(work)?;
                next[h][a] = State {
                    minimum: current.minimum.clone(),
                    mass,
                    phased: mixed.scale(&reciprocal).outward(work),
                };
            }
        }
        table = next;
    }
    let state = &table[1][0];
    let answer = state.phased.scale(&gaussian(&state.minimum, work + 4));
    (answer.0.width() <= error(bits) && answer.1.width() <= error(bits)).then_some(answer)
}

fn double_1d(
    metric: &Rational,
    shift: &Rational,
    frequency: &Rational,
    bits: u32,
) -> Option<PhaseInterval> {
    double_lattice(
        &[vec![metric.clone()]],
        std::slice::from_ref(shift),
        std::slice::from_ref(frequency),
        bits,
    )
}

struct ExactQuadratic {
    metric: Rational,
    center: Rational,
    quadratic: Rational,
    linear: Rational,
    constant: Rational,
}

impl ExactQuadratic {
    fn child(&self, parity: bool) -> Self {
        let parity = integer(i64::from(parity));
        Self {
            metric: &self.metric * integer(4),
            center: (&self.center - &parity) / integer(2),
            quadratic: &self.quadratic * integer(4),
            linear: &self.quadratic * &parity * integer(4) + &self.linear * integer(2),
            constant: &self.constant + &self.linear * &parity + &self.quadratic * &parity * &parity,
        }
    }

    fn gram(&self, a: &Self, b: &Self, bits: u32) -> Option<PhaseInterval> {
        let work = bits.checked_add(12)?;
        let metric = &self.metric * integer(2);
        let coupling = &self.quadratic * integer(4);
        let center = &a.center + &b.center;
        let difference = &a.center - &b.center;
        let inverse = metric.recip();
        let off = -&coupling * &inverse;
        let matrix = [
            vec![&metric + &coupling * &coupling * &inverse, off.clone()],
            vec![off, inverse],
        ];
        let det_factor = Interval::new(metric.clone(), metric)
            .sqrt_positive(work)?
            .reciprocal_positive(work)?
            .scale(&integer(2).recip());
        let mut out = PhaseInterval::zero();
        for parity in [integer(0), integer(1)] {
            let f = (&a.linear - &b.linear + &parity) / integer(2);
            let g = (&a.linear + &b.linear - &parity) / integer(2);
            let shift = [-&center, -g - &coupling * &center];
            let frequency = [&f + &coupling * &difference, -&difference];
            let theta = double_lattice(&matrix, &shift, &frequency, work)?;
            let (re, im) = phase(&(&a.constant - &b.constant + &f * &center), work);
            out = out.add(&theta.multiply(&PhaseInterval(re, im)));
        }
        Some(out.scale(&det_factor).outward(work))
    }

    fn evaluate(&self, bits: u32, depth: u32) -> Option<PhaseInterval> {
        if self.metric >= integer(4 * (i64::from(bits) + 8)) {
            let point = (&self.center + integer(2).recip()).floor();
            let distance = &point - &self.center;
            let amount = gaussian(&(&self.metric * &distance * &distance), bits + 8);
            let (re, im) = phase(
                &(&self.quadratic * &point * &point + &self.linear * &point + &self.constant),
                bits + 8,
            );
            // Every omitted integer is at distance at least 1/2, with
            // at most two per unit shell. Bound both tails with a geometric
            // series using metric >= 4(bits+8) and π > ln(2).
            let epsilon = error(bits + 5);
            let tail = Interval::new(-&epsilon, epsilon);
            return Some(PhaseInterval(
                re.multiply(&amount).add(&tail),
                im.multiply(&amount).add(&tail),
            ));
        }
        if depth == 0 {
            return None;
        }
        let work = bits.checked_add(24)?;
        let children = [self.child(false), self.child(true)];
        let diagonals = [
            self.gram(&children[0], &children[0], work)?,
            self.gram(&children[1], &children[1], work)?,
        ];
        let selected = usize::from(diagonals[1].0.lo > diagonals[0].0.lo);
        let upper = diagonals[0].0.hi.clone().max(diagonals[1].0.hi.clone());
        if upper <= error(2 * bits + 12) {
            let epsilon = error(bits + 4);
            let enclosure = Interval::new(-&epsilon, epsilon);
            return Some(PhaseInterval(enclosure.clone(), enclosure));
        }
        let anchor = children[selected].evaluate(work, depth - 1)?;
        let denominator = anchor
            .0
            .multiply(&anchor.0)
            .add(&anchor.1.multiply(&anchor.1));
        let reciprocal = denominator.reciprocal_positive(work)?;
        let other = self.gram(&children[1 - selected], &children[selected], work)?;
        let answer = anchor
            .add(&other.multiply(&anchor).scale(&reciprocal))
            .outward(work);
        (answer.0.width() <= error(bits) && answer.1.width() <= error(bits)).then_some(answer)
    }
}

/// Check a floating-point diagnostic against a separate rational enclosure.
/// The envelope includes a small allowance for the f64 result and conversion.
pub(super) fn contains_quadratic_fixture(real: f64, imag: f64) -> bool {
    let fraction = |n: i64, d: i64| Rational::new(n.into(), d.into());
    let Some((re, im)) = gaussian_sum_1d(
        &fraction(1, 2),
        &fraction(3, 8),
        &fraction(1, 16),
        &fraction(1, 8),
        &fraction(1, 8),
        40,
    ) else {
        return false;
    };
    let pad = fraction(1, 1 << 36);
    let pad = Interval::new(-&pad, pad);
    let (Some(real), Some(imag)) = (Rational::from_float(real), Rational::from_float(imag)) else {
        return false;
    };
    re.width() < error(40)
        && im.width() < error(40)
        && re.add(&pad).contains(&real)
        && im.add(&pad).contains(&imag)
}

pub(super) fn check_fixture() -> bool {
    let zero = Rational::zero();
    let one = Rational::one();
    let bits = 80;
    let (real, imag) = phase(&Rational::new(1.into(), 4.into()), bits);
    let (cos, sin) = phase(&Rational::new(1.into(), 8.into()), bits);
    let identity = cos.multiply(&cos).add(&sin.multiply(&sin));
    let a = gaussian(&integer(1), bits);
    let b = gaussian(&integer(2), bits);
    let product = a.multiply(&a);
    let left = b.lo.clone().max(product.lo);
    let right = b.hi.clone().min(product.hi);
    real.contains(&zero)
        && imag.contains(&one)
        && real.width() < error(bits)
        && imag.width() < error(bits)
        && cos.width() < error(bits)
        && sin.width() < error(bits)
        && identity.contains(&one)
        && a.width() < error(bits)
        && b.width() < error(bits)
        && left <= right
}

pub(super) fn check_doubling_fixture() -> bool {
    let fraction = |n: i64, d: i64| Rational::new(n.into(), d.into());
    let metric = fraction(3, 4);
    let shift = fraction(3, 8);
    let frequency = fraction(2, 7);
    let bits = 56;
    let Some(doubled) = double_1d(&metric, &shift, &frequency, bits) else {
        return false;
    };
    let Some(direct) = gaussian_sum_1d(
        &metric,
        &(-&shift),
        &fraction(0, 1),
        &frequency,
        &(&frequency * &shift),
        bits,
    ) else {
        return false;
    };
    let overlap = |a: Interval, b: Interval| a.lo.max(b.lo) <= a.hi.min(b.hi);
    overlap(doubled.0, direct.0) && overlap(doubled.1, direct.1)
}

/// Check the damped Fourier filter from Section 7 on the exact shell z²=1.
/// This combines the phase transform and Gaussian oracle, then encloses the
/// contribution of aliased shells analytically.
pub(super) fn check_damped_filter() -> bool {
    let period = 16;
    let bits = 52;
    let metric = integer(2);
    let phase_linear = integer(8).recip();
    let Some(inverse_damping) = gaussian(&metric, bits).reciprocal_positive(bits) else {
        return false;
    };
    let outer_scale = inverse_damping.scale(&integer(period).recip());
    let mut result = PhaseInterval::zero();
    for b in 0..period {
        let frequency = Rational::new(b.into(), period.into());
        let (re, im) = phase(&(-&frequency), bits);
        let outer = PhaseInterval(re, im).scale(&outer_scale);
        let Some((inside_re, inside_im)) = gaussian_sum_1d(
            &metric,
            &Rational::zero(),
            &frequency,
            &phase_linear,
            &Rational::zero(),
            bits,
        ) else {
            return false;
        };
        result = result
            .add(&outer.multiply(&PhaseInterval(inside_re, inside_im)))
            .outward(bits);
    }
    // Any alias z²≡1 mod 16 outside z=±1 has |z|≥5. The damping leaves
    // e^(-2π(z²-1)), bounded by 2^(-48-(|z|-5)) on both tails.
    let alias = error(46);
    let alias = Interval::new(-&alias, alias);
    let exact_root = Interval::new(integer(2), integer(2))
        .sqrt_positive(bits)
        .unwrap();
    let real = result.0.add(&alias);
    let imaginary = result.1.add(&alias);
    real.width() < error(30)
        && imaginary.width() < error(30)
        && real.lo <= exact_root.hi
        && exact_root.lo <= real.hi
        && imaginary.contains(&Rational::zero())
}

/// Real intervals for the compensated Gaussian mass of each residue in
/// [-radius,radius]. Fourier inversion selects the residue; subtracting an
/// enclosure of the positive aliases leaves the contribution of its center.
pub(super) fn gaussian_selectors(radius: u32, bits: u32) -> Option<GaussianSelectors> {
    // Work grows with the inverse Gaussian at the edge of the box.
    // Larger requests must be split into bounded boxes by the caller.
    if radius > 8 || bits > 256 {
        return None;
    }
    let mut period = 2 * radius + 4;
    while period * (period - 2 * radius) < bits + 4 {
        period += 2;
    }
    let work = bits + 6 * radius * radius + 16;
    let one = Rational::one();
    let zero = Rational::zero();
    let mut transform = Vec::new();
    for k in 0..=period / 2 {
        let frequency = Rational::new(k.into(), period.into());
        let (re, _) = gaussian_sum_1d(&one, &zero, &zero, &frequency, &zero, work)?;
        transform.push(re.outward(work));
    }
    let alias = Interval::new(zero, error(period * (period - 2 * radius) - 2));
    let mut masses = Vec::new();
    for offset in 0..=radius {
        let mut mass = transform[0].clone();
        for k in 1..=period / 2 {
            let turns = Rational::new((k * offset).into(), period.into());
            let (cosine, _) = phase(&turns, work);
            let multiplicity = integer(if k == period / 2 { 1 } else { 2 });
            mass = mass.add(&transform[k as usize].multiply(&cosine).scale(&multiplicity));
        }
        // For every k ≠ 0, (offset+kP)^2-offset² ≥ |k|P(P-2r).
        // With π > ln(2), both normalized alias tails are below
        // 4 * 2^(-P(P-2r)). They are nonnegative.
        let g = gaussian(&integer(i64::from(offset * offset)), work);
        let compensation = g
            .reciprocal_positive(work)?
            .scale(&integer(i64::from(period)).recip());
        masses.push(
            mass.multiply(&compensation)
                .add(&alias.neg())
                .outward(bits + 2),
        );
    }
    Some(GaussianSelectors { masses, bits })
}

pub(super) struct GaussianSelectors {
    masses: Vec<Interval>,
    bits: u32,
}

pub(super) struct GaussianSum {
    interval: Interval,
    bits: u32,
}

impl GaussianSelectors {
    pub(super) fn sum(&self) -> GaussianSum {
        GaussianSum {
            interval: Interval::new(Rational::zero(), Rational::zero()),
            bits: self.bits,
        }
    }
}

impl GaussianSum {
    pub(super) fn add(
        &mut self,
        axes: &[&GaussianSelectors],
        offsets: &[usize],
        weight: BigUint,
    ) -> Option<()> {
        if axes.len() != offsets.len() {
            return None;
        }
        let magnitude = Rational::from_integer(weight.into());
        let mut term = Interval::new(magnitude.clone(), magnitude);
        for (axis, &offset) in axes.iter().zip(offsets) {
            term = term.multiply(axis.masses.get(offset)?).outward(self.bits);
        }
        self.interval = self.interval.add(&term);
        Some(())
    }

    /// Real midpoint and a common dyadic radius; sine terms cancel exactly.
    pub(super) fn enclosure(&self) -> (BigInt, BigInt, BigInt) {
        let denominator = BigInt::one() << self.bits;
        let scale = Rational::from_integer(denominator.clone());
        let low = (&self.interval.lo * &scale).floor().to_integer();
        let high = (&self.interval.hi * scale).ceil().to_integer();
        let midpoint: BigInt = (&low + &high) / 2u8;
        let error = (&midpoint - low).max(high - &midpoint);
        (midpoint, error, denominator)
    }
}

/// Connected analytic control. Evaluate a damped shell via Poisson and
/// certified Gaussian recursion, then compare with an algebraic enclosure.
pub(super) fn analytic_shell() -> Option<bool> {
    let metric = integer(2);
    let bits = 32;
    let period = 16;
    let frequency = integer(8).recip();
    let damping = gaussian(&metric, bits + 24).reciprocal_positive(bits + 24)?;
    let scale = damping.scale(&integer(period).recip());
    let mut total = PhaseInterval::zero();
    for b in 0..=period / 2 {
        let quadratic = Rational::new(b.into(), period.into());
        let (re, im) = phase(&(-&quadratic), bits + 24);
        let outer = PhaseInterval(re, im).scale(&scale);
        let value = if b == 0 || b == period / 2 {
            // At half a turn, z² and z have the same parity.
            let turns = &frequency + &quadratic;
            double_1d(&metric, &Rational::zero(), &turns, bits)?
        } else {
            let request = ExactQuadratic {
                metric: metric.clone(),
                center: Rational::zero(),
                quadratic,
                linear: frequency.clone(),
                constant: Rational::zero(),
            };
            request.evaluate(bits, 12)?
        };
        let product = outer.multiply(&value);
        if b == 0 || b == period / 2 {
            total = total.add(&product);
        } else {
            // The term at period-b is conjugate by z -> -z.
            total.0 = total.0.add(&product.0.scale(&integer(2)));
        }
    }
    let alias = Interval::new(-error(46), error(46));
    let real = total.0.add(&alias);
    let imaginary = total.1.add(&alias);
    let exact = Interval::new(integer(2), integer(2)).sqrt_positive(bits + 16)?;
    Some(
        real.width() < error(16)
            && real.lo <= exact.hi
            && exact.lo <= real.hi
            && imaginary.contains(&Rational::zero()),
    )
}

/// Verify the half-frequency reciprocal's geometric expansion, then recover
/// its limiting value with the exact interpolation weights from Section 9.
pub(super) fn check_window_reciprocal() -> bool {
    fn node(p: i64, r: i64, bits: u32) -> Option<PhaseInterval> {
        let turns = Rational::new(r.into(), (2 * p).into());
        let (re, im) = phase(&turns, bits + 16);
        let re = re.add(&Interval::new(integer(-1), integer(-1)));
        let factor = re
            .multiply(&re)
            .add(&im.multiply(&im))
            .reciprocal_positive(bits + 16)?
            .scale(&integer(p).recip());
        Some(PhaseInterval(
            re.multiply(&factor),
            im.neg().multiply(&factor),
        ))
    }

    let overlap = |a: &Interval, b: &Interval| a.lo <= b.hi && b.lo <= a.hi;
    for r in [-5, 1, 3] {
        let p = 7;
        let mut geometric = PhaseInterval::zero();
        for k in 0..p {
            let turns = Rational::new((r * k).into(), (2 * p).into());
            let (re, im) = phase(&turns, 56);
            geometric = geometric.add(&PhaseInterval(re, im));
        }
        geometric = geometric.scale(&Interval::new(
            integer(-2 * p).recip(),
            integer(-2 * p).recip(),
        ));
        let Some(direct) = node(p, r, 56) else {
            return false;
        };
        if !overlap(&geometric.0, &direct.0) || !overlap(&geometric.1, &direct.1) {
            return false;
        }
    }

    let r = 1;
    let degree = 16i64;
    let first = 128i64;
    let mut value_at_zero = PhaseInterval::zero();
    for j in 0..=degree {
        let p = first + j;
        let sign = if (degree - j) % 2 == 0 { 1 } else { -1 };
        let factorial = |n| (1..=n).map(BigInt::from).product::<BigInt>();
        let weight = Rational::new(
            BigInt::from(sign) * BigInt::from(p).pow(degree as u32),
            factorial(j) * factorial(degree - j),
        );
        let Some(direct) = node(p, r, 192) else {
            return false;
        };
        value_at_zero = value_at_zero.add(&direct.scale(&Interval::new(weight.clone(), weight)));
    }
    // Cauchy bound from the disk centered at 1/first, radius 2/first.
    // On the disk the removable function has modulus at most one, so
    // 2*(5/9)^(degree+1) bounds the interpolation truncation error.
    let bound = integer(2) * Rational::new(5u8.into(), 9u8.into()).pow((degree + 1) as i32);
    let truncation = Interval::new(-&bound, bound);
    let limit = pi(100).reciprocal_positive(100).unwrap().neg();
    overlap(&value_at_zero.1.add(&truncation), &limit)
        && value_at_zero.0.add(&truncation).contains(&Rational::zero())
}

#[cfg(test)]
mod tests {
    #[test]
    fn certified_doubling_overlaps_an_independent_tail_enclosure() {
        assert!(super::check_doubling_fixture());
    }

    #[test]
    fn rank_two_diagonal_case_overlaps_the_product_of_rank_one_sums() {
        let f = |n: i64, d: i64| super::Rational::new(n.into(), d.into());
        let a = f(3, 4);
        let b = f(2, 3);
        let shifts = [f(1, 4), f(3, 8)];
        let phases = [f(1, 3), f(0, 1)];
        let actual = super::double_lattice(
            &[vec![a.clone(), f(0, 1)], vec![f(0, 1), b.clone()]],
            &shifts,
            &phases,
            32,
        )
        .unwrap();
        let expected = super::double_1d(&a, &shifts[0], &phases[0], 36)
            .unwrap()
            .multiply(&super::double_1d(&b, &shifts[1], &phases[1], 36).unwrap());
        let overlap = |a: super::Interval, b: super::Interval| a.lo.max(b.lo) <= a.hi.min(b.hi);
        assert!(overlap(actual.0, expected.0) && overlap(actual.1, expected.1));
    }

    #[test]
    fn certified_quadratic_recursion_overlaps_direct_tail_enclosure() {
        let f = |n: i64, d: i64| super::Rational::new(n.into(), d.into());
        let request = super::ExactQuadratic {
            metric: f(60, 1),
            center: f(1, 8),
            quadratic: f(1, 16),
            linear: f(2, 7),
            constant: f(0, 1),
        };
        let fast = request.evaluate(12, 8).unwrap();
        let direct = super::gaussian_sum_1d(
            &request.metric,
            &request.center,
            &request.quadratic,
            &request.linear,
            &request.constant,
            24,
        )
        .unwrap();
        let overlap = |a: super::Interval, b: super::Interval| a.lo.max(b.lo) <= a.hi.min(b.hi);
        assert!(overlap(fast.0, direct.0) && overlap(fast.1, direct.1));
    }

    #[test]
    fn damped_fourier_filter_recovers_an_exact_shell_sum() {
        assert!(super::check_damped_filter());
    }

    #[test]
    fn verifies_reciprocal_removal_at_odd_half_frequencies() {
        assert!(super::check_window_reciprocal());
    }

    #[test]
    fn encloses_phase_and_gaussian_primitives_to_eighty_bits() {
        assert!(super::check_fixture());
    }
}
