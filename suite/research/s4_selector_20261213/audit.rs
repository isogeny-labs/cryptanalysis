include!("../s4_double_20261213/points.rs");
type F = [usize; 7];

fn eval(p: P, e: F, mode: usize) -> i32 {
    let [u, v, r] = p;
    let z = m((v + 3 * r).pow(2) + 7 * r * r);
    let w = m(u * u);
    let y = m(r * r);
    let q = if mode == 0 { 0 } else { m(u * v) };
    let mut t = 1;
    for (x, n) in [u, v, r, z, w, y, q].into_iter().zip(e) {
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
            let mut e: F = [0; 7];
            for j in 0..7 {
                e[j] = it.next().unwrap();
            }
            assert_eq!(it.next(), None);
            assert!(e[3 + mode..].iter().all(|&x| x == 0));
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
                        for w in 0..=d - i - j - k - l {
                            for y in 0..=d - i - j - k - l - w {
                                let q = d - i - j - k - l - w - y;
                                if [l, w, y, q][mode..].iter().any(|&x| x != 0) {
                                    continue;
                                }
                                let e = [i, j, k, l, w, y, q];
                                cols.push(e);
                                if leads.iter().all(|h| (0..7).any(|b| h[b] > e[b])) {
                                    standard.insert(e);
                                }
                            }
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
    verify_rank(p, &cols, mode, &profile, expected);
    assert_eq!(num(fields[6]), p.len());
}
fn verify_rank(p: &[P], cols: &[F], mode: usize, profile: &[usize], expected: usize) {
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
}

fn choose(n: usize, k: usize) -> usize {
    if k > n {
        0
    } else {
        (1..=k).fold(1, |a, i| a * (n + 1 - i) / i)
    }
}
fn main() {
    let mut orig = BTreeMap::new();
    for line in include_str!("plain.csv").lines().skip(1) {
        let v: Vec<_> = line.split(',').collect();
        assert!(orig.insert((v[0], v[1]), v).is_none());
    }
    assert_eq!(orig.len(), 891);
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = data.lines().skip(1);
    while let Some(line) = lines.next() {
        let f: Vec<_> = line.split(',').collect();
        assert_eq!(f.len(), 17);
        let old = orig.remove(&(f[0], f[1])).unwrap();
        let p = survivors(num(f[0]), f[1].parse().unwrap());
        let n = p.len();
        assert_eq!(n, num(f[2]));
        assert_eq!(f[7], old[9]);
        let h: Vec<_> = f[7].split(':').map(num).collect();
        let d = h.len() - 1;
        let mut cols = vec![];
        for t in 0..=d {
            for u in 0..=t {
                for v in 0..=t - u {
                    cols.push([u, v, t - u - v, 0, 0, 0, 0]);
                }
            }
        }
        verify_rank(&p, &cols, 0, &h, d);
        let j = d / 2;
        let aux = num(f[6]);
        assert!(aux <= 4);
        let caps: Vec<_> = f[8].split(':').map(num).collect();
        assert_eq!(caps.len(), aux + 1);
        for k in 0..=aux {
            let cap: usize = (0..=j)
                .map(|i| choose(k, i) * h[..=j - i].iter().sum::<usize>())
                .sum();
            assert_eq!(cap, caps[k]);
            assert_eq!(cap >= n, k == aux);
        }
        assert_eq!(num(f[9]), n + (aux + 1) * j);
        check(&mut lines, &f[10..], &p, aux, j + 1);
    }
    assert!(orig.is_empty());
    println!("Verified 891 pivot profiles, minimality certificates and generated bases");
}
