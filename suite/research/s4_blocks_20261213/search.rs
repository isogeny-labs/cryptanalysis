// Encode u,v,r exponents in five-bit digits. Fourth coordinate is padding.
fn layer(d: usize) -> Vec<usize> {
    (0..=d)
        .flat_map(|a| (0..=d - a).map(move |b| a + 32 * b + 1024 * (d - a - b)))
        .collect()
}
fn universe(d: usize, face: bool) -> Vec<usize> {
    if face {
        layer(d)
    } else {
        (0..=d).flat_map(layer).collect()
    }
}
fn label(x: usize) -> String {
    format!("{}{}{}", x & 31, (x >> 5) & 31, x >> 10)
}
fn encode(b: &[usize]) -> String {
    b.iter().map(|&x| label(x)).collect::<Vec<_>>().join(":")
}
fn check(b: &[usize], face: bool) -> bool {
    let mut pairs = vec![0u128; 20 * 1024];
    for (i, &x) in b.iter().enumerate() {
        for &y in b {
            pairs[x + y] |= 1 << i;
        }
    }
    if universe(12, face).iter().any(|&p| pairs[p] == 0) {
        return false;
    }
    // Two feasible factors are adjacent if they occur in one triple.
    for p in universe(18, face) {
        let mut possible = 0u128;
        let mut adj = [0u128; 84];
        for (i, &x) in b.iter().enumerate() {
            if p >= x && pairs[p - x] != 0 {
                possible |= 1 << i;
                adj[i] = pairs[p - x];
            }
        }
        if possible == 0 {
            return false;
        }
        let mut reached = possible & possible.wrapping_neg();
        let mut queue = reached;
        while queue != 0 && reached != possible {
            let i = queue.trailing_zeros() as usize;
            queue &= queue - 1;
            queue |= adj[i] & !reached;
            reached |= adj[i];
        }
        if reached != possible {
            return false;
        }
    }
    true
}
fn divides(x: usize, y: usize) -> bool {
    (x & 31) <= (y & 31) && ((x >> 5) & 31) <= ((y >> 5) & 31) && (x >> 10) <= (y >> 10)
}
fn main() {
    let mut forced = vec![];
    let mut optional = vec![];
    for x in layer(6) {
        let mut a = [x & 31, (x >> 5) & 31, x >> 10];
        a.sort();
        if a[0] == 0 && a[1] < 3 {
            forced.push(x);
        } else if a[0] == 0 {
            optional.push(x);
        }
    }
    assert_eq!((forced.len(), optional.len()), (15, 3));
    optional.extend(
        layer(6)
            .into_iter()
            .filter(|x| x & 31 != 0 && (x >> 5) & 31 != 0 && x >> 10 != 0),
    );
    assert_eq!(optional.len(), 13);
    let all = universe(6, false);
    let mut minima = [usize::MAX; 8];
    let mut closures = vec![];
    for mask in 0usize..8192 {
        let mut b = forced.clone();
        for (i, &x) in optional.iter().enumerate() {
            if mask >> i & 1 == 1 {
                b.push(x);
            }
        }
        if !check(&b, true) {
            continue;
        }
        minima[mask % 8] = minima[mask % 8].min((mask / 8).count_ones() as usize);
        let closure: Vec<_> = all
            .iter()
            .copied()
            .filter(|&x| b.iter().any(|&y| divides(x, y)))
            .collect();
        println!("face,{mask},{},{}", b.len(), closure.len());
        closures.push((closure.len(), mask, closure));
    }
    println!("interiors,{minima:?}");
    let mut best = usize::MAX;
    closures.sort();
    for (n, mask, b) in closures {
        if n > best {
            break;
        }
        if check(&b, false) {
            best = n;
            println!("closed,{mask},{n},{}", encode(&b));
        }
    }
    assert!(check(&all, false));
    for a in 1..=32 {
        let mut order: Vec<_> = (4..all.len()).collect();
        order.sort_by_key(|&i| i * a % 89);
        let mut b = all.clone();
        for i in order {
            let candidate: Vec<_> = b.iter().copied().filter(|&x| x != all[i]).collect();
            if check(&candidate, false) {
                b = candidate;
            }
        }
        println!("greedy,{a},{},{}", b.len(), encode(&b));
    }
}
