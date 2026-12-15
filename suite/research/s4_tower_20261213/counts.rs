// Exact arithmetic on the fixed examples only. No field computations.
fn choose(n: u128, k: u128) -> u128 {
    (1..=k).fold(1, |a, i| a.checked_mul(n + 1 - i).unwrap() / i)
}

fn bounds(w: u128, b: u128, levels: u32) -> (u128, u128, u128) {
    assert!(w >= 5 && b >= 2 && levels >= 1);
    let low = 2 * u128::from(levels) * (b - 1);
    let terminal = low + 4 + (w - 1) / b.pow(levels);
    (2 * u128::from(levels) + 3, terminal, low + 2 * terminal + 2)
}

fn main() {
    for (w, b, levels) in [
        (64, 5, 1),
        (64, 2, 6),
        (256, 9, 1),
        (256, 4, 2),
        (256, 2, 8),
        (1024, 18, 1),
        (1024, 6, 2),
        (1024, 2, 10),
        (65536, 148, 1),
        (65536, 2, 16),
    ] {
        let (n, t, d) = bounds(w, b, levels);
        println!(
            "| {w} | {b} | {levels} | {n} | {t} | {d} | {} |",
            choose(n + d, n)
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digit_sum(mut i: u128, b: u128, levels: u32) -> u128 {
        let mut sum = 0;
        for _ in 0..levels {
            sum += i % b;
            i /= b;
        }
        sum + i
    }

    #[test]
    fn tails_and_last_survivor() {
        for w in 5..=48 {
            for b in 2..=9 {
                for levels in 1..=6 {
                    let (n, t, d) = bounds(w, b, levels);
                    for i in 0..w {
                        for j in 0..w - i {
                            let k = 3.min(w - 1 - i - j);
                            assert!(digit_sum(i, b, levels) + digit_sum(j, b, levels) + k < t);
                        }
                    }
                    // Multiply the Hilbert factors one at a time, keeping one zero
                    // coefficient beyond the predicted last survivor.
                    let mut hilbert = vec![0u128; d as usize + 1];
                    hilbert[0] = 1;
                    for cap in std::iter::repeat_n(b, (n - 3) as usize).chain([4, t, t]) {
                        let mut next = vec![0; hilbert.len()];
                        for (i, &v) in hilbert.iter().enumerate() {
                            if v == 0 {
                                continue;
                            }
                            for j in 0..cap as usize {
                                next[i + j] += v;
                            }
                        }
                        hilbert = next;
                    }
                    assert_eq!(hilbert[d as usize], 0);
                    assert_eq!(hilbert[d as usize - 1], 1);
                    assert_eq!(hilbert.iter().sum::<u128>(), 4 * b.pow(2 * levels) * t * t);
                }
            }
        }
    }
}
