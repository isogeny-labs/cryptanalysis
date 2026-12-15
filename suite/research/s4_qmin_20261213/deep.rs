#![allow(unused_imports)]
include!("span.inc");
include!("forms.rs");
fn simple(k: usize, s: usize) -> Graph {
    let mut g = candidate(k, 0);
    let mut state = s as u64;
    let mut draw = |n: u64| {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 32) % n) as usize
    };
    // Three squares, three quartics, two octics with sparse corrections.
    g[6] = vec![(6, 6, 1)];
    g[7] = vec![(7, 7, 1)];
    for i in 3..8 {
        let width = 3 + i;
        for _ in 0..1 + s / 64 {
            let term = (draw(width as u64), draw(width as u64), 1 + draw(12) as i32);
            g[i].push(term);
        }
    }
    g
}
fn main() {
    for k in [8] {
        let mut group = vec![];
        for line in include_str!("initial.csv").lines().skip(1) {
            let f: Vec<_> = line.split(',').map(num).collect();
            if f[5] == k {
                group.push((f[0], f[1], survivors(f[0], f[1] as i32)));
            }
        }
        group.sort_by_key(|x| std::cmp::Reverse(x.2.len()));
        'trial: for s in 0..128 {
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
