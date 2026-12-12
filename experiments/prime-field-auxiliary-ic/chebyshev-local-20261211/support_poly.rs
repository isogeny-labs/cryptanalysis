//! Direct support histograms versus cycle subsets and polynomial products.
//! Field operations and enumeration ranges follow weighted_cycles.rs.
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

fn good_masks<const N: usize>(q: usize, p: [usize; N], w: [usize; N]) -> Vec<usize> {
    let mut result = Vec::new();
    let mut seen = 0;
    for start in 0..N {
        if seen & (1 << start) != 0 {
            continue;
        }
        let mut i = start;
        let mut mask = 0;
        let mut product = 1;
        loop {
            assert_eq!(seen & (1 << i), 0);
            mask |= 1 << i;
            seen |= 1 << i;
            product = mul(q, product, w[i]);
            i = p[i];
            if i == start {
                break;
            }
        }
        if product == 1 {
            result.push(mask);
        }
    }
    result
}

fn check<const N: usize>(q: usize, p: [usize; N], w: [usize; N]) -> Vec<usize> {
    let mut counts = vec![0; 1 << N];
    let mut sizes = vec![0; N + 1];
    for code in 0..q.pow(N as u32) {
        let v = digits::<N>(code, q);
        if (0..N).all(|i| v[i] == mul(q, w[i], v[p[i]])) {
            let mask = v
                .iter()
                .enumerate()
                .fold(0, |m, (i, &x)| m | (usize::from(x != 0) << i));
            counts[mask] += 1;
            sizes[v.iter().filter(|&&x| x != 0).count()] += 1;
        }
    }
    let cycles = good_masks(q, p, w);
    // Enumerate every subset. Inadmissible masks must have zero count.
    let mut masks = vec![0; 1 << N];
    for subset in 0usize..1 << cycles.len() {
        let mut union = 0;
        for (i, &mask) in cycles.iter().enumerate() {
            if subset & (1 << i) != 0 {
                union |= mask;
            }
        }
        assert_eq!(masks[union], 0);
        masks[union] = (q - 1).pow(subset.count_ones());
    }
    assert_eq!(counts, masks, "support q={q} p={p:?} w={w:?}");
    // Separately multiply the binomials, descending to use each factor once.
    let mut coefficients = vec![0; N + 1];
    coefficients[0] = 1;
    for c in cycles {
        let len = c.count_ones() as usize;
        for i in (len..=N).rev() {
            coefficients[i] += (q - 1) * coefficients[i - len];
        }
    }
    assert_eq!(sizes, coefficients, "degree q={q} p={p:?} w={w:?}");
    sizes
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
    // Two good 2-cycles have the same degree. The final singleton is forced to zero.
    let example = check(5, [1, 0, 3, 2, 4], [2, 3, 1, 1, 2]);
    assert_eq!(example, [1, 0, 8, 0, 16, 0]);
    println!("example {example:?}");
    println!("Q max_length cases masks coefficients");
    for q in [2, 3, 4, 5, 9] {
        let mut cases = vec![
            general::<0>(q),
            general::<1>(q),
            general::<2>(q),
            general::<3>(q),
        ];
        if q != 9 {
            cases.push(general::<4>(q));
        }
        let masks: usize = cases.iter().enumerate().map(|(n, &count)| count << n).sum();
        let coeff: usize = cases
            .iter()
            .enumerate()
            .map(|(n, &count)| count * (n + 1))
            .sum();
        println!(
            "{q} {} {} {masks} {coeff}",
            cases.len() - 1,
            cases.iter().sum::<usize>()
        );
    }
    println!("Q edge_tuples masks coefficients");
    for q in [2, 3, 4, 5] {
        let n = edges(q);
        println!("{q} {n} {} {}", 64 * n, 7 * n);
    }
}
