//! Compute reduced multiples and canonical relation rows from #2862 coefficients.
use std::{collections::BTreeMap, env, fs, path::Path};
const N: usize = 455;
const CUT: [usize; 4] = [1, 13, 91, N];
type Row = [u8; N];
fn add(v: &mut Row, c: u8, w: &Row) {
    if c == 0 {
        return;
    }
    for (x, &y) in v.iter_mut().zip(w) {
        *x = (*x + c * y) % 13;
    }
}
fn insert(piv: &mut [Option<Row>], mut v: Row) {
    // Reduce all occupied columns before choosing a new pivot.
    for i in (0..N).rev() {
        if v[i] != 0 {
            if let Some(w) = &piv[i] {
                let c = 13 - v[i];
                add(&mut v, c, w);
            }
        }
    }
    if let Some(i) = v.iter().rposition(|&x| x != 0) {
        assert!(piv[i].is_none());
        let a = (1..13).find(|x| x * v[i] % 13 == 1).unwrap();
        for x in &mut v {
            *x = *x * a % 13;
        }
        for w in piv.iter_mut().flatten() {
            if w[i] != 0 {
                add(w, 13 - w[i], &v);
            }
        }
        piv[i] = Some(v);
    }
}
fn main() {
    let arg = env::args().nth(1).unwrap();
    let d = Path::new(&arg);
    let input = fs::read(d.join("input.bin")).unwrap();
    assert!(input.len() == (1365 + 13) * N && input.iter().all(|&x| x < 13));
    let mut rows: Vec<Row> = input
        .chunks_exact(N)
        .map(|r| r.try_into().unwrap())
        .collect();
    let targets = rows.split_off(1365);
    let mut words = vec![vec![]];
    let mut parents = vec![];
    for i in 0..N {
        for j in words[i].last().copied().unwrap_or(0)..12 {
            let mut w = words[i].clone();
            w.push(j);
            words.push(w);
            parents.push((i, j));
        }
    }
    assert_eq!(words.len(), 1820);
    let index: BTreeMap<_, _> = words
        .iter()
        .enumerate()
        .map(|(i, w)| (w.clone(), i))
        .collect();
    let action: Vec<Vec<_>> = (0..12)
        .map(|j| {
            words[..N]
                .iter()
                .map(|w| {
                    let mut u = w.clone();
                    u.push(j);
                    u.sort_unstable();
                    index[&u]
                })
                .collect()
        })
        .collect();
    let mut report = String::from("t,cap,r0,r1,r2,r3\n");
    let mut all = vec![];
    let mut kernels = vec![];
    for (t, q) in targets.into_iter().enumerate() {
        let mut products = vec![q];
        let mut piv = vec![None; N];
        for i in 0..N {
            if i > 0 {
                let (prev, j) = parents[i - 1];
                let mut r = [0; N];
                for (&c, &k) in products[prev].iter().zip(&action[j]) {
                    if k < N {
                        r[k] = (r[k] + c) % 13;
                    } else {
                        add(&mut r, c, &rows[k - N]);
                    }
                }
                products.push(r);
            }
            insert(&mut piv, products[i]);
            if let Some(j) = CUT.iter().position(|&n| n == i + 1) {
                let [a, b, c, e] = CUT.map(|n| piv[..n].iter().flatten().count());
                report.push_str(&format!("{t},{},{a},{b},{c},{e}\n", 3 + j));
            }
        }
        all.extend(products.concat());
        for row in piv.into_iter().flatten() {
            kernels.extend(row);
        }
    }
    fs::write(d.join("multiples.bin"), all).unwrap();
    fs::write(d.join("kernels.bin"), kernels).unwrap();
    fs::write(d.join("profiles.csv"), report).unwrap();
}
