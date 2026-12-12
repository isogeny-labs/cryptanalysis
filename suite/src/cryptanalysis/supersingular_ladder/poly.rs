//! Polynomials over `F_{p^2}`: evaluation, arithmetic, exact monic gcd,
//! random root finding (distinct-degree + Cantor–Zassenhaus splitting), the
//! `RootInFp` subfield-root criterion for monic quadratics (SuperSolver's
//! trick, used by HyperSolver's neighborhood inspection), and batched
//! inversion (Montgomery's trick).
//!
//! Polynomials are stored in **descending** coefficient order:
//! `Poly[i]` is the coefficient of `X^(len-1-i)`.  Monic polynomials have
//! `poly[0] == 1`.

use num_bigint::BigUint;
use num_traits::{One, Zero};
use rand::Rng;

use super::field::{Fp, Fp2};

/// A polynomial over `F_{p^2}`, descending coefficients.
pub type Poly = Vec<Fp2>;

/// Evaluate `f` at `x` (Horner).
pub fn eval(f: &Poly, x: &Fp2) -> Fp2 {
    let mut acc = Fp2::zero(x.modulus().clone(), x.nonresidue().clone());
    for c in f {
        acc = acc.mul(x).add(c);
    }
    acc
}

/// Multiply two polynomials (schoolbook).
pub fn poly_mul(a: &Poly, b: &Poly) -> Poly {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out =
        vec![Fp2::zero(a[0].modulus().clone(), a[0].nonresidue().clone()); a.len() + b.len() - 1];
    for (i, ca) in a.iter().enumerate() {
        if ca.is_zero() {
            continue;
        }
        for (j, cb) in b.iter().enumerate() {
            out[i + j] = out[i + j].add(&ca.mul(cb));
        }
    }
    out
}

/// Subtract `b` from `a` coefficient-wise (padded to the longer).
pub fn poly_sub(a: &Poly, b: &Poly) -> Poly {
    let n = a.len().max(b.len());
    let (p, nu) = match a.first().or_else(|| b.first()) {
        Some(f) => (f.modulus().clone(), f.nonresidue().clone()),
        None => return Vec::new(),
    };
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let ai = a.len().checked_sub(n - k).map(|i| &a[i]);
        let bi = b.len().checked_sub(n - k).map(|i| &b[i]);
        let av = ai.map_or_else(|| Fp2::zero(p.clone(), nu.clone()), |v| v.clone());
        let bv = bi.map_or_else(|| Fp2::zero(p.clone(), nu.clone()), |v| v.clone());
        out.push(av.sub(&bv));
    }
    out
}

/// Add a constant polynomial.
pub fn poly_add_const(f: &Poly, c: &Fp2) -> Poly {
    let mut out = f.clone();
    if out.is_empty() {
        out.push(Fp2::zero(c.modulus().clone(), c.nonresidue().clone()));
    }
    *out.last_mut().unwrap() = out.last().unwrap().add(c);
    out
}

/// Divide `a` by monic `b`: `(quotient, remainder)`.
pub fn poly_div_rem(a: &Poly, b: &Poly) -> (Poly, Poly) {
    assert!(
        !b.is_empty() && !b[0].is_zero(),
        "divisor must be nonzero and monic-normalized"
    );
    if a.len() < b.len() {
        return (
            vec![Fp2::zero(a[0].modulus().clone(), a[0].nonresidue().clone()); 1],
            a.clone(),
        );
    }
    let mut rem = a.clone();
    let mut quot =
        vec![Fp2::zero(a[0].modulus().clone(), a[0].nonresidue().clone()); a.len() - b.len() + 1];
    let blen = b.len();
    for k in 0..=(a.len() - blen) {
        let lead = rem[k].clone();
        if lead.is_zero() {
            continue;
        }
        quot[k] = lead.clone();
        for j in 0..blen {
            rem[k + j] = rem[k + j].sub(&b[j].mul(&lead));
        }
    }
    // trim leading zeros of the remainder
    while rem.len() > 1 && rem[0].is_zero() {
        rem.remove(0);
    }
    if rem.len() == 1 && rem[0].is_zero() {
        rem.clear();
    }
    (quot, rem)
}

/// Exact monic gcd over `F_{p^2}` (Euclidean algorithm).  Returns the
/// monic gcd; `Vec::new()` for two zeros.
pub fn poly_gcd(a: &Poly, b: &Poly) -> Poly {
    let mut x = normalize(a);
    let mut y = normalize(b);
    loop {
        if y.is_empty() {
            return x;
        }
        // make y monic
        let inv = y[0].inv().expect("y[0] nonzero");
        for c in y.iter_mut() {
            *c = c.mul(&inv);
        }
        let (_, r) = poly_div_rem(&x, &y);
        x = y;
        y = r;
    }
}

/// Normalize: trim leading zeros and scale to monic.  Empty for the zero
/// polynomial.
pub fn normalize(f: &Poly) -> Poly {
    let mut g = f.clone();
    while g.len() > 1 && g[0].is_zero() {
        g.remove(0);
    }
    if g.is_empty() || g[0].is_zero() {
        return Vec::new();
    }
    let inv = g[0].inv().expect("leading coefficient nonzero");
    for c in g.iter_mut() {
        *c = c.mul(&inv);
    }
    g
}

/// Formal derivative (descending order).
pub fn poly_derivative(f: &Poly) -> Poly {
    let n = f.len();
    if n <= 1 {
        return Vec::new();
    }
    let p = f[0].modulus().clone();
    let mut out = Vec::with_capacity(n - 1);
    // descending: coefficient of X^(n-1-i) is f[i]; derivative degree n-2
    for i in 0..(n - 1) {
        // power of the term f[i] * X^(n-1-i) is n-1-i
        let power = (n - 1 - i) as u32;
        if power == 0 {
            continue;
        }
        let coeff = f[i].mul_fp(&Fp::from_u64(p.clone(), power as u64));
        out.push(coeff);
    }
    out
}

/// `X^e mod m` for monic `m` (square-and-multiply).
pub fn poly_pow_mod(base: &Poly, e: &BigUint, m: &Poly) -> Poly {
    assert!(!m.is_empty() && !m[0].is_zero(), "modulus must be monic");
    let mut bitbuf: Vec<u8> = Vec::new();
    for limb in e.to_radix_le(256).iter() {
        for k in 0..8 {
            bitbuf.push(u8::from(((*limb >> k) & 1) == 1));
        }
    }
    while bitbuf.last() == Some(&0) {
        bitbuf.pop();
    }
    let p = m[0].modulus().clone();
    let nu = m[0].nonresidue().clone();
    let mut acc = vec![Fp2::one(p.clone(), nu.clone())];
    let mut base_r = normalize(base);
    if base_r.len() > m.len() {
        let (_, r) = poly_div_rem(&base_r, m);
        base_r = r;
    }
    for &b in bitbuf.iter().rev() {
        let sq = poly_mul(&acc, &acc);
        let (_, r) = poly_div_rem(&sq, m);
        acc = r;
        if b == 1 {
            let pr = poly_mul(&acc, &base_r);
            let (_, r) = poly_div_rem(&pr, m);
            acc = r;
        }
    }
    acc
}

/// All distinct `F_{p^2}`-roots of `f` (the roots of `gcd(f, X^q - X)`,
/// each once), via distinct-degree factorisation + Cantor–Zassenhaus
/// splitting.  Empty when `f` has no `F_{p^2}`-root.  `q = p^2`.
///
/// The returned vector is **sorted**, so the result depends only on `f`
/// and not on the (internally randomised) Cantor–Zassenhaus draws — this
/// keeps `random_root` and the demo reproducible from a seeded RNG.
pub fn linear_factors(f: &Poly, p: &BigUint) -> Vec<Fp2> {
    let q = p * p;
    let nu = find_nu(f);
    // X as a descending polynomial: coefficient of X^1 is 1.
    let x_poly = vec![
        Fp2::one(p.clone(), nu.clone()),
        Fp2::zero(p.clone(), nu.clone()),
    ];
    // X^q mod f
    let h = poly_pow_mod(&x_poly, &q, f);
    let g = poly_gcd(f, &poly_sub(&h, &x_poly));
    let mut roots = split_linear(&g, p, 40);
    roots.sort();
    roots
}

fn find_nu(f: &Poly) -> BigUint {
    f.first()
        .map(|z| z.nonresidue().clone())
        .unwrap_or_else(BigUint::zero)
}

/// True when `g` is the constant polynomial (empty or a unit).
pub fn poly_is_constant(g: &Poly) -> bool {
    g.len() <= 1
}

/// Split a squarefree polynomial that is a product of linear factors into
/// its roots.  `budget` random attempts for the CZ splits.
fn split_linear(g: &Poly, p: &BigUint, budget: u32) -> Vec<Fp2> {
    let mut roots = Vec::new();
    let mut stack = vec![normalize(g)];
    let mut tries = 0u32;
    let q_exp = (p * p - BigUint::one()) / BigUint::from(2u32);
    while let Some(cur) = stack.pop() {
        if cur.len() <= 1 {
            continue;
        }
        if cur.len() == 2 {
            // cur = X - r  =>  r = -cur[1]
            roots.push(cur[1].neg());
            continue;
        }
        // Cantor–Zassenhaus: split by the quadratic character of (root + r).
        // Retry when the split is not complete: a root a with a + r(a) = 0
        // gives y(a) = 0 and lands in neither gcd(cur, y-1) nor
        // gcd(cur, y+1); such r is rejected via gcd(cur, X + r).
        let mut split: Option<(Poly, Poly)> = None;
        while tries < budget && split.is_none() {
            tries += 1;
            let r = random_poly_below(cur.len() - 1, p);
            let base = add_x(&r, p);
            if !poly_is_constant(&poly_gcd(&cur, &base)) {
                continue; // some root kills X + r; try another r
            }
            let y = poly_pow_mod(&base, &q_exp, &cur);
            let one = Fp2::one(p.clone(), base[0].nonresidue().clone());
            let g1 = poly_gcd(&cur, &poly_add_const(&y, &one.neg()));
            let g2 = poly_gcd(&cur, &poly_add_const(&y, &one));
            if g1.len() > 1
                && g2.len() > 1
                && g1.len() < cur.len()
                && g2.len() < cur.len()
                && g1.len() + g2.len() == cur.len() + 1
            {
                split = Some((g1, g2));
            }
        }
        match split {
            Some((g1, g2)) => {
                stack.push(g1);
                stack.push(g2);
            }
            None => {
                // budget exhausted on this factor (should be rare)
            }
        }
    }
    roots
}

/// Random polynomial of degree `< deg` (i.e. `deg` coefficients, descending,
/// leading may be zero).
fn random_poly_below(deg: usize, p: &BigUint) -> Poly {
    let nu = find_nu_from_p(p);
    let mut rng = rand::thread_rng();
    (0..deg).map(|_| random_fp2(p, &nu, &mut rng)).collect()
}

/// `X + f` for a descending polynomial `f` (adds 1 to the `X^1`
/// coefficient).  Returns the degree-1 polynomial `[1, f0]` when `f` is a
/// constant.
fn add_x(f: &Poly, p: &BigUint) -> Poly {
    let nu = find_nu_from_p(p);
    let one = Fp2::one(p.clone(), nu.clone());
    let n = f.len();
    if n == 0 {
        return vec![one, Fp2::zero(p.clone(), nu.clone())];
    }
    if n == 1 {
        return vec![one, f[0].clone()];
    }
    let mut g = f.clone();
    g[n - 2] = g[n - 2].add(&one);
    g
}

fn find_nu_from_p(p: &BigUint) -> BigUint {
    super::field::find_nonresidue(p)
}

/// Random element of `F_{p^2}`.
pub fn random_fp2(p: &BigUint, nu: &BigUint, rng: &mut impl Rng) -> Fp2 {
    let nbits = p.bits() as usize;
    let nbytes = nbits.div_ceil(8) + 1;
    let bytes1: Vec<u8> = (0..nbytes).map(|_| rng.gen()).collect();
    let bytes2: Vec<u8> = (0..nbytes).map(|_| rng.gen()).collect();
    Fp2::new(
        p.clone(),
        nu.clone(),
        Fp::random(p, &bytes1).to_biguint(),
        Fp::random(p, &bytes2).to_biguint(),
    )
}

/// `RootInFp` for a monic quadratic over `F_{p^2}`: does it have a root in
/// the base field `F_p`?
///
/// Write `f = X^2 + A·X + B` with `A, B ∈ F_{p^2}`.  A root `ρ ∈ F_p` must
/// kill both the `F_p`-part `re(f) = X^2 + re(A)·X + re(B)` and the
/// `F_p`-linear part `im(f) = im(A)·X + im(B)`.  When `im(f)` is a genuine
/// linear polynomial `d·X + e`, the two share a root iff the resultant
/// `e(e − re(A)·d) + re(B)·d^2 = 0` (the paper's criterion).  When
/// `im(f) ≡ 0` the polynomial lies in `F_p[X]` and we test the `F_p`
/// discriminant directly (the resultant criterion would wrongly answer
/// "yes" for an irreducible `F_p`-quadratic).
pub fn root_in_fp(f: &Poly) -> bool {
    assert!(
        f.len() == 3 && f[0].is_one(),
        "root_in_fp expects a monic quadratic"
    );
    let a = f[1].re_part();
    let c = f[2].re_part();
    let d = f[1].im_part();
    let e = f[2].im_part();
    if d.is_zero() && e.is_zero() {
        // f ∈ F_p[X]: root iff discriminant a^2 - 4c is a square in F_p.
        let disc = a.sqr().sub(&Fp::from_u64(a.modulus().clone(), 4).mul(&c));
        disc.is_square()
    } else {
        // e(e - a d) + d^2 c == 0
        let term1 = e.mul(&e.sub(&a.mul(&d)));
        let term2 = d.sqr().mul(&c);
        term1.add(&term2).is_zero()
    }
}

/// Batched inversion of a list of nonzero `F_{p^2}` elements
/// (Montgomery's trick): one inversion instead of `n`.  Zeros are returned
/// as `None` markers; the caller must not pass zeros (the ladder checks the
/// denominators first).
pub fn batch_inv(xs: &[Fp2]) -> Vec<Option<Fp2>> {
    let n = xs.len();
    if n == 0 {
        return Vec::new();
    }
    // prefix products
    let mut prefix = Vec::with_capacity(n + 1);
    prefix.push(Fp2::one(
        xs[0].modulus().clone(),
        xs[0].nonresidue().clone(),
    ));
    for x in xs {
        prefix.push(prefix.last().unwrap().mul(x));
    }
    let mut inv_total = match prefix[n].inv() {
        Some(v) => v,
        None => return xs.iter().map(|_| None).collect(),
    };
    let mut out: Vec<Option<Fp2>> = vec![None; n];
    for i in (0..n).rev() {
        out[i] = Some(prefix[i].mul(&inv_total));
        inv_total = inv_total.mul(&xs[i]);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn setup(p_val: u64) -> (BigUint, BigUint) {
        let p = BigUint::from(p_val);
        let nu = super::super::field::find_nonresidue(&p);
        (p, nu)
    }

    fn fp2u(p: &BigUint, nu: &BigUint, re: u64, im: u64) -> Fp2 {
        Fp2::from_u64(p.clone(), nu.clone(), re, im)
    }

    fn lin(p: &BigUint, nu: &BigUint, r: &Fp2) -> Poly {
        vec![Fp2::one(p.clone(), nu.clone()), r.neg()]
    }

    #[test]
    fn eval_matches_direct() {
        let (p, nu) = setup(101);
        let f = vec![
            Fp2::one(p.clone(), nu.clone()),
            fp2u(&p, &nu, 3, 0),
            fp2u(&p, &nu, 7, 5),
        ];
        let x = fp2u(&p, &nu, 2, 3);
        // f(X) = X^2 + 3X + 7 at X = 2+3X
        let direct = x
            .sqr()
            .add(&x.mul_fp(&Fp::from_u64(p.clone(), 3)))
            .add(&fp2u(&p, &nu, 7, 5));
        assert_eq!(eval(&f, &x), direct);
    }

    #[test]
    fn gcd_and_div_rem() {
        let (p, nu) = setup(101);
        let r1 = fp2u(&p, &nu, 1, 0);
        let r2 = fp2u(&p, &nu, 2, 0);
        let r3 = fp2u(&p, &nu, 3, 0);
        let f = poly_mul(
            &poly_mul(&lin(&p, &nu, &r1), &lin(&p, &nu, &r2)),
            &lin(&p, &nu, &r3),
        );
        let g = poly_mul(&lin(&p, &nu, &r2), &lin(&p, &nu, &r3));
        let gcd = poly_gcd(&f, &g);
        assert_eq!(gcd, g, "gcd(f, g) = g");
        let (q, r) = poly_div_rem(&f, &g);
        assert!(r.is_empty(), "g divides f");
        assert_eq!(q, lin(&p, &nu, &r1));
    }

    #[test]
    fn linear_factors_finds_roots() {
        let (p, nu) = setup(101);
        let r1 = fp2u(&p, &nu, 5, 0);
        let r2 = fp2u(&p, &nu, 50, 0);
        let r3 = fp2u(&p, &nu, 77, 0);
        let f = poly_mul(
            &poly_mul(&lin(&p, &nu, &r1), &lin(&p, &nu, &r2)),
            &lin(&p, &nu, &r3),
        );
        let roots = linear_factors(&f, &p);
        let mut sorted: Vec<u64> = roots
            .iter()
            .map(|z| z.to_fp().unwrap().to_u64().unwrap())
            .collect();
        sorted.sort_unstable();
        assert_eq!(sorted, vec![5, 50, 77]);
    }

    #[test]
    fn random_root_is_a_root() {
        let (p, nu) = setup(1009);
        let mut rng = StdRng::seed_from_u64(7);
        for _ in 0..10 {
            let root = random_fp2(&p, &nu, &mut rng);
            let a = random_fp2(&p, &nu, &mut rng);
            let b = random_fp2(&p, &nu, &mut rng);
            // f = (X - root)(X^2 + aX + b)
            let f = poly_mul(
                &lin(&p, &nu, &root),
                &vec![Fp2::one(p.clone(), nu.clone()), a, b],
            );
            let r = linear_factors(&f, &p);
            assert!(r.iter().any(|z| z == &root), "planted root recovered");
        }
    }

    #[test]
    fn root_in_fp_criterion() {
        let (p, nu) = setup(101);
        let one = Fp2::one(p.clone(), nu.clone());
        let zero = Fp2::zero(p.clone(), nu.clone());

        // (1) f = X^2 - 5X + 6 in F_p[X]: roots 2, 3 in F_p => true
        let f1 = vec![
            one.clone(),
            fp2u(&p, &nu, 0, 0).sub(&fp2u(&p, &nu, 5, 0)),
            fp2u(&p, &nu, 6, 0),
        ];
        assert!(root_in_fp(&f1));

        // (2) f = X^2 - nu (nu a nonresidue; -nu also a nonresidue since
        // 101 = 1 mod 4): no F_p root => false
        let f2 = vec![
            one.clone(),
            zero.clone(),
            zero.clone().sub(&Fp2::new(
                p.clone(),
                nu.clone(),
                nu.clone(),
                BigUint::zero(),
            )),
        ];
        assert!(!root_in_fp(&f2));

        // (3) im(f) = 0 but irreducible over F_p: X^2 - v with v a
        // nonresidue mod 101
        let mut nonres = None;
        for v in [2u64, 3, 5, 6, 7] {
            let fpv = Fp::from_u64(p.clone(), v);
            if fpv.legendre_residue() == Some(2) {
                nonres = Some(v);
                break;
            }
        }
        let v = nonres.expect("a nonresidue exists");
        let f3 = vec![
            one.clone(),
            zero.clone(),
            zero.clone().sub(&fp2u(&p, &nu, v, 0)),
        ];
        assert!(!root_in_fp(&f3), "X^2 - {v} irreducible over F_p");

        // (4) im(f) != 0 with a common F_p root: f = (X - 2)(X - (1 + X)).
        // re(f) = X^2 - 3X + 2 (roots 1, 2), im(f) = -X + 2 (root 2):
        // common root 2 => true.
        let rho = fp2u(&p, &nu, 1, 1);
        let f4 = poly_mul(&lin(&p, &nu, &fp2u(&p, &nu, 2, 0)), &lin(&p, &nu, &rho));
        assert_eq!(f4.len(), 3);
        assert!(root_in_fp(&f4), "common F_p root via resultant criterion");

        // (5) im(f) != 0 without a common root: f = (X - (1+X))(X - (2+3X)):
        // roots 1+X and 2+3X, neither in F_p => false.
        let f5 = poly_mul(&lin(&p, &nu, &rho), &lin(&p, &nu, &fp2u(&p, &nu, 2, 3)));
        assert_eq!(f5.len(), 3);
        assert!(!root_in_fp(&f5), "no common root");
    }

    #[test]
    fn batch_inv_matches_individual() {
        let (p, nu) = setup(101);
        let mut rng = StdRng::seed_from_u64(11);
        let xs: Vec<Fp2> = (0..20)
            .map(|_| random_fp2(&p, &nu, &mut rng))
            .filter(|z| !z.is_zero())
            .collect();
        let outs = batch_inv(&xs);
        for (x, o) in xs.iter().zip(outs.iter()) {
            let o = o.as_ref().expect("nonzero input");
            assert_eq!(x.mul(o), Fp2::one(p.clone(), nu.clone()));
        }
    }
}
