//! Small-dimensional numerical check of Appendix A's linear-phase doubling.
//! The diagnostic uses f64 and bounded nearest-point enumeration. It is not
//! a certified arbitrary-precision evaluator and does not round scalar nodes.

use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, Default)]
struct Complex {
    real: f64,
    imag: f64,
}

impl Complex {
    fn phase(turns: f64) -> Self {
        let (imag, real) = (TAU * turns.rem_euclid(1.0)).sin_cos();
        Self { real, imag }
    }
    fn add(self, other: Self) -> Self {
        Self {
            real: self.real + other.real,
            imag: self.imag + other.imag,
        }
    }
    fn multiply(self, other: Self) -> Self {
        Self {
            real: self.real * other.real - self.imag * other.imag,
            imag: self.real * other.imag + self.imag * other.real,
        }
    }
    fn magnitude(self) -> f64 {
        self.real.hypot(self.imag)
    }
    fn divide_by_conjugate(self, other: Self) -> Self {
        self.multiply(other)
            .scale((other.real * other.real + other.imag * other.imag).recip())
    }
    fn scale(self, n: f64) -> Self {
        Self {
            real: self.real * n,
            imag: self.imag * n,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct State {
    nearest: f64,
    mass: f64,
    phased: Complex,
}

/// Traverse a finite coefficient box for independent comparison and top-level
/// initialization. The rank and radius are small in the numerical fixture.
fn visit_box(lo: &[i32], hi: &[i32], z: &mut Vec<i32>, f: &mut impl FnMut(&[i32])) {
    if z.len() == lo.len() {
        f(z);
        return;
    }
    let i = z.len();
    for coefficient in lo[i]..=hi[i] {
        z.push(coefficient);
        visit_box(lo, hi, z, f);
        z.pop();
    }
}

fn norm(matrix: &[Vec<f64>], point: &[f64]) -> f64 {
    matrix
        .iter()
        .zip(point)
        .map(|(row, x)| x * row.iter().zip(point).map(|(a, y)| a * y).sum::<f64>())
        .sum()
}

fn phase(point: &[f64], frequency: &[f64]) -> Complex {
    Complex::phase(point.iter().zip(frequency).map(|(x, f)| x * f).sum())
}

fn top_level(
    matrix: &[Vec<f64>],
    translate: &[f64],
    frequency: &[f64],
    norm_lower_bound: f64,
) -> State {
    let nearest_box_center: Vec<_> = translate.iter().map(|x| -x.round() as i32).collect();
    let shifted = |z: &[i32]| {
        z.iter()
            .zip(translate)
            .map(|(&n, x)| f64::from(n) + x)
            .collect::<Vec<_>>()
    };
    // A point outside this radius has norm above the rounded candidate.
    let candidate = norm(matrix, &shifted(&nearest_box_center));
    let radius = (candidate / norm_lower_bound).sqrt().ceil() as i32 + 2;
    let lo: Vec<_> = nearest_box_center.iter().map(|x| x - radius).collect();
    let hi: Vec<_> = nearest_box_center.iter().map(|x| x + radius).collect();
    let mut out = State {
        nearest: f64::INFINITY,
        ..State::default()
    };
    visit_box(&lo, &hi, &mut Vec::new(), &mut |z| {
        let x = shifted(z);
        let q = norm(matrix, &x);
        // The fixtures use dyadic data, so the nearest-distance ties are exact.
        if q < out.nearest {
            out = State {
                nearest: q,
                mass: 1.0,
                phased: phase(&x, frequency),
            };
        } else if q == out.nearest {
            out.mass += 1.0;
            out.phased = out.phased.add(phase(&x, frequency));
        }
    });
    out
}

fn doubled(matrix: &[Vec<f64>], shift: &[f64], frequency: &[f64], levels: i32) -> Option<Complex> {
    let rank = shift.len();
    if !(1..=3).contains(&rank)
        || !(6..=24).contains(&levels)
        || frequency.len() != rank
        || matrix.len() != rank
        || matrix.iter().any(|row| row.len() != rank)
    {
        return None;
    }
    let lower = if rank == 2 {
        // For a positive-definite 2×2 metric, det/trace bounds λ_min.
        let determinant = matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0];
        if matrix[0][0] <= 0.0 || matrix[0][1] != matrix[1][0] || determinant <= 0.0 {
            return None;
        }
        determinant / (matrix[0][0] + matrix[1][1])
    } else {
        matrix
            .iter()
            .enumerate()
            .map(|(i, row)| {
                row[i]
                    - row
                        .iter()
                        .enumerate()
                        .filter(|(j, _)| i != *j)
                        .map(|(_, x)| x.abs())
                        .sum::<f64>()
            })
            .fold(f64::INFINITY, f64::min)
    };
    if !lower.is_finite() || lower <= 0.0 {
        return None;
    }

    let classes = 1 << rank;
    let mut table = std::array::from_fn::<_, 2, _>(|h| {
        (0..classes)
            .map(|class| {
                let translate: Vec<_> = shift
                    .iter()
                    .enumerate()
                    .map(|(i, &x)| {
                        (if h == 0 { 0.0 } else { x }) + f64::from((class >> i) & 1) * 0.5
                    })
                    .collect();
                top_level(matrix, &translate, frequency, lower)
            })
            .collect::<Vec<_>>()
    });
    for level in (0..levels).rev() {
        let tau = 2f64.powi(level);
        let next = std::array::from_fn::<_, 2, _>(|h| {
            (0..classes)
                .map(|class| {
                    let nearest = table[h][class as usize].nearest;
                    let mut square_mass = 0.0;
                    let mut mixed = Complex::default();
                    for b in 0..classes {
                        let u = table[h][(class ^ b) as usize];
                        let v = table[0][b as usize];
                        let exponent = -2.0 * PI * tau * (u.nearest + v.nearest - nearest);
                        let weight = exponent.min(0.0).exp();
                        square_mass += weight * u.mass * v.mass;
                        mixed = mixed.add(u.phased.multiply(v.phased).scale(weight));
                    }
                    let mass = square_mass.sqrt();
                    State {
                        nearest,
                        mass,
                        phased: mixed.scale(mass.recip()),
                    }
                })
                .collect::<Vec<_>>()
        });
        table = next;
    }
    let state = table[1][0];
    Some(state.phased.scale((-PI * state.nearest).exp()))
}

/// Numerical replay of the one-child quadratic recursion in rank one.
/// Each Gram entry is a rank-two linear-phase query after Poisson summation.
#[derive(Clone, Copy)]
struct QuadraticPhase {
    metric: f64,
    center: f64,
    quadratic: f64,
    linear: f64,
    constant: f64,
}

impl QuadraticPhase {
    fn term(self, coordinate: f64) -> Complex {
        Complex::phase(
            self.quadratic * coordinate * coordinate + self.linear * coordinate + self.constant,
        )
        .scale((-PI * self.metric * (coordinate - self.center).powi(2)).exp())
    }

    fn child(self, parity: f64) -> Self {
        Self {
            metric: 4.0 * self.metric,
            center: (self.center - parity) / 2.0,
            quadratic: 4.0 * self.quadratic,
            linear: 4.0 * self.quadratic * parity + 2.0 * self.linear,
            constant: self.quadratic * parity * parity + self.linear * parity + self.constant,
        }
    }

    fn gram(self, first: Self, second: Self) -> Option<Complex> {
        let b = 2.0 * self.metric;
        let center = first.center + second.center;
        let difference = first.center - second.center;
        let coupling = 4.0 * self.quadratic;
        let matrix = [
            vec![b + coupling * coupling / b, -coupling / b],
            vec![-coupling / b, 1.0 / b],
        ];
        let mut sum = Complex::default();
        for parity in [0.0, 1.0] {
            let f = (first.linear - second.linear + parity) / 2.0;
            let g = (first.linear + second.linear - parity) / 2.0;
            // Pull the sheared lattice back to integral coefficients.
            let translate = [-center, -g - coupling * center];
            let frequency = [f + coupling * difference, -difference];
            let offset = first.constant - second.constant + f * center;
            sum = sum.add(
                Complex::phase(offset).multiply(doubled(&matrix, &translate, &frequency, 16)?),
            );
        }
        Some(sum.scale(0.5 / b.sqrt()))
    }

    fn evaluate(self, depth: u8) -> Option<Complex> {
        if self.metric >= 80.0 {
            return Some(self.term(self.center.round()));
        }
        if depth == 0 {
            return None;
        }
        let children = [self.child(0.0), self.child(1.0)];
        let diagonal = [
            self.gram(children[0], children[0])?,
            self.gram(children[1], children[1])?,
        ];
        let selected = usize::from(diagonal[0].real < diagonal[1].real);
        if diagonal[selected].real.abs() < 1e-28 {
            return Some(Complex::default());
        }
        let anchor = children[selected].evaluate(depth - 1)?;
        if anchor.magnitude() < 1e-14 {
            return None;
        }
        let other = self.gram(children[1 - selected], children[selected])?;
        Some(anchor.add(other.divide_by_conjugate(anchor)))
    }
}

pub(super) fn check_fixture() -> bool {
    // Non-diagonal rational metric and nontrivial real and imaginary parts.
    let matrix = [vec![0.5, 0.125], vec![0.125, 0.375]];
    for (shift, frequency) in [
        ([0.25, -0.125], [0.25, -0.375]),
        ([0.5, 0.5], [0.5, 0.0]),
        ([-0.375, 0.25], [0.0, 0.0]),
    ] {
        let mut direct = Complex::default();
        visit_box(&[-16; 2], &[16; 2], &mut Vec::new(), &mut |z| {
            let x = [f64::from(z[0]) + shift[0], f64::from(z[1]) + shift[1]];
            direct = direct.add(phase(&x, &frequency).scale((-PI * norm(&matrix, &x)).exp()));
        });
        let Some(actual) = doubled(&matrix, &shift, &frequency, 12) else {
            return false;
        };
        if (actual.real - direct.real).hypot(actual.imag - direct.imag) > 1e-12 {
            return false;
        }
    }
    for (center, linear, quadratic) in [(0.375, 0.125, 0.0625), (0.5, 0.25, -0.125)] {
        let request = QuadraticPhase {
            metric: 0.5,
            center,
            quadratic,
            linear,
            constant: 0.125,
        };
        let direct = (-16..=16).fold(Complex::default(), |sum, z| {
            sum.add(request.term(f64::from(z)))
        });
        let Some(actual) = request.evaluate(12) else {
            return false;
        };
        if (actual.real - direct.real).hypot(actual.imag - direct.imag) > 1e-11 {
            return false;
        }
        if center == 0.375
            && !super::precision::contains_quadratic_fixture(actual.real, actual.imag)
        {
            return false;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    #[test]
    fn gaussian_doubling_and_quadratic_recursion_match_direct_enumeration() {
        assert!(super::check_fixture());
    }
}
