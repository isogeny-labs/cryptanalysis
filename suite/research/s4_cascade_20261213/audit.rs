include!("../s4_double_20261213/points.rs");
type F = [usize; 10];
#[allow(dead_code, unused_imports)]
mod screen {
    include!("search.rs");
    pub(super) fn graph(k: usize) -> Vec<Vec<(usize, usize, i32)>> {
        candidate(k, [0, 0, 211, 64, 0, 50, 0, 0][k])
    }
}
type Forms = Vec<Vec<(usize, usize, i32)>>;
fn eval(p: P, e: F, g: &Forms) -> i32 {
    let mut x = [0; 10];
    x[..3].copy_from_slice(&p);
    for (i, f) in g.iter().enumerate() {
        x[i + 3] = m(f.iter().map(|&(a, b, c)| c * x[a] * x[b]).sum());
    }
    x.into_iter()
        .zip(e)
        .fold(1, |s, (x, n)| m(s * x.pow(n as u32)))
}
fn head_rank(g: &Forms) -> usize {
    let vars = g.len() + 3;
    let rows = g.len() * vars;
    let mut h = vec![vec![0; 1000]; rows];
    for (i, f) in g.iter().enumerate() {
        for &(a, b, c) in f {
            for l in 0..vars {
                let mut e = [a, b, l];
                e.sort();
                let cell = &mut h[i * vars + l][100 * e[0] + 10 * e[1] + e[2]];
                *cell = m(*cell + c);
            }
        }
    }
    let mut r = 0;
    for j in 0..1000 {
        if let Some(t) = (r..rows).find(|&i| h[i][j] != 0) {
            h.swap(t, r);
            for i in r + 1..rows {
                let k = h[i][j];
                if k != 0 {
                    for b in j..1000 {
                        h[i][b] = m(h[r][j] * h[i][b] - k * h[r][b]);
                    }
                }
            }
            r += 1;
        }
    }
    r
}
// Rank of every degree prefix via survivor-row pivots. No skipped columns.
fn check<'a>(lines: &mut impl Iterator<Item = &'a str>, fields: &[&str], p: &[P], g: &Forms) {
    let k = g.len();
    let profile: Vec<_> = fields[0].split(':').map(num).collect();
    let expected = profile.len() - 1;
    assert!((2..=3).contains(&expected));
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
            let mut e: F = [0; 10];
            for j in 0..10 {
                e[j] = it.next().unwrap();
            }
            assert_eq!(it.next(), None);

            assert!(e[k + 3..].iter().all(|&a| a == 0));
            let order = (e.iter().sum::<usize>(), e);
            if let Some(h) = head {
                assert!(order < h);
                tails.insert(e);
            } else {
                assert!(x == 1 && order.0 <= expected && leads.insert(e));
                head = Some(order);
            }
            for (s, &pt) in sum.iter_mut().zip(p) {
                *s = m(*s + x as i32 * eval(pt, e, g));
            }
        }
        assert!(head.is_some() && sum.iter().all(|&x| x == 0));
    }
    let mut standard = BTreeSet::new();
    let mut cols = vec![];
    for (d, &gain) in profile.iter().enumerate() {
        let start = standard.len();
        // Build the degree layer by multiplying the last one by each variable.
        let mut layer = BTreeSet::new();
        if d == 0 {
            layer.insert([0; 10]);
        } else {
            for &e in &cols {
                let mut f: F = e;
                if f.iter().sum::<usize>() != d - 1 {
                    continue;
                }
                for b in 0..k + 3 {
                    f[b] += 1;
                    layer.insert(f);
                    f[b] -= 1;
                }
            }
        }
        for e in layer {
            cols.push(e);
            if leads.iter().all(|h| (0..10).any(|b| h[b] > e[b])) {
                standard.insert(e);
            }
        }
        assert_eq!(standard.len() - start, gain);
    }
    assert!(tails.is_subset(&standard));
    assert_eq!(standard.len(), p.len());
    assert_eq!(cols.len(), num(fields[2]));
    assert_eq!(
        num(fields[3]),
        cols.len() - k - if expected == 2 { 0 } else { head_rank(g) }
    );
    verify_rank(p, &cols, &profile, expected, g);
    assert_eq!(num(fields[6]), p.len());
}
fn verify_rank(p: &[P], cols: &[F], profile: &[usize], expected: usize, g: &Forms) {
    let mut a: Vec<Vec<_>> = p
        .iter()
        .map(|&pt| cols.iter().map(|&e| eval(pt, e, g)).collect())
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

fn main() {
    for k in 0..=7 {
        println!("Head rank {k} {}", head_rank(&screen::graph(k)));
    }
    let mut orig = BTreeMap::new();
    for line in include_str!("reference.csv").lines().skip(1) {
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
        assert_eq!(&f[..6], &old[..6]);
        let aux = num(f[6]);
        let plain: Vec<_> = old[7].split(':').map(num).collect();
        let mut cols = vec![];
        for d in 0..plain.len() {
            for a in 0..=d {
                for b in 0..=d - a {
                    cols.push([a, b, d - a - b, 0, 0, 0, 0, 0, 0, 0]);
                }
            }
        }
        verify_rank(&p, &cols, &plain, plain.len() - 1, &vec![]);
        let h = |j: usize| old[7].split(':').take(j + 1).map(num).sum::<usize>();
        assert_eq!([num(f[7]), num(f[8])], [h(1), h(2)]);
        for k in 0..=aux {
            let bound = h(2) + k * h(1) + (k * k - k) / 2;
            assert_eq!(bound >= n, k == aux);
            assert_eq!(bound >= n && (k != 1 || h(4) >= n), k == aux);
            if k == aux {
                assert_eq!(bound, num(f[9]));
            }
        }
        check(&mut lines, &f[10..], &p, &screen::graph(aux));
    }
    assert!(orig.is_empty());
    println!("Verified 891 minimal graphs and unpruned profiles");
}
