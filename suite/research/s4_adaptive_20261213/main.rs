#[allow(dead_code)]
mod experiment {
    include!("../s4_symbolic_20261213/main.rs");
    use std::io::Write;

    #[derive(Clone, Copy, PartialEq)]
    enum Policy {
        Raw,
        Last,
        First,
        Low,
    }

    struct Trial {
        span: Matrix,
        tried: usize,
        skipped: usize,
        degree: usize,
        steps: Cost,
        elimination: Cost,
        conversion: Cost,
    }

    // Same charges as Matrix::insert, returning the newly normalized row.
    // A reversed input vector makes low grid columns pivot first.
    fn accept(m: &mut Matrix, mut v: Vector) -> Option<Vector> {
        for i in (0..v.len()).rev() {
            if v[i] == 0 {
                continue;
            }
            if !m.rows[i].is_empty() {
                subtract(&mut v, &m.rows[i], i, &mut m.cost);
                continue;
            }
            let inv = (1..13).find(|&x| v[i] * x % 13 == 1).unwrap();
            m.cost.inv += 1;
            for x in &mut v[..=i] {
                if *x != 0 {
                    *x = *x * inv % 13;
                    m.cost.mul += 1;
                }
            }
            m.rows[i] = v[..=i].to_vec();
            m.rank += 1;
            return Some(v);
        }
        None
    }

    fn adaptive(g: &Grid, q: &Poly, mode: Policy) -> Trial {
        let mut m = Matrix::new(g.n);
        let mut parents = BTreeMap::<E, Vector>::new();
        let mut leads = vec![];
        let mut steps = Cost::default();
        let (mut tried, mut skipped, mut degree) = (0, 0, 0);
        let mut pos = 0;
        while pos < g.n {
            let start = m.rank;
            degree = g.exps[pos].iter().sum::<usize>();
            while pos < g.n && g.exps[pos].iter().sum::<usize>() == degree {
                let e = g.exps[pos];
                pos += 1;
                if leads.iter().any(|&h| divides(h, e)) {
                    skipped += 1;
                    continue;
                }
                tried += 1;
                let mut v = if degree == 0 {
                    g.encode(q)[..g.n].to_vec()
                } else {
                    let j = if mode == Policy::First {
                        e.iter().position(|&x| x != 0)
                    } else {
                        e.iter().rposition(|&x| x != 0)
                    }
                    .unwrap();
                    let mut p = e;
                    p[j] -= 1;
                    g.step(&parents[&p], j, &mut steps)
                };
                if mode == Policy::Low {
                    v.reverse();
                }
                let raw = (mode == Policy::Raw).then(|| v.clone());
                if let Some(mut normalized) = accept(&mut m, v) {
                    if mode == Policy::Low {
                        normalized.reverse();
                    }
                    parents.insert(e, raw.unwrap_or(normalized));
                } else {
                    leads.push(e);
                }
            }
            if start == m.rank {
                break;
            }
        }
        assert_eq!(tried, parents.len() + leads.len());
        assert_eq!(m.rank, parents.len());
        assert_eq!(pos, tried + skipped);
        let elimination = m.cost;
        let mut conversion = Cost::default();
        if mode == Policy::Low {
            let mut high = Matrix::new(g.n);
            for mut row in m.rows.into_iter().filter(|v| !v.is_empty()) {
                row.resize(g.n, 0);
                row.reverse();
                high.insert(row);
            }
            assert_eq!(high.rank, m.rank);
            conversion = high.cost;
            m = high;
        }
        Trial {
            span: m,
            tried,
            skipped,
            degree,
            steps,
            elimination,
            conversion,
        }
    }

    // Independent membership check using direct suffix subtraction, without
    // either insertion routine. Inclusion and equal dimensions imply equality.
    fn compare(a: &Matrix, b: &Matrix) {
        assert_eq!(a.rank, b.rank);
        for row in &a.rows {
            if row.is_empty() {
                continue;
            }
            let mut r = row.clone();
            for i in (0..r.len()).rev() {
                let x = r[i];
                if x == 0 {
                    continue;
                }
                let pivot = &b.rows[i];
                assert_eq!(pivot.len(), i + 1);
                for j in 0..=i {
                    r[j] = (r[j] + (13 - x) * pivot[j]) % 13;
                }
            }
            assert!(r.iter().all(|&x| x == 0));
        }
    }

    pub(super) fn panel() {
        let mut out = std::io::BufWriter::new(std::fs::File::create_new("bases").unwrap());
        writeln!(out,"mask,t,dim,grid_mul,grid_add,grid_inv,image_mul,image_add,image_inv,plain,p_rows,p_cols,p_quot,p_mul,p_add,p_inv,graph,g_rows,g_cols,g_quot,g_mul,g_add,g_inv").unwrap();
        println!("mask,t,mode,rank,tried,skipped,degree,step_mul,elim_mul,elim_add,conv_mul,conv_add,p_mul,p_add,g_mul,g_add");
        for line in include_str!("../s4_symbolic_20261213/cases.csv").lines() {
            let (mask, t) = line.split_once(',').unwrap();
            let mask: usize = mask.parse().unwrap();
            let xs: Vec<i32> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
            let g = Grid::new(xs.len(), &input::on(&xs));
            let q = input::quartic(t.parse().unwrap());
            let base = image(&g, &q);
            let plain = build(&g, &base, false);
            let graph = build(&g, &base, true);
            writeln!(
                out,
                "{line},{},{},{},{},{}",
                g.n - base.rank,
                g.grid.cost.csv(),
                base.cost.csv(),
                plain.csv(),
                graph.csv()
            )
            .unwrap();
            for row in plain.basis.iter().chain(&graph.basis) {
                writeln!(out, "R {row}").unwrap();
            }
            for (name, mode) in [
                ("raw", Policy::Raw),
                ("last", Policy::Last),
                ("first", Policy::First),
                ("low", Policy::Low),
            ] {
                let a = adaptive(&g, &q, mode);
                compare(&a.span, &base);
                let p = build(&g, &a.span, false);
                let z = build(&g, &a.span, true);
                assert_eq!(p.basis, plain.basis);
                assert_eq!(z.basis, graph.basis);
                assert_eq!(p.profile, plain.profile);
                assert_eq!(z.profile, graph.profile);
                assert_eq!(a.steps.mul, a.steps.sub);
                assert_eq!(a.steps.inv, 0);
                assert_eq!(a.elimination.inv, base.rank);
                assert_eq!(
                    a.conversion.inv,
                    if mode == Policy::Low { base.rank } else { 0 }
                );
                assert_eq!(p.cost.inv, g.n - base.rank);
                assert_eq!(z.cost.inv, p.cost.inv);
                println!(
                    "{line},{name},{},{},{},{},{},{},{},{},{},{},{},{},{}",
                    base.rank,
                    a.tried,
                    a.skipped,
                    a.degree,
                    a.steps.mul,
                    a.elimination.mul,
                    a.elimination.sub,
                    a.conversion.mul,
                    a.conversion.sub,
                    p.cost.mul,
                    p.cost.sub,
                    z.cost.mul,
                    z.cost.sub
                );
            }
        }
        out.flush().unwrap();
    }
}
#[cfg(not(test))]
fn main() {
    experiment::panel()
}
#[test]
fn adaptive_image() {
    experiment::panel()
}
