include!("../s4_menu_20261213/main.rs");
type Q = [i32; 6];
struct Case {
    mask: usize,
    t: usize,
    d: usize,
    s: Vec<P>,
    // Plain powers through d-1, later multiplied by powers of q.
    plain: Vec<(usize, Vec<i32>)>,
}
fn cases() -> Vec<Case> {
    let mut out = vec![];
    for line in include_str!("menu.csv").lines().skip(1).step_by(2) {
        let r: Vec<_> = line.split(',').collect();
        let (mask, t, d) = (num(r[0]), num(r[1]), num(r[4]));
        let s = survivors(mask, t as i32);
        assert_eq!(s.len(), num(r[2]));
        let plain = columns(d - 1, false)
            .into_iter()
            .map(|e| (e.iter().sum(), s.iter().map(|&p| value(p, e, 3)).collect()))
            .collect();
        out.push(Case {
            mask,
            t,
            d,
            s,
            plain,
        });
    }
    assert_eq!(out.len(), 891);
    out.sort_by_key(|c| (count(c.d - 1) - c.s.len(), c.d, c.mask, c.t));
    out
}
fn candidates() -> Vec<Q> {
    let mut a = vec![];
    for k in 0..6 {
        for mut code in 0..13i32.pow(5 - k) {
            let mut q = [0; 6];
            q[k as usize] = 1;
            for x in q[k as usize + 1..].iter_mut().rev() {
                *x = code % 13;
                code /= 13;
            }
            a.push(q);
        }
    }
    a.sort_unstable_by_key(|q| (q.iter().filter(|&&x| x != 0).count(), *q));
    assert_eq!(a.len(), 402234);
    assert!(a.windows(2).all(|w| w[0] != w[1]));
    assert!(a.iter().all(|q| q.iter().find(|&&x| x != 0) == Some(&1)));
    a
}
// Incremental column rank. Pivot rows have unit leading entries.
fn passes(c: &Case, [a, b, h, e, f, g]: Q) -> bool {
    let n = c.s.len();
    let z: Vec<_> =
        c.s.iter()
            .map(|&[u, v, r]| m(u * (a * u + e * v + f * r) + v * (b * v + g * r) + r * h * r))
            .collect();
    let mut basis = vec![vec![]; n];
    let mut rank = 0;
    let mut pow = vec![1; n];
    for k in 0..c.d {
        for (degree, values) in &c.plain {
            if degree + k >= c.d {
                break;
            }
            let mut w: Vec<_> = values.iter().zip(&pow).map(|(x, y)| m(x * y)).collect();
            for i in 0..n {
                let t = w[i];
                if t == 0 {
                    continue;
                }
                if basis[i].is_empty() {
                    let b = (1..13).find(|x| m(t * x) == 1).unwrap();
                    for x in &mut w[i..] {
                        *x = m(*x * b);
                    }
                    basis[i] = w;
                    rank += 1;
                    if rank == n {
                        return true;
                    }
                    break;
                }
                for j in i..n {
                    w[j] = m(w[j] - t * basis[i][j]);
                }
            }
        }
        for (w, x) in pow.iter_mut().zip(&z) {
            *w = m(*w * x);
        }
    }
    false
}
// Independent expansion and survivor-row elimination. The graph value is
// evaluated once per survivor. Charge non-unit absolute coefficients.
fn audit(c: &Case, q: Q, full: bool) -> usize {
    let es = columns(if full { c.d } else { c.d - 1 }, true);
    let mut products = 0;
    let mut adds = 0;
    let mut rows: Vec<Vec<i32>> =
        c.s.iter()
            .map(|&[u, v, r]| {
                let mut z = 0;
                for (b, (x, y)) in
                    q.into_iter()
                        .zip([(u, u), (v, v), (r, r), (u, v), (u, r), (v, r)])
                {
                    if b != 0 {
                        let xy = m(x * y);
                        products += 1;
                        let term = match b {
                            1 => xy,
                            12 => -xy,
                            _ => {
                                products += 1;
                                m(b * xy)
                            }
                        };
                        z = m(z + term);
                        adds += 1;
                    }
                }
                es.iter()
                    .map(|&e| {
                        let mut v0 = 1;
                        for (x, j) in [u, v, r, z].into_iter().zip(e) {
                            for _ in 0..j {
                                v0 = m(v0 * x);
                                products += 1;
                            }
                        }
                        v0
                    })
                    .collect()
            })
            .collect();
    let (p, mul, sub) = reduce(&mut rows);
    if full {
        let eval = es.iter().map(|e| e.iter().sum::<usize>()).sum::<usize>();
        let graph = q
            .iter()
            .map(|&x| match x {
                0 => 0,
                1 | 12 => 1,
                _ => 2,
            })
            .sum::<usize>();
        assert_eq!(products, c.s.len() * (eval + graph));
        assert_eq!(p.len(), c.s.len());
        let mut gains = vec![0; c.d + 1];
        for &k in &p {
            gains[es[k].iter().sum::<usize>()] += 1;
        }
        assert_eq!(gains.iter().position(|&x| x == 0), Some(c.d));
        let profile = gains
            .iter()
            .map(|x| x.to_string())
            .collect::<Vec<_>>()
            .join(":");
        println!(
            "{},{},{},{},{},{},{},{},{},{}",
            c.mask,
            c.t,
            p.len(),
            c.d,
            es.len(),
            count(c.d),
            products + mul,
            adds + sub,
            p.len(),
            profile
        );
    }
    p.len()
}
#[test]
fn universal() {
    let panel = cases();
    let mut failures = vec![0; panel.len()];
    let mut tests = 0usize;
    let mut sparse = std::collections::BTreeSet::new();
    for (i, q) in candidates().into_iter().enumerate() {
        if let Some(j) = panel.iter().position(|c| {
            tests += 1;
            !passes(c, q)
        }) {
            let c = &panel[j];
            failures[j] += 1;
            let rank = audit(c, q, false);
            assert!(rank < c.s.len());
            if q.iter().filter(|&&x| x != 0).count() <= 2 {
                assert!(sparse.insert(q));
            }
            println!("MISS {i} {q:?} {} {} {rank} {}", c.mask, c.t, c.s.len());
        } else {
            println!("WIN {i} {q:?} {tests}");
            println!("mask,t,n,opt,cols,quotient,mul,add,inv,profile");
            for c in &panel {
                audit(c, q, true);
            }
            assert_eq!(q, [0, 1, 3, 0, 0, 6]);
            assert_eq!(i, 1271);
            assert_eq!(sparse.len(), 186);
            for a in 0..6 {
                let mut x = [0; 6];
                x[a] = 1;
                assert!(sparse.contains(&x));
                for b in a + 1..6 {
                    for t in 1..13 {
                        let mut y = x;
                        y[b] = t;
                        assert!(sparse.contains(&y));
                    }
                }
            }
            break;
        }
    }
    for (c, n) in panel.iter().zip(&failures) {
        if *n != 0 {
            println!("REJECT {} {} {n}", c.mask, c.t);
        }
    }
    println!("TOTAL {} {tests} 1", failures.iter().sum::<usize>());
    assert_eq!(failures.iter().sum::<usize>(), 1271);
    assert_eq!(tests, 6241);
}
