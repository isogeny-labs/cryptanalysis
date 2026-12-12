//! Group by basis images before testing normalization. Field and traversal helpers follow matching_extrema.rs.
use std::collections::HashMap;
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

type Perm = [usize; 4];

// Flood-fill using the given relabellings and one scale at a time.
fn direct(q: usize, generators: &[Vector]) -> (Vec<usize>, Vec<Vector>) {
    let mut owner = vec![usize::MAX; q.pow(6)];
    let mut reps = Vec::new();
    for id in 0..owner.len() {
        if owner[id] != usize::MAX {
            continue;
        }
        let label = reps.len();
        owner[id] = label;
        let v = digits(id, q);
        reps.push(v);
        let mut stack = vec![v];
        while let Some(a) = stack.pop() {
            let mut visit = |b: Vector| {
                let h = &mut owner[encode(b, q)];
                if *h == usize::MAX {
                    *h = label;
                    stack.push(b);
                }
                assert_eq!(*h, label);
            };
            for p in generators {
                visit(p.map(|i| a[i]));
            }
            for i in 0..5 {
                for scale in 2..q {
                    let mut b = a;
                    for (j, (u, v)) in EDGES.iter().copied().enumerate() {
                        if i == 4 || u == i || v == i {
                            b[j] = mul(q, scale, b[j]);
                        }
                    }
                    visit(b);
                }
            }
        }
    }
    (owner, reps)
}

fn weights(q: usize) -> Vec<Vector> {
    let t = q - 1;
    (0..t.pow(5))
        .map(|code| {
            let [u, a, b, c, d] = digits(code, t).map(|v| v + 1);
            let v = [a, b, c, d];
            EDGES.map(|(i, j)| mul(q, u, mul(q, v[i], v[j])))
        })
        .collect()
}

fn subgroup(matching: bool) -> Vec<Vector> {
    let mut perms = Vec::new();
    for code in 0..256 {
        let s: Perm = digits(code, 4);
        if (0..4).any(|i| s[..i].contains(&s[i])) {
            continue;
        }
        let p = permute(s);
        let preserves = |i: usize| p[i] == i || p[i] == 5 - i;
        if preserves(0) && (matching || (preserves(1) && preserves(2))) {
            perms.push(p);
        }
    }
    perms
}

fn fixes(q: usize, p: Vector, g: Vector, v: Vector) -> bool {
    (0..6).all(|i| mul(q, g[i], v[p[i]]) == v[i])
}

fn basis(i: usize) -> Vector {
    std::array::from_fn(|j| usize::from(i == j))
}

fn apply(q: usize, p: Vector, g: Vector, v: Vector) -> Vector {
    std::array::from_fn(|i| mul(q, g[i], v[p[i]]))
}

type Signature = [Vector; 6];
fn images(q: usize, p: Vector, g: Vector) -> Signature {
    std::array::from_fn(|i| apply(q, p, g, basis(i)))
}

fn normalize(q: usize, code: usize) -> [usize; 5] {
    let [u, a, b, c, d] = digits(code, q - 1).map(|x| x + 1);
    let inv = (1..q).find(|&x| mul(q, x, a) == 1).unwrap();
    [
        mul(q, u, mul(q, a, a)),
        1,
        mul(q, b, inv),
        mul(q, c, inv),
        mul(q, d, inv),
    ]
}

fn normalized_weights(q: usize, values: [usize; 5]) -> Vector {
    EDGES.map(|(i, j)| mul(q, values[0], mul(q, values[i + 1], values[j + 1])))
}

struct ImageClass {
    perm: Vector,
    scales: [usize; 5],
    seen: usize,
}
fn check(q: usize, matching: bool) {
    let t = q - 1;
    let (name, order, expected, gens) = if matching {
        (
            "matching",
            8,
            if q == 2 { 2 } else { 1 },
            vec![[1, 0, 2, 3], [0, 1, 3, 2], [2, 3, 0, 1]],
        )
    } else {
        (
            "klein",
            4,
            if q == 2 { 8 } else { 3 },
            vec![[1, 0, 3, 2], [2, 3, 0, 1]],
        )
    };
    let generators: Vec<_> = gens.into_iter().map(permute).collect();
    let (owner, reps) = direct(q, &generators);
    let mut sizes = vec![0; reps.len()];
    for &k in &owner {
        sizes[k] += 1;
    }
    let largest = *sizes.iter().max().unwrap();
    let count = sizes.iter().filter(|&&n| n == largest).count();
    assert_eq!(largest, order * t.pow(4));
    assert_eq!(count, expected);
    let mut vectors = 0;
    for (id, &k) in owner.iter().enumerate() {
        let v: Vector = digits(id, q);
        let pairs = [0, 1, 2].map(|i| usize::from(v[i] != 0) + usize::from(v[5 - i] != 0));
        let partial = pairs.iter().filter(|&&n| n == 1).count();
        let peak = partial >= 2
            && (q == 2 || pairs.iter().sum::<usize>() == 4)
            && (!matching || pairs[1] != pairs[2]);
        assert_eq!(peak, sizes[k] == largest);
        vectors += usize::from(peak);
    }
    assert_eq!(vectors, expected * largest);

    let perms = subgroup(matching);
    assert_eq!(perms.len(), order);
    let scales = weights(q);
    let mut classes: HashMap<Signature, ImageClass> = HashMap::new();
    let mut raw = vec![0; reps.len()];
    for p in perms {
        for (code, &g) in scales.iter().enumerate() {
            let key = images(q, p, g);
            let norm = normalize(q, code);
            assert_eq!(key, images(q, p, normalized_weights(q, norm)));
            let entry = classes.entry(key).or_insert(ImageClass {
                perm: p,
                scales: norm,
                seen: 0,
            });
            assert_eq!((entry.perm, entry.scales), (p, norm));
            // Exactly one raw tuple for each possible scale at vertex zero.
            let v0 = digits::<5>(code, t)[1];
            assert_eq!(entry.seen & (1 << v0), 0);
            entry.seen |= 1 << v0;
            for (k, &v) in reps.iter().enumerate() {
                raw[k] += usize::from(fixes(q, p, g, v));
            }
        }
    }
    assert_eq!(classes.len(), order * t.pow(4));
    let mut effective = vec![0; reps.len()];
    let mut transport = vec![0; owner.len()];
    for (key, entry) in &classes {
        assert_eq!(entry.seen, (1 << t) - 1);
        let g = normalized_weights(q, entry.scales);
        for (k, &v) in reps.iter().enumerate() {
            let target = apply(q, entry.perm, g, v);
            let id = encode(target, q);
            assert_eq!(owner[id], k);
            transport[id] += 1;
            if target == v {
                effective[k] += 1;
                if sizes[k] == largest {
                    assert_eq!(*key, std::array::from_fn(basis));
                }
            }
        }
    }
    for (k, &size) in sizes.iter().enumerate() {
        assert_eq!(raw[k], t * effective[k]);
        assert_eq!(size * effective[k], classes.len());
        assert_eq!(size == largest, effective[k] == 1);
    }
    for (id, &k) in owner.iter().enumerate() {
        assert_eq!(transport[id], effective[k]);
    }
    println!(
        "Q={q} {name} raw={} maps={} copies={t} reps={} trivial={count} targets={}",
        order * scales.len(),
        classes.len(),
        reps.len(),
        owner.len()
    );
}

fn main() {
    for q in [2, 3, 4, 5, 7, 9] {
        check(q, false);
        check(q, true);
    }
}
