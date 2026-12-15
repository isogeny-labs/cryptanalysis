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
    fn replay(g: &Grid, base: &Matrix, rows: &[Vector]) -> (usize, usize) {
        let mut m = copy(base);
        for r in rows {
            m.insert(r.clone());
        }
        let (p, c) = g.profile(&m);
        (p.len() - 1, m.cost.mul + c.mul)
    }
    fn try_mix(
        g: &Grid,
        target: &Matrix,
        lo: &[Vector],
        mid: &[Vector],
        limit: usize,
        ops: &mut usize,
    ) -> Option<(Vec<Vector>, usize)> {
        let mut seed = 1u64;
        for attempt in 0..=32 {
            let mut b = copy(target);
            let mut picked = vec![];
            for (i, r) in lo.iter().chain(mid).enumerate() {
                let mut v = r.clone();
                v.resize(g.n, 0);
                if attempt > 0 && i < lo.len() {
                    for (j, y) in lo.iter().enumerate() {
                        if j == i {
                            continue;
                        }
                        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let a = ((seed >> 32) % 13) as i32;
                        if a != 0 {
                            for (x, &u) in v.iter_mut().zip(y) {
                                if u != 0 {
                                    *x = mod13(*x + a * u);
                                    *ops += 1;
                                }
                            }
                        }
                    }
                }
                let rank = b.rank;
                add(g, &mut b, &v);
                if b.rank > rank {
                    picked.push(v);
                }
                if picked.len() == limit || b.rank == b.rows.len() {
                    break;
                }
            }
            *ops += b.cost.mul;
            if b.rank == b.rows.len() {
                return Some((picked, attempt));
            }
        }
        None
    }
    // Each row of the returned matrix is a coordinate functional on ker P.
    // P is the transpose of the two top layers of the projected pool.
    fn kernel(rows: &[Vector]) -> Vec<Vector> {
        let mut p = Matrix::new(rows.len());
        for j in count(8)..rows[0].len() {
            p.insert(rows.iter().map(|r| r[j]).collect());
        }
        let mut cols = vec![vec![]; rows.len()];
        for f in 0..rows.len() {
            if !p.rows[f].is_empty() {
                continue;
            }
            let mut v = vec![0; rows.len()];
            v[f] = 1;
            for (i, r) in p.rows.iter().enumerate() {
                if !r.is_empty() {
                    v[i] = mod13(-r.iter().zip(&v).map(|(x, y)| x * y).sum::<i32>());
                }
            }
            for j in count(8)..rows[0].len() {
                assert_eq!(mod13(rows.iter().zip(&v).map(|(r, y)| r[j] * y).sum()), 0);
            }
            for (i, x) in v.into_iter().enumerate() {
                cols[i].push(x);
            }
        }
        assert_eq!(cols[0].len() + p.rank, rows.len());
        cols
    }
    // Enumerate all closed sets of coordinates with rank up to the budget.
    fn flats(cols: &[Vector], b: &Matrix, start: usize, limit: usize, out: &mut BTreeSet<u64>) {
        let mut mask = 0;
        for (i, c) in cols.iter().enumerate() {
            if reduce(c.clone(), b, &mut Cost::default())
                .iter()
                .all(|&x| x == 0)
            {
                mask |= 1u64 << i;
            }
        }
        out.insert(mask);
        if b.rank == limit {
            return;
        }
        for j in start..cols.len() {
            if mask & (1u64 << j) == 0 {
                let mut a = copy(b);
                a.insert(cols[j].clone());
                flats(cols, &a, j + 1, limit, out);
            }
        }
    }
    fn witness(
        g: &Grid,
        base: &Matrix,
        target: &Matrix,
        rows: &[Vector],
        raw: &[Vector],
        cols: &[Vector],
        skip: u64,
        n: usize,
    ) -> Option<usize> {
        let mut span = Matrix::new(g.n);
        let mut k = Matrix::new(cols[0].len());
        let mut direct = copy(base);
        for (i, v) in rows.iter().enumerate() {
            if skip & (1u64 << i) == 0 {
                span.insert(v.clone());
                direct.insert(raw[i].clone());
            } else {
                k.insert(cols[i].clone());
            }
        }
        assert_eq!(span.rank + skip.count_ones() as usize, rows.len());
        let mut low = vec![];
        let mut mid = vec![];
        for (i, r) in span.rows.iter().enumerate().filter(|(_, v)| !v.is_empty()) {
            match deg(g.exps[i]) {
                8 => low.push(r.clone()),
                9 => mid.push(r.clone()),
                10 => {}
                _ => panic!("deeper pivot"),
            }
        }
        assert_eq!(low.len() + k.rank, cols[0].len());
        if let Some((mut picked, _)) = try_mix(g, target, &low, &mid, n, &mut 0) {
            for x in &mut picked {
                x.resize(g.n, 0);
                assert!(reduce(x.clone(), &direct, &mut Cost::default())
                    .iter()
                    .all(|&a| a == 0));
            }
            assert_eq!(replay(g, base, &picked).0, 9);
            Some(picked.len())
        } else {
            None
        }
    }
    fn case(g: &Grid, mask: u32, t: i32) {
        let w = g.w;
        let d = w - 2;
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
        let (p, _) = g.profile(&base);
        let initial = p.get(w - 1).copied().unwrap_or(0);
        let mut target = Matrix::new(layer(d).len());
        for r in &base.rows {
            add(g, &mut target, r);
        }
        let gap = target.rows.len() - target.rank;
        assert_eq!(gap, p.get(d).copied().unwrap_or(0));
        assert_eq!((initial, gap), (1, 30));
        let raw: Vec<_> = layer(8)
            .into_iter()
            .map(|e| step(e, &rem, &mut Cost::default()))
            .collect();
        let rows: Vec<_> = raw
            .iter()
            .map(|r| reduce(r.clone(), &base, &mut Cost::default()))
            .collect();
        let cols = kernel(&rows);
        let l = cols[0].len();
        let zero = cols.iter().filter(|x| x.iter().all(|&y| y == 0)).count();
        let mut full = Matrix::new(g.n);
        for r in &rows {
            full.insert(r.clone());
        }
        assert_eq!(full.rank, 45);
        assert!(full.rows[..count(7)].iter().all(|v| v.is_empty()));
        assert_eq!(
            full.rows[..count(8)]
                .iter()
                .filter(|v| !v.is_empty())
                .count(),
            l
        );
        // Post-panel checks for a uniform construction after arbitrary independent omissions.
        let mut low_products = copy(&target);
        let mut middle = copy(&target);
        for (i, r) in full.rows.iter().enumerate().filter(|(_, r)| !r.is_empty()) {
            match deg(g.exps[i]) {
                8 => add(g, &mut low_products, r),
                9 => add(g, &mut middle, r),
                _ => {}
            }
        }
        let gain = low_products.rank - target.rank;
        let mid = middle.rank - target.rank;
        let mut out = vec![
            mask.to_string(),
            t.to_string(),
            l.to_string(),
            zero.to_string(),
        ];
        for n in 12usize..=14 {
            let need = (gap - n).div_ceil(2);
            if l < need {
                out.extend(["-1", "-1", "0", "0"].map(str::to_owned));
                continue;
            }
            let mut sets = BTreeSet::new();
            flats(&cols, &Matrix::new(l), 0, (l - need).min(2), &mut sets);
            let mut choices: Vec<_> = sets.into_iter().collect();
            choices.sort_by_key(|&x| (std::cmp::Reverse(x.count_ones()), x));
            let upper = if l - need > 2 {
                45 - need
            } else {
                choices[0].count_ones() as usize
            };
            let mut found = None;
            for omit in choices {
                if let Some(size) = witness(g, &base, &target, &rows, &raw, &cols, omit, n) {
                    found = Some((omit, size));
                    break;
                }
            }
            let (omit, size) = found.unwrap_or((0, 0));
            out.extend([
                upper.to_string(),
                if size == 0 {
                    "-1".to_string()
                } else {
                    omit.count_ones().to_string()
                },
                omit.to_string(),
                size.to_string(),
            ]);
        }
        out.push(gain.to_string());
        out.push(mid.to_string());
        println!("{}", out.join(","));
    }
    pub(super) fn panel() {
        println!(
            "mask,t,low,zero,b12,o12,mask12,size12,b13,o13,mask13,size13,b14,o14,mask14,size14,gain,mid"
        );
        let mut total = 0;
        for mask in 0u32..8192 {
            if mask.count_ones() != 11 {
                continue;
            }
            let xs: Vec<_> = (0..13).filter(|&j| mask & (1 << j) != 0).collect();
            let g = Grid::new(11, &super::input::on(&xs));
            for line in include_str!("panel.csv").lines().skip(1) {
                let a: Vec<_> = line.split(',').collect();
                if a[0] == "11" && a[1] == mask.to_string() && a[3] == "1" {
                    case(&g, mask, a[2].parse().unwrap());
                    total += 1;
                }
            }
        }
        assert_eq!(total, 891);
    }
}
#[test]
fn supports() {
    study::panel()
}
