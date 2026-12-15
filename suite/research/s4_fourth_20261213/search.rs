#![allow(unused_imports)]
include!("../s4_double_20261213/points.rs");

// Products including 1 enumerate every column through degree two.
fn rank(points: &[P], [a, b, c]: P) -> usize {
    let coords: Vec<_> = points
        .iter()
        .map(|&[u, v, r]| {
            [
                1,
                u,
                v,
                r,
                m(v * v + 6 * v * r + 3 * r * r),
                m(u * u),
                m(r * r),
                m(a * u * v + b * u * r + c * v * r),
            ]
        })
        .collect();
    let mut pivots = vec![vec![]; points.len()];
    let mut count = 0;
    for i in 0..8 {
        for j in i..8 {
            let mut col: Vec<_> = coords.iter().map(|x| m(x[i] * x[j])).collect();
            for k in 0..col.len() {
                let t = col[k];
                if t == 0 {
                    continue;
                }
                if pivots[k].is_empty() {
                    let inv = (1..13).find(|x| m(x * t) == 1).unwrap();
                    for x in &mut col[k..] {
                        *x = m(*x * inv);
                    }
                    pivots[k] = col;
                    count += 1;
                    break;
                }
                for l in k..col.len() {
                    col[l] = m(col[l] - t * pivots[k][l]);
                }
            }
        }
    }
    count
}

fn main() {
    let mut cases = vec![];
    print!("uv,ur,vr,ambient");
    for (line, old) in include_str!("ref.csv")
        .lines()
        .skip(1)
        .zip(include_str!("plain.csv").lines().skip(1))
    {
        let f: Vec<_> = line.split(',').collect();
        let b: Vec<_> = old.split(',').collect();
        assert_eq!(&f[..3], &b[..3]);
        let d = b[9].split(':').count() - 1;
        let cutoff = f[13].split(':').count() - 1;
        if cutoff == 1 + d / 2 {
            continue;
        }
        assert_eq!((d, cutoff), (5, 4));
        let p = survivors(num(f[0]), f[1].parse().unwrap());
        assert_eq!(p.len(), num(f[2]));
        assert!(p.len() > 25);
        assert_eq!(rank(&p, [0; 3]), 25);
        print!(",m{}_t{}", f[0], f[1]);
        cases.push(p);
    }
    println!();
    assert_eq!(cases.len(), 11);
    let mut grid = vec![];
    for u in 0..5 {
        for v in 0..5 {
            for r in 0..5 {
                grid.push([u, v, r]);
            }
        }
    }
    let mut forms = vec![];
    for a in 0..13 {
        for b in 0..13 {
            for c in 0..13 {
                let q = [a, b, c];
                if q.iter().find(|&&x| x != 0) == Some(&1) {
                    forms.push(q);
                }
            }
        }
    }
    forms.sort_by_key(|q| (q.iter().filter(|&&x| x != 0).count(), *q));
    assert_eq!(forms.len(), 183);
    let mut winners = vec![];
    for q in forms {
        let [a, b, c] = q;
        let cap = rank(&grid, q);
        let mut ok = true;
        print!("{a},{b},{c},{cap}");
        for p in &cases {
            let r = rank(p, q);
            assert!(r <= cap);
            ok &= r == p.len();
            print!(",{r}");
        }
        println!();
        if ok {
            winners.push(q);
        }
    }
    eprintln!("Winners {} first {:?}", winners.len(), winners.first());
}
