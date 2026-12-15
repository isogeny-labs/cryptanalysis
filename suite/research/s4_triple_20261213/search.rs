include!("../s4_double_20261213/points.rs");
type Q = [i32; 4];
type V = Vec<i32>;
// Columns through degree d in the five old variables.
fn cols(points: &[P], d: usize) -> Vec<V> {
    let vals: Vec<_> = points
        .iter()
        .map(|&[u, v, r]| [1, u, v, r, m(v * v + 6 * v * r + 3 * r * r), m(u * u)])
        .collect();
    let mut out = vec![];
    for i in 0..6 {
        for j in i..6 {
            for k in j..6 {
                if (d == 0 && k != 0) || (d == 1 && j != 0) || (d == 2 && i != 0) {
                    continue;
                }
                out.push(vals.iter().map(|x| m(x[i] * x[j] * x[k])).collect());
            }
        }
    }
    out
}
// Track row operations on the identity. The zero rows give a basis
// of the annihilator of the old columns.
fn annihilator(cols: Vec<V>) -> Vec<V> {
    let n = cols[0].len();
    let width = cols.len();
    let mut a: Vec<V> = (0..n)
        .map(|i| {
            let mut row: V = cols.iter().map(|x| x[i]).collect();
            row.resize(width + n, 0);
            row[width + i] = 1;
            row
        })
        .collect();
    let mut rank = 0;
    for k in 0..width {
        let Some(h) = (rank..n).find(|&i| a[i][k] != 0) else {
            continue;
        };
        a.swap(rank, h);
        let inv = (1..13).find(|x| m(x * a[rank][k]) == 1).unwrap();
        for i in rank + 1..n {
            let t = m(a[i][k] * inv);
            for j in k..width + n {
                a[i][j] = m(a[i][j] - t * a[rank][j]);
            }
        }
        rank += 1;
    }
    a.into_iter()
        .skip(rank)
        .map(|row| {
            assert!(row[..width].iter().all(|&x| x == 0));
            row[width..].to_vec()
        })
        .collect()
}
struct Case {
    p: Vec<P>,
    ann: Vec<V>,
    blocks: Vec<Vec<V>>,
}
fn passes(c: &Case, [a, b, h, d]: Q) -> bool {
    let y: V =
        c.p.iter()
            .map(|&[u, v, r]| m(a * r * r + b * u * v + h * u * r + d * v * r))
            .collect();
    let mut pow = vec![1; y.len()];
    let n = c.ann.len();
    let mut rows = vec![V::new(); n];
    let mut rank = 0;
    for block in &c.blocks {
        for (x, z) in pow.iter_mut().zip(&y) {
            *x = m(*x * z);
        }
        for col in block {
            let w: V = pow.iter().zip(col).map(|(x, t)| m(x * t)).collect();
            let mut v: V = c
                .ann
                .iter()
                .map(|r| m(r.iter().zip(&w).map(|(x, t)| x * t).sum()))
                .collect();
            for i in 0..n {
                let t = v[i];
                if t == 0 {
                    continue;
                }
                if rows[i].is_empty() {
                    let inv = (1..13).find(|x| m(x * t) == 1).unwrap();
                    for x in &mut v[i..] {
                        *x = m(*x * inv);
                    }
                    rows[i] = v;
                    rank += 1;
                    if rank == n {
                        return true;
                    }
                    break;
                }
                for j in i..n {
                    v[j] = m(v[j] - t * rows[i][j]);
                }
            }
        }
    }
    false
}
fn main() {
    let mut cases = vec![];
    for (line, old) in include_str!("ref.csv")
        .lines()
        .skip(1)
        .zip(include_str!("plain.csv").lines().skip(1))
    {
        let x: Vec<_> = line.split(',').collect();
        let y: Vec<_> = old.split(',').collect();
        assert_eq!(&x[..3], &y[..3]);
        let n = num(x[2]);
        let h: Vec<_> = x[20].split(':').map(num).collect();
        let plain: Vec<_> = y[9].split(':').map(num).collect();
        let j = (0..h.len())
            .find(|&k| {
                h[..=k].iter().sum::<usize>() + h[..k].iter().sum::<usize>() >= n
                    && plain.iter().take(2 * k + 1).sum::<usize>() >= n
            })
            .unwrap();
        if j + 1 == h.len() - 1 {
            continue;
        }
        assert!(j == 2 || j == 3);
        let p = survivors(num(x[0]), x[1].parse().unwrap());
        assert_eq!(p.len(), n);
        let ann = annihilator(cols(&p, j));
        assert_eq!(ann.len() + h[..=j].iter().sum::<usize>(), n);
        let blocks = (0..j).rev().map(|k| cols(&p, k)).collect();
        cases.push(Case { p, ann, blocks });
    }
    assert_eq!(cases.len(), 126);
    let mut choices = vec![];
    for i in 0..4 {
        for mut t in 0..13i32.pow(3 - i) {
            let mut q = [0; 4];
            q[i as usize] = 1;
            for x in q[i as usize + 1..].iter_mut().rev() {
                *x = t % 13;
                t /= 13;
            }
            choices.push(q);
        }
    }
    choices.sort_by_key(|q| (q.iter().filter(|&&x| x != 0).count(), *q));
    assert_eq!(choices.len(), 2380);
    assert_eq!(choices.iter().collect::<BTreeSet<_>>().len(), 2380);
    let mut union = 0u128;
    let mut first = None;
    println!("rr,uv,ur,vr,miss3,miss4,failures");
    for q in choices {
        let mut misses = [0; 2];
        let mut bits = 0u128;
        for (i, c) in cases.iter().enumerate() {
            if !passes(c, q) {
                bits |= 1u128 << i;
                misses[c.blocks.len() - 2] += 1;
            }
        }
        if bits == 0 && first.is_none() {
            first = Some(q);
        }
        union |= !bits;
        println!(
            "{},{},{},{},{},{},{bits:032x}",
            q[0], q[1], q[2], q[3], misses[0], misses[1]
        );
    }
    eprintln!(
        "Winner {first:?} uncovered {}",
        (!union as u128).count_ones()
    );
}
