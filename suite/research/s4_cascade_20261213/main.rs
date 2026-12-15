// See the preparation script in s4_double_20261213 for the pinned extraction of the #2808 image routine.
#![allow(dead_code)]
mod cascade {
    include!("core.inc");
    type F = [usize; 10];
    fn term10(e: F, x: i32) -> String {
        let mut line = x.to_string();
        for a in e {
            line.push_str(&format!(",{a}"));
        }
        line
    }

    type Form = &'static [(usize, usize, i32)];
    const U: Form = &[(0, 0, 1)];
    const V: Form = &[(1, 1, 1)];
    const W: Form = &[(2, 2, 1)];
    const LARGE: &[Form] = &[
        U,
        V,
        W,
        &[(3, 3, 1), (4, 4, 3), (3, 4, 11)],
        &[(4, 4, 3), (1, 5, 1)],
        &[(5, 5, 1), (1, 5, 1), (0, 3, 1)],
        &[(3, 4, 7), (5, 3, 10)],
    ];
    fn witness(k: usize) -> &'static [Form] {
        match k {
            0 => &[],
            1 => &[&[(1, 1, 1), (1, 2, 6), (2, 2, 3)]],
            2 => &[
                &[(0, 0, 1), (0, 1, 8), (2, 2, 6)],
                &[(3, 3, 1), (0, 3, 10), (0, 1, 4)],
            ],
            3 => &[
                &[(0, 0, 1), (1, 2, 2)],
                &[(3, 3, 3), (0, 3, 3), (0, 0, 6)],
                &[(2, 3, 1), (3, 3, 8), (0, 3, 1), (0, 1, 5)],
            ],
            4 => &[
                U,
                V,
                &[(3, 3, 12), (4, 4, 3)],
                &[(4, 4, 1), (3, 3, 2), (3, 4, 1)],
            ],
            5 => &[
                U,
                V,
                &[(3, 3, 1), (2, 4, 2), (3, 4, 3)],
                &[(4, 4, 8), (1, 4, 6)],
                &[(3, 4, 3), (2, 3, 12)],
            ],
            6 | 7 => &LARGE[..k],
            _ => unreachable!(),
        }
    }
    fn apply(g: &Grid, v: &[i32], j: usize, c: &mut Cost, forms: &[Form]) -> Vector {
        if j < 3 {
            return g.step(v, j, c);
        }
        let f = forms[j - 3];
        if let [(a, b, 1)] = f {
            return g.step(&g.step(v, *a, c), *b, c);
        }
        let mut out = vec![0; g.n];
        for &(a, b, k) in f {
            let w = apply(g, v, a, c, forms);
            for (x, t) in out.iter_mut().zip(apply(g, &w, b, c, forms)) {
                if t != 0 {
                    *x = mod13(*x + k * t);
                    c.mul += 1;
                    c.sub += 1;
                }
            }
        }
        out
    }

    // Only the first 10 pivot flags and the quotient dimension are needed.
    fn select(m: &Matrix) -> (usize, usize, usize, usize) {
        let n = m.rows.len() - m.rank;
        let mut rank = 0;
        let mut h = [0; 3];
        for (i, p) in m.rows[..count(2)].iter().enumerate() {
            if p.is_empty() {
                rank += 1;
            }
            for d in [1, 2] {
                if i + 1 == count(d) {
                    h[d] = rank;
                }
            }
        }
        let (mut linear, mut cap) = (h[1], h[2]);
        for k in 0..=7 {
            if cap >= n {
                return (k, h[1], h[2], cap);
            }
            cap += linear;
            linear += 1;
        }
        unreachable!()
    }

    fn layer10(block: &mut Vec<F>, mut e: F, j: usize, d: usize, vars: usize) {
        if j + 1 == vars {
            e[j] = d;
            block.push(e);
            return;
        }
        for i in 0..=d {
            e[j] = i;
            layer10(block, e, j + 1, d - i, vars);
        }
    }

    fn extend(g: &Grid, m: &Matrix, k: usize) -> Output {
        let n = g.n - m.rank;
        let mut pivots = vec![Vector::new(); n];
        let mut standard = vec![];
        let mut cache = BTreeMap::<F, Vector>::new();
        let mut leads = Vec::<F>::new();
        let mut basis = vec![];
        let mut profile = vec![];
        let mut cost = Cost::default();
        let mut cols = 0;
        for d in 0..=n {
            let before = standard.len();
            let mut block = vec![];
            assert!(d <= 3);
            layer10(&mut block, [0; 10], 0, d, 3 + k);
            cols += block.len();
            for e in block {
                if leads.iter().any(|&h| (0..10).all(|j| h[j] <= e[j])) {
                    continue;
                }
                let mut v = if let Some(j) = e.iter().position(|&x| x != 0) {
                    let mut parent = e;
                    parent[j] -= 1;
                    apply(g, &cache[&parent], j, &mut cost, witness(k))
                } else {
                    let mut one = vec![0; g.n];
                    one[0] = 1;
                    one
                };
                for i in (0..g.n).rev() {
                    if v[i] != 0 && !m.rows[i].is_empty() {
                        subtract(&mut v, &m.rows[i], i, &mut cost);
                    }
                }
                let mut row: Vector = v
                    .iter()
                    .zip(&m.rows)
                    .filter_map(|(&x, p)| p.is_empty().then_some(x))
                    .collect();
                row.resize(2 * n + 1, 0);
                row[n + standard.len()] = 1;
                let mut independent = false;
                for i in (0..n).rev() {
                    if row[i] == 0 {
                        continue;
                    }
                    if pivots[i].is_empty() {
                        let inv = (1..13).find(|a| row[i] * a % 13 == 1).unwrap();
                        cost.inv += 1;
                        for x in &mut row {
                            if *x != 0 {
                                *x = *x * inv % 13;
                                cost.mul += 1;
                            }
                        }
                        pivots[i] = row.clone();
                        independent = true;
                        break;
                    }
                    subtract(&mut row, &pivots[i], i, &mut cost);
                }
                if independent {
                    standard.push(e);
                    cache.insert(e, v);
                } else {
                    assert_eq!(row[n + standard.len()], 1);
                    let mut terms = vec![term10(e, 1)];
                    for (&h, &x) in standard.iter().zip(&row[n..]) {
                        if x != 0 {
                            terms.push(term10(h, x));
                        }
                    }
                    basis.push(terms.join(" "));
                    leads.push(e);
                }
            }
            profile.push(standard.len() - before);
            if before == standard.len() {
                break;
            }
        }
        assert_eq!(standard.len(), n);
        assert_eq!(profile.last(), Some(&0));
        let d = profile.len() - 1;
        // Raw columns minus independent multiples of the graph heads.
        let quot = match d {
            1 => cols,
            2 => cols - k,
            3 => cols - k - k * (k + 3),
            _ => unreachable!(),
        };
        Output {
            profile,
            basis,
            cost,
            cols,
            quot,
        }
    }

    pub(super) fn panel() {
        println!("mask,t,dim,setup_mul,setup_add,setup_inv,aux,h1,h2,cap,profile,rows,cols,quot,mul,add,inv");
        for line in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
            let (mask, t) = line.split_once(',').unwrap();
            let mask: usize = mask.parse().unwrap();
            let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
            let g = Grid::new(xs.len(), &input::on(&xs));
            let a = adaptive(&g, &input::quartic(t.parse().unwrap()), Policy::First);

            let (k, h1, h2, cap) = select(&a.span);
            let result = extend(&g, &a.span, k);
            let c = g.grid.cost;
            println!(
                "{line},{},{},{},{},{k},{h1},{h2},{cap},{}",
                g.n - a.span.rank,
                c.mul + a.steps.mul + a.elimination.mul,
                c.sub + a.steps.sub + a.elimination.sub,
                c.inv + a.elimination.inv,
                result.csv()
            );
            for row in &result.basis {
                println!("R {row}");
            }
        }
    }
}
#[cfg(not(test))]
fn main() {
    cascade::panel()
}
#[test]
fn cascade_panel() {
    cascade::panel()
}
