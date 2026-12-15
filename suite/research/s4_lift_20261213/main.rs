// Coefficient construction and the older normal-form reference are pinned.
#[allow(dead_code)]
mod input {
    include!("../s4_bucket_check_20261213/main.rs");
    pub(super) fn on(xs: &[i32]) -> Vec<Poly> {
        let w = xs.len();
        let mut rows = Vec::new();
        for i in 0..=w {
            for j in i..=w {
                let mut g = term([0; 4]);
                for d in 0..w {
                    let x = xs[d];
                    let cs = match usize::from(d == i) + usize::from(d == j) {
                        0 => [x * x * x, -x * x, x, -1],
                        1 => [3 * x * x, -2 * x, 1, 0],
                        _ => [3 * x, -1, 0, 0],
                    };
                    let mut factor = Poly::new();
                    for (k, c) in cs.into_iter().enumerate() {
                        let mut e = [0; 4];
                        if k > 0 {
                            e[k - 1] = 1;
                        }
                        add(&mut factor, e, c);
                    }
                    g = product(&g, &factor);
                }
                rows.push(g);
            }
        }
        rows
    }

    pub(super) fn generators(w: usize) -> Vec<Poly> {
        grid(w)
    }
    pub(super) fn quartic(t: i32) -> Poly {
        Transform::new(&[0, 1, 2, 3, 4]).convert(|[i, j, k]| s4(i as i32, j as i32, k as i32, t))
    }
}
#[allow(dead_code)]
mod study {
    include!("../s4_threshold_20261213/main.rs");
    fn copy(m: &Matrix) -> Matrix {
        Matrix {
            rows: m.rows.clone(),
            rank: m.rank,
            cost: Cost::default(),
        }
    }
    fn reduce(mut v: Vector, m: &Matrix, c: &mut Cost) -> Vector {
        for i in (0..v.len()).rev() {
            if v[i] != 0 && !m.rows[i].is_empty() {
                subtract(&mut v, &m.rows[i], i, c);
            }
        }
        v
    }
    fn add(g: &Grid, m: &mut Matrix, r: &[i32]) {
        let d = g.w - 2;
        let Some(i) = r.iter().rposition(|&x| x != 0) else {
            return;
        };
        let a = deg(g.exps[i]);
        if a > d {
            return;
        }
        for s in layer(d - a) {
            let mut v = vec![0; m.rows.len()];
            for j in (0..=i).rev().take_while(|&j| deg(g.exps[j]) == a) {
                if r[j] != 0 {
                    let e = std::array::from_fn(|k| g.exps[j][k] + s[k]);
                    v[g.ids[&e] - count(d - 1)] = r[j];
                }
            }
            m.insert(v);
        }
    }
    fn plus(a: Cost, b: Cost) -> Cost {
        Cost {
            mul: a.mul + b.mul,
            sub: a.sub + b.sub,
            inv: a.inv + b.inv,
        }
    }
    fn cells(m: &Matrix) -> usize {
        m.rows.iter().map(Vec::len).sum()
    }
    fn parent(mut e: E) -> (E, usize) {
        let j = e.iter().position(|&x| x != 0).unwrap();
        e[j] -= 1;
        (e, j)
    }
    // Input occupies [start, count(11)). No coefficient below start is read.
    fn eliminate(g: &Grid, base: &Matrix, mut a: Vector, start: usize, c: &mut Cost) -> Vector {
        for i in (start..g.exps.len()).rev() {
            let row = if i >= g.n {
                &g.grid.rows[i]
            } else {
                &base.rows[i]
            };
            if !row.is_empty() && a[i - start] != 0 {
                subtract(&mut a, &row[start..], i - start, c);
            }
        }
        a.truncate(g.n - start);
        a
    }
    fn shifted(g: &Grid, rem: &BTreeMap<E, Vector>, e: E, start: usize) -> Vector {
        let (p, j) = parent(e);
        let mut a = vec![0; g.exps.len() - start];
        for (i, &x) in rem[&p].iter().enumerate().skip(count(6)) {
            if x != 0 {
                let mut f = g.exps[i];
                f[j] += 1;
                a[g.ids[&f] - start] = x;
            }
        }
        a
    }
    fn lift(
        g: &Grid,
        base: &Matrix,
        rem: &BTreeMap<E, Vector>,
        coeff: &[i32],
        c: &mut Cost,
    ) -> Vector {
        let mut a = vec![0; g.exps.len()];
        for (e, &b) in layer(8).into_iter().zip(coeff) {
            if b == 0 {
                continue;
            }
            let (p, j) = parent(e);
            for (i, &x) in rem[&p].iter().enumerate() {
                if x != 0 {
                    let mut f = g.exps[i];
                    f[j] += 1;
                    let k = g.ids[&f];
                    a[k] = mod13(a[k] - (13 - b) * x);
                    c.mul += 1;
                    c.sub += 1;
                }
            }
        }
        eliminate(g, base, a, 0, c)
    }
    fn target(g: &Grid, base: &Matrix) -> Matrix {
        let mut b = Matrix::new(layer(9).len());
        for r in &base.rows {
            add(g, &mut b, r);
        }
        assert_eq!(b.rows.len() - b.rank, 30);
        b
    }
    struct Select {
        pivots: Matrix,
        free: Vec<usize>,
        selected: Vec<usize>,
        lifted: Matrix,
        profile: Vec<usize>,
        thin: Cost,
        tail: Cost,
        finish: Cost,
        selection_cells: usize,
        support: usize,
    }
    fn selective(g: &Grid, base: &Matrix, rem: &BTreeMap<E, Vector>) -> Select {
        let start = count(7);
        let free: Vec<_> = (start..g.n).filter(|&i| base.rows[i].is_empty()).collect();
        let mut pivots = Matrix::new(45 + free.len());
        let mut thin = Cost::default();
        for (i, e) in layer(8).into_iter().enumerate() {
            let v = eliminate(g, base, shifted(g, rem, e, start), start, &mut thin);
            let mut row = vec![0; 45];
            row[i] = 1;
            row.extend(free.iter().map(|&k| v[k - start]));
            pivots.insert(row);
        }
        assert_eq!(pivots.rank, 45);
        assert!(pivots.rows[..45].iter().all(Vec::is_empty));
        let mut b = target(g, base);
        let mut selected = vec![];
        let mut used = [false; 45];
        for (j, &i) in free.iter().enumerate() {
            let r = &pivots.rows[45 + j];
            if r.is_empty() || deg(g.exps[i]) > 9 {
                continue;
            }
            let mut head = vec![0; i + 1];
            for (&k, &x) in free.iter().zip(&r[45..]) {
                head[k] = x;
            }
            let prev = b.rank;
            add(g, &mut b, &head);
            if b.rank > prev {
                selected.push(j);
                for (u, &x) in used.iter_mut().zip(r) {
                    *u |= x != 0;
                }
            }
            if b.rank == b.rows.len() {
                break;
            }
        }
        assert_eq!(selected.len(), 12);
        assert_eq!(b.rank, b.rows.len());
        assert_eq!(
            selected
                .iter()
                .filter(|&&j| deg(g.exps[free[j]]) == 8)
                .count(),
            9
        );
        let support = used.into_iter().filter(|x| *x).count();
        assert_eq!(support, 45);
        thin = plus(thin, plus(b.cost, pivots.cost));
        let selection_cells = cells(&pivots) + cells(&b);
        drop(b);
        let mut lifted = copy(base);
        let mut tail = Cost::default();
        for &j in &selected {
            let r = &pivots.rows[45 + j];
            let v = lift(g, base, rem, &r[..45], &mut tail);
            assert_eq!(v.iter().rposition(|&x| x != 0), Some(free[j]));
            lifted.insert(v);
        }
        let (profile, c) = g.profile(&lifted);
        assert_eq!(profile.len(), 10);
        let finish = plus(lifted.cost, c);
        Select {
            pivots,
            free,
            selected,
            lifted,
            profile,
            thin,
            tail,
            finish,
            selection_cells,
            support,
        }
    }
    fn case(g: &Grid, mask: u32, t: i32) {
        let w = g.w;
        let q = super::input::quartic(t);
        let mut base = Matrix::new(g.n);
        let mut rem = BTreeMap::<E, Vector>::new();
        let step = |e: E, prev: &BTreeMap<E, Vector>, cost: &mut Cost| {
            let j = e.iter().position(|&x| x > 0).unwrap();
            let mut f = e;
            f[j] -= 1;
            g.step(&prev[&f], j, cost)
        };
        for k in 0..=w - 4 {
            for e in layer(k) {
                let v = if k == 0 {
                    g.encode(&q)[..g.n].to_vec()
                } else {
                    step(e, &rem, &mut Cost::default())
                };
                base.insert(v.clone());
                rem.insert(e, v);
            }
        }
        let sel = selective(g, &base, &rem);
        // Full affine reference begins only after constructing the twelve rows.
        let mut direct = copy(&base);
        let mut proj = Matrix::new(g.n);
        let mut steps = Cost::default();
        let mut project = Cost::default();
        let mut prefix = Cost::default();
        let mut pc = 0;
        for (i, e) in layer(8).into_iter().enumerate() {
            let v = step(e, &rem, &mut steps);
            direct.insert(v.clone());
            proj.insert(reduce(v, &base, &mut project));
            if i == 35 {
                let (p, h) = g.profile(&direct);
                assert_eq!(p.len(), 10);
                prefix = plus(steps, plus(direct.cost, h));
                pc = cells(&direct) - cells(&base);
            }
        }
        let (p, h) = g.profile(&direct);
        assert_eq!(p.len(), 10);
        let full = plus(steps, plus(direct.cost, h));
        let mut b = target(g, &base);
        let mut ids = vec![];
        let mut reference = copy(&base);
        assert_eq!(proj.rank, 45);
        for (i, r) in proj.rows.iter().enumerate().filter(|(_, r)| !r.is_empty()) {
            let j = sel.free.binary_search(&i).unwrap();
            let small = &sel.pivots.rows[45 + j];
            assert_eq!(small.len(), 46 + j);
            let mut expanded = vec![0; i + 1 - count(7)];
            for (&k, &x) in sel.free.iter().zip(&small[45..]) {
                expanded[k - count(7)] = x;
            }
            assert_eq!(&r[count(7)..], expanded);
            if b.rank == b.rows.len() {
                continue;
            }
            let prev = b.rank;
            add(g, &mut b, r);
            if b.rank > prev {
                ids.push(j);
                assert_eq!(r, &sel.lifted.rows[i]);
                let mut v = r.clone();
                v.resize(g.n, 0);
                reference.insert(v);
            }
        }
        assert_eq!(ids, sel.selected);
        let (p, h) = g.profile(&reference);
        assert_eq!(p, sel.profile);
        assert_eq!(sel.lifted.rows, reference.rows);
        let projected = plus(
            plus(steps, project),
            plus(proj.cost, plus(b.cost, plus(reference.cost, h))),
        );
        let total = plus(sel.thin, plus(sel.tail, sel.finish));
        let lifted_cells = cells(&sel.lifted) - cells(&base);
        let full_cells = cells(&direct) - cells(&base);
        let projected_cells = cells(&proj) + cells(&b);
        println!(
            "{mask},{t},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            sel.free.len(),
            sel.support,
            sel.thin.mul,
            sel.tail.mul,
            sel.finish.mul,
            total.csv(),
            projected.csv(),
            full.csv(),
            prefix.csv(),
            sel.selection_cells,
            lifted_cells,
            projected_cells,
            full_cells,
            pc,
            list(&ids),
            list(&sel.profile),
            cells(&sel.pivots),
            proj.rank
        );
    }
    pub(super) fn panel() {
        println!("mask,t,free,support,thin_mul,lift_mul,finish_mul,total_mul,total_sub,total_inv,projected_mul,projected_sub,projected_inv,full_mul,full_sub,full_inv,prefix_mul,prefix_sub,prefix_inv,selection_cells,output_cells,projected_cells,full_cells,prefix_cells,indices,profile,tagged_cells,rank");
        let mut total = 0;
        for mask in 0u32..8192 {
            if mask.count_ones() != 11 {
                continue;
            }
            let xs: Vec<_> = (0..13).filter(|&j| mask & (1 << j) != 0).collect();
            let g = Grid::new(11, &super::input::on(&xs));
            for s in include_str!("../s4_support_20261213/results.csv")
                .lines()
                .skip(1)
            {
                let a: Vec<_> = s.split(',').collect();
                if a[0] == mask.to_string() {
                    case(&g, mask, a[1].parse().unwrap());
                    total += 1;
                }
            }
        }
        assert_eq!(total, 891);
    }
}
#[test]
fn lifts() {
    study::panel()
}
