// See prepare.sh for the pinned extraction of the #2808 image routine.
#![allow(dead_code)]
mod double {
    include!("core.inc");
    type F = [usize; 5];
    fn term5(e: F, x: i32) -> String {
        format!("{x},{},{},{},{},{}", e[0], e[1], e[2], e[3], e[4])
    }

    fn extend(g: &Grid, m: &Matrix, second: usize) -> Output {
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
            for l in 0..=d {
                for k in 0..=d - l {
                    for [i, j, h, _] in layer(d - k - l) {
                        block.push([i, j, h, k, l]);
                    }
                }
            }
            block.sort_unstable();
            cols += block.len();
            for e in block {
                if leads.iter().any(|&h| (0..5).all(|j| h[j] <= e[j])) {
                    continue;
                }
                let mut v = if let Some(j) = e.iter().position(|&x| x != 0) {
                    let mut parent = e;
                    parent[j] -= 1;
                    if j < 4 {
                        times(g, &cache[&parent], j, &mut cost)
                    } else {
                        let u = g.step(&cache[&parent], 0, &mut cost);
                        g.step(&u, second, &mut cost)
                    }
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
                    let mut terms = vec![term5(e, 1)];
                    for (&h, &x) in standard.iter().zip(&row[n..]) {
                        if x != 0 {
                            terms.push(term5(h, x));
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
        let b = |j: usize| (1..=5).fold(1, |x, i| x * (j + i) / i);
        assert_eq!(cols, b(d));
        let quot =
            cols - 2 * d.checked_sub(2).map(b).unwrap_or(0) + d.checked_sub(4).map(b).unwrap_or(0);
        Output {
            profile,
            basis,
            cost,
            cols,
            quot,
        }
    }
    pub(super) fn paired() {
        println!("mask,t,dim,setup_mul,setup_add,setup_inv,one,o_rows,o_cols,o_quot,o_mul,o_add,o_inv,uv,t_rows,t_cols,t_quot,t_mul,t_add,t_inv,uu,s_rows,s_cols,s_quot,s_mul,s_add,s_inv");
        for line in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
            let (mask, t) = line.split_once(',').unwrap();
            let mask: usize = mask.parse().unwrap();
            let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
            let g = Grid::new(xs.len(), &input::on(&xs));
            let a = adaptive(&g, &input::quartic(t.parse().unwrap()), Policy::First);
            let p = build(&g, &a.span, true);
            let z = extend(&g, &a.span, 1);
            let y = extend(&g, &a.span, 0);
            let c = g.grid.cost;
            println!(
                "{line},{},{},{},{},{},{},{}",
                g.n - a.span.rank,
                c.mul + a.steps.mul + a.elimination.mul,
                c.sub + a.steps.sub + a.elimination.sub,
                c.inv + a.elimination.inv,
                p.csv(),
                z.csv(),
                y.csv()
            );
            for row in p.basis.iter().chain(&z.basis).chain(&y.basis) {
                println!("R {row}");
            }
        }
    }
}
#[cfg(not(test))]
fn main() {
    double::paired()
}
#[test]
fn two_graphs() {
    double::paired()
}
