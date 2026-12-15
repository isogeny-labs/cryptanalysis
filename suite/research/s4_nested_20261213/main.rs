// See the preparation script in s4_double_20261213 for the pinned extraction of the #2808 image routine.
#![allow(dead_code)]
mod nested {
    include!("core.inc");
    type F = [usize; 10];
    fn term10(e: F, x: i32) -> String {
        let mut line = x.to_string();
        for a in e {
            line.push_str(&format!(",{a}"));
        }
        line
    }

    // Slots 0..2 are u,v,r and 3..5 their squares.
    const FORMS: [&[(usize, usize, i32)]; 4] = [
        &[(3, 3, 1), (1, 4, 3), (3, 4, 11)],
        &[(4, 4, 1), (1, 4, 2), (1, 5, 1)],
        &[(5, 5, 1), (1, 5, 1), (0, 3, 1)],
        &[(3, 4, 7), (2, 3, 10)],
    ];
    fn apply(g: &Grid, v: &[i32], j: usize, c: &mut Cost) -> Vector {
        if j < 3 {
            return g.step(v, j, c);
        }
        if j < 6 {
            return g.step(&g.step(v, j - 3, c), j - 3, c);
        }
        let mut out = vec![0; g.n];
        for &(a, b, k) in FORMS[j - 6] {
            let w = apply(g, v, a, c);
            for (x, t) in out.iter_mut().zip(apply(g, &w, b, c)) {
                if t != 0 {
                    *x = mod13(*x + k * t);
                    c.mul += 1;
                    c.sub += 1;
                }
            }
        }
        out
    }

    fn layer10(block: &mut Vec<F>, mut e: F, j: usize, d: usize) {
        if j == 9 {
            e[j] = d;
            block.push(e);
            return;
        }
        for i in 0..=d {
            e[j] = i;
            layer10(block, e, j + 1, d - i);
        }
    }

    fn extend(g: &Grid, m: &Matrix) -> Output {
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
            layer10(&mut block, [0; 10], 0, d);
            cols += block.len();
            for e in block {
                if leads.iter().any(|&h| (0..10).all(|j| h[j] <= e[j])) {
                    continue;
                }
                let mut v = if let Some(j) = e.iter().position(|&x| x != 0) {
                    let mut parent = e;
                    parent[j] -= 1;
                    apply(g, &cache[&parent], j, &mut cost)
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
            2 => cols - 7,
            3 => cols - 7 - 70,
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
        println!("mask,t,dim,setup_mul,setup_add,setup_inv,profile,rows,cols,quot,mul,add,inv");
        for line in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
            let (mask, t) = line.split_once(',').unwrap();
            let mask: usize = mask.parse().unwrap();
            let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
            let g = Grid::new(xs.len(), &input::on(&xs));
            let a = adaptive(&g, &input::quartic(t.parse().unwrap()), Policy::First);

            let result = extend(&g, &a.span);
            let c = g.grid.cost;
            println!(
                "{line},{},{},{},{},{}",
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
    nested::panel()
}
#[test]
fn nested_panel() {
    nested::panel()
}
