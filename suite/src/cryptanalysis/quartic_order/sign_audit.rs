//! Compare the stored ternary quartics over the odd-degree subfield.
use super::{geometry, num, one, params, read, z, Curve, Value, N};
use num_bigint::BigInt as I;
use std::collections::BTreeMap;
pub(super) type F = [N; 3];
type Poly = BTreeMap<[usize; 3], F>;
pub(super) fn base(a: N) -> F {
    [a, z(), z()]
}
pub(super) fn decode(v: &Value, p: &N) -> F {
    assert_eq!(v.as_array().unwrap().len(), 3);
    std::array::from_fn(|i| {
        let part = |key: &str| {
            let a = v[i][key].as_array().unwrap();
            assert_eq!(a.len(), 1);
            let x = num(a[0].as_str().unwrap());
            assert!(x < *p);
            x
        };
        assert_eq!(part("b"), z(), "outside cubic field");
        part("a")
    })
}
pub(super) struct Field {
    pub(super) p: N,
    pub(super) b: N,
}
impl Field {
    pub(super) fn mul(&self, a: &F, b: &F) -> F {
        let mut c: [N; 5] = std::array::from_fn(|_| z());
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                c[i + j] += x * y;
            }
        }
        for i in (3..=4).rev() {
            let k = &c[i] % &self.p;
            c[i - 2] += &k * 3u8;
            c[i - 3] += (&self.p - &self.b) * k;
        }
        std::array::from_fn(|i| &c[i] % &self.p)
    }
    pub(super) fn sum(&self, a: &F, b: &F) -> F {
        std::array::from_fn(|i| (&a[i] + &b[i]) % &self.p)
    }
    pub(super) fn frob(&self, a: &F) -> F {
        let mut x = base(one());
        for j in (0..self.p.bits()).rev() {
            x = self.mul(&x, &x);
            if self.p.bit(j) {
                x = self.mul(&x, a);
            }
        }
        x
    }
    pub(super) fn check(&self) {
        let w = [z(), one(), z()];
        let t = self.frob(&w);
        assert_ne!(t, w);
        assert_eq!(self.frob(&self.frob(&t)), w);
    }
    pub(super) fn nonsingular(&self, m: &[Vec<F>]) -> bool {
        let mut d = base(z());
        for i in 0..3 {
            for (j, k, sign) in [
                ((i + 1) % 3, (i + 2) % 3, one()),
                ((i + 2) % 3, (i + 1) % 3, &self.p - one()),
            ] {
                let v = self.mul(&m[0][i], &self.mul(&m[1][j], &m[2][k]));
                d = self.sum(&d, &self.mul(&v, &base(sign)));
            }
        }
        d != base(z())
    }
    fn pull(&self, src: &Value, m: &[Vec<F>]) -> Poly {
        let mut out = Poly::new();
        for term in src["quartic"].as_array().unwrap() {
            let exp: [usize; 3] = serde_json::from_value(term["exponents_xyz"].clone()).unwrap();
            assert_eq!(exp.iter().sum::<usize>(), 4);
            let mut t = Poly::from([([0; 3], decode(&term["coefficient"], &self.p))]);
            for (r, n) in m.iter().zip(exp) {
                for _ in 0..n {
                    let mut s = Poly::new();
                    for (idx, v) in t {
                        for (j, x) in r.iter().enumerate() {
                            let mut h = idx;
                            h[j] += 1;
                            let a = s.entry(h).or_insert_with(|| base(z()));
                            *a = self.sum(a, &self.mul(&v, x));
                        }
                    }
                    t = s;
                }
            }
            for (i, v) in t {
                let a = out.entry(i).or_insert_with(|| base(z()));
                *a = self.sum(a, &v);
            }
        }
        out
    }
}
fn descent(c: &Curve) {
    let k = Field {
        p: c.p.clone(),
        b: num("18958286285566608000408668544493926415504680968679321075787234672564"),
    };
    k.check();
    let src = read(
        "p224_finite_field_theta",
        "6efda6ea41ce8e544a0c59a88b1f802889b96f131852cb07675d054f94256805",
    );
    let proof = read(
        "p224_marking_descent_verification",
        "36b377107a9adf5be4d00d6e72f27832824a593e26a0de8b46c783aa41f02ca7",
    );
    let mut m: Vec<Vec<F>> = proof["coordinate_change"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            r.as_array()
                .unwrap()
                .iter()
                .map(|x| decode(x, &c.p))
                .collect()
        })
        .collect();
    assert!(m.len() == 3 && m.iter().all(|r| r.len() == 3) && k.nonsingular(&m));
    let s = decode(&proof["quartic_pullback_scalar"], &c.p);
    assert_ne!(s, base(z()));
    let want: Poly = c
        .terms
        .iter()
        .map(|(i, j, x)| ([*i, *j, 4 - i - j], k.mul(&s, &base(x.clone()))))
        .collect();
    assert_eq!(want.len(), 15);
    assert_eq!(k.pull(&src, &m), want);
    m[0][0] = k.sum(&m[0][0], &base(one()));
    assert_ne!(k.pull(&src, &m), want);
    println!("cubic_field=true invertible=true pullback_matches=15 altered_matrix_rejected=true");
}
/// Reconcile the two signs across odd and even extensions.
///
/// # Panics
/// On invalid artifacts or a failed comparison.
pub fn replay() {
    let (c, _) = geometry(false);
    descent(&c);
    signed(&c.p);
    let (p, n) = params(false);
    let t = I::from(&p + one() - n);
    let p = I::from(p);
    let old = read(
        "p224_frobenius_certificate",
        "14079b86d9ca33af19ea7ff6d58e87406dcb53c234d0494be659c1ab964c45ec",
    );
    let pred: Vec<I> = old["expected_jacobian"]["l_polynomial_coefficients_low_to_high"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().parse().unwrap())
        .collect();
    let line = include_str!("../../../../research/p224_jets_20261213/expected.txt")
        .lines()
        .last()
        .unwrap();
    let actual: Vec<I> = line
        .strip_prefix("L=[")
        .unwrap()
        .strip_suffix(']')
        .unwrap()
        .split(", ")
        .map(|s| s.parse().unwrap())
        .collect();
    assert_eq!(pred.len(), 7);
    assert_eq!(actual.len(), 7);
    let mut cube = vec![I::from(1)];
    for _ in 0..3 {
        let mut a = vec![I::default(); cube.len() + 2];
        for (i, x) in cube.iter().enumerate() {
            a[i] += x;
            a[i + 1] -= &t * x;
            a[i + 2] += &p * x;
        }
        cube = a;
    }
    assert_eq!(pred, cube);
    for (i, x) in pred.iter().enumerate() {
        assert_eq!(actual[i], if i % 2 == 0 { x.clone() } else { -x });
    }
    println!("L_actual(T)=L_predicted(-T)");
    for (tag, v) in [("predicted", pred), ("actual", actual)] {
        let mut sums = vec![I::default()];
        for k in 1..=6 {
            let s = -(&v[k] * I::from(k)) - (1..k).map(|j| &v[j] * &sums[k - j]).sum::<I>();
            sums.push(s);
        }
        println!(
            "{tag} trace_1={} trace_2={} trace_3={} trace_6={}",
            sums[1], sums[2], sums[3], sums[6]
        );
        let third = 3u8 * (&t * &t * &t - 3u8 * &p * &t);
        assert_ne!(third, I::default());
        assert_eq!(sums[3], if tag == "actual" { -third } else { third });
    }
}
fn signed(p: &N) {
    let orbits = "bbfcb01024feb450162a10105fc704f70d5d898556e0525ddb95f038731b3918";
    let bridge = "84e735cbe747a38d2948f810051eb6faaa921412f84bc07ea3f294376d768c84";
    let d = read("p224_signed_divisor_orbits", orbits);
    let b = read("p224_destination_weil_bridge", bridge);
    let receipt = read(
        "p224_signed_orientation",
        "d65b5be555ccd27f79015e1a6e1292bb14c9659a26d56d5c9dfce228c32456c6",
    );
    assert_eq!(
        receipt["input_sha256"]["p224_signed_divisor_orbits.json"],
        orbits
    );
    assert_eq!(
        receipt["input_sha256"]["p224_destination_weil_bridge.json"],
        bridge
    );
    assert_eq!(
        receipt["checks"]["orbits_are_destination_group_inverses"],
        true
    );
    let nr = num("23262824917328850619534927041737880296449585999787473673423898970443");
    assert_eq!(nr.modpow(&((p - one()) >> 1), p), p - one());
    let pair = d["divisor_orbits"].as_array().unwrap();
    assert_eq!(pair.len(), 2);
    let mut changed = 0;
    for (key, len) in [("u", 4), ("v", 3)] {
        let origin = b["canonical_origin_divisor"][key].as_array().unwrap();
        assert_eq!(origin.len(), len);
        for c in origin {
            decode(c, p);
        }
        let a = pair[0]["representative_divisor"][key].as_array().unwrap();
        let other = pair[1]["representative_divisor"][key].as_array().unwrap();
        assert_eq!((a.len(), other.len()), (len, len));
        for (x, y) in a.iter().zip(other) {
            let mut conjugate = x.clone();
            for term in conjugate.as_array_mut().unwrap() {
                let v = num(term["b"][0].as_str().unwrap());
                if v != z() {
                    changed += 1;
                }
                term["b"][0] = Value::String(format!("0x{:x}", (p - v) % p));
            }
            assert_eq!(&conjugate, y);
        }
    }
    assert!(changed > 0);
    println!("origin_fixed=true signed_divisors_exchanged=true nonzero_quadratic_entries={changed} inverse_receipt_bound=true");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[should_panic(expected = "outside cubic field")]
    fn reject_quadratic() {
        let v = serde_json::json!([{"a":["0x1"],"b":["0x1"]},null,null]);
        decode(&v, &7u8.into());
    }
}
