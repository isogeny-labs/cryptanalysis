include!("algebra.rs");

fn image(g: &Grid, q: &Poly) -> Matrix {
    let mut m = Matrix::new(g.n);
    let mut rem = BTreeMap::<E, Vector>::new();
    for &e in &g.exps[..g.n] {
        let v = if let Some(j) = e.iter().rposition(|&x| x != 0) {
            let mut a = e;
            a[j] -= 1;
            g.step(&rem[&a], j, &mut m.cost)
        } else {
            assert!(q.keys().all(|&x| g.ids[&x] < g.n));
            g.encode(q)[..g.n].to_vec()
        };
        m.insert(v.clone());
        rem.insert(e, v);
    }
    m
}

fn times(g: &Grid, v: &[i32], j: usize, c: &mut Cost) -> Vector {
    if j < 3 {
        return g.step(v, j, c);
    }
    let y = g.step(v, 1, c);
    let r = g.step(v, 2, c);
    let mut a = g.step(&y, 1, c);
    let b = g.step(&y, 2, c);
    let d = g.step(&r, 2, c);
    for (row, factor) in [(b, 6), (d, 3)] {
        for (x, t) in a.iter_mut().zip(row) {
            if t != 0 {
                *x = mod13(*x + factor * t);
                c.mul += 1;
                c.sub += 1;
            }
        }
    }
    a
}
fn divides(a: E, b: E) -> bool {
    (0..4).all(|j| a[j] <= b[j])
}
fn term_line(e: E, x: i32) -> String {
    format!("{x},{},{},{},{}", e[0], e[1], e[2], e[3])
}
struct Output {
    profile: Vec<usize>,
    basis: Vec<String>,
    cost: Cost,
    cols: usize,
    quot: usize,
}
impl Output {
    fn csv(&self) -> String {
        let gains = self
            .profile
            .iter()
            .map(usize::to_string)
            .collect::<Vec<_>>()
            .join(":");
        format!(
            "{gains},{},{},{},{}",
            self.basis.len(),
            self.cols,
            self.quot,
            self.cost.csv()
        )
    }
}
// Only the grid, image and choice of generators reach this function.
fn build(g: &Grid, m: &Matrix, graph: bool) -> Output {
    let n = g.n - m.rank;
    let mut pivots = vec![Vector::new(); n];
    let mut standard = vec![];
    let mut cache = BTreeMap::<E, Vector>::new();
    let mut leads = Vec::<E>::new();
    let mut basis = vec![];
    let mut profile = vec![];
    let mut cost = Cost::default();
    let mut cols = 0;
    for d in 0..=n {
        let before = standard.len();
        let mut block = vec![];
        for k in 0..=if graph { d } else { 0 } {
            for mut e in layer(d - k) {
                e[3] = k;
                block.push(e);
            }
        }
        block.sort_unstable();
        cols += block.len();
        for e in block {
            if leads.iter().any(|&h| divides(h, e)) {
                continue;
            }
            let mut v = if let Some(j) = e.iter().position(|&x| x != 0) {
                let mut parent = e;
                parent[j] -= 1;
                times(g, &cache[&parent], j, &mut cost)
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
                let mut terms = vec![term_line(e, 1)];
                for (&h, &x) in standard.iter().zip(&row[n..]) {
                    if x != 0 {
                        terms.push(term_line(h, x));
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
    let quot = if graph {
        (1..=profile.len()).map(|i| i * i).sum()
    } else {
        cols
    };
    Output {
        profile,
        basis,
        cost,
        cols,
        quot,
    }
}

fn run() {
    println!("mask,t,dim,grid_mul,grid_add,grid_inv,image_mul,image_add,image_inv,plain,p_rows,p_cols,p_quot,p_mul,p_add,p_inv,graph,g_rows,g_cols,g_quot,g_mul,g_add,g_inv");
    for line in include_str!("cases.csv").lines() {
        let (mask, t) = line.split_once(',').unwrap();
        let mask: usize = mask.parse().unwrap();
        let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
        assert_eq!(xs.len(), 11);
        let g = Grid::new(xs.len(), &input::on(&xs));
        let m = image(&g, &input::quartic(t.parse().unwrap()));
        let p = build(&g, &m, false);
        let z = build(&g, &m, true);
        println!(
            "{line},{},{},{},{},{}",
            g.n - m.rank,
            g.grid.cost.csv(),
            m.cost.csv(),
            p.csv(),
            z.csv()
        );
        for row in p.basis.iter().chain(&z.basis) {
            println!("R {row}");
        }
    }
}
#[cfg(not(test))]
fn main() {
    run()
}
#[test]
fn symbolic() {
    run()
}
