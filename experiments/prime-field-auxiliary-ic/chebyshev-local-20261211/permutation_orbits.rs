//! Enumerate from the five scales and the four vertices. No invariant is used
//! to decide whether two vectors are in the same orbit.
use std::collections::{BTreeMap, BTreeSet};

const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
type Vector = [usize; 6];

fn mul(q: usize, x: usize, y: usize) -> usize {
    match q {
        4 => {
            // i² = 1 + i
            let (a, b, c, d) = (x % 2, x / 2, y % 2, y / 2);
            (a * c + b * d) % 2 + 2 * ((a * d + b * c + b * d) % 2)
        }
        9 => {
            // i² = -1
            let (a, b, c, d) = (x % 3, x / 3, y % 3, y / 3);
            (a * c + 2 * b * d) % 3 + 3 * ((a * d + b * c) % 3)
        }
        2 | 3 | 5 | 7 | 11 => (x * y) % q,
        _ => unreachable!(),
    }
}

fn digits<const N: usize>(mut index: usize, t: usize) -> [usize; N] {
    std::array::from_fn(|_| {
        let digit = index % t + 1;
        index /= t;
        digit
    })
}

fn encode(v: Vector, t: usize) -> usize {
    v.iter().rev().fold(0, |acc, x| acc * t + (x - 1))
}

fn permutations() -> Vec<Vector> {
    let mut perms = Vec::new();
    let mut images = BTreeMap::new();
    for i in 0..256 {
        let v = digits::<4>(i, 4).map(|x| x - 1);
        let mut sorted = v;
        sorted.sort_unstable();
        if sorted != [0, 1, 2, 3] {
            continue;
        }
        let p = EDGES.map(|(a, b)| {
            let (j, k) = (v[a], v[b]);
            EDGES
                .iter()
                .position(|&edge| edge == (j.min(k), j.max(k)))
                .unwrap()
        });
        let image = [0, 1, 2].map(|a| {
            assert_eq!(p[a] + p[5 - a], 5);
            p[a].min(p[5 - a])
        });
        *images.entry(image).or_insert(0) += 1;
        perms.push(p);
    }
    assert_eq!(perms.len(), 24);
    assert_eq!(images.len(), 6);
    assert!(images.values().all(|&n| n == 4));
    perms
}

fn check(q: usize, perms: &[Vector]) {
    let t = q - 1;
    let times = |a, b| mul(q, a, b);
    let factors: Vec<_> = (0..t.pow(5))
        .map(|code| {
            let [u, a, b, c, d] = digits(code, t);
            let v = [a, b, c, d];
            EDGES.map(|(j, k)| times(u, times(v[j], v[k])))
        })
        .collect();
    let mut owner = vec![usize::MAX; t.pow(6)];
    let mut reps = Vec::new();
    for i in 0..owner.len() {
        if owner[i] != usize::MAX {
            continue;
        }
        let v = digits(i, t);
        assert_eq!(encode(v, t), i);
        let id = reps.len();
        let mut count = 0;
        for scale in &factors {
            let w = std::array::from_fn(|j| times(v[j], scale[j]));
            let old = &mut owner[encode(w, t)];
            if *old == usize::MAX {
                *old = id;
                count += 1;
            }
            assert_eq!(*old, id);
        }
        assert_eq!(count, t.pow(4));
        reps.push(v);
    }
    assert_eq!(reps.len(), t * t);

    let mut done = vec![false; reps.len()];
    let mut hist = [0usize; 7];
    for (i, v) in reps.iter().enumerate() {
        if done[i] {
            continue;
        }
        let ids: BTreeSet<_> = perms
            .iter()
            .map(|p| owner[encode(p.map(|j| v[j]), t)])
            .collect();
        assert!(ids.contains(&i));
        let width = ids.len();
        assert!(matches!(width, 1 | 2 | 3 | 6));
        hist[width] += 1;
        for id in ids {
            assert!(!done[id]);
            done[id] = true;
            // Check the exceptional locus only after classification.
            let [a, b, c] = [0, 1, 2].map(|j| times(reps[id][j], reps[id][5 - j]));
            let exceptional = (2..q).any(|x| {
                times(times(x, x), x) == 1 && times(x, b) == a && times(times(x, x), b) == c
            });
            assert_eq!(width == 2, exceptional);
        }
    }
    assert!(done.into_iter().all(|x| x));
    let d = match t % 3 {
        0 => 3,
        _ => 1,
    };
    assert_eq!(
        hist,
        [
            0,
            1,
            (d - 1) / 2,
            t - 1,
            0,
            0,
            (t * t + 3 - (3 * t + d)) / 6
        ]
    );
    let total: usize = hist.iter().sum();
    assert_eq!(6 * total, t * t + 3 * t + 2 * d);
    println!(
        "{q} {} {} {} {} {} {} {total}",
        owner.len(),
        reps.len(),
        hist[1],
        hist[2],
        hist[3],
        hist[6]
    );
}

fn main() {
    let perms = permutations();
    println!("Q vectors diagonal w1 w2 w3 w6 total");
    for q in [2, 3, 4, 5, 7, 9, 11] {
        check(q, &perms);
    }
}
