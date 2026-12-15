// Deterministic rank checks for small, fixed prime fields.
use std::collections::BTreeSet;
type Row = Vec<i64>;

fn pow(mut x: i64, mut n: usize, p: i64) -> i64 {
    let mut a = 1;
    while n > 0 {
        if n % 2 == 1 {
            a = a * x % p;
        }
        x = x * x % p;
        n /= 2;
    }
    a
}

// Return pivot columns of an evaluation matrix in left-to-right order.
fn pivots(mut a: Vec<Row>, p: i64) -> Vec<usize> {
    let mut out = Vec::new();
    for j in 0..a[0].len() {
        let i = out.len();
        let Some(k) = (i..a.len()).find(|&t| a[t][j] != 0) else {
            continue;
        };
        a.swap(i, k);
        let inv = pow(a[i][j], (p - 2) as usize, p);
        let (done, rest) = a.split_at_mut(i + 1);
        for r in rest {
            let f = r[j] * inv % p;
            if f != 0 {
                for (x, y) in r[j..].iter_mut().zip(&done[i][j..]) {
                    *x = (*x - f * y).rem_euclid(p);
                }
            }
        }
        out.push(j);
        if out.len() == a.len() {
            break;
        }
    }
    out
}

// V_(d+1) = V_d + sum_i x_i V_d. Keep only independent columns at each step.
fn cutoff(points: &[Row], p: i64) -> usize {
    let mut a = vec![vec![1]; points.len()];
    for d in 0..points.len() {
        let cols = pivots(a.clone(), p);
        if cols.len() == points.len() {
            return d + 1;
        }
        for (row, point) in a.iter_mut().zip(points) {
            let basis: Row = cols.iter().map(|&j| row[j]).collect();
            row.clear();
            row.extend_from_slice(&basis);
            for &x in point {
                row.extend(basis.iter().map(|&v| x * v % p));
            }
        }
    }
    panic!("distinct rows must interpolate")
}

fn check(p: i64, h: usize) -> (usize, usize, usize, usize, usize, usize, usize) {
    let mut points = BTreeSet::new();
    for x in 0..p {
        for y in x..p {
            for z in y..p {
                let (u, v, r) = ((x + y + z) % p, (x * y + x * z + y * z) % p, x * y * z % p);
                if ((u + r).pow(2) - 4 * v) % p == 0 {
                    points.insert((u, v, r));
                }
            }
        }
    }
    let w = p as usize;
    let b = (1..=w)
        .find(|&m| w.div_ceil(m).pow(2) <= m.pow(h as u32))
        .unwrap();
    let side = w.div_ceil(b);
    let high: Vec<_> = (0..w)
        .flat_map(|i| (0..w - i).flat_map(move |j| (0..4.min(w - i - j)).map(move |k| (i, j, k))))
        .collect();
    let eval = |(u, v, r): (i64, i64, i64), (i, j, k): (usize, usize, usize)| {
        pow(u, i, p) * pow(v, j, p) * pow(r, k, p) % p
    };
    let full: Vec<Row> = points
        .iter()
        .map(|&x| high.iter().map(|&e| eval(x, e)).collect())
        .collect();
    let cols = pivots(full.clone(), p);
    let s = points.len();
    assert_eq!(cols.len(), s);
    let mut square: Vec<Row> = full
        .iter()
        .map(|r| cols.iter().map(|&j| r[j]).collect())
        .collect();
    let mut labels = Vec::new();
    for (t, &point) in points.iter().enumerate() {
        let label = (0..side * side)
            .find(|&block| {
                square[t] = cols
                    .iter()
                    .map(|&j| {
                        let (a, c, k) = high[j];
                        if a / b * side + c / b == block {
                            eval(point, (a % b, c % b, k))
                        } else {
                            0
                        }
                    })
                    .collect();
                pivots(square.clone(), p).len() == s
            })
            .expect("a row choice must preserve rank");
        labels.push(label);
    }
    // Rebuild the lifted evaluation matrix from scratch using numeric label
    // digits as field elements and ordinary monomials in the extra variables.
    let lifted: Vec<Row> = points
        .iter()
        .zip(&labels)
        .map(|(&x, &label)| {
            let mut row = Vec::new();
            for code in 0..b.pow(h as u32) {
                let mut factor = 1;
                for t in 0..h {
                    let place = b.pow(t as u32);
                    factor = factor * pow(((label / place) % b) as i64, (code / place) % b, p) % p;
                }
                for i in 0..b {
                    for j in 0..b {
                        for k in 0..4 {
                            row.push(factor * eval(x, (i, j, k)) % p);
                        }
                    }
                }
            }
            row
        })
        .collect();
    assert_eq!(pivots(lifted, p).len(), s);
    let mut coords: Vec<Row> = points.iter().map(|&(u, v, r)| vec![u, v, r]).collect();
    let old = cutoff(&coords, p);
    for (row, &label) in coords.iter_mut().zip(&labels) {
        for t in 0..h {
            row.push(((label / b.pow(t as u32)) % b) as i64);
        }
    }
    let new = cutoff(&coords, p);
    assert!(new <= old && new <= (h + 2) * (b - 1) + 4);
    // A subset of an independent block stays independent. Spread unused
    // codes round-robin without combining different blocks.
    let mut classes = std::collections::BTreeMap::new();
    for &label in &labels {
        classes.entry(label).or_insert(0usize);
    }
    let groups = classes.len();
    let codes = b.pow(h as u32);
    let ids: Vec<_> = classes.keys().copied().collect();
    for (row, label) in coords.iter_mut().zip(&labels) {
        let id = ids.binary_search(label).unwrap();
        let index = classes.get_mut(label).unwrap();
        let code = id + groups * (*index % ((codes - 1 - id) / groups + 1));
        *index += 1;
        for t in 0..h {
            row[t + 3] = ((code / b.pow(t as u32)) % b) as i64;
        }
    }
    let split = cutoff(&coords, p);
    assert!(split <= old && split <= (h + 2) * (b - 1) + 4);
    (
        s,
        b,
        labels.into_iter().collect::<BTreeSet<_>>().len(),
        (h + 2) * (b - 1) + 4,
        old,
        new,
        split,
    )
}

fn main() {
    for p in [5, 7, 11, 13, 17, 19] {
        for h in [1, 3] {
            let (s, b, used, d, old, new, split) = check(p, h);
            println!(
                "| {p} | {} | {s} | {b} | {used} | {d} | {old} | {new} | {split} |",
                h + 3
            );
        }
    }
}

#[test]
fn independent_blocks() {
    for (p, s) in [(5, 7), (7, 13), (11, 29), (13, 43), (17, 61), (19, 75)] {
        for h in [1, 3] {
            assert_eq!(check(p, h).0, s);
        }
    }
}
