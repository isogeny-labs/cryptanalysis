include!("points.rs");
type F = [usize; 12];
#[derive(Default)]
struct Forms {
    k: usize,
    code: usize,
    stair: Vec<Vec<usize>>,
}
include!("evaluation.inc");
fn eval(p: P, e: F, g: &Forms) -> i32 {
    if g.code == 0 && g.stair.is_empty() {
        return prior(p, e, &g.k);
    }
    let [u, v, r] = p;
    let [a, b, c] = p.map(|z| m(z * z));
    let (d, f, h) = (m(a * a), m(b * b), m(c * c));
    let mut x = [u, v, r, a, b, c, d, f, h, m(a * b), m(b * c), 0];
    if !g.stair.is_empty() {
        for (i, w) in g.stair.iter().enumerate() {
            x[3 + i] = w.iter().fold(1, |acc, &j| m(acc * p[j]));
        }
    } else {
        assert_eq!(g.k, if g.code == 71 { 7 } else { 8 });
        match g.code {
            1 => (),
            2 => x[10] = m(b * c + u * a),
            40 => x[6..11].copy_from_slice(&[
                m(d + a * u),
                m(f + 2 * a * v),
                m(h + 5 * c * r),
                m(a * b - 3 * a * u),
                m(b * c + 5 * a * v),
            ]),
            71 => {
                x[6] = m(d + a * u);
                x[7] = m(f + 2 * a * v);
                x[8] = m(h + 5 * c * r);
                x[9] = m(x[6] * x[6] - 3 * a * u);
            }
            80 | 82 | 83 | 110 => {
                if g.code == 110 {
                    x[6] = m(d + u * a);
                }
                x[9] = m(x[6] * x[6]);
                x[10] = m(f * f
                    + match g.code {
                        82 => u * v,
                        83 => u * r,
                        _ => 0,
                    });
            }
            _ => unreachable!(),
        }
    }
    x.into_iter()
        .zip(e)
        .fold(1, |acc, (z, i)| m(acc * z.pow(i as u32)))
}
include!("rank.inc");
include!("flats.inc");
fn main() {
    let compressed = std::env::args().nth(2).as_deref() == Some("compact");
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = data.lines().skip(1);
    println!(
        "mask,t,linear,free,quadratic,rank2,rank3,syz,dreg,flat_dim,indices,loss,forced,lower"
    );
    let mut count = 0;
    for parent in include_str!("frontier.csv").lines().skip(1) {
        let old: Vec<_> = parent.split(',').collect();
        let p = survivors(num(old[0]), old[1].parse().unwrap());
        let n = p.len();
        assert_eq!(n, num(old[2]));
        let f: Vec<_> = lines.next().unwrap().split(',').collect();
        assert_eq!(f.len(), if compressed { 22 } else { 20 });
        assert_eq!(&f[..6], &old[..6]);
        let a = affine(&p);
        assert_eq!(a, num(f[6]));
        let mut basis = vec![vec![]; n];
        let mut h2 = 0;
        for d in 0..=2 {
            for e in layer(3, d) {
                h2 += usize::from(insert(
                    p.iter().map(|&x| eval(x, e, &Forms::default())).collect(),
                    &mut basis,
                ));
            }
        }
        let base = (0..=9)
            .find(|&j| 3 * n <= (a + j) * (a + j + 1) && h2 + j * a + (j * j - j) / 2 >= n)
            .unwrap();
        assert_eq!(base, num(f[7]));
        let minimum = num(f[16]);
        assert!((base..=base + 1).contains(&minimum) && minimum <= 9);
        let mut indices = vec![];
        let (mut dim, mut loss, mut forced) = (0, 0, 0);
        if minimum > base {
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
        let k = num(f[8]);
        let lin = n - a;
        assert!(minimum <= lin);
        let chosen = lin <= 9;
        assert_eq!(k, if chosen { lin } else { minimum });
        let code = num(f[17]);
        assert_eq!(code > 0, !chosen && (k == 8 || (k == 7 && n == 43)));
        assert_eq!(f[18], if chosen { old[7] } else { "" });
        let stair: Vec<Vec<usize>> = f[18]
            .split(':')
            .filter(|w| !w.is_empty())
            .map(|w| w.bytes().map(|b| usize::from(b - b'0')).collect())
            .collect();
        assert_eq!(stair.len(), if chosen { k } else { 0 });
        for (i, w) in stair.iter().enumerate() {
            assert!(w.len() >= 2);
            let (x, y) = w.split_at(w.len() / 2);
            for z in [x, y] {
                assert!(z.len() == 1 || stair[..i].iter().any(|t| t == z));
            }
        }
        let graph = Forms { k, code, stair };
        let vars = 3 + k;
        let cols = (vars + 1) * (vars + 2) / 2;
        assert_eq!((num(f[11]), num(f[12]), num(f[15])), (cols, cols - k, n));
        let mut rows = vec![vec![]; 4];
        for _ in 0..num(f[10]) {
            let (d, row) = parse(lines.next().unwrap(), vars, &p, &graph);
            assert!(d <= 2);
            rows[d].push(row);
        }
        let mut piv = vec![vec![]; n];
        let mut gains = vec![];
        for d in 0..=2 {
            let mut gain = 0;
            for e in layer(vars, d) {
                gain += usize::from(insert(
                    p.iter().map(|&x| eval(x, e, &graph)).collect(),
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
            if !compressed || d != 2 || chosen {
                assert_eq!(width - rank, gains.get(d).copied().unwrap_or(0));
            } else {
                assert!(width - rank >= gains[2]);
            }
            assert_eq!(rank - lower, rows[d].len());
            values.push(rank);
        }
        let [l, t, c] = values[..] else {
            unreachable!()
        };
        let r = vars - l;
        let q = rows[2].len();
        assert_eq!(r + 1, a + k);
        assert_eq!(gains.len() - 1, if chosen { 2 } else { 3 });
        let lower = if chosen {
            r * (r + 1) / 2
        } else {
            ((r + 1) * (r + 2)).div_ceil(6)
        };
        assert!(lower <= q);
        if compressed {
            assert_eq!(q, lower);
        } else {
            assert_eq!(n + q, (r + 1) * (r + 2) / 2);
        }
        let syz = r * q - r * (r + 1) * (r + 2) / 6;
        println!(
            "{},{},{l},{r},{q},{t},{c},{syz},{},{dim},{},{loss},{forced},{}",
            f[0],
            f[1],
            gains.len() - 1,
            indices
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(":"),
            l + lower
        );
        count += 1;
    }
    assert!(lines.next().is_none());
    assert_eq!(count, 891);
    eprintln!("Verified 891 budget-nine lifts, evaluations and homogeneous spans");
}
