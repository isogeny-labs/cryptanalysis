//! Compare cycle products with a direct coordinate-by-coordinate fixed-point test.
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

fn mul(q: usize, x: usize, y: usize) -> usize {
    match q {
        2 | 3 | 5 => x * y % q,
        4 | 9 => {
            let p = if q == 4 { 2 } else { 3 };
            let (a, b, c, d) = (x % p, x / p, y % p, y / p);
            // i² = 1+i over F2 and i² = -1 over F3.
            let constant = (a * c + (p - 1) * b * d) % p;
            let linear = (a * d + b * c + if p == 2 { b * d } else { 0 }) % p;
            constant + p * linear
        }
        _ => unreachable!(),
    }
}

fn digits<const N: usize>(mut code: usize, base: usize) -> [usize; N] {
    std::array::from_fn(|_| {
        let x = code % base;
        code /= base;
        x
    })
}

fn permutations<const N: usize>() -> Vec<[usize; N]> {
    let mut result = Vec::new();
    for code in 0..N.pow(N as u32) {
        let v = digits(code, N);
        let mut sorted = v;
        sorted.sort_unstable();
        if sorted == std::array::from_fn(|i| i) {
            result.push(v);
        }
    }
    assert_eq!(result.len(), (1..=N).product());
    result
}

fn predict<const N: usize>(q: usize, p: [usize; N], w: [usize; N]) -> (usize, usize) {
    let mut seen = [false; N];
    let mut good = 0;
    let mut bad = false;
    for start in 0..N {
        if seen[start] {
            continue;
        }
        let mut i = start;
        let mut product = 1;
        while !seen[i] {
            seen[i] = true;
            product = mul(q, product, w[i]);
            i = p[i];
        }
        assert_eq!(i, start);
        if product == 1 {
            good += 1;
        } else {
            bad = true;
        }
    }
    (q.pow(good), if bad { 0 } else { (q - 1).pow(good) })
}

fn check<const N: usize>(q: usize, p: [usize; N], w: [usize; N]) -> (usize, usize) {
    let mut total = 0;
    let mut full = 0;
    for code in 0..q.pow(N as u32) {
        let v = digits::<N>(code, q);
        if (0..N).all(|i| v[i] == mul(q, w[i], v[p[i]])) {
            total += 1;
            full += usize::from(!v.contains(&0));
        }
    }
    let actual = (total, full);
    assert_eq!(actual, predict(q, p, w), "q={q}, p={p:?}, w={w:?}");
    actual
}

fn general<const N: usize>(q: usize) -> usize {
    let mut cases = 0;
    for p in permutations::<N>() {
        for code in 0..(q - 1).pow(N as u32) {
            let w = digits(code, q - 1).map(|a| a + 1);
            check(q, p, w);
            cases += 1;
        }
    }
    cases
}

fn edges(q: usize) -> usize {
    let mut cases = 0;
    for s in permutations::<4>() {
        let p = EDGES.map(|(i, j)| {
            let (a, b) = (s[i], s[j]);
            EDGES
                .iter()
                .position(|&e| e == (a.min(b), a.max(b)))
                .unwrap()
        });
        for code in 0..(q - 1).pow(5) {
            let [u, a, b, c, d] = digits(code, q - 1).map(|x| x + 1);
            let v = [a, b, c, d];
            let w = EDGES.map(|(i, j)| mul(q, u, mul(q, v[i], v[j])));
            check(q, p, w);
            cases += 1;
        }
    }
    assert_eq!(cases, 24 * (q - 1).pow(5));
    cases
}

fn main() {
    // A singleton followed by a two-cycle over F5.
    assert_eq!(check(5, [0, 2, 1], [1, 2, 3]), (25, 16));
    assert_eq!(check(5, [0, 2, 1], [2, 2, 3]), (5, 0));
    assert_eq!(check(5, [0, 2, 1], [2, 2, 2]), (1, 0));
    println!("Q max_length general_cases");
    for q in [2, 3, 4, 5, 9] {
        let mut cases = general::<0>(q) + general::<1>(q) + general::<2>(q) + general::<3>(q);
        let max = if q == 9 {
            3
        } else {
            cases += general::<4>(q);
            4
        };
        println!("{q} {max} {cases}");
    }
    println!("Q six_edge_tuples");
    for q in [2, 3, 4, 5] {
        println!("{q} {}", edges(q));
    }
}
