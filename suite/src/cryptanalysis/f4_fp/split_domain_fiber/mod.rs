//! Reduced lex basis of S4(x,y,z,t) with one explicit domain for x,y,z.
//! On a smooth curve the possible lifts of y and z, with a fixed lift of t,
//! give at most four distinct x completions. The three domain polynomials
//! split without multiplicities, so their quotient is a product of fields.
//! Imposing S4 retains precisely the factors at the grid zeros.
//!
//! Ported from [the Rust construction in crypto](https://github.com/isogeny-labs/crypto/tree/1ef4d14e67a3ed5f759479f7177a7a5d4b76240f/research/summation_fiber_lex_20261212).
use super::Poly;
use std::cell::Cell;
mod interpolate;

type Point = [u64; 3];

/// 161^3 is the largest equal-width grid within 4.2 million cells.
pub const MAX_WIDTH: usize = 161;
/// Bound both interpolation and expanded output independently of grid size.
pub const MAX_POINTS: usize = 4096;

/// Each operation is in F_p. Inversions are atomic. Validation, memory and
/// integer indexing are outside this accounting model.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Operations {
    pub additions: u64,
    pub subtractions: u64,
    pub multiplications: u64,
    pub inversions: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub struct S4Basis {
    /// Monic, reduced, x > y > z. The empty zero set yields the unit basis.
    pub basis: Vec<Poly>,
    pub points: usize,
    pub grid: Operations,
    pub interpolation: Operations,
}

// All operands are reduced modulo a prime below 2^32. Counts are per call,
// including the construction of the S3 quadratics and the staircase.
struct Field {
    p: u64,
    ops: Cell<Operations>,
}
impl Field {
    fn add(&self, x: u64, y: u64) -> u64 {
        let mut ops = self.ops.get();
        ops.additions += 1;
        self.ops.set(ops);
        (x + y) % self.p
    }
    fn sub(&self, x: u64, y: u64) -> u64 {
        let mut ops = self.ops.get();
        ops.subtractions += 1;
        self.ops.set(ops);
        (x + self.p - y) % self.p
    }
    fn mul(&self, x: u64, y: u64) -> u64 {
        let mut ops = self.ops.get();
        ops.multiplications += 1;
        self.ops.set(ops);
        (x * y) % self.p
    }
    fn inverse(&self, x: u64) -> Result<u64, &'static str> {
        let mut ops = self.ops.get();
        ops.inversions += 1;
        self.ops.set(ops);
        if x == 0 {
            return Err("duplicate interpolation node");
        }
        Ok(super::invmod(x, self.p))
    }

    // S3(x,y,U) in descending powers of U.
    fn quadratic(&self, x: u64, y: u64, a: u64, b: u64) -> [u64; 3] {
        let d = self.sub(x, y);
        let s = self.add(x, y);
        let v = self.mul(x, y);
        let u = self.sub(v, a);
        let middle = self.add(self.mul(s, self.add(v, a)), self.mul(2, b));
        [
            self.mul(d, d),
            self.mul(self.p - 2, middle),
            self.sub(self.mul(u, u), self.mul(self.mul(4, b), s)),
        ]
    }

    fn vanishes(&self, [a, b, c]: [u64; 3], [d, e, f]: [u64; 3]) -> bool {
        // The polynomial resultant identity works even if a or d vanishes.
        let af_cd = self.sub(self.mul(a, f), self.mul(c, d));
        let ae_bd = self.sub(self.mul(a, e), self.mul(b, d));
        let bf_ce = self.sub(self.mul(b, f), self.mul(c, e));
        self.mul(af_cd, af_cd) == self.mul(ae_bd, bf_ce)
    }
}

/// Compute the full reduced lex basis for a short Weierstrass S4 specialization.
/// The shared, nonempty domain and target contain canonical field elements.
/// No rational-lift filter is applied to the polynomial zero set.
pub fn basis(p: u64, a: u64, b: u64, target: u64, domain: &[u64]) -> Result<S4Basis, &'static str> {
    if p <= 3
        || p > u64::from(u32::MAX)
        || !crate::cryptanalysis::prime_orbit_index_calculus::is_prime_u64(p)
    {
        return Err("p must be prime with 3 < p < 2^32");
    }
    if [a, b, target].iter().any(|&v| v >= p) {
        return Err("a, b and target-x must be less than p");
    }
    if (4 * u128::from(a).pow(3) + 27 * u128::from(b).pow(2)).is_multiple_of(u128::from(p)) {
        return Err("singular curve");
    }
    if domain.is_empty() || domain.len() > MAX_WIDTH {
        return Err("domain must contain 1 to 161 elements");
    }
    if domain.iter().any(|&v| v >= p) {
        return Err("domain elements must be less than p");
    }
    let mut xs = domain.to_vec();
    xs.sort_unstable();
    if xs.windows(2).any(|w| w[0] == w[1]) {
        return Err("duplicate domain element");
    }

    let field = Field {
        p,
        ops: Cell::default(),
    };
    let fixed: Vec<_> = xs
        .iter()
        .map(|&z| field.quadratic(z, target, a, b))
        .collect();
    let mut points = Vec::new();
    for (i, &x) in xs.iter().enumerate() {
        for (j, &y) in xs.iter().enumerate().skip(i) {
            let left = field.quadratic(x, y, a, b);
            for (&z, &right) in xs.iter().zip(&fixed).skip(j) {
                if !field.vanishes(left, right) {
                    continue;
                }
                // Distinct permutations of a sorted triple have orbit size
                // one, three or six. Every root must enter interpolation once.
                points.push([x, y, z]);
                if x != z {
                    points.extend([[y, z, x], [z, x, y]]);
                    if x != y && y != z {
                        points.extend([[x, z, y], [z, y, x], [y, x, z]]);
                    }
                }
                if points.len() > MAX_POINTS {
                    return Err("more than 4096 solutions for fiber interpolation");
                }
            }
        }
    }
    let grid = field.ops.take();
    let basis = interpolate::reconstruct(&field, &points)?;
    Ok(S4Basis {
        basis,
        points: points.len(),
        grid,
        interpolation: field.ops.get(),
    })
}

#[cfg(test)]
mod tests;
