//! Modular-polynomial instantiation and the inversion-free (2,3)-gcd of
//! the HyperSolver paper.
//!
//! * `instantiate_phi(l, j)` — the classical modular polynomial `Phi_l(X,
//!   Y)` instantiated at `Y = j`, built from the coefficient tables of
//!   [`crate::cryptanalysis::modular_polynomial`] (q-series verified in
//!   that module).
//! * `non_backtracking(l, j, j_prev)` — `N_l(J, J') = Phi_l(X, J)/(X -
//!   J')`, whose roots are the `l`-neighbours of `J` other than `J'`.
//! * [`n2_optimized`] / [`n3_optimized`] — the paper's Algorithms 4/5,
//!   hand-tuned instantiations of `N_2`/`N_3`; cross-checked against the
//!   generic path in the tests.
//! * [`inversion_free_gcd_23`] — the symbolic gcd used by the diagonal
//!   pushouts: given `N2 = x^2 + a x + b` and `N3 = x^3 + A x^2 + B x + C`
//!   with a common root `J` (degree-1 gcd, the generic case of the paper's
//!   Lemma A.1), the paper's formulas give
//!   `mu = b(A - a) - C`, `lambda = B - b - a(A - a)`, `J = mu / lambda`
//!   with no division inside the gcd.  (One Euclidean step:
//!   `N3 = (x + A - a)·N2 + (lambda·x - mu)`.)
//! * [`free_neighbour`] — the other root of `N2`: `T = -a - J`.
//! * [`inspection_poly_3`] — the paper's Eq. (2):
//!   `N3/(X - J) = x^2 + x(A + J) + B + J(A + J)`.

use num_bigint::{BigInt, BigUint};
use num_traits::{Signed, Zero};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use super::field::{Fp, Fp2};
use super::poly::{self, Poly};
use crate::cryptanalysis::modular_polynomial;

/// Symmetrised coefficient list of `Phi_l`: `(i, j, c)` meaning `c·X^i·Y^j`.
/// Levels 2 and 3 come from the shipped lookup tables; every other prime
/// `l <= [`modular_polynomial::MAX_PHI_PRIME_LEVEL`] is computed exactly
/// (and verified over `Z`) by [`modular_polynomial::phi_prime`], and the
/// table is cached per level.
pub fn phi_table(l: u32) -> Vec<(u32, u32, BigInt)> {
    static CACHE: OnceLock<Mutex<HashMap<u32, Vec<(u32, u32, BigInt)>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = cache.lock().expect("phi-table cache not poisoned");
    if let Some(t) = guard.get(&l) {
        return t.clone();
    }
    let t = phi_table_uncached(l);
    guard.insert(l, t.clone());
    t
}

fn phi_table_uncached(l: u32) -> Vec<(u32, u32, BigInt)> {
    let mp = match l {
        2 => modular_polynomial::phi_2(),
        3 => modular_polynomial::phi_3(),
        other => modular_polynomial::phi_prime(other)
            .unwrap_or_else(|e| panic!("unsupported modular polynomial level {other}: {e}")),
    };
    let mut out = Vec::new();
    for ((i, j), c) in &mp.coeffs {
        if c.is_zero() {
            continue;
        }
        out.push((*i, *j, c.clone()));
        if i != j {
            out.push((*j, *i, c.clone()));
        }
    }
    out
}

/// Integer coefficient reduced mod p into `F_p`.
fn coeff_fp(p: &BigUint, c: &BigInt) -> Fp {
    let av = BigUint::from_bytes_be(&c.magnitude().to_bytes_be());
    let r = Fp::new(p.clone(), av);
    if c.is_negative() {
        r.neg()
    } else {
        r
    }
}

fn integer_as_fp(p: &BigUint, v: i64) -> Fp {
    if v >= 0 {
        Fp::new(p.clone(), BigUint::from(v as u64))
    } else {
        let av = Fp::new(p.clone(), BigUint::from((-v) as u64));
        av.neg()
    }
}

fn integer_fp2(p: &BigUint, nu: &BigUint, v: i64) -> Fp2 {
    Fp2::from_fp(
        p.clone(),
        nu.clone(),
        integer_as_fp(p, v),
        Fp::zero(p.clone()),
    )
}

fn integer_from_str(p: &BigUint, s: &str) -> Fp {
    let c = BigInt::parse_bytes(s.as_bytes(), 10).expect("valid integer");
    coeff_fp(p, &c)
}

fn integer_from_str_fp2(p: &BigUint, nu: &BigUint, s: &str) -> Fp2 {
    Fp2::from_fp(
        p.clone(),
        nu.clone(),
        integer_from_str(p, s),
        Fp::zero(p.clone()),
    )
}

/// Generic instantiation `Phi_l(X, j)`: substitute `Y = j` into the
/// classical bivariate polynomial.  Result is monic of degree `l + 1`.
pub fn instantiate_phi(l: u32, j: &Fp2) -> Poly {
    let p = j.modulus().clone();
    let nu = j.nonresidue().clone();
    let table = phi_table(l);
    let deg = (l + 1) as usize;
    // jpow[k] = j^k for k = 0..=l+1
    let mut jpow = vec![Fp2::one(p.clone(), nu.clone()); l as usize + 2];
    for k in 1..jpow.len() {
        jpow[k] = jpow[k - 1].mul(j);
    }
    // asc[i] = coefficient of X^i
    let mut asc = vec![Fp2::zero(p.clone(), nu.clone()); deg + 1];
    for (i, jj, c) in &table {
        if *i as usize > deg {
            continue;
        }
        let cj = coeff_fp(&p, c);
        let term = jpow[*jj as usize].mul_fp(&cj);
        asc[*i as usize] = asc[*i as usize].add(&term);
    }
    asc.reverse(); // descending
    asc
}

/// `N_l(J, J') = Phi_l(X, J) / (X - J')`: the `l`-neighbours of `J` other
/// than `J'`.  Returns `None` when `J'` is not actually a root of
/// `Phi_l(X, J)` (defensive; the ladder always passes genuine neighbours).
pub fn non_backtracking(l: u32, j: &Fp2, j_prev: &Fp2) -> Option<Poly> {
    let f = instantiate_phi(l, j);
    let x_minus_prev = vec![
        Fp2::one(j.modulus().clone(), j.nonresidue().clone()),
        j_prev.neg(),
    ];
    let (q, r) = poly::poly_div_rem(&f, &x_minus_prev);
    if !r.is_empty() {
        return None;
    }
    Some(poly::normalize(&q))
}

/// The paper's Algorithm 4: optimized `N_2(j1, j2)`.
///
/// ```text
/// t1 = 1488*j1
/// a1 = -j1^2 + t1 - 162000 + j2
/// a2 = j1*(t1 + 40773375) + 8748000000 + a1*j2
/// returns x^2 + a1 x + a2
/// ```
pub fn n2_optimized(j1: &Fp2, j2: &Fp2) -> Poly {
    let p = j1.modulus().clone();
    let nu = j1.nonresidue().clone();
    let t1 = j1.mul_fp(&integer_as_fp(&p, 1488));
    let a1 = j1
        .sqr()
        .neg()
        .add(&t1)
        .sub(&integer_fp2(&p, &nu, 162000))
        .add(j2);
    let a2 = j1
        .mul(&t1.add(&integer_fp2(&p, &nu, 40773375)))
        .add(&integer_fp2(&p, &nu, 8748000000))
        .add(&a1.mul(j2));
    vec![Fp2::one(p, nu), a1, a2]
}

/// The paper's Algorithm 5: optimized `N_3(j1, j2)`.
///
/// ```text
/// t1 = 8900222976000*j1 ; t2 = 2232*j1 ; t3 = j1^2
/// c1 = -770845966336000000 ; c2 = 1855425871872000000000
/// a1 = j1*(-t3 + t2 - 1069956) + 36864000 + j2
/// a2 = t3*(t2 + 2587918086) + t1 + 452984832000000 + a1*j2
/// a3 = j1*(-1069956*t3 + t1 + c1) + c2 + a2*j2
/// returns x^3 + a1 x^2 + a2 x + a3
/// ```
pub fn n3_optimized(j1: &Fp2, j2: &Fp2) -> Poly {
    let p = j1.modulus().clone();
    let nu = j1.nonresidue().clone();
    let t1 = j1.mul_fp(&integer_from_str(&p, "8900222976000"));
    let t2 = j1.mul_fp(&integer_as_fp(&p, 2232));
    let t3 = j1.sqr();
    let c1 = integer_from_str_fp2(&p, &nu, "-770845966336000000");
    let c2 = integer_from_str_fp2(&p, &nu, "1855425871872000000000");
    let a1 = j1
        .mul(&t3.neg().add(&t2).sub(&integer_fp2(&p, &nu, 1069956)))
        .add(&integer_fp2(&p, &nu, 36864000))
        .add(j2);
    let a2 = t3
        .mul(&t2.add(&integer_fp2(&p, &nu, 2587918086)))
        .add(&t1)
        .add(&integer_fp2(&p, &nu, 452984832000000))
        .add(&a1.mul(j2));
    let a3 = j1
        .mul(&integer_fp2(&p, &nu, -1069956).mul(&t3).add(&t1).add(&c1))
        .add(&c2)
        .add(&a2.mul(j2));
    vec![Fp2::one(p, nu), a1, a2, a3]
}

/// The symbolic inversion-free (2,3)-gcd.  Given `N2 = x^2 + a x + b` and
/// `N3 = x^3 + A x^2 + B x + C` sharing the single root `J`, returns
/// `(mu, lambda)` with `J = mu / lambda` (the paper's §3.2 formulas).
pub fn inversion_free_gcd_23(
    a: &Fp2,
    b: &Fp2,
    big_a: &Fp2,
    big_b: &Fp2,
    big_c: &Fp2,
) -> (Fp2, Fp2) {
    let tau = big_a.sub(a);
    let mu = b.mul(&tau).sub(big_c);
    let lambda = big_b.sub(b).sub(&a.mul(&tau));
    (mu, lambda)
}

/// The free 2-neighbour: the other root of `N2 = x^2 + a x + b` beside `J`:
/// `T = -a - J`.
pub fn free_neighbour(a: &Fp2, j: &Fp2) -> Fp2 {
    a.neg().sub(j)
}

/// The paper's Eq. (2): the inspection polynomial
/// `I3 = N3/(X - J) = x^2 + x(A + J) + B + J(A + J)` for
/// `N3 = x^3 + A x^2 + B x + C`.
pub fn inspection_poly_3(big_a: &Fp2, big_b: &Fp2, _big_c: &Fp2, j: &Fp2) -> Poly {
    let s = big_a.add(j);
    vec![
        Fp2::one(j.modulus().clone(), j.nonresidue().clone()),
        s.clone(),
        big_b.add(&j.mul(&s)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::{Rng, SeedableRng};

    fn setup(p_val: u64) -> (BigUint, BigUint) {
        let p = BigUint::from(p_val);
        let nu = super::super::field::find_nonresidue(&p);
        (p, nu)
    }

    fn rand_fp2(p: &BigUint, nu: &BigUint, rng: &mut StdRng) -> Fp2 {
        let nbits = p.bits() as usize;
        let nbytes = nbits.div_ceil(8) + 1;
        let b1: Vec<u8> = (0..nbytes).map(|_| rng.gen()).collect();
        let b2: Vec<u8> = (0..nbytes).map(|_| rng.gen()).collect();
        Fp2::new(
            p.clone(),
            nu.clone(),
            Fp::random(p, &b1).to_biguint(),
            Fp::random(p, &b2).to_biguint(),
        )
    }

    /// `count` supersingular j-invariants over `F_{p^2}`: start from a
    /// known supersingular j (j = 0 for `p = 2 mod 3`, j = 1728 for
    /// `p = 3 mod 4`) and walk through random 2-neighbours (isogenies
    /// preserve supersingularity, and every neighbour of a supersingular j
    /// is supersingular, hence `F_{p^2}`-rational, so `Phi_l(X, j)` splits
    /// for these j).
    fn supersingular_js(
        p_val: u64,
        start_j1728: bool,
        count: usize,
        seed: u64,
    ) -> (BigUint, BigUint, Vec<Fp2>) {
        let (p, nu) = setup(p_val);
        let mut rng = StdRng::seed_from_u64(seed);
        let j0 = if start_j1728 {
            Fp2::from_u64(p.clone(), nu.clone(), 1728, 0)
        } else {
            Fp2::zero(p.clone(), nu.clone())
        };
        let mut js = vec![j0];
        let mut guard = 0;
        while js.len() < count && guard < 5000 {
            guard += 1;
            let j = js[rng.gen_range(0..js.len())].clone();
            let f = instantiate_phi(2, &j);
            let roots = super::super::poly::linear_factors(&f, &p);
            if !roots.is_empty() {
                let r = roots[rng.gen_range(0..roots.len())].clone();
                if !js.contains(&r) {
                    js.push(r);
                }
            }
        }
        assert!(
            js.len() >= count,
            "collected {} of {count} supersingular j-invariants",
            js.len()
        );
        (p, nu, js)
    }

    /// Plant `N2 = (x-J)(x-T)` and `N3 = (x-J)(x-V3)(x-V4)` coefficients.
    fn planted(j: &Fp2, t: &Fp2, v3: &Fp2, v4: &Fp2) -> (Fp2, Fp2, Fp2, Fp2, Fp2) {
        // N2 = x^2 - (J+T) x + J T
        let a = j.add(t).neg();
        let b = j.mul(t);
        // N3 = x^3 - (J+V3+V4) x^2 + (J V3 + J V4 + V3 V4) x - J V3 V4
        let big_a = j.add(v3).add(v4).neg();
        let big_b = j.mul(v3).add(&j.mul(v4)).add(&v3.mul(v4));
        let big_c = j.mul(v3).mul(v4).neg();
        (a, b, big_a, big_b, big_c)
    }

    /// True when `Phi_l(X, j)` has no repeated root (j not a collision
    /// point: j = 0 and j = 1728 have extra automorphisms that make
    /// neighbours collide, so their modular polynomials are not squarefree).
    fn phi_squarefree(_p: &BigUint, _nu: &BigUint, j: &Fp2, l: u32) -> bool {
        let f = instantiate_phi(l, j);
        let d = super::super::poly::poly_derivative(&f);
        let g = super::super::poly::poly_gcd(&f, &d);
        super::super::poly::poly_is_constant(&g)
    }

    /// Non-degenerate supersingular j-invariants (squarefree `Phi_2` and
    /// `Phi_3`), for the neighbour-structure tests.
    fn nondeg_supersingular_js(
        p_val: u64,
        count: usize,
        seed: u64,
    ) -> (BigUint, BigUint, Vec<Fp2>) {
        let (p, nu, js) = supersingular_js(p_val, true, count + 6, seed);
        let mut out = Vec::new();
        for j in js {
            if phi_squarefree(&p, &nu, &j, 2) && phi_squarefree(&p, &nu, &j, 3) {
                out.push(j);
            }
            if out.len() >= count {
                break;
            }
        }
        assert!(out.len() >= count, "enough non-degenerate j's");
        (p, nu, out)
    }

    #[test]
    fn phi2_instantiation_is_monic_and_splits() {
        // For supersingular j, Phi_2(X, j) is monic of degree 3 and splits
        // over F_{p^2} (all 2-neighbours are supersingular).
        let (p, _nu, js) = nondeg_supersingular_js(211, 8, 17);
        let mut rng = StdRng::seed_from_u64(101);
        for _ in 0..10 {
            let j = js[rng.gen_range(0..js.len())].clone();
            let f = instantiate_phi(2, &j);
            assert_eq!(f.len(), 4, "Phi_2 has degree 3 in X");
            assert!(f[0].is_one(), "monic");
            let roots = super::super::poly::linear_factors(&f, &p);
            assert_eq!(roots.len(), 3, "Phi_2(X, j) splits into 3 roots");
        }
    }

    #[test]
    fn phi3_instantiation_is_monic_and_splits() {
        let (p, _nu, js) = nondeg_supersingular_js(211, 8, 19);
        let mut rng = StdRng::seed_from_u64(103);
        for _ in 0..10 {
            let j = js[rng.gen_range(0..js.len())].clone();
            let f = instantiate_phi(3, &j);
            assert_eq!(f.len(), 5, "Phi_3 has degree 4 in X");
            assert!(f[0].is_one(), "monic");
            let roots = super::super::poly::linear_factors(&f, &p);
            assert_eq!(roots.len(), 4, "Phi_3(X, j) splits into 4 roots");
        }
    }

    #[test]
    fn optimized_n2_n3_match_generic() {
        let (p, _nu, js) = nondeg_supersingular_js(211, 10, 23);
        let mut rng = StdRng::seed_from_u64(29);
        for _ in 0..20 {
            let j = js[rng.gen_range(0..js.len())].clone();
            let f2 = instantiate_phi(2, &j);
            let roots2 = super::super::poly::linear_factors(&f2, &p);
            let j2 = roots2[rng.gen_range(0..roots2.len())].clone();
            let n2_generic = non_backtracking(2, &j, &j2).expect("j2 is a root");
            let n2_opt = n2_optimized(&j, &j2);
            assert_eq!(n2_generic, n2_opt, "Algorithm 4 == generic N_2");

            let f3 = instantiate_phi(3, &j);
            let roots3 = super::super::poly::linear_factors(&f3, &p);
            let j3 = roots3[rng.gen_range(0..roots3.len())].clone();
            let n3_generic = non_backtracking(3, &j, &j3).expect("j3 is a root");
            let n3_opt = n3_optimized(&j, &j3);
            assert_eq!(n3_generic, n3_opt, "Algorithm 5 == generic N_3");
        }
    }

    #[test]
    fn n2_roots_are_the_other_two_neighbours() {
        let (p, _nu, js) = nondeg_supersingular_js(211, 8, 31);
        let mut rng = StdRng::seed_from_u64(37);
        for _ in 0..10 {
            let j = js[rng.gen_range(0..js.len())].clone();
            let f2 = instantiate_phi(2, &j);
            let mut roots = super::super::poly::linear_factors(&f2, &p);
            roots.sort();
            let j2 = roots.pop().unwrap();
            let n = non_backtracking(2, &j, &j2).unwrap();
            let mut nroots = super::super::poly::linear_factors(&n, &p);
            nroots.sort();
            roots.sort();
            assert_eq!(roots, nroots, "N_2 roots = remaining neighbours");
        }
    }

    #[test]
    fn inversion_free_gcd_finds_common_root() {
        let (p, nu) = setup(1009);
        let mut rng = StdRng::seed_from_u64(31);
        for _ in 0..20 {
            let j = rand_fp2(&p, &nu, &mut rng);
            let t = rand_fp2(&p, &nu, &mut rng);
            let v3 = rand_fp2(&p, &nu, &mut rng);
            let v4 = rand_fp2(&p, &nu, &mut rng);
            let (a, b, big_a, big_b, big_c) = planted(&j, &t, &v3, &v4);
            let (mu, lambda) = inversion_free_gcd_23(&a, &b, &big_a, &big_b, &big_c);
            let pushout = mu.mul(&lambda.inv().expect("lambda != 0"));
            assert_eq!(pushout, j, "mu/lambda recovers the common root");
            // consistent with an exact gcd
            let g = super::super::poly::poly_gcd(
                &vec![Fp2::one(p.clone(), nu.clone()), a.clone(), b.clone()],
                &vec![
                    Fp2::one(p.clone(), nu.clone()),
                    big_a.clone(),
                    big_b.clone(),
                    big_c.clone(),
                ],
            );
            assert_eq!(g.len(), 2, "degree-1 gcd");
            assert_eq!(g[1].neg(), j, "exact gcd root matches");
        }
    }

    #[test]
    fn inspection_poly_3_is_the_quotient() {
        let (p, nu) = setup(1009);
        let mut rng = StdRng::seed_from_u64(37);
        for _ in 0..10 {
            let j = rand_fp2(&p, &nu, &mut rng);
            let v3 = rand_fp2(&p, &nu, &mut rng);
            let v4 = rand_fp2(&p, &nu, &mut rng);
            // N3 with roots {J, v3, v4} (the `t` argument only shapes N2).
            let (_, _, ba, bb, bc) = planted(&j, &j, &v3, &v4);
            let i3 = inspection_poly_3(&ba, &bb, &bc, &j);
            let n3 = vec![Fp2::one(p.clone(), nu.clone()), ba, bb, bc];
            let prod =
                super::super::poly::poly_mul(&vec![Fp2::one(p.clone(), nu.clone()), j.neg()], &i3);
            assert_eq!(prod, n3, "(x-J)*I3 == N3");
        }
    }

    #[test]
    fn phi2_known_value() {
        // Hand-anchored: j = 0 has the triple 2-neighbour j = 54000 (the
        // kernel (-1,0) 2-isogeny of y^2 = x^3 + 1 lands on y^2 = x^3 -
        // 15x + 22 with j = 54000; verified independently in velu.rs).
        // Phi_2(54000, 0) must vanish.
        let p = BigUint::from(1000003u64);
        let nu = super::super::field::find_nonresidue(&p);
        let j0 = Fp2::zero(p.clone(), nu.clone());
        let f = instantiate_phi(2, &j0);
        let j54000 = Fp2::from_u64(p.clone(), nu.clone(), 54000, 0);
        assert_eq!(
            super::super::poly::eval(&f, &j54000),
            Fp2::zero(p, nu),
            "Phi_2(54000, 0) = 0"
        );
    }
}
