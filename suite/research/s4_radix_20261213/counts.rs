// Exact counts for the six examples in the note. No random inputs.
fn choose(n: u128, k: u128) -> u128 {
    (1..=k).fold(1, |x, i| x * (n + 1 - i) / i)
}

fn degree(w: u128, b: u128) -> u128 {
    let t = 2 * b + 1;
    assert!(b >= 2 && t <= w);
    t + (w - t) / b + 1
}

fn main() {
    for (w, b) in [(16, 3), (32, 4), (64, 6), (128, 8), (256, 11), (1024, 23)] {
        let d = degree(w, b);
        let rows = 2 * b * b * (2 * d + 1 - 2 * b);
        println!(
            "| {w} | {b} | {d} | {rows} | {} | {} |",
            choose(w + 3, 3),
            choose(d + 5, 5)
        );
    }
}

#[test]
fn digit_enumeration() {
    for w in 5..=48 {
        for b in 2..=(w - 1) / 2 {
            let d = degree(w, b);
            let mut peak = 0;
            for i in 0..=w {
                for j in 0..=w - i {
                    for k in 0..=3.min(w - i - j) {
                        peak = peak.max(i / b + i % b + j / b + j % b + k);
                    }
                }
            }
            assert_eq!(peak + 1, d);
            let mut count = 0;
            for i in 0..b {
                for j in 0..b {
                    for k in 0..4 {
                        for a in 0..=d - i - j - k {
                            let c = d - i - j - k - a;
                            assert!(i + j + k + b * (a + c) > w);
                            count += 1;
                        }
                    }
                }
            }
            assert_eq!(count, 2 * b * b * (2 * d + 1 - 2 * b));
        }
    }
}
