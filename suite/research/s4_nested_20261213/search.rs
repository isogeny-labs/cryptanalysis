include!("../s4_double_20261213/points.rs");

// Small integer coefficients. The last two summands mix cubic and quartic terms.
fn candidate(seed: u64) -> [[(usize, usize, i32); 3]; 4] {
    let mut s = seed;
    let mut draw = |n: u64| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((s >> 32) % n) as usize
    };
    let mut forms = [[(0, 0, 1); 3]; 4];
    for (i, f) in forms.iter_mut().enumerate() {
        f[0] = if i < 3 { (3 + i, 3 + i, 1) } else { (3, 4, 1) };
        f[1] = (draw(3), 3 + draw(3), 1 + draw(12) as i32);
        f[2] = (draw(6), 3 + draw(3), 1 + draw(12) as i32);
    }
    forms
}
fn main() {
    let mut cases: Vec<_> = include_str!("../s4_symbolic_20261213/cases.csv")
        .lines()
        .map(|id| {
            let (mask, t) = id.split_once(',').unwrap();
            (id, survivors(num(mask), t.parse().unwrap()))
        })
        .collect();
    assert_eq!(cases.len(), 891);
    cases.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
    assert_eq!(cases[1].1.len(), 54);
    'trial: for seed in 0..256 {
        let forms = candidate(seed);
        for (idx, (id, pts)) in cases.iter().enumerate() {
            let mut piv = vec![None::<Vec<i32>>; 66];
            for (i, &[u, v, r]) in pts.iter().enumerate() {
                let mut x = vec![u, v, r, m(u * u), m(v * v), m(r * r)];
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
                for j in 0..66 {
                    let t = row[j];
                    if t == 0 {
                        continue;
                    }
                    if let Some(p) = &piv[j] {
                        for k in j..66 {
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
                    println!("reject,{seed},{idx},{id},{i}");
                    continue 'trial;
                }
            }
        }
        println!("winner,{seed},{forms:?}");
        return;
    }
    panic!("exhausted");
}
