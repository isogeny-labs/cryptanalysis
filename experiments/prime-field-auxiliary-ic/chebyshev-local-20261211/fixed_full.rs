//! Check the full-support table by listing the orbit of every normalized triple.
//! Coordinates and field encodings follow permutation_burnside.rs.
use std::collections::BTreeMap;
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
type Vector = [usize; 6];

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
        2 | 3 | 5 | 7 => x * y % q,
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

fn permute(s: [usize; 4]) -> Vector {
    EDGES.map(|(i, j)| {
        let (a, b) = (s[i], s[j]);
        EDGES
            .iter()
            .position(|&e| e == (a.min(b), a.max(b)))
            .unwrap()
    })
}

// Label a full-support orbit by the triple (x,1,y). Build it with all five
// scales and verify disjointness, multiplicity and exhaustive coverage.
fn classes(q: usize) -> Vec<usize> {
    let t = q - 1;
    let mut owner = vec![usize::MAX; q.pow(6)];
    let mut hits = vec![0usize; q.pow(6)];
    for label in 0..t * t {
        let [x, y] = digits(label, t).map(|a| a + 1);
        let r = [x, 1, y, 1, 1, 1];
        for code in 0..t.pow(5) {
            let [u, a, b, c, d] = digits(code, t).map(|v| v + 1);
            let v = [a, b, c, d];
            let image = std::array::from_fn(|e| {
                let (i, j) = EDGES[e];
                mul(q, mul(q, r[e], v[i]), mul(q, u, v[j]))
            });
            let z = encode(image, q);
            if hits[z] == 0 {
                owner[z] = label;
            }
            assert_eq!(owner[z], label);
            hits[z] += 1;
        }
    }
    for (i, m) in hits.into_iter().enumerate() {
        assert_eq!(m, if digits::<6>(i, q).contains(&0) { 0 } else { t });
    }
    owner
}

fn products(q: usize, v: Vector) -> [usize; 3] {
    std::array::from_fn(|i| mul(q, v[i], v[5 - i]))
}

fn check(q: usize) {
    let t = q - 1;
    let d = match t % 3 {
        0 => 3,
        _ => 1,
    };
    let owner = classes(q);
    let mut table = BTreeMap::new();
    let mut least: Vec<_> = (0..t * t).collect();
    let mut sum = 0;
    for code in 0..256 {
        let s = digits::<4>(code, 4);
        let mut sorted = s;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        let p = permute(s);
        let matching = [0, 1, 2].map(|i| p[i].min(5 - p[i]));
        let fixed_pairs = (0..3).filter(|&i| matching[i] == i).count();
        let signature = (
            (0..4).filter(|&i| s[i] == i).count(),
            (0..4).filter(|&i| s[s[i]] == i).count(),
        );
        let (k, expected) = match signature {
            (4, 4) | (0, 4) => (3, t * t),
            (2, 4) | (0, 0) => (1, t),
            (1, 1) => (0, d),
            _ => unreachable!(),
        };
        assert_eq!(fixed_pairs, k);
        let mut action = vec![None; t * t];
        for id in 0..t.pow(6) {
            let r = digits(id, t).map(|a| a + 1);
            let z = owner[encode(r, q)];
            let image = p.map(|i| r[i]);
            let dest = owner[encode(image, q)];
            assert_eq!(*action[z].get_or_insert(dest), dest);
            let a = products(q, r);
            let b = products(q, image);
            assert_eq!(b, matching.map(|i| a[i]));
            let proportional = (0..3).all(|i| mul(q, b[i], a[1]) == mul(q, a[i], b[1]));
            assert_eq!(proportional, z == dest);
        }
        let mut fixed = 0;
        for (i, image) in action.into_iter().enumerate() {
            let j = image.unwrap();
            least[i] = least[i].min(j);
            fixed += usize::from(i == j);
        }
        assert_eq!(fixed, expected);
        sum += fixed;
        *table.entry(signature).or_insert(0usize) += 1;
    }
    assert_eq!(
        table,
        BTreeMap::from([
            ((4, 4), 1),
            ((2, 4), 6),
            ((0, 4), 3),
            ((1, 1), 8),
            ((0, 0), 6)
        ])
    );
    let joint = (0..t * t).filter(|&i| least[i] == i).count();
    assert_eq!(sum, 24 * joint);
    assert_eq!(6 * joint, t * t + 3 * t + 2 * d);
    println!("{q} {} {} {t} {d} {sum} {joint}", t.pow(6), t * t);
}

fn main() {
    println!("Q vectors identity_or_double single_or_four three_cycle sum joint");
    for q in [2, 3, 4, 5, 7, 9] {
        check(q);
    }
}
