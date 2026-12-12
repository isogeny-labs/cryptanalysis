//! Direct action on all six-vectors. No support type or product invariant
//! is used to construct the partition.
use std::collections::{BTreeMap, BTreeSet};

const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
type Vector = [usize; 6];
type Shape = [usize; 4];

fn mul(q: usize, x: usize, y: usize) -> usize {
    match q {
        4 | 9 => {
            let p = if q == 4 { 2 } else { 3 };
            let (a, b, c, d) = (x % p, x / p, y % p, y / p);
            // i² = i + 1 in F4 and i² = -1 in F9.
            let constant = (a * c + (p - 1) * b * d) % p;
            let linear = (a * d + b * c + if p == 2 { b * d } else { 0 }) % p;
            constant + p * linear
        }
        2 | 3 | 5 | 7 | 11 => x * y % q,
        _ => unreachable!(),
    }
}

fn digits<const N: usize>(mut code: usize, q: usize) -> [usize; N] {
    std::array::from_fn(|_| {
        let a = code % q;
        code /= q;
        a
    })
}

fn encode(v: Vector, q: usize) -> usize {
    v.into_iter().rev().fold(0, |n, x| n * q + x)
}

fn edge_perms() -> Vec<Vector> {
    let mut perms = Vec::new();
    for code in 0..256 {
        let s = digits::<4>(code, 4);
        let mut sorted = s;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        perms.push(EDGES.map(|(i, j)| {
            let (a, b) = (s[i], s[j]);
            EDGES
                .iter()
                .position(|&e| e == (a.min(b), a.max(b)))
                .unwrap()
        }));
    }
    assert_eq!(perms.len(), 24);
    perms
}

// Deduplicate only identical actions on the six coordinates.
fn multipliers(q: usize) -> BTreeSet<Vector> {
    let t = q - 1;
    (0..t.pow(5))
        .map(|code| {
            let [u, a, b, c, d] = digits(code, t).map(|x| x + 1);
            let v = [a, b, c, d];
            EDGES.map(|(i, j)| mul(q, u, mul(q, v[i], v[j])))
        })
        .collect()
}

fn partition(q: usize, perms: &[Vector]) -> Vec<usize> {
    let mut owner = vec![usize::MAX; q.pow(6)];
    let weights = multipliers(q);
    for id in 0..owner.len() {
        if owner[id] != usize::MAX {
            continue;
        }
        let v = digits::<6>(id, q);
        for perm in perms {
            let p = perm.map(|i| v[i]);
            for scale in &weights {
                let w = std::array::from_fn(|j| mul(q, p[j], scale[j]));
                let old = &mut owner[encode(w, q)];
                assert!(*old == usize::MAX || *old == id);
                *old = id;
            }
        }
        assert_eq!(owner[id], id);
    }
    owner
}

fn degrees(v: Vector) -> Shape {
    let mut deg = [0; 4];
    for ((i, j), x) in EDGES.into_iter().zip(v) {
        if x != 0 {
            deg[i] += 1;
            deg[j] += 1;
        }
    }
    deg.sort_unstable();
    deg
}

fn check(q: usize, perms: &[Vector]) {
    let owner = partition(q, perms);
    let t = q - 1;
    let h = match t % 2 {
        0 => 2,
        _ => 1,
    };
    let d = match t % 3 {
        0 => 3,
        _ => 1,
    };
    let pairs = (t + h) / 2;
    let full = (t * t + 3 * t + 2 * d) / 6;
    let mut by_degree = BTreeMap::new();
    let mut hist = [0usize; 7];
    let mut ratios = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (code, &id) in owner.iter().enumerate() {
        let v = digits::<6>(code, q);
        let tag = degrees(v);
        assert_eq!(tag, degrees(digits(id, q)));
        seen.insert(v.map(|a| a != 0));
        let weight = v.iter().filter(|&&a| a != 0).count();
        if id == code {
            *by_degree.entry(tag).or_insert(0) += 1;
            hist[weight] += 1;
        }
        if tag == [2, 2, 2, 2] || tag == [2, 2, 3, 3] {
            let prods = [0, 1, 2].map(|j| mul(q, v[j], v[5 - j]));
            let mut nz = prods.into_iter().filter(|&z| z != 0);
            let (a, b) = (nz.next().unwrap(), nz.next().unwrap());
            assert_eq!(nz.next(), None);
            let r = (1..q).find(|&x| mul(q, x, b) == a).unwrap();
            let inv = (1..q).find(|&x| mul(q, x, a) == b).unwrap();
            assert_eq!(*ratios.entry((tag, r.min(inv))).or_insert(id), id);
        }
    }
    assert_eq!(seen.len(), 64);
    assert_eq!(ratios.len(), 2 * pairs);
    assert_eq!(ratios.values().collect::<BTreeSet<_>>().len(), 2 * pairs);
    let expected = BTreeMap::from([
        ([0, 0, 0, 0], 1),
        ([0, 0, 1, 1], 1),
        ([0, 1, 1, 2], 1),
        ([1, 1, 1, 1], 1),
        ([1, 1, 1, 3], 1),
        ([0, 2, 2, 2], 1),
        ([1, 1, 2, 2], 1),
        ([1, 2, 2, 3], 1),
        ([2, 2, 2, 2], pairs),
        ([2, 2, 3, 3], pairs),
        ([3, 3, 3, 3], full),
    ]);
    assert_eq!(by_degree, expected);
    assert_eq!(hist, [1, 1, 2, 3, 1 + pairs, pairs, full]);
    let total: usize = hist.iter().sum();
    assert_eq!(total, 8 + t + h + full);
    println!("{q} {} {hist:?} {total}", owner.len());
}

fn main() {
    let perms = edge_perms();
    println!("Q vectors [counts by weight 0 to 6] total");
    for q in [2, 3, 4, 5, 7, 9, 11] {
        check(q, &perms);
    }
}
