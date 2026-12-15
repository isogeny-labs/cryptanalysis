use std::io::{self, Read};
type Row = [i32; 10];
fn support(x: &[i32]) -> usize {
    x.iter().filter(|&&a| a != 0).count()
}
fn interpolate(mut a: [Row; 4]) -> Option<[Row; 4]> {
    for k in 0..4 {
        let i = (k..4).find(|&i| a[i][k] != 0)?;
        a.swap(k, i);
        let inv = (1..13).find(|x| x * a[k][k] % 13 == 1).unwrap();
        for x in &mut a[k] {
            *x = *x * inv % 13;
        }
        let p = a[k];
        for (j, r) in a.iter_mut().enumerate() {
            if j != k {
                let b = 13 - r[k];
                for (x, y) in r.iter_mut().zip(p) {
                    *x = (*x + b * y) % 13;
                }
            }
        }
    }
    Some(a)
}
fn residual(r: &Row, b: &[Row; 4], j: usize) -> i32 {
    (r[j] + 676 - r[0] * b[0][j] - r[1] * b[1][j] - r[2] * b[2][j] - r[3] * b[3][j]) % 13
}
fn basis(rows: &[Row], b: &[Row; 4]) -> Vec<(usize, [i32; 6])> {
    let mut cols: Vec<[i32; 6]> = b.iter().map(|r| r[4..].try_into().unwrap()).collect();
    for r in rows {
        cols.push(std::array::from_fn(|j| residual(r, b, j + 4)));
    }
    let mut buckets = vec![vec![]; rows.len() + 7];
    // Last nonzero coefficient is 1.
    for k in 0..6 {
        for mut code in 0..13usize.pow(k as u32) {
            let mut v = [0; 6];
            v[k] = 1;
            for x in &mut v[..k] {
                *x = (code % 13) as i32;
                code /= 13;
            }
            let w = support(&v)
                + cols
                    .iter()
                    .filter(|c| (0..6).map(|i| c[i] * v[i]).sum::<i32>() % 13 != 0)
                    .count();
            buckets[w].push(v);
        }
    }
    let mut pivots = [[0; 6]; 6];
    let mut out = vec![];
    for (w, vs) in buckets.into_iter().enumerate() {
        for v in vs {
            let mut u = v;
            for k in 0..6 {
                if u[k] == 0 {
                    continue;
                }
                let p = pivots[k];
                if p[k] == 0 {
                    pivots[k] = u;
                    out.push((w, v));
                    if out.len() == 6 {
                        return out;
                    }
                    break;
                }
                let a = u[k];
                for j in k..6 {
                    u[j] = (u[j] * p[k] + (13 - a) * p[j]) % 13;
                }
            }
        }
    }
    unreachable!()
}
fn main() {
    let mut s = String::new();
    io::stdin().read_to_string(&mut s).unwrap();
    let mut input = s.split_whitespace().map(|x| x.parse::<usize>().unwrap());
    for t in 0..13 {
        let n = input.next().unwrap();
        let rows: Vec<Row> = (0..n)
            .map(|_| {
                let [u, v, r] = std::array::from_fn(|_| input.next().unwrap() as i32);
                [
                    1,
                    u,
                    v,
                    r,
                    u * u % 13,
                    u * v % 13,
                    u * r % 13,
                    v * v % 13,
                    v * r % 13,
                    r * r % 13,
                ]
            })
            .collect();
        let mut count = 0;
        let mut best = usize::MAX;
        let mut wins = vec![];
        let m = n * (n - 1) / 2;
        let fixed = m - 6 + n - 4 + rows.iter().map(|r| support(&r[1..4])).sum::<usize>();
        for i in 0..n {
            for j in i + 1..n {
                for k in j + 1..n {
                    for l in k + 1..n {
                        let f = [i, j, k, l];
                        let a = f.map(|i| rows[i]);
                        let Some(b) = interpolate(a) else { continue };
                        count += 1;
                        let base = fixed - a.iter().map(|r| support(&r[1..4])).sum::<usize>();
                        let cost = base
                            + 6
                            + b.iter().map(|r| support(&r[4..])).sum::<usize>()
                            + rows
                                .iter()
                                .map(|r| (4..10).filter(|&p| residual(r, &b, p) != 0).count())
                                .sum::<usize>();
                        if cost < best {
                            best = cost;
                            wins.clear();
                        }
                        if cost == best {
                            wins.push((f, b, base));
                        }
                    }
                }
            }
        }
        println!("G {t} {n} {count} {best} {}", wins.len());
        for (f, b, base) in wins {
            let opt = basis(&rows, &b);
            print!("F {} {} {} {} {}", f[0], f[1], f[2], f[3], base);
            for (w, v) in opt {
                print!(" {w}");
                for x in v {
                    print!(" {x}");
                }
            }
            println!();
        }
    }
    assert!(input.next().is_none());
}
