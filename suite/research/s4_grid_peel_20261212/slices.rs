//! Derived from s4_grid_boundary_20261212/boundary.rs. The divisor now
//! has degree 1 through 4. The companion constants use the prime subfield.
//! The returned ring reduces individual additional monomials on demand.
use super::*;
type Triple = [P; 3];
pub(super) struct Ring {
    p: u64,
    pub(super) lm: Exp,
    tail: P, // the normal form of lm
}

impl Ring {
    fn new(q: &P, p: u64) -> Self {
        let mut tail = q.clone();
        let lm = *q.keys().max_by_key(|m| order(m)).unwrap();
        let inv = gb::invmod(tail.remove(&lm).unwrap(), p);
        Self {
            p,
            lm,
            tail: scale(&tail, neg(inv, p), p),
        }
    }
    // The key orders the work list by grevlex. Reductions strictly decrease it,
    // so a term is processed at most once, even with cancellations.
    fn reduce(&self, f: P) -> P {
        let mut todo: BTreeMap<_, _> = f.into_iter().map(|(m, c)| (order(&m), c)).collect();
        let mut out = P::new();
        while let Some(((d, Reverse(k), Reverse(j)), c)) = todo.pop_last() {
            let m = [d - k - j, j, k];
            if !divides(self.lm, m) {
                out.insert(m, c);
                continue;
            }
            for (e, &t) in &self.tail {
                let key = order(&std::array::from_fn(|i| m[i] - self.lm[i] + e[i]));
                let v = mulmod(c, t, self.p);
                if let Some(prev) = todo.remove(&key) {
                    let a = addmod(prev, v, self.p);
                    if a != 0 {
                        todo.insert(key, a);
                    }
                } else {
                    todo.insert(key, v);
                }
            }
        }
        out
    }

    // Monic relation on the full slices with head m, a multiple of lm.
    pub(super) fn relation(&self, m: Exp, boundary: &BTreeMap<Exp, Poly>) -> Poly {
        assert!(divides(self.lm, m));
        let shift: Exp = std::array::from_fn(|i| m[i] - self.lm[i]);
        let first = self
            .tail
            .iter()
            .map(|(e, &c)| (std::array::from_fn(|i| e[i] + shift[i]), c))
            .collect();
        let rem = self.reduce(first);
        // A degree-w multiple can reduce to other degree-w terms outside
        // the monomial ideal of the slice divisor. Their precomputed tails
        // have strictly smaller total degree, so one extra pass suffices.
        let mut tail = P::new();
        for (e, c) in rem {
            if let Some(rule) = boundary.get(&e) {
                for (v, d) in &rule[1..] {
                    accum(&mut tail, [v[0], v[1], v[2]], mulmod(c, *d, self.p), self.p);
                }
            } else {
                accum(&mut tail, e, neg(c, self.p), self.p);
            }
        }
        ordered(m, tail)
    }
    // Multiplication by T, u-T, or T^2-uT+v, respectively.
    fn step(&self, a: &Triple, op: usize) -> Triple {
        let [x, y, z] = a;
        let p = self.p;
        let shift = |f: &P, i: usize| -> P {
            f.iter()
                .map(|(&e, &c)| {
                    let mut m = e;
                    m[i] += 1;
                    (m, c)
                })
                .collect()
        };
        let b = match op {
            0 => [
                shift(z, 2),
                sub(x, &shift(z, 1), p),
                sum(y, &shift(z, 0), p),
            ],
            1 => [
                sub(&shift(x, 0), &shift(z, 2), p),
                sub(&sum(&shift(y, 0), &shift(z, 1), p), x, p),
                scale(y, p - 1, p),
            ],
            2 => [
                sum(&shift(x, 1), &shift(y, 2), p),
                sub(&shift(z, 2), &shift(x, 0), p),
                x.clone(),
            ],
            _ => unreachable!(),
        };
        b
    }
    fn trace(&self, a: &Triple) -> P {
        // Power sums 3, u, u^2 - 2v. Valid also in characteristics 2 and 3.
        let p = self.p;
        let h = sub(
            &mul(&var(0), &var(0), p),
            &scale(&var(1), gb::integer(2, p), p),
            p,
        );
        sum(
            &sum(
                &scale(&a[0], gb::integer(3, p), p),
                &mul(&a[1], &var(0), p),
                p,
            ),
            &mul(&a[2], &h, p),
            p,
        )
    }

    // B*T=r modulo H. The previous tensor contains B as a factor
    // before any reduction by Q, so division is just an exponent shift.
    fn diagonal(&self, a: &Triple) -> Triple {
        let shifted = self.step(a, 0).map(|poly| {
            poly.into_iter()
                .map(|(mut m, v)| {
                    assert!(m[2] > 0, "missing exact factor r");
                    m[2] -= 1;
                    (m, v)
                })
                .collect()
        });
        self.step(&shifted, 1)
    }
}

fn factored_pair(ring: &Ring, domain: &[u64]) -> (Triple, P) {
    let p = ring.p;
    let mut b = [con(1), P::new(), P::new()];
    let mut norm = con(1);
    for &d in domain {
        let yz = ring.step(&b, 2);
        let sum_yz = ring.step(&b, 1);
        let dd = mulmod(d, d, p);
        b = std::array::from_fn(|i| {
            sum(
                &sub(&yz[i], &scale(&sum_yz[i], d, p), p),
                &scale(&b[i], dd, p),
                p,
            )
        });
        norm = mul(&norm, &scale(&h(d, p), p - 1, p), p);
    }
    (b, norm)
}

pub(super) fn maximal(domain: &[u64], q: &P, p: u64, cols: &[Exp], cost: &mut Stages) -> Vec<Poly> {
    let (ring, mut tails) = build(domain, q, p, cost);
    assert_eq!(degree(&ring.lm), 4);
    let mut out = vec![ordered(ring.lm, scale(&ring.tail, p - 1, p))];
    for m in cols {
        if let Some(f) = tails.remove(m) {
            out.push(f)
        }
    }
    assert!(tails.is_empty());
    let last = cost.0.last_mut().unwrap();
    assert_eq!(last.0, "reduce_boundary");
    last.0 = "reduce_and_emit";
    for (v, c) in last.1.iter_mut().zip(gb::read()) {
        *v += c
    }
    out
}
pub(super) fn build(
    domain: &[u64],
    q: &P,
    p: u64,
    cost: &mut Stages,
) -> (Ring, BTreeMap<Exp, Poly>) {
    let w = domain.len();
    let ring = Ring::new(q, p);
    let mut a = [con(1), P::new(), P::new()];
    for &d in domain {
        let next = ring.step(&a, 0);
        a = std::array::from_fn(|i| sub(&next[i], &scale(&a[i], d, p), p));
    }
    let (mut adj, norm) = factored_pair(&ring, domain);
    cost.record("root_product");
    let mut pairs = Vec::new();
    for k in 0..=w {
        pairs.push(ring.trace(&adj));
        if k < w {
            adj = ring.step(&adj, 0);
        }
    }
    cost.record("pair_trace");
    let mut tails = BTreeMap::new();
    let mut visit = |j: usize, k: usize, b: &Triple| {
        let i = w - j - k;
        let m = [i as u32, j as u32, k as u32];
        if divides(ring.lm, m) || tails.contains_key(&m) {
            return;
        }
        let mut t = ring.trace(b);
        if i == 0 {
            t = sub(&t, &pairs[k], p);
        }
        if k == w {
            t = sum(&t, &norm, p);
        }
        assert_eq!(t.remove(&m), Some(1));
        assert!(t.keys().all(|e| degree(e) < w as u32));
        tails.insert(m, t);
    };
    let [u, v, r] = ring.lm.map(|x| x as usize);
    // Horizontal and vertical strips. Widths sum to at most four.
    for j in 0..v {
        let mut b = a.clone();
        for _ in 0..j {
            b = ring.step(&b, 1);
        }
        for k in 0..=w - j {
            visit(j, k, &b);
            if k < w - j {
                b = ring.step(&b, 2);
            }
        }
    }
    for k in 0..r {
        let mut b = a.clone();
        for _ in 0..k {
            b = ring.step(&b, 2);
        }
        for j in 0..=w - k {
            visit(j, k, &b);
            if j < w - k {
                b = ring.step(&b, 1);
            }
        }
    }
    cost.record("axis_slices");
    // Diagonal i fixed. Reuse the starting powers for all diagonals.
    if u != 0 {
        let mut b = a.clone();
        for k in 0..=w {
            if k > w - u {
                let mut t = b.clone();
                for j in 0..=k {
                    visit(j, k - j, &t);
                    if j < k {
                        t = ring.diagonal(&t);
                    }
                }
            }
            if k < w {
                b = ring.step(&b, 2);
            }
        }
    }
    cost.record("diagonal_slices");
    let degree = degree(&ring.lm) as usize;
    assert!((1..=4).contains(&degree));
    assert_eq!(tails.len(), degree * (2 * w + 3 - degree) / 2);
    let out = tails
        .into_iter()
        .map(|(m, t)| (m, ordered(m, ring.reduce(t))))
        .collect();
    cost.record("reduce_boundary");
    (ring, out)
}
