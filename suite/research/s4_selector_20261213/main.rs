// See the preparation script in s4_double_20261213 for the pinned extraction of the #2808 image routine.
#![allow(dead_code)]
mod selector {
    include!("core.inc");
    type F = [usize; 7];
    fn term7(e: F, x: i32) -> String {
        format!(
            "{x},{},{},{},{},{},{},{}",
            e[0], e[1], e[2], e[3], e[4], e[5], e[6]
        )
    }

    fn extend(g: &Grid, m: &Matrix, aux: usize) -> Output {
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
            for a in 0..=if aux >= 4 { d } else { 0 } {
                for b in 0..=if aux >= 3 { d - a } else { 0 } {
                    for l in 0..=if aux >= 2 { d - b - a } else { 0 } {
                        for k in 0..=if aux >= 1 { d - l - b - a } else { 0 } {
                            for [i, j, h, _] in layer(d - k - l - b - a) {
                                block.push([i, j, h, k, l, b, a]);
                            }
                        }
                    }
                }
            }
            block.sort_unstable();
            cols += block.len();
            for e in block {
                if leads.iter().any(|&h| (0..7).all(|j| h[j] <= e[j])) {
                    continue;
                }
                let mut v = if let Some(j) = e.iter().position(|&x| x != 0) {
                    let mut parent = e;
                    parent[j] -= 1;
                    if j < 4 {
                        times(g, &cache[&parent], j, &mut cost)
                    } else {
                        if j == 6 {
                            let u = g.step(&cache[&parent], 0, &mut cost);
                            g.step(&u, 1, &mut cost)
                        } else if j == 5 {
                            let r = g.step(&cache[&parent], 2, &mut cost);
                            g.step(&r, 2, &mut cost)
                        } else {
                            let u = g.step(&cache[&parent], 0, &mut cost);
                            g.step(&u, 0, &mut cost)
                        }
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
                    let mut terms = vec![term7(e, 1)];
                    for (&h, &x) in standard.iter().zip(&row[n..]) {
                        if x != 0 {
                            terms.push(term7(h, x));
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
        let c = |n: usize| (n + 1) * (n + 2) * (n + 3) / 6;
        let weights: &[usize] = match aux {
            0 => &[1],
            1 => &[1, 1],
            2 => &[1, 2, 1],
            3 => &[1, 3, 3, 1],
            4 => &[1, 3, 2],
            _ => unreachable!(),
        };
        let quot = weights
            .iter()
            .enumerate()
            .filter(|(i, _)| *i <= d)
            .map(|(i, x)| {
                x * if aux == 4 {
                    c(d - i) * (d - i + 4) / 4
                } else {
                    c(d - i)
                }
            })
            .sum();
        Output {
            profile,
            basis,
            cost,
            cols,
            quot,
        }
    }

    fn csv(v: &[usize]) -> String {
        v.iter().map(usize::to_string).collect::<Vec<_>>().join(":")
    }

    // Inputs are only the high-pivot echelon pattern and its dimension.
    fn select(m: &Matrix) -> (usize, Vec<usize>, Vec<usize>, usize) {
        let n = m.rows.len() - m.rank;
        assert_eq!(m.rows.len(), count(10));
        let mut gains = vec![0usize; 12];
        let mut lo = 0;
        let mut adds = 0;
        for d in 0..=10 {
            let end = count(d);
            for r in &m.rows[lo..end] {
                if r.is_empty() {
                    gains[d] += 1;
                    adds += 1;
                }
            }
            lo = end;
        }
        let d = gains.iter().position(|&x| x == 0).unwrap();
        assert!(d > 0 && gains[d..].iter().all(|&x| x == 0));
        gains.truncate(d + 1);
        let j = d / 2;
        let mut bound = gains[..=j].to_vec();
        for i in 1..=j {
            bound[i] += bound[i - 1];
            adds += 1;
        }
        let mut caps = vec![bound[j]];
        while bound[j] < n {
            assert!(caps.len() <= 4, "no supported prefix reaches the bound");
            for i in (1..=j).rev() {
                bound[i] += bound[i - 1];
                adds += 1;
            }
            caps.push(bound[j]);
        }
        (caps.len() - 1, gains, caps, adds)
    }
    pub(super) fn panel() {
        println!("mask,t,dim,setup_mul,setup_add,setup_inv,aux,plain,caps,integer_add,profile,rows,cols,quot,mul,add,inv");
        for line in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
            let (mask, t) = line.split_once(',').unwrap();
            let mask: usize = mask.parse().unwrap();
            let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
            let g = Grid::new(xs.len(), &input::on(&xs));
            let a = adaptive(&g, &input::quartic(t.parse().unwrap()), Policy::First);

            let (k, h, caps, adds) = select(&a.span);
            let result = extend(&g, &a.span, k);
            assert_eq!(result.profile.len(), (h.len() - 1) / 2 + 2);
            let c = g.grid.cost;
            println!(
                "{line},{},{},{},{},{k},{},{},{adds},{}",
                g.n - a.span.rank,
                c.mul + a.steps.mul + a.elimination.mul,
                c.sub + a.steps.sub + a.elimination.sub,
                c.inv + a.elimination.inv,
                csv(&h),
                csv(&caps),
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
    selector::panel()
}
#[test]
fn minimum_prefix() {
    selector::panel()
}
