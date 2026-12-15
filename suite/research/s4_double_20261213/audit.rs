include!("points.rs");
type F = [usize; 5];

fn eval(p: P, e: F, mode: usize) -> i32 {
    let [u, v, r] = p;
    let z = m((v + 3 * r).pow(2) + 7 * r * r);
    let w = match mode {
        0 => 0,
        1 => m(u * v),
        2 => m(u * u),
        _ => unreachable!(),
    };
    let mut t = 1;
    for (x, n) in [u, v, r, z, w].into_iter().zip(e) {
        for _ in 0..n {
            t = m(t * x);
        }
    }
    t
}
// Rank of every degree prefix via survivor-row pivots. No skipped columns.
fn check<'a>(
    lines: &mut impl Iterator<Item = &'a str>,
    fields: &[&str],
    p: &[P],
    mode: usize,
    expected: usize,
) {
    let profile: Vec<_> = fields[0].split(':').map(num).collect();
    assert_eq!(profile.len(), expected + 1);
    let mut leads = BTreeSet::new();
    let mut tails = BTreeSet::new();
    for _ in 0..num(fields[1]) {
        let line = lines.next().unwrap().strip_prefix("R ").unwrap();
        let mut sum = vec![0; p.len()];
        let mut head = None;
        for term in line.split_whitespace() {
            let mut it = term.split(',').map(num);
            let x = it.next().unwrap();
            assert!((1..13).contains(&x));
            let mut e: F = [0; 5];
            for j in 0..if mode == 0 { 4 } else { 5 } {
                e[j] = it.next().unwrap();
            }
            assert_eq!(it.next(), None);
            let order = (e.iter().sum::<usize>(), e);
            if let Some(h) = head {
                assert!(order < h);
                tails.insert(e);
            } else {
                assert!(x == 1 && order.0 <= expected && leads.insert(e));
                head = Some(order);
            }
            for (s, &pt) in sum.iter_mut().zip(p) {
                *s = m(*s + x as i32 * eval(pt, e, mode));
            }
        }
        assert!(head.is_some() && sum.iter().all(|&x| x == 0));
    }
    let mut standard = BTreeSet::new();
    let mut cols = vec![];
    for (d, &gain) in profile.iter().enumerate() {
        let start = standard.len();
        for i in 0..=d {
            for j in 0..=d - i {
                for k in 0..=d - i - j {
                    for l in 0..=d - i - j - k {
                        let w = d - i - j - k - l;
                        if mode == 0 && w != 0 {
                            continue;
                        }
                        let e = [i, j, k, l, w];
                        cols.push(e);
                        if leads.iter().all(|h| (0..5).any(|b| h[b] > e[b])) {
                            standard.insert(e);
                        }
                    }
                }
            }
        }
        assert_eq!(standard.len() - start, gain);
    }
    assert!(tails.is_subset(&standard));
    assert_eq!(standard.len(), p.len());
    assert_eq!(cols.len(), num(fields[2]));
    let mut a: Vec<Vec<_>> = p
        .iter()
        .map(|&pt| cols.iter().map(|&e| eval(pt, e, mode)).collect())
        .collect();
    let mut rank = 0;
    let mut gains = vec![0; profile.len()];
    for (k, e) in cols.iter().enumerate() {
        let Some(h) = (rank..a.len()).find(|&h| a[h][k] != 0) else {
            continue;
        };
        a.swap(rank, h);
        let inv = (1..13).find(|x| m(x * a[rank][k]) == 1).unwrap();
        for i in rank + 1..a.len() {
            let t = m(a[i][k] * inv);
            for j in k..cols.len() {
                a[i][j] = m(a[i][j] - t * a[rank][j]);
            }
        }
        rank += 1;
        gains[e.iter().sum::<usize>()] += 1;
    }
    assert_eq!(rank, p.len());
    assert_eq!(gains, profile);
    assert_eq!(gains.iter().position(|&g| g == 0), Some(expected));
    assert_eq!(num(fields[6]), rank);
}
fn main() {
    let mut refs = BTreeMap::new();
    for line in include_str!("ref.csv").lines().skip(1) {
        let r: Vec<_> = line.split(',').collect();
        assert!(refs.insert((r[0], r[1]), r).is_none());
    }
    assert_eq!(refs.len(), 891);
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = data.lines().skip(1);
    while let Some(line) = lines.next() {
        let f: Vec<_> = line.split(',').collect();
        assert_eq!(f.len(), 27);
        let r = refs.remove(&(f[0], f[1])).unwrap();
        let p = survivors(num(f[0]), f[1].parse().unwrap());
        assert_eq!(num(f[2]), p.len());
        assert_eq!(f[2], r[2]);
        assert_eq!(f[6], r[16]);
        let h: Vec<_> = r[16].split(':').map(num).collect();
        let plain: Vec<_> = r[9].split(':').map(num).collect();
        let j = (0..h.len())
            .find(|&d| {
                h[..=d].iter().sum::<usize>() + h[..d].iter().sum::<usize>() >= p.len()
                    && plain.iter().take(2 * d + 1).sum::<usize>() >= p.len()
            })
            .unwrap();
        for i in 0..3 {
            check(
                &mut lines,
                &f[6 + 7 * i..13 + 7 * i],
                &p,
                i,
                if i == 0 { h.len() - 1 } else { j + 1 },
            );
        }
    }
    assert!(refs.is_empty());
    println!("Verified 2673 bases, all ranks and lower bounds");
}
