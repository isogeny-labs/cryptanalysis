include!("../s4_double_20261213/points.rs");
type Forms = Vec<Vec<(usize, usize, i32)>>;

fn candidate(k: usize, seed: u64) -> Forms {
    let mut s = seed;
    let mut draw = |n: usize| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 32) as usize % n
    };
    if k == 1 {
        return vec![vec![(1, 1, 1), (1, 2, 6), (2, 2, 3)]];
    }
    let a = (k / 2).min(3);
    let mut f = vec![];
    for i in 0..a {
        let mut q = vec![(i, i, 1)];
        if seed >= 64 {
            for _ in 0..2 {
                q.push((draw(3), draw(3), 1 + draw(12) as i32));
            }
        }
        f.push(q);
    }
    for i in 0..k - a {
        let mut q = vec![if i < a {
            (3 + i, 3 + i, 1)
        } else if a > 1 {
            (3, 4, 1)
        } else {
            (3, 2, 1)
        }];
        for _ in 0..2 {
            q.push((draw(3 + a), 3 + draw(a), 1 + draw(12) as i32));
        }
        if seed >= 64 {
            q.push((draw(3), draw(3), 1 + draw(12) as i32));
        }
        f.push(q);
    }
    f
}
fn fails(pts: &[P], forms: &Forms) -> Option<usize> {
    let width = (4 + forms.len()) * (5 + forms.len()) / 2;
    let mut piv = vec![None::<Vec<i32>>; width];
    for (i, p) in pts.iter().enumerate() {
        let mut x = p.to_vec();
        for f in forms {
            x.push(m(f.iter().map(|&(a, b, c)| c * x[a] * x[b]).sum()));
        }
        x.push(1);
        let mut row = vec![];
        for (j, &a) in x.iter().enumerate() {
            for b in &x[..=j] {
                row.push(m(a * b));
            }
        }
        let mut found = false;
        for j in 0..width {
            let t = row[j];
            if t == 0 {
                continue;
            }
            if let Some(p) = &piv[j] {
                for k in j..width {
                    row[k] = m(row[k] - t * p[k]);
                }
            } else {
                let inv = (1..13).find(|&a| m(t * a) == 1).unwrap();
                for x in &mut row[j..] {
                    *x = m(*x * inv);
                }
                piv[j] = Some(row);
                found = true;
                break;
            }
        }
        if !found {
            return Some(i);
        }
    }
    None
}
fn main() {
    let mut groups: BTreeMap<usize, Vec<_>> = BTreeMap::new();
    for line in include_str!("reference.csv").lines().skip(1) {
        let v: Vec<_> = line.split(',').collect();
        let p = survivors(num(v[0]), v[1].parse().unwrap());
        assert_eq!(p.len(), num(v[2]));
        let h = |j: usize| v[7].split(':').take(j + 1).map(num).sum::<usize>();
        let k = (0usize..=7)
            .find(|&k| {
                (k != 1 || h(4) >= p.len())
                    && h(2) + k * h(1) + k * k.saturating_sub(1) / 2 >= p.len()
            })
            .unwrap();
        groups.entry(k).or_default().push((v[0], v[1], p));
    }
    for (k, mut cases) in groups {
        cases.sort_by_key(|x| std::cmp::Reverse(x.2.len()));
        println!("group,{k},{}", cases.len());
        'trial: for seed in 0..1024 {
            let f = candidate(k, seed);
            for (idx, (mask, t, p)) in cases.iter().enumerate() {
                if let Some(i) = fails(p, &f) {
                    println!("reject,{k},{seed},{idx},{mask},{t},{i}");
                    continue 'trial;
                }
            }
            println!("winner,{k},{seed},{f:?}");
            break;
        }
    }
}
