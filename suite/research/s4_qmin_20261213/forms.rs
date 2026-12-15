// Terms are (left slot, right slot, nonzero coefficient).
fn candidate(k: usize, seed: usize) -> Vec<Vec<(usize, usize, i32)>> {
    let mut s = seed as u64;
    let mut draw = |n: usize| {
        s = s
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (s >> 32) as usize % n
    };
    let mut g = vec![];
    for i in 0..k {
        let f = if seed == 0 {
            match i {
                0..=2 => vec![(i, i, 1)],
                3..=5 => vec![(i, i, 1)],
                6 => vec![(3, 4, 1)],
                7 => vec![(4, 5, 1)],
                8 => vec![(3, 5, 1), (0, 3, 1)],
                _ => unreachable!(),
            }
        } else {
            let width = i + 3;
            let mut f = vec![(i, i, 1)];
            for _ in 0..(1 + seed / 8).min(5) {
                f.push((draw(width), draw(width), 1 + draw(12) as i32));
            }
            f
        };
        g.push(f);
    }
    g
}
