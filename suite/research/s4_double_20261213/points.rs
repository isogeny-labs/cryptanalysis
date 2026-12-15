type P = [i32; 3];

fn m(x: i32) -> i32 {
    x.rem_euclid(13)
}

fn survivors(mask: usize, t: i32) -> Vec<P> {
    let mut s = vec![];
    let quad = |x: i32, y: i32| {
        [
            (x - y) * (x - y),
            -2 * (x + y) * (x * y + 1) - 4,
            (x * y - 1) * (x * y - 1) - 4 * x - 4 * y,
        ]
        .map(m)
    };
    for x in 0..13 {
        for y in x..13 {
            for z in y..13 {
                let bits = (1 << x) | (1 << y) | (1 << z);
                if mask & bits != bits {
                    continue;
                }
                let [a, b, c] = quad(x, y);
                let [d, e, f] = quad(t, z);
                if m((a * f - c * d).pow(2) - (b * d - a * e) * (c * e - b * f)) == 0 {
                    s.push([x + y + z, x * y + (x + y) * z, x * y * z].map(m));
                }
            }
        }
    }
    s.sort();
    assert!(s.windows(2).all(|w| w[0] != w[1]));
    s
}

use std::collections::{BTreeMap, BTreeSet};
fn num(s: &str) -> usize {
    s.parse().unwrap()
}
