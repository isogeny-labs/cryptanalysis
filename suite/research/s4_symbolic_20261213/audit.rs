type P = [i32; 3];

fn m(x: i32) -> i32 {
    x.rem_euclid(13)
}

fn survivors(mask: usize, t: i32) -> Vec<P> {
    let mut s = vec![];
    let quad = |x: i32, y: i32| {
        [
            (x - y) * (x - y),
            -2 * (x + y) * (x * y + 1) - 4,
            (x * y - 1) * (x * y - 1) - 4 * x - 4 * y,
        ]
        .map(m)
    };
    for x in 0..13 {
        for y in x..13 {
            for z in y..13 {
                let bits = (1 << x) | (1 << y) | (1 << z);
                if mask & bits != bits {
                    continue;
                }
                let [a, b, c] = quad(x, y);
                let [d, e, f] = quad(t, z);
                if m((a * f - c * d).pow(2) - (b * d - a * e) * (c * e - b * f)) == 0 {
                    s.push([x + y + z, x * y + (x + y) * z, x * y * z].map(m));
                }
            }
        }
    }
    s.sort();
    assert!(s.windows(2).all(|w| w[0] != w[1]));
    s
}

use std::collections::{BTreeMap, BTreeSet};
fn num(s: &str) -> usize {
    s.parse().unwrap()
}
fn check<'a>(
    lines: &mut impl Iterator<Item = &'a str>,
    fields: &[&str],
    p: &[P],
    reference: &str,
    graph: bool,
) {
    assert_eq!(fields[0], reference);
    let profile: Vec<_> = reference.split(':').map(num).collect();
    let mut leads = BTreeSet::new();
    let mut tails = BTreeSet::new();
    for _ in 0..num(fields[1]) {
        let line = lines.next().unwrap().strip_prefix("R ").unwrap();
        let mut sum = vec![0; p.len()];
        let mut head = None;
        for term in line.split_whitespace() {
            let [a, i, j, k, l]: [usize; 5] = term
                .split(',')
                .map(num)
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();
            assert!((1..13).contains(&a) && (graph || l == 0));
            let e = [i, j, k, l];
            let order = (i + j + k + l, e);
            if let Some(h) = head {
                assert!(order < h);
                tails.insert(e);
            } else {
                assert!(a == 1 && order.0 < profile.len() && leads.insert(e));
                head = Some(order);
            }
            for (s, &[u, v, r]) in sum.iter_mut().zip(p) {
                let z = m((v + 3 * r).pow(2) + 7 * r * r);
                let mut x = a as i32;
                for (b, n) in [u, v, r, z].into_iter().zip(e) {
                    for _ in 0..n {
                        x = m(x * b);
                    }
                }
                *s = m(*s + x);
            }
        }
        assert!(head.is_some() && sum.iter().all(|&x| x == 0));
    }
    let mut standard = BTreeSet::new();
    let mut cols = 0;
    for (d, &target) in profile.iter().enumerate() {
        let old = standard.len();
        for i in 0..=d {
            for j in 0..=d - i {
                for k in 0..=d - i - j {
                    let l = d - i - j - k;
                    if !graph && l > 0 {
                        continue;
                    }
                    cols += 1;
                    let e = [i, j, k, l];
                    if leads.iter().all(|h| (0..4).any(|b| h[b] > e[b])) {
                        standard.insert(e);
                    }
                }
            }
        }
        assert_eq!(standard.len() - old, target);
    }
    assert!(tails.is_subset(&standard));
    assert_eq!(profile.last(), Some(&0));
    assert_eq!(standard.len(), p.len());
    assert_eq!(cols, num(fields[2]));
    let d = profile.len() - 1;
    let removed = if graph {
        (d + 2) * (d + 1) * d * (d - 1) / 24
    } else {
        0
    };
    assert_eq!(cols - removed, num(fields[3]));
    assert_eq!(num(fields[6]), p.len());
}
fn main() {
    let text = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = text.lines().skip(1);
    let mut refs = BTreeMap::new();
    for line in include_str!("graph.csv").lines().skip(1) {
        let f: Vec<_> = line.split(',').collect();
        assert!(refs.insert((f[0], f[1]), (f[2], f[9], "")).is_none());
    }
    for line in include_str!("plain.csv").lines().skip(1).step_by(10) {
        let f: Vec<_> = line.split(',').collect();
        assert_eq!(f[2], "0");
        refs.get_mut(&(f[0], f[1])).unwrap().2 = f[14];
    }
    assert_eq!(refs.len(), 891);
    while let Some(line) = lines.next() {
        let f: Vec<_> = line.split(',').collect();
        assert_eq!(f.len(), 23);
        let (n, graph, plain) = refs.remove(&(f[0], f[1])).unwrap();
        let p = survivors(num(f[0]), f[1].parse().unwrap());
        assert_eq!(num(n), p.len());
        assert_eq!(f[2], n);
        assert_eq!(num(f[5]), 78);
        assert_eq!(num(f[8]) + p.len(), 286);
        check(&mut lines, &f[9..16], &p, plain, false);
        check(&mut lines, &f[16..], &p, graph, true);
    }
    assert!(refs.is_empty());
    println!("Verified 891 paired presentations");
}
