include!("../s4_double_20261213/points.rs");
type F = [usize; 10];
fn eval(p: P, e: F) -> i32 {
    let [u, v, r] = p;
    let [a, b, c] = p.map(|x| m(x * x));
    let x = [
        u,
        v,
        r,
        a,
        b,
        c,
        m(a * (a - 2 * b) + 3 * v * b),
        m(b * (b + 2 * v) + v * c),
        m(c * (c + v) + u * a),
        m(a * (7 * b - 3 * r)),
    ];
    x.into_iter()
        .zip(e)
        .fold(1, |s, (x, n)| m(s * x.pow(n as u32)))
}
// Form homogeneous graph heads by evaluating each quadratic on unit
// vectors and pair sums, and rank all their linear multiples.
fn head_rank() -> usize {
    let mut h = vec![vec![0; 1000]; 70];
    let forms = |p: [i32; 6]| {
        let [u, v, r, a, b, c] = p;
        [
            u * u,
            v * v,
            r * r,
            a * a + 3 * v * b + 11 * a * b,
            b * b + 2 * v * b + v * c,
            c * c + v * c + u * a,
            7 * a * b + 10 * r * a,
        ]
    };
    for i in 0..6 {
        for j in i..6 {
            let mut x = [0; 6];
            x[i] = 1;
            let mut y = [0; 6];
            y[j] = 1;
            let mut z = x;
            z[j] += 1;
            for l in 0..10 {
                let mut e = [i, j, l];
                e.sort();
                for f in 0..7 {
                    h[10 * f + l][100 * e[0] + 10 * e[1] + e[2]] = m(if i == j {
                        forms(x)[f]
                    } else {
                        forms(z)[f] - forms(x)[f] - forms(y)[f]
                    });
                }
            }
        }
    }
    let mut r = 0;
    for j in 0..1000 {
        if let Some(t) = (r..70).find(|&i| h[i][j] != 0) {
            h.swap(t, r);
            for i in r + 1..70 {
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
fn check<'a>(lines: &mut impl Iterator<Item = &'a str>, fields: &[&str], p: &[P]) {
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

            let order = (e.iter().sum::<usize>(), e);
            if let Some(h) = head {
                assert!(order < h);
                tails.insert(e);
            } else {
                assert!(x == 1 && order.0 <= expected && leads.insert(e));
                head = Some(order);
            }
            for (s, &pt) in sum.iter_mut().zip(p) {
                *s = m(*s + x as i32 * eval(pt, e));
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
                for b in 0..10 {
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
    assert_eq!(num(fields[3]), if expected == 2 { 59 } else { 209 });
    verify_rank(p, &cols, &profile, expected);
    assert_eq!(num(fields[6]), p.len());
}
fn verify_rank(p: &[P], cols: &[F], profile: &[usize], expected: usize) {
    let mut a: Vec<Vec<_>> = p
        .iter()
        .map(|&pt| cols.iter().map(|&e| eval(pt, e)).collect())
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
    let rank = head_rank();
    println!("Cubic head rank {rank}");
    assert_eq!(rank, 70);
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
        assert_eq!(f.len(), 13);
        let old = orig.remove(&(f[0], f[1])).unwrap();
        let p = survivors(num(f[0]), f[1].parse().unwrap());
        let n = p.len();
        assert_eq!(n, num(f[2]));
        assert_eq!(&f[..6], &old[..6]);
        check(&mut lines, &f[6..], &p);
    }
    assert!(orig.is_empty());
    println!("Verified 891 nested bases and unpruned profiles");
}
