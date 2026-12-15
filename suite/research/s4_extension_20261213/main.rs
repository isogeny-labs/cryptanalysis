// Coefficient construction and the older normal-form reference are pinned.
#[allow(dead_code)]
mod input {
    include!("../s4_bucket_check_20261213/main.rs");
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
    fn partition(rows: &[Vector], start: usize, total: &mut usize) -> Vec<usize> {
        let mut ids: Vec<_> = (0..rows.len()).collect();
        let mut sizes = vec![];
        while !ids.is_empty() {
            let mut m = Matrix::new(rows[0].len() - start);
            ids.retain(|&i| {
                let a = m.rank;
                m.insert(rows[i][start..].to_vec());
                a == m.rank
            });
            *total += m.cost.mul;
            if m.rank == 0 {
                sizes.extend(vec![1; ids.len()]);
                break;
            }
            sizes.push(m.rank);
        }
        sizes
    }
    // If r is the rank on a subset, it contains at most min(r,s) elements from
    // any independent class of size s. Zero rows must be removed before use.
    fn floor(rows: &[Vector], start: usize, total: &mut usize) -> Vec<usize> {
        let nz: Vec<_> = rows
            .iter()
            .filter(|v| v[start..].iter().any(|&x| x != 0))
            .cloned()
            .collect();
        let z = rows.len() - nz.len();
        let sizes = partition(&nz, start, total);
        (0..=rows.len())
            .map(|m| {
                (0..=m)
                    .find(|&r| z + sizes.iter().map(|&s| s.min(r)).sum::<usize>() >= m)
                    .unwrap()
            })
            .collect()
    }
    // Exploratory strengthening. Balance coverage by putting the least
    // frequent indices first. Each round chooses an independent set.
    fn cover(rows: &[Vector], start: usize, total: &mut usize) -> Vec<usize> {
        let n = rows.len();
        let mut frequency = vec![0usize; n];
        let mut lower = vec![0; n + 1];
        let mut order: Vec<_> = (0..n).collect();
        for k in 1..=n {
            order.sort_by_key(|&i| (frequency[i], i));
            let mut b = Matrix::new(rows[0].len() - start);
            for &i in &order {
                let prev = b.rank;
                b.insert(rows[i][start..].to_vec());
                if b.rank > prev {
                    frequency[i] += 1;
                }
            }
            *total += b.cost.mul;
            let mut h = frequency.clone();
            h.sort_unstable();
            let mut sum = 0usize;
            for (i, f) in h.into_iter().enumerate() {
                sum += f;
                lower[i + 1] = lower[i + 1].max(sum.div_ceil(k));
            }
        }
        lower
    }
    fn subset(g: &Grid, rows: &[Vector], ids: &[usize], target: &Matrix, work: &mut usize) -> bool {
        let mut basis = Matrix::new(g.n);
        for &i in ids {
            basis.insert(rows[i].clone());
        }
        let mut block = copy(target);
        for r in &basis.rows {
            add(g, &mut block, r);
        }
        *work += basis.cost.mul + block.cost.mul;
        block.rank == block.rows.len()
    }
    fn verify(g: &Grid, base: &Matrix, rows: &[Vector], expected: usize) -> usize {
        let mut m = copy(base);
        for r in rows {
            m.insert(r.clone());
        }
        let (p, c) = g.profile(&m);
        assert_eq!(p.len() - 1, expected);
        m.cost.mul + c.mul
    }
    fn case(g: &Grid, t: i32) {
        let w = g.w;
        let d = w - 2;
        let q = super::input::quartic(t);
        let mut base = Matrix::new(g.n);
        let mut rem = BTreeMap::<E, Vector>::new();
        let mut raw = vec![];
        let mut steps = vec![];
        for k in 0..=w - 3 {
            for e in layer(k) {
                let mut cost = Cost::default();
                let v = if k == 0 {
                    g.encode(&q)[..g.n].to_vec()
                } else {
                    let j = e.iter().position(|&x| x > 0).unwrap();
                    let mut f = e;
                    f[j] -= 1;
                    g.step(&rem[&f], j, &mut cost)
                };
                if k == w - 3 {
                    raw.push(v);
                    steps.push(cost.mul);
                } else {
                    base.insert(v.clone());
                    rem.insert(e, v);
                }
            }
        }
        let (p, _) = g.profile(&base);
        let old = include_str!("../s4_collision_20261213/results.csv")
            .lines()
            .find(|s| s.starts_with(&format!("{w},{t},")))
            .unwrap();
        assert_eq!(list(&p), old.split(',').last().unwrap());
        let mut target = Matrix::new(layer(d).len());
        for r in &base.rows {
            add(g, &mut target, r);
        }
        let gap = target.rows.len() - target.rank;
        assert_eq!(gap, p[d]);
        let full = verify(g, &base, &raw, d) + steps.iter().sum::<usize>();
        let mut red = Cost::default();
        let rows: Vec<_> = raw
            .iter()
            .map(|v| reduce(v.clone(), &base, &mut red))
            .collect();
        let mut all = Matrix::new(g.n);
        for v in &rows {
            all.insert(v.clone());
        }
        let high = all.rows[count(d)..]
            .iter()
            .filter(|v| !v.is_empty())
            .count();
        let mut low = vec![];
        let mut mid = vec![];
        for (i, v) in all.rows.iter().enumerate().take(count(d)) {
            if v.is_empty() {
                continue;
            }
            let mut r = v.clone();
            r.resize(g.n, 0);
            assert!(deg(g.exps[i]) >= d - 1, "deeper pivot {w} {t}");
            if deg(g.exps[i]) == d - 1 {
                low.push(r);
            } else {
                mid.push(r);
            }
        }
        let mut lowblock = copy(&target);
        for r in &low {
            add(g, &mut lowblock, r);
        }
        let gain = lowblock.rank - target.rank;
        let bound = (0..=raw.len())
            .find(|&n| n + (2 * n.min(low.len())).min(gain - gain.div_ceil(3)) >= gap)
            .unwrap();
        let mut spent = target.cost.mul
            + red.mul
            + all.cost.mul
            + lowblock.cost.mul
            + steps.iter().sum::<usize>();
        let mut best = vec![];
        let mut trial = 0;
        let mut seed = 1u64;
        for attempt in 0..=32 {
            let mut b = copy(&target);
            let mut picked = vec![];
            for i in 0..low.len() + mid.len() {
                let mut v = if i < low.len() {
                    low[i].clone()
                } else {
                    mid[i - low.len()].clone()
                };
                if attempt > 0 && i < low.len() {
                    for (j, r) in low.iter().enumerate() {
                        if j == i {
                            continue;
                        }
                        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                        let a = ((seed >> 32) % 13) as i32;
                        if a != 0 {
                            for (x, &y) in v.iter_mut().zip(r) {
                                if y != 0 {
                                    *x = mod13(*x + a * y);
                                    spent += 1;
                                }
                            }
                        }
                    }
                }
                let before = b.rank;
                add(g, &mut b, &v);
                if b.rank > before {
                    picked.push(v);
                }
                if b.rank == b.rows.len() {
                    break;
                }
            }
            spent += b.cost.mul;
            if b.rank == b.rows.len() && (best.is_empty() || picked.len() < best.len()) {
                best = picked;
                trial = attempt;
            }
            if best.len() == bound {
                break;
            }
        }
        assert!(best.len() >= bound);
        for v in &best {
            assert!(reduce(v.clone(), &all, &mut Cost::default())
                .iter()
                .all(|&x| x == 0));
        }
        let replay = verify(g, &base, &best, d);
        let mut overhead = target.cost.mul + red.mul + steps.iter().sum::<usize>();
        let hi = floor(&rows, count(d), &mut overhead);
        let both = floor(&rows, count(d - 1), &mut overhead);
        let mono = (bound..=rows.len())
            .find(|&n| {
                n >= hi[n] && n - hi[n] + (2 * (n - both[n])).min(gain - gain.div_ceil(3)) >= gap
            })
            .unwrap();
        let mut audit = 0;
        let top = cover(&rows, count(d), &mut audit);
        let two = cover(&rows, count(d - 1), &mut audit);
        let strong = (mono..=rows.len())
            .find(|&n| {
                let h = top[n].max(hi[n]);
                let r = two[n].max(both[n]);
                n - h + (2 * (n - r)).min(gain - gain.div_ceil(3)) >= gap
            })
            .unwrap();
        let mut ids: Vec<_> = (0..rows.len()).collect();
        let mut left = mono;
        let mut right = rows.len();
        while left < right {
            let m = (left + right) / 2;
            if subset(g, &rows, &ids[..m], &target, &mut overhead) {
                right = m;
            } else {
                left = m + 1;
            }
        }
        ids.truncate(left);
        for j in (0..left).rev() {
            let mut a = ids.clone();
            a.remove(j);
            if subset(g, &rows, &a, &target, &mut overhead) {
                ids = a;
            }
        }
        assert!(ids.len() >= strong);
        let chosen: Vec<_> = ids.iter().map(|&i| raw[i].clone()).collect();
        let cost = verify(g, &base, &chosen, d) + ids.iter().map(|&i| steps[i]).sum::<usize>();
        let prefix = verify(g, &base, &raw[..left], d) + steps[..left].iter().sum::<usize>();
        println!("{w},{t},{gap},{},{high},{},{},{gain},{bound},{},{trial},{mono},{left},{},{},{full},{spent},{replay},{overhead},{prefix},{cost},{strong},{audit}",raw.len(),mid.len(),low.len(),best.len(),ids.len(),list(&ids));
    }
    pub(super) fn panel() {
        println!("width,t,gap,pool,high,mid,low,gain,bound,combo,trial,mono_bound,prefix,chosen,indices,full_mul,combo_search,combo_replay,mono_search,prefix_mul,chosen_mul,cover_bound,cover_mul");
        for w in 11..=13 {
            let g = Grid::new(w, &super::input::generators(w));
            for line in include_str!("../s4_direction_20261213/results.csv")
                .lines()
                .skip(1)
            {
                let a: Vec<_> = line.split(',').collect();
                if a[0] == w.to_string() && a[10] != "0" {
                    case(&g, a[1].parse().unwrap());
                }
            }
        }
    }
}
#[test]
fn extensions() {
    study::panel()
}
