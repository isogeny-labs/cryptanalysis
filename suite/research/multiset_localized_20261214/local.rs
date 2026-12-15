//! Constructor only. All inputs come from the pinned coefficient operations.
#![allow(dead_code)]
include!("../s4_orbitbase_20261214/algebra.rs");
include!("../s4_orbitbase_20261214/control.rs");

type Frame = [usize; 4];
type Row = [i32; 4];
type Square = [Row; 4];
fn invert(mut a: Square) -> Option<Square> {
    let mut b = [[0; 4]; 4];
    for i in 0..4 {
        b[i][i] = 1;
    }
    for k in 0..4 {
        let i = (k..4).find(|&j| a[j][k] != 0)?;
        a.swap(k, i);
        b.swap(k, i);
        let inv = (1..13).find(|x| x * a[k][k] % 13 == 1).unwrap();
        for j in 0..4 {
            a[k][j] = a[k][j] * inv % 13;
            b[k][j] = b[k][j] * inv % 13;
        }
        for i in 0..4 {
            if i == k {
                continue;
            }
            let c = 13 - a[i][k];
            for j in 0..4 {
                a[i][j] = (a[i][j] + c * a[k][j]) % 13;
                b[i][j] = (b[i][j] + c * b[k][j]) % 13;
            }
        }
    }
    Some(b)
}
fn dot(x: Row, y: Row) -> i32 {
    (x[0] * y[0] + x[1] * y[1] + x[2] * y[2] + x[3] * y[3]) % 13
}
struct Product {
    variables: [usize; 2],
    excluded: u64,
    support: u64,
    v: V,
}
fn local(f: &Field, p: &Part, calls: &mut usize) -> (Vec<Vec<usize>>, M) {
    let n = p.one.len();
    let mut span = Span {
        f,
        piv: vec![None; n],
    };
    let mut words = vec![vec![]];
    let mut values = vec![p.one.clone()];
    assert!(span.insert(p.one.clone(), 0));
    let mut apply = |v: &V, j: usize| {
        *calls += 1;
        f.apply(v, &p.act[j])
    };
    let mut i = 0;
    while words.len() < n {
        for j in words[i].last().copied().unwrap_or(0)..3 {
            let v = apply(&values[i], j);
            if span.insert(v.clone(), words.len()) {
                let mut w = words[i].clone();
                w.push(j);
                words.push(w);
                values.push(v);
            }
            if words.len() == n {
                break;
            }
        }
        i += 1;
    }
    // Local columns 0,1,2 are global variables restricted to this piece.
    let mut list = vec![vec![0], vec![1], vec![2]];
    list.extend(words.clone());
    let mut out = vec![];
    for i in 0..list.len() {
        for j in i..list.len() {
            let mut v = p.one.clone();
            for &s in list[i].iter().chain(&list[j]) {
                v = apply(&v, s);
            }
            out.push(span.convert(v));
        }
    }
    (words, out)
}
fn solve(t: u8, f: &Field) {
    let family = Family::new(f, control::input(t));
    let groups: Vec<V> = (0..6)
        .map(|i| (2 * i..if i == 5 { 13 } else { 2 * i + 2 }).collect())
        .collect();
    let mut blocks = vec![];
    let mut pieces = vec![];
    let mut calls = 0;
    let mut n = 0;
    let mut columns = 0;
    for i in 0..6 {
        for j in i..6 {
            for k in j..6 {
                let tensor = Tensor::new(f, &[i, j, k].map(|l| groups[l].clone()));
                let p = tensor.solve(&family.q);
                let d = p.one.len();
                columns += tensor.orbits.len();
                let mut words = vec![];
                if d > 0 {
                    let (w, prods) = local(f, &p, &mut calls);
                    words = w;
                    pieces.push((n, d, prods));
                }
                blocks.push(format!(
                    "[{i},{j},{k},{},{d},{words:?}]",
                    tensor.orbits.len()
                ));
                n += d;
            }
        }
    }
    assert!(n <= 64 && columns == 455);
    let mut a = vec![[0; 4]; n];
    let mut full = BTreeMap::new();
    for (off, d, prods) in pieces {
        let ix = |i| if i < 3 { i } else { i + off };
        let mut it = prods.into_iter();
        a[off][0] = 1;
        for i in 0..d + 3 {
            for j in i..d + 3 {
                let v = it.next().unwrap();
                if i < 3 && j == 3 {
                    for k in 0..d {
                        a[off + k][i + 1] = v[k] as i32;
                    }
                }
                let entry = full.entry([ix(i), ix(j)]).or_insert_with(|| vec![0; n]);
                entry[off..off + d].copy_from_slice(&v);
            }
        }
        assert!(it.next().is_none());
    }
    let mut products = vec![];
    for (variables, v) in full {
        let mut support = 0u64;
        for (i, &x) in v.iter().enumerate() {
            if x != 0 {
                support |= 1 << i;
            }
        }
        if support == 0 {
            continue;
        }
        let mut excluded = 0u64;
        for i in variables {
            if i >= 3 {
                excluded |= 1 << (i - 3);
            }
        }
        products.push(Product {
            variables,
            excluded,
            support,
            v,
        });
    }
    let mut count = 0usize;
    let mut best = usize::MAX;
    let mut wins = vec![];
    for i in 0..n {
        for j in i + 1..n {
            for k in j + 1..n {
                for l in k + 1..n {
                    let frame: Frame = [i, j, k, l];
                    let Some(inv) = invert(frame.map(|i| a[i])) else {
                        continue;
                    };
                    count += 1;
                    let mask = frame.iter().fold(0u64, |m, &i| m | (1 << i));
                    let mut cost = n * (n - 1) / 2;
                    for p in &products {
                        if p.excluded & mask != 0 {
                            continue;
                        }
                        if p.support & mask == 0 {
                            cost += p.support.count_ones() as usize;
                            continue;
                        }
                        let y = frame.map(|i| p.v[i] as i32);
                        let c = inv.map(|x| dot(x, y));
                        cost += c.iter().filter(|&&x| x != 0).count();
                        for (&x, &r) in p.v.iter().zip(&a) {
                            cost += (x as i32 != dot(r, c)) as usize;
                        }
                    }
                    if cost < best {
                        best = cost;
                        wins.clear();
                    }
                    if cost == best {
                        wins.push(frame);
                    }
                }
            }
        }
    }
    assert!(count > 0);
    let rows = products
        .iter()
        .map(|p| format!("[{:?},{:?}]", p.variables, p.v))
        .collect::<Vec<_>>();
    println!(
        r#"{{"t":{t},"n":{n},"calls":{calls},"blocks":[{}],"affine":{a:?},"products":[{}],"valid":{count},"cost":{best},"wins":{wins:?}}}"#,
        blocks.join(","),
        rows.join(",")
    );
}
fn main() {
    let f = Field::new(13, &[0]);
    for t in 0..13 {
        solve(t, &f);
    }
}
