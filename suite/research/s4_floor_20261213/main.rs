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
    fn add(g: &Grid, m: &mut Matrix, r: &[i32], d: usize) {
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
    type Point = [i32; 3];
    fn survivors(xs: &[i32], t: i32) -> Vec<Point> {
        let mut out = BTreeSet::new();
        for (i, &x) in xs.iter().enumerate() {
            for (j, &y) in xs.iter().enumerate().skip(i) {
                let [a, b, c] = quadratic(x, y);
                for &z in &xs[j..] {
                    let [d, e, f] = quadratic(z, t);
                    if mod13((a * f - d * c).pow(2) - (a * e - d * b) * (b * f - e * c)) == 0 {
                        assert!(out.insert([
                            mod13(x + y + z),
                            mod13(x * y + x * z + y * z),
                            mod13(x * y * z)
                        ]));
                    }
                }
            }
        }
        out.into_iter().collect()
    }
    fn select(g: &Grid, base: &Matrix, pool: &Matrix, d: usize) -> (usize, usize, Cost) {
        let mut block = Matrix::new(layer(d).len());
        for r in &base.rows {
            add(g, &mut block, r, d);
        }
        let mut selected = copy(base);
        for (i, r) in pool.rows.iter().enumerate() {
            if block.rank == block.rows.len() {
                break;
            }
            if r.is_empty() || !base.rows[i].is_empty() || deg(g.exps[i]) > d {
                continue;
            }
            let rank = block.rank;
            add(g, &mut block, r, d);
            if rank < block.rank {
                let mut v = r.clone();
                v.resize(g.n, 0);
                selected.insert(v);
            }
        }
        assert_eq!(block.rank, block.rows.len());
        let (p, c) = g.profile(&selected);
        assert!(p.len() <= d + 1);
        (
            selected.rank - base.rank,
            p.len() - 1,
            plus(c, plus(block.cost, selected.cost)),
        )
    }
    // Tag each evaluation row with the corresponding monomial. Point columns
    // pivot first. A pivot among tags yields a polynomial vanishing on the input.
    fn interpolate(
        g: &Grid,
        pts: &[Point],
        base: &Matrix,
        full: &Matrix,
        goal: &[usize],
    ) -> (usize, Cost) {
        let d = goal.len() - 1;
        let n = count(d);
        let mut m = Matrix::new(n + pts.len());
        let mut pool = copy(base);
        let mut eval = Cost::default();
        let mut gains = vec![0; d + 1];
        for (i, &e) in g.exps[..n].iter().enumerate() {
            let mut v = vec![0; n + pts.len()];
            v[i] = 1;
            for (j, p) in pts.iter().enumerate() {
                let mut a = 1;
                for k in 0..3 {
                    for _ in 0..e[k] {
                        a = mod13(a * p[k]);
                        eval.mul += 1;
                    }
                }
                v[n + j] = a;
            }
            m.insert(v);
            if m.rows[i].is_empty() {
                gains[deg(e)] += 1;
            } else {
                let mut r = m.rows[i].clone();
                r.resize(g.n, 0);
                assert!(reduce(r.clone(), full, &mut Cost::default())
                    .iter()
                    .all(|&x| x == 0));
                pool.insert(r);
            }
        }
        assert_eq!(gains, goal);
        assert_eq!(g.profile(&pool).0, goal);
        let (size, reg, c) = select(g, base, &pool, d);
        assert_eq!(reg, d);
        (size, plus(plus(eval, m.cost), plus(pool.cost, c)))
    }
    fn case(g: &Grid, xs: &[i32], fields: &[&str]) {
        let t = fields[1].parse::<i32>().unwrap();
        let pts = survivors(xs, t);
        let goal = endpoint(&pts, 11);
        let floor = goal.len() - 1;
        let q = super::input::quartic(t);
        let mut m = Matrix::new(g.n);
        let mut rem = BTreeMap::<E, Vector>::new();
        let mut base = Matrix::new(0);
        let mut steps = Cost::default();
        let mut regs = vec![];
        let mut costs = vec![];
        let mut first7 = 0;
        let mut opt = 0;
        let mut seven = (0, 0, Cost::default());
        let mut best = (0, 0, Cost::default());
        let mut p9 = vec![];
        for k in 0..=10 {
            for e in layer(k) {
                let v = if k == 0 {
                    g.encode(&q)[..g.n].to_vec()
                } else {
                    let j = e.iter().rposition(|&x| x > 0).unwrap();
                    let mut a = e;
                    a[j] -= 1;
                    g.step(&rem[&a], j, &mut steps)
                };
                m.insert(v.clone());
                rem.insert(e, v);
            }
            if k == 7 {
                base = copy(&m);
                m.cost = Cost::default();
                steps = Cost::default();
            }
            if k < 8 {
                continue;
            }
            let (p, c) = g.profile(&m);
            let reg = p.len() - 1;
            regs.push(reg);
            costs.push(plus(plus(steps, m.cost), c));
            assert!(reg >= floor);
            if k == 8 {
                assert_eq!(p[8], 21);
                assert_eq!(reg, 9);
            }
            if k == 9 {
                assert_eq!(list(&p), fields[10]);
                p9 = p.clone();
            }
            if k == 10 {
                assert_eq!(m.rank + pts.len(), g.n);
                assert_eq!(p, goal);
            }
            if reg <= 7 && first7 == 0 {
                first7 = k;
                seven = select(g, &base, &m, 7);
            }
            if reg == floor && opt == 0 {
                opt = k;
                best = select(g, &base, &m, floor);
                assert_eq!(best.1, floor);
            }
        }
        assert!(opt > 0);
        assert_eq!(first7 == 0, floor > 7);
        let (isz, ic) = interpolate(g, &pts, &base, &m, &goal);
        // Post-panel ablation. Can evaluation relations replace the
        // whole cap-seven basis while retaining Q and the grid?
        let mut bare = Matrix::new(g.n);
        bare.insert(g.encode(&q)[..g.n].to_vec());
        let (bare_size, bare_cost) = interpolate(g, &pts, &bare, &m, &goal);
        let bare_cost = plus(bare_cost, bare.cost);
        let direct = costs[opt - 8];
        println!(
            "{},{t},{},{},{},{},{first7},{opt},{},{},{},{isz},{},{},{},{},{},{},{},{}",
            fields[0],
            pts.len(),
            list(&regs),
            list(&p9),
            list(&goal),
            seven.0,
            seven.1,
            best.0,
            costs[1].csv(),
            costs[2].csv(),
            seven.2.mul,
            plus(direct, best.2).csv(),
            ic.csv(),
            m.rank,
            bare_size,
            bare_cost.csv()
        );
    }
    pub(super) fn panel() {
        println!("mask,t,survivors,cutoffs,cap9,endpoint,first7,optimal_cap,seven_size,seven_reg,opt_size,interp_size,cap9_mul,cap9_sub,cap9_inv,cap10_mul,cap10_sub,cap10_inv,seven_extra_mul,opt_mul,opt_sub,opt_inv,interp_mul,interp_sub,interp_inv,rank,bare_size,bare_mul,bare_sub,bare_inv");
        let mut total = 0;
        for mask in 0u32..8192 {
            if mask.count_ones() != 11 {
                continue;
            }
            let xs: Vec<_> = (0..13).filter(|&j| mask & (1 << j) != 0).collect();
            let g = Grid::new(11, &super::input::on(&xs));
            for line in include_str!("panel.csv").lines().skip(1) {
                let a: Vec<_> = line.split(',').collect();
                if a[0] == mask.to_string() {
                    case(&g, &xs, &a);
                    total += 1;
                }
            }
        }
        assert_eq!(total, 891);
    }
}
#[test]
fn floors() {
    study::panel()
}
