//! Generate every orbit and count fixing group elements, including all
//! repetitions of a multiplier tuple coming from distinct group elements.
type Six = [usize; 6];
const PAIRS: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];

fn digits<const N: usize>(mut code: usize, base: usize) -> [usize; N] {
    std::array::from_fn(|_| {
        let d = code % base;
        code /= base;
        d
    })
}

fn product_table<const Q: usize>() -> [[usize; Q]; Q] {
    assert!(matches!(Q, 2 | 3 | 5 | 7 | 9 | 11));
    // a + 3b encodes a + b*i over F9 with i^2 = -1.
    let p = if Q == 9 { 3 } else { Q };
    std::array::from_fn(|x| {
        std::array::from_fn(|y| {
            let (a, b, c, d) = (x % p, x / p, y % p, y / p);
            (a * c + p * p - b * d) % p + p * ((a * d + b * c) % p)
        })
    })
}

fn check<const Q: usize>() {
    let t = Q - 1;
    let mul = product_table::<Q>();
    let mut fixed_sum = 0usize;
    let mut weights: Vec<Six> = Vec::with_capacity(t.pow(5));
    for code in 0..t.pow(5) {
        let [u, a, b, c, d] = digits(code, t).map(|x| x + 1);
        let v = [a, b, c, d];
        let w = PAIRS.map(|(i, j)| mul[u][mul[v[i]][v[j]]]);
        // Every coefficient with unit multiplier is unrestricted.
        let free = w.iter().filter(|&&x| x == 1).count();
        fixed_sum += Q.pow(free as u32);
        weights.push(w);
    }
    let mut by_mask = [0usize; 64];
    let mut histogram = [0usize; 7];
    let mut owner = vec![None; Q.pow(6)];
    let mut checks = 0;
    for seed in 0..owner.len() {
        if owner[seed].is_some() {
            continue;
        }
        let q: Six = digits(seed, Q);
        let mask = q
            .iter()
            .enumerate()
            .fold(0usize, |s, (i, &x)| s | (((x != 0) as usize) << i));
        let mut size = 0;
        let mut stabilizer = 0;
        for w in &weights {
            let mut image = 0;
            for (&factor, &x) in w.iter().zip(&q).rev() {
                let y = mul[factor][x];
                assert_eq!(x == 0, y == 0);
                image = image * Q + y;
            }
            if image == seed {
                stabilizer += 1;
            }
            match owner[image] {
                Some(previous) => assert_eq!(previous, seed),
                None => {
                    owner[image] = Some(seed);
                    size += 1;
                }
            }
        }
        let n = mask.count_ones();
        let m = (0..3).filter(|&i| q[i] != 0 && q[5 - i] != 0).count() as u32;
        let e = m.saturating_sub(1);
        assert_eq!(size, t.pow(n - e));
        assert_eq!(stabilizer, t.pow(5 - (n - e)));
        assert_eq!(size * stabilizer, weights.len());
        by_mask[mask] += 1;
        histogram[n as usize] += 1;
        checks += weights.len();
    }
    assert!(owner.iter().all(Option::is_some));
    for (mask, &count) in by_mask.iter().enumerate() {
        let m = [0b100001, 0b010010, 0b001100]
            .iter()
            .filter(|&&pair| mask & pair == pair)
            .count() as u32;
        assert_eq!(count, t.pow(m.saturating_sub(1)));
    }
    let total = by_mask.iter().sum::<usize>();
    assert_eq!(histogram, [1, 6, 15, 20, 12 + 3 * t, 6 * t, t * t]);
    assert_eq!(total, 54 + 9 * t + t * t);
    assert_eq!(fixed_sum, total * weights.len());
    println!("F{Q} orbits={total} histogram={histogram:?} fixed_sum={fixed_sum} actions={checks}");
}

fn main() {
    check::<2>();
    check::<3>();
    check::<5>();
    check::<7>();
    check::<9>();
    check::<11>();
}
