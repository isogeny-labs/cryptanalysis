#![allow(unused_imports)]
include!("span.inc");
include!("forms.rs");
fn simple(k: usize, s: usize) -> Graph {
    let mut g = candidate(k, 0);
    // Hold the three squares and the pure quartic part fixed.
    // Try one mixed term, then two, then independent corrections.
    let mut state = s as u64;
    let mut draw = |n: u64| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 32) % n) as usize
    };
    for j in 0..(1 + s / 32).min(k - 3) {
        let idx = 3 + (s + j) % (k - 3);
        g[idx].push((draw(3), draw(6), 1 + draw(12) as i32));
    }
    g
}
fn main() {
    for k in 4..=8 {
        let mut group = vec![];
        for line in include_str!("initial.csv").lines().skip(1) {
            let f: Vec<_> = line.split(',').map(num).collect();
            if f[5] == k {
                group.push((f[0], f[1], survivors(f[0], f[1] as i32)));
            }
        }
        group.sort_by_key(|x| std::cmp::Reverse(x.2.len()));
        'trial: for s in 0..96 {
            let g = simple(k, s);
            for (i, (mask, t, p)) in group.iter().enumerate() {
                let (a, b) = defect(p, &g);
                if a + b > 0 {
                    println!("miss,{k},{s},{i},{mask},{t},{a},{b}");
                    continue 'trial;
                }
            }
            println!("winner,{k},{s},{},{g:?}", group.len());
            break;
        }
    }
}
