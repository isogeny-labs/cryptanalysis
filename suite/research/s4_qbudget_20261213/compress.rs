// Deterministic row mixing on the coefficient stream. No points.
use std::collections::BTreeMap;
type E = [usize; 12];
type Row = Vec<i32>;
fn number(x: &str) -> usize {
    x.parse().unwrap()
}
fn coefficient(z: usize, i: usize, j: usize) -> i32 {
    assert!(z < 64 && i < 32 && j < 16);
    let mut a = (1 + 512 * z + 16 * i + j) as u64;
    let mut r = 1;
    for _ in 0..16 {
        r = r * a % 65537;
        a = a * a % 65537;
    }
    (r % 13) as i32
}
fn times(mut e: E, i: usize) -> E {
    e[i] += 1;
    e
}
struct Space {
    basis: Vec<E>,
    index: BTreeMap<E, usize>,
    shift: Vec<Vec<usize>>,
    low: usize,
}
impl Space {
    fn new(r: usize) -> Self {
        let mut basis = vec![[0; 12]];
        let mut low = 0;
        for _ in 0..3 {
            low = basis.len();
            let mut block = std::collections::BTreeSet::new();
            for &e in &basis {
                for i in 0..r {
                    block.insert(times(e, i));
                }
            }
            basis = vec![[0; 12]];
            basis.extend(block);
            basis.sort_by_key(|e| e.iter().sum::<usize>());
        }
        let index: BTreeMap<_, _> = basis.iter().enumerate().map(|(i, &e)| (e, i)).collect();
        let shift = (0..r)
            .map(|i| basis[..low].iter().map(|&e| index[&times(e, i)]).collect())
            .collect();
        Self {
            basis,
            index,
            shift,
            low,
        }
    }
    fn product(&self, f: &[i32], i: usize) -> Row {
        let mut out = vec![0; self.basis.len()];
        for (&j, &v) in self.shift[i].iter().zip(f) {
            out[j] = v;
        }
        out
    }
}
fn reduce(row: &mut Row, piv: &[Row], start: usize) {
    for i in (start..row.len()).rev() {
        let c = row[i];
        if c == 0 || piv[i].is_empty() {
            continue;
        }
        for (x, &y) in row.iter_mut().zip(&piv[i]) {
            *x = (*x + (13 - c) * y) % 13;
        }
    }
}
fn insert(mut row: Row, piv: &mut [Row]) -> bool {
    reduce(&mut row, piv, 0);
    if let Some(i) = row.iter().rposition(|&x| x != 0) {
        let inv = (1..13).find(|a| a * row[i] % 13 == 1).unwrap();
        row.truncate(i + 1);
        for x in &mut row {
            *x = *x * inv % 13;
        }
        piv[i] = row;
        true
    } else {
        false
    }
}
// Every added row is an ideal consequence. Only use the fixed
// degree-three pivots when constructing commutator witnesses.
fn check(s: &Space, rows: &[Row], n: usize) -> (usize, usize, usize) {
    let size = s.basis.len();
    let mut piv = vec![vec![]; size];
    for f in rows {
        insert(f.clone(), &mut piv);
    }
    for i in 0..s.shift.len() {
        for f in rows {
            insert(s.product(f, i), &mut piv);
        }
    }
    let miss = piv[s.low..].iter().filter(|v| v.is_empty()).count();
    let mut excess = piv.iter().filter(|v| v.is_empty()).count() - n;
    if miss != 0 || excess == 0 {
        return (miss, excess, 0);
    }
    let mut trials = 0;
    for j in (0..s.low).rev() {
        if s.basis[j].iter().sum::<usize>() != 2 {
            break;
        }
        let nf: Vec<_> = (0..s.shift.len())
            .map(|i| {
                let mut row = vec![0; size];
                row[s.shift[i][j]] = 1;
                reduce(&mut row, &piv, s.low);
                row.truncate(s.low);
                row
            })
            .collect();
        for a in 0..nf.len() {
            for b in 0..a {
                let mut row = s.product(&nf[a], b);
                for (x, y) in row.iter_mut().zip(s.product(&nf[b], a)) {
                    *x = (*x + 13 - y) % 13;
                }
                trials += 1;
                if insert(row, &mut piv) {
                    excess -= 1;
                    if excess == 0 {
                        return (0, 0, trials);
                    }
                }
            }
        }
    }
    (0, excess, trials)
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let data = std::fs::read_to_string(&args[1]).unwrap();
    let mut lines = data.lines().skip(1);
    let mut fails = 0;
    let verify = args.get(2).is_some_and(|s| s == "verify");
    println!("mask,t,code,missing,excess,commutators");
    for _ in 0..891 {
        let header = lines.next().unwrap();
        let f: Vec<_> = header.split(',').collect();
        let n = number(f[2]);
        let r = 3 + number(f[8]);
        let count = number(f[10]);
        let raw: Vec<_> = lines.by_ref().take(count).collect();
        let m = ((r + 1) * (r + 2)).div_ceil(6);
        if f[9].split(':').count() == 3 || (!verify && m == count) {
            continue;
        }
        let s = Space::new(r);
        let rows: Vec<Row> = raw
            .iter()
            .map(|line| {
                let mut row = vec![0; s.low];
                for t in line.strip_prefix("R ").unwrap().split_whitespace() {
                    let v: Vec<_> = t.split(',').map(number).collect();
                    let e: E = v[1..].try_into().unwrap();
                    row[s.index[&e]] = v[0] as i32;
                }
                row
            })
            .collect();
        if verify {
            assert_eq!(count, m);
            let (a, b, t) = check(&s, &rows, n);
            assert_eq!((a, b), (0, 0));
            println!("{},{},-1,{a},{b},{t}", f[0], f[1]);
            continue;
        }
        let mut found = false;
        for z in 0..64 {
            let mut out = rows[..m].to_vec();
            for (i, row) in out.iter_mut().enumerate() {
                for (j, extra) in rows[m..].iter().enumerate() {
                    let c = coefficient(z, i, j);
                    for (x, &y) in row.iter_mut().zip(extra) {
                        *x = (*x + c * y) % 13;
                    }
                }
            }
            let (a, b, t) = check(&s, &out, n);
            println!("{},{},{z},{a},{b},{t}", f[0], f[1]);
            if a + b == 0 {
                found = true;
                break;
            }
        }
        fails += usize::from(!found);
    }
    assert!(lines.next().is_none());
    eprintln!("{fails} failures");
}
