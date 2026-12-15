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
    fn case(g: &Grid, mask: u32, t: i32, old: Option<&str>) {
        let w = g.w;
        let d = w - 2;
        let fixed = [36, 35, 33][w - 11];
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
        let mut block = copy(&target);
        let mut lowblock = copy(&target);
        let mut all = Matrix::new(g.n);
        let mut steps = Cost::default();
        let mut red = Cost::default();
        let mut raw = vec![];
        let mut lo = vec![];
        let mut mid = vec![];
        let mut first = if gap == 0 { Some(0) } else { None };
        let mut stop_mul = target.cost.mul;
        let mut fixed_steps = 0;
        let mut search = 0;
        let mut compact = 0;
        let mut lower = 0;
        let mut mixture = 0;
        let mut compact_mul = 0;
        let mut check_mul = 0;
        let n = if w == 11 { 12 } else { 10 };
        let mut seen = vec![false; g.n];
        let mut low_count = 0;
        let mut low_gain = 0;
        for e in layer(w - 3) {
            let v = step(e, &rem, &mut steps);
            let r = reduce(v.clone(), &base, &mut red);
            raw.push(v);
            let k = raw.len();
            if k == fixed {
                fixed_steps = steps.mul;
            }
            all.insert(r);
            if let Some(i) = (0..g.n).find(|&j| !seen[j] && !all.rows[j].is_empty()) {
                seen[i] = true;
                let row = &all.rows[i];
                add(g, &mut block, row);
                if old.is_some() {
                    let degree = deg(g.exps[i]);
                    assert!(degree >= d - 1);
                    if degree == d - 1 {
                        add(g, &mut lowblock, row);
                        lo.push(row.clone());
                    }
                    if degree == d {
                        mid.push(row.clone());
                    }
                }
            }
            let common = steps.mul + red.mul + all.cost.mul + target.cost.mul;
            if first.is_none() && block.rank == block.rows.len() {
                first = Some(k);
                stop_mul = common + block.cost.mul;
            }
            if old.is_some() && compact == 0 {
                let gain = lowblock.rank - target.rank;
                let cap = n + (2 * lo.len().min(n)).min(gain - gain.div_ceil(3));
                if cap >= gap && first.is_some() {
                    if lower == 0 {
                        lower = k;
                    }
                    if let Some((mut selected, a)) = try_mix(g, &target, &lo, &mid, n, &mut search)
                    {
                        assert_eq!(selected.len(), n);
                        for x in &mut selected {
                            x.resize(g.n, 0);
                            assert!(reduce(x.clone(), &all, &mut Cost::default())
                                .iter()
                                .all(|&u| u == 0));
                        }
                        let (reg, c) = replay(g, &base, &selected);
                        assert_eq!(reg, d);
                        compact = k;
                        mixture = a;
                        compact_mul = common + block.cost.mul + lowblock.cost.mul + search;
                        check_mul = c;
                        low_count = lo.len();
                        low_gain = gain;
                    }
                }
            }
        }
        let (fr, fc) = replay(g, &base, &raw[..fixed]);
        let (reg, c) = replay(g, &base, &raw);
        let full = c + steps.mul;
        let fixed_mul = fc + fixed_steps;
        assert_eq!(first.is_some(), reg <= d);
        assert_eq!(first.is_some_and(|k| k <= fixed), fr <= d);
        if let Some(k) = first {
            assert!(replay(g, &base, &raw[..k]).0 <= d);
            if k > 0 {
                assert!(replay(g, &base, &raw[..k - 1]).0 > d);
            }
        } else {
            stop_mul = steps.mul + red.mul + all.cost.mul + target.cost.mul + block.cost.mul;
        }
        if let Some(line) = old {
            let a: Vec<_> = line.split(',').collect();
            assert_eq!(initial, 1);
            for (j, x) in [
                (2, gap),
                (9, n),
                (12, first.unwrap()),
                (15, full),
                (19, fixed_mul),
            ] {
                assert_eq!(a[j], x.to_string());
            }
        }
        let k = first.map_or(-1, |x| x as i32);
        println!("{w},{mask},{t},{initial},{gap},{fixed},{k},{fr},{reg},{fixed_mul},{stop_mul},{full},{lower},{compact},{mixture},{low_count},{low_gain},{compact_mul},{check_mul}");
    }
    pub(super) fn panel() {
        println!("width,mask,t,initial,gap,fixed,first,fixed_reg,full_reg,fixed_mul,stop_mul,full_mul,lower,compact,trial,low,gain,compact_mul,check_mul");
        let mut total = 0;
        for w in 11usize..=13 {
            for mask in 0u32..8192 {
                if mask.count_ones() != w as u32 {
                    continue;
                }
                let xs: Vec<_> = (0..13).filter(|&j| mask & (1 << j) != 0).collect();
                let grid = super::input::on(&xs);
                let orig = mask == (1 << w) - 1;
                if orig {
                    assert_eq!(grid, super::input::generators(w));
                }
                let g = Grid::new(w, &grid);
                for t in 0..13 {
                    let old = include_str!("../s4_extension_20261213/results.csv")
                        .lines()
                        .find(|l| l.starts_with(&format!("{w},{t},")));
                    if orig && old.is_none() {
                        continue;
                    }
                    case(&g, mask, t, if orig { old } else { None });
                    total += 1;
                }
            }
        }
        assert_eq!(total, 1192);
    }
}
#[test]
fn prefixes() {
    study::panel()
}
