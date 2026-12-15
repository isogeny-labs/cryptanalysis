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
        let retained = plus(sel.thin, plus(sel.tail, sel.finish));
        assert_eq!(sel.profile[8], 21);
        let (cap, reference, full_cost, eight) = direct_check(g, &base, &rem);
        let mut steps = Cost::default();
        let mut expanded = copy(&sel.lifted);
        for k in 8..=cap {
            for e in layer(k) {
                let v = step(e, &rem, &mut steps);
                expanded.insert(v.clone());
                rem.insert(e, v);
            }
        }
        // The old pivots remain fixed. New pivot rows give a filtered complement.
        let mut candidates = Vec::new();
        let mut hist = vec![0usize; 11];
        for (i, r) in expanded.rows.iter().enumerate() {
            if r.is_empty() || !sel.lifted.rows[i].is_empty() {
                continue;
            }
            let degree = deg(g.exps[i]);
            hist[degree] += 1;
            if degree <= 8 {
                let mut v = r.clone();
                v.resize(g.n, 0);
                candidates.push((degree, v));
            }
        }
        assert_eq!(expanded.rank, reference.rank);
        assert_eq!(g.profile(&expanded).0, g.profile(&reference).0);
        for r in expanded.rows.iter().filter(|v| !v.is_empty()) {
            assert!(reduce(r.clone(), &reference, &mut Cost::default())
                .iter()
                .all(|&a| a == 0));
        }
        let mut block = Matrix::new(layer(8).len());
        for r in &sel.lifted.rows {
            add_eight(g, &mut block, r);
        }
        let gap = block.rows.len() - block.rank;
        assert_eq!(gap, 21);
        let mut capacity = 0;
        let mut bound = 0;
        for (a, _) in &candidates {
            if capacity >= gap {
                break;
            }
            capacity += layer(8 - *a).len();
            bound += 1;
        }
        assert!(capacity >= gap);
        let mut work = plus(plus(steps, expanded.cost), block.cost);
        let mut best = vec![];
        let mut trial = 0;
        let mut seed = 1u64;
        for attempt in 0..=32 {
            let mut picked = vec![];
            let mut b = copy(&block);
            for (i, (d, r)) in candidates.iter().enumerate() {
                let mut v = r.clone();
                if attempt > 0 {
                    for (j, (e, a)) in candidates.iter().enumerate() {
                        if i == j || d != e {
                            continue;
                        }
                        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let scale = ((seed >> 32) % 13) as i32;
                        if scale != 0 {
                            for (x, &y) in v.iter_mut().zip(a) {
                                if y != 0 {
                                    *x = mod13(*x - scale * y);
                                    work.mul += 1;
                                    work.sub += 1;
                                }
                            }
                        }
                    }
                }
                let before = b.rank;
                add_eight(g, &mut b, &v);
                if b.rank > before {
                    picked.push(v);
                }
                if b.rank == b.rows.len() {
                    break;
                }
            }
            work = plus(work, b.cost);
            if b.rank == b.rows.len() && (best.is_empty() || picked.len() < best.len()) {
                best = picked;
                trial = attempt;
            }
            if best.len() == bound {
                break;
            }
        }
        assert!(best.len() >= bound);
        let mut final_span = copy(&sel.lifted);
        let mut degrees = vec![];
        for v in &best {
            assert!(reduce(v.clone(), &reference, &mut Cost::default())
                .iter()
                .all(|&x| x == 0));
            degrees.push(deg(g.exps[v.iter().rposition(|&x| x != 0).unwrap()]));
            final_span.insert(v.clone());
        }
        let (p, c) = g.profile(&final_span);
        assert!(p.len() <= 9);
        assert_eq!(final_span.rank, sel.lifted.rank + best.len());
        let replay = plus(final_span.cost, c);
        let full = g.profile(&reference).0;
        println!(
            "{mask},{t},{cap},{eight},{},{bound},{},{trial},{},{},{},{},{},{},{},{}",
            list(&hist),
            best.len(),
            list(&degrees),
            list(&p),
            list(&full),
            retained.csv(),
            work.csv(),
            replay.csv(),
            full_cost.csv(),
            reference.rank
        );
    }
    // Direct filtration uses the last dividing variable. It never inserts
    // the twelve retained rows and does not use the selection block.
    fn direct_check(
        g: &Grid,
        base: &Matrix,
        parents: &BTreeMap<E, Vector>,
    ) -> (usize, Matrix, Cost, usize) {
        let mut m = copy(base);
        let mut rem = parents.clone();
        let mut c = Cost::default();
        let mut eight = 0;
        for k in 8..=10 {
            for e in layer(k) {
                let j = e.iter().rposition(|&x| x > 0).unwrap();
                let mut a = e;
                a[j] -= 1;
                let v = g.step(&rem[&a], j, &mut c);
                m.insert(v.clone());
                rem.insert(e, v);
            }
            let (p, h) = g.profile(&m);
            if k == 8 {
                eight = p.get(8).copied().unwrap_or(0);
            }
            if p.len() <= 9 {
                let cost = plus(plus(c, m.cost), h);
                return (k, m, cost, eight);
            }
        }
        panic!("full grid never reaches degree eight")
    }
    fn add_eight(g: &Grid, m: &mut Matrix, r: &[i32]) {
        let d = 8;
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
    pub(super) fn panel() {
        println!("mask,t,cap,cap8_gap,pivots,bound,selected,trial,degrees,profile,full_profile,retained_mul,retained_sub,retained_inv,search_mul,search_sub,search_inv,replay_mul,replay_sub,replay_inv,full_mul,full_sub,full_inv,rank");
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
fn eights() {
    study::panel()
}
