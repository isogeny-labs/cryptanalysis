include!("points.rs");
type F = [usize; 12];
type Forms = usize;
fn eval(p: P, e: F, k: &Forms) -> i32 {
    let [u, v, r] = p;
    let [a, b, c] = p.map(|x| m(x * x));
    let mut x = [
        u,
        v,
        r,
        a,
        b,
        c,
        m(a * a),
        m(b * b),
        m(c * c),
        m(a * b),
        m(b * c),
        m(a * (c + u)),
    ];
    match k {
        0 | 1 | 9 => (),
        2 => {
            x[3] = m(u * (u + v));
            x[4] = m(b - 2 * u * x[3]);
        }
        3 => {
            let d = m(u * (u - 4 * r));
            let f = m(b - d * r);
            x[3..6].copy_from_slice(&[d, f, m(c + 6 * d * f)]);
        }
        8 => {
            let d = m(a * (a - 5 * c));
            let f = m(b * b + 4 * d * u);
            x[6..11].copy_from_slice(&[
                d,
                f,
                m(c * c - 2 * v * a),
                m(d * d - r * a),
                m(f * f - 6 * c * d),
            ]);
        }
        4 => {
            x[3] = m(a - 6 * v * r);
            x[6] = m(x[3] * x[3]);
        }
        5 => {
            x[6] = m(a * a - 4 * u * v);
            x[7] = m(b * b - 5 * v * a);
        }
        6 | 7 => x[8] = m(c * c + u * v),
        _ => unreachable!(),
    }
    x.into_iter()
        .zip(e)
        .fold(1, |s, (x, n)| m(s * x.pow(n as u32)))
}
include!("rank.inc");

fn affine(p: &[P]) -> usize {
    let mut piv = vec![vec![]; 4];
    p.iter()
        .filter(|x| insert(vec![1, x[0], x[1], x[2]], &mut piv))
        .count()
}
// Reconstruct the largest line or plane from independent spanning
// tuples, without the direction/normal enumeration of probe.rs.
fn flat(p: &[P], dimension: usize) -> Vec<usize> {
    let mut best = vec![];
    for i in 0..p.len() {
        for j in i + 1..p.len() {
            let stop = if dimension == 1 { j + 2 } else { p.len() };
            for l in j + 1..stop {
                let mut basis = vec![p[i], p[j]];
                if dimension == 2 {
                    basis.push(p[l]);
                }
                if affine(&basis) != dimension + 1 {
                    continue;
                }
                let mut set = vec![];
                for (s, &pt) in p.iter().enumerate() {
                    basis.push(pt);
                    if affine(&basis) == dimension + 1 {
                        set.push(s);
                    }
                    basis.pop();
                }
                if set.len() > best.len() {
                    best = set;
                }
            }
        }
    }
    best
}

fn main() {
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = data.lines().skip(1);
    println!("mask,t,linear,free,quadratic,rank2,rank3,syz,dreg,flat_dim,indices,loss,forced");
    let mut count = 0;
    for parent in include_str!("frontier.csv").lines().skip(1) {
        let old: Vec<_> = parent.split(',').collect();
        let p = survivors(num(old[0]), old[1].parse().unwrap());
        let n = p.len();
        assert_eq!(n, num(old[2]));
        let f: Vec<_> = lines.next().unwrap().split(',').collect();
        assert_eq!(f.len(), 16);
        assert_eq!(&f[..6], &old[..6]);
        let a = affine(&p);
        assert_eq!(a, num(f[6]));
        let mut basis = vec![vec![]; n];
        let mut h2 = 0;
        for d in 0..=2 {
            for e in layer(3, d) {
                h2 += usize::from(insert(
                    p.iter().map(|&x| eval(x, e, &0)).collect(),
                    &mut basis,
                ));
            }
        }
        let base = (0..=9)
            .find(|&j| 3 * n <= (a + j) * (a + j + 1) && h2 + j * a + (j * j - j) / 2 >= n)
            .unwrap();
        assert_eq!(base, num(f[7]));
        let k = num(f[8]);
        assert!((base..=base + 1).contains(&k) && k <= 9);
        let mut indices = vec![];
        let (mut dim, mut loss, mut forced) = (0, 0, 0);
        if k > base {
            dim = if base == 1 { 1 } else { 2 };
            indices = flat(&p, dim);
            let s = dim + base;
            let t = indices.len();
            assert!(3 * t > (s + 1) * (s + 2));
            // Interpolation forces exactly s free directions on the subset.
            assert!(s * (s + 1) / 2 < t && t <= (s + 1) * (s + 2) / 2);
            loss = s * (s + 1) * (s + 2) / 6 - s * ((s + 1) * (s + 2) / 2 - t);
            let r = a - 1 + base;
            let q = (r + 1) * (r + 2) / 2 - n;
            forced = r * q + loss - r * (r + 1) * (r + 2) / 6;
        }
        let vars = 3 + k;
        let cols = (vars + 1) * (vars + 2) / 2;
        assert_eq!((num(f[11]), num(f[12]), num(f[15])), (cols, cols - k, n));
        let mut rows = vec![vec![]; 4];
        for _ in 0..num(f[10]) {
            let (d, row) = parse(lines.next().unwrap(), vars, &p, &k);
            assert!(d <= 2);
            rows[d].push(row);
        }
        let mut piv = vec![vec![]; n];
        let mut gains = vec![];
        for d in 0..=2 {
            let mut gain = 0;
            for e in layer(vars, d) {
                gain += usize::from(insert(
                    p.iter().map(|&x| eval(x, e, &k)).collect(),
                    &mut piv,
                ));
            }
            gains.push(gain);
        }
        assert_eq!(gains.iter().sum::<usize>(), n);
        if gains[2] != 0 {
            gains.push(0);
        }
        assert_eq!(gains, f[9].split(':').map(num).collect::<Vec<_>>());
        let mut values = vec![];
        for d in 1..=3 {
            let (width, lower, rank) = ranks(&rows, vars, d);
            assert_eq!(width - rank, gains.get(d).copied().unwrap_or(0));
            assert_eq!(rank - lower, rows[d].len());
            values.push(rank);
        }
        let [l, t, c] = values[..] else {
            unreachable!()
        };
        let r = vars - l;
        let q = rows[2].len();
        assert_eq!(n + q, (r + 1) * (r + 2) / 2);
        let syz = r * q - r * (r + 1) * (r + 2) / 6;
        println!(
            "{},{},{l},{r},{q},{t},{c},{syz},{},{dim},{},{loss},{forced}",
            f[0],
            f[1],
            gains.len() - 1,
            indices
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(":")
        );
        count += 1;
    }
    assert!(lines.next().is_none());
    assert_eq!(count, 891);
    eprintln!("Verified 891 minimal coordinate counts, graph ideals and homogeneous spans");
}
