type P = [i32; 3];
type E = [usize; 4];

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
fn columns(d: usize, graph: bool) -> Vec<E> {
    let mut out = vec![];
    for n in 0..=d {
        for k in 0..=if graph { n } else { 0 } {
            for a in 0..=n - k {
                for b in 0..=n - k - a {
                    out.push([a, b, n - k - a - b, k]);
                }
            }
        }
    }
    out
}
fn value(p: P, e: E, index: usize) -> i32 {
    let mut f = 1;
    for i in 0..3 {
        for _ in 0..e[i] + if i == index { 2 * e[3] } else { 0 } {
            f = m(f * p[i]);
        }
    }
    f
}
fn matrix(s: &[P], es: &[E], j: usize) -> Vec<Vec<i32>> {
    s.iter()
        .map(|&p| es.iter().map(|&e| value(p, e, j)).collect())
        .collect()
}
// Forward elimination on survivor rows. Count field operations independently
// of the earlier tagged monomial insertion construction.
fn reduce(a: &mut [Vec<i32>]) -> (Vec<usize>, usize, usize) {
    let width = a[0].len();
    let mut pivots = vec![];
    let (mut products, mut subs) = (0, 0);
    let mut charged = 0;
    for k in 0..width {
        let i = pivots.len();
        let Some(h) = (i..a.len()).find(|&h| a[h][k] != 0) else {
            continue;
        };
        a.swap(i, h);
        let inv = [0, 1, 7, 9, 10, 8, 11, 2, 5, 3, 4, 6, 12][a[i][k] as usize];
        let active = a[i + 1..].iter().filter(|r| r[k] != 0).count();
        charged += (1 + active) * (width - k);
        for x in &mut a[i][k..] {
            *x = m(*x * inv);
            products += 1;
        }
        assert_eq!(a[i][k], 1);
        for h in i + 1..a.len() {
            let t = a[h][k];
            if t != 0 {
                for l in k..width {
                    a[h][l] = m(a[h][l] - t * a[i][l]);
                    products += 1;
                    subs += 1;
                }
            }
        }
        pivots.push(k);
    }
    assert_eq!(products, charged);
    assert_eq!(
        products - subs,
        pivots.iter().map(|k| width - k).sum::<usize>()
    );
    (pivots, products, subs)
}
fn cubic(mask: usize, s: &[P]) {
    let es = columns(3, false);
    let mut a = matrix(s, &es, 3);
    let (p, ..) = reduce(&mut a);
    assert_eq!((s.len(), es.len(), p.len()), (30, 20, 19));
    let mut c = [0; 20];
    c[(0..20).find(|k| !p.contains(k)).unwrap()] = 1;
    for (i, &k) in p.iter().enumerate().rev() {
        c[k] = m(-a[i].iter().zip(c).map(|(x, y)| x * y).sum::<i32>());
    }
    assert!(c[10..].iter().any(|&x| x != 0));
    for &[u, v, r] in s {
        let mon = [
            1,
            r,
            v,
            u,
            r * r,
            v * r,
            v * v,
            u * r,
            u * v,
            u * u,
            r * r * r,
            v * r * r,
            v * v * r,
            v * v * v,
            u * r * r,
            u * v * r,
            u * v * v,
            u * u * r,
            u * u * v,
            u * u * u,
        ];
        assert_eq!(m(mon.iter().zip(c).map(|(x, y)| x * y).sum()), 0);
    }
    println!("CUBIC {mask} {c:?}");
}
fn num(x: &str) -> usize {
    x.parse().unwrap()
}
fn count(j: usize) -> usize {
    (1..=j + 1).map(|x| x * x).sum()
}
#[test]
fn menu() {
    let rows: Vec<_> = include_str!("panel.csv")
        .lines()
        .skip(1)
        .map(|line| line.split(',').collect::<Vec<_>>())
        .collect();
    assert_eq!(rows.len(), 8910);
    let mut covers = vec![];
    let mut defects = vec![];
    let mut ids = std::collections::BTreeSet::new();
    println!("mask,t,n,bound,opt,form,cutoff,cols,quotient,mul,sub,inv,profile");
    for block in rows.chunks_exact(10) {
        let r = &block[0];
        let mask = num(r[0]);
        let t = num(r[1]);
        assert!(ids.insert((mask, t)));
        let s = survivors(mask, t as i32);
        let bound = 1 + (num(r[3]) / 2).max((0..10).find(|&j| count(j) >= s.len()).unwrap());
        let mut opt = bound;
        if t == 10 && [6142, 7934, 8174].contains(&mask) {
            assert_eq!(bound, 4);
            cubic(mask, &s);
            defects.push(mask);
            opt = 5;
        }
        let mut cover = 0u16;
        for (i, row) in block.iter().enumerate() {
            assert_eq!((&row[..2], num(row[2])), (&r[..2], i));
            assert!(num(row[4]) >= opt);
            if i > 0 && num(row[4]) == opt {
                cover |= 1 << i;
            }
        }
        assert!(cover & 12 != 0);
        covers.push(cover);
        for form in [2, 3] {
            let row = &block[form];
            let d = num(row[4]);
            let es = columns(d, true);
            let mut a = matrix(&s, &es, form - 1);
            let (p, mul, sub) = reduce(&mut a);
            assert_eq!(p.len(), s.len());
            let mut gains = vec![0; d + 1];
            for &k in &p {
                gains[es[k].iter().sum::<usize>()] += 1;
            }
            assert_eq!(gains.iter().position(|&g| g == 0), Some(d));
            assert_eq!(gains, row[14].split(':').map(num).collect::<Vec<_>>());
            assert_eq!((es.len(), count(d)), (num(row[6]), num(row[8])));
            let eval = s.len()
                * es.iter()
                    .map(|e| e.iter().sum::<usize>() + e[3])
                    .sum::<usize>();
            assert_eq!(
                eval,
                s.len()
                    * (1..=d)
                        .map(|k| 5 * k * (k + 1) * (k + 2) * (k + 3) / 24)
                        .sum::<usize>()
            );
            println!(
                "{mask},{t},{},{bound},{opt},{form},{d},{},{},{},{sub},{},{}",
                s.len(),
                es.len(),
                count(d),
                mul + eval,
                p.len(),
                row[14]
            );
        }
    }
    assert_eq!(defects, [6142, 7934, 8174]);
    let small: Vec<_> = (1u16..512)
        .filter(|x| x.count_ones() <= 2 && covers.iter().all(|&c| c & (x << 1) != 0))
        .collect();
    assert_eq!(small, [6]);
}
