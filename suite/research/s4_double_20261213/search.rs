include!("points.rs");
type Q = [i32; 5];
struct Case {
    mask: usize,
    t: usize,
    p: Vec<P>,
    j: usize,
}
fn cases() -> Vec<Case> {
    let mut c = vec![];
    let mut counts = BTreeMap::new();
    for line in include_str!("ref.csv").lines().skip(1) {
        let f: Vec<_> = line.split(',').collect();
        let h: Vec<_> = f[16].split(':').map(num).collect();
        let plain: Vec<_> = f[9].split(':').map(num).collect();
        let n = num(f[2]);
        let rank = |x: &[usize], k: usize| x.iter().take(k).sum::<usize>();
        let j = (0..h.len())
            .find(|&k| rank(&h, k + 1) + rank(&h, k) >= n && rank(&plain, 2 * k + 1) >= n)
            .unwrap();
        *counts.entry((h.len() - 1, j + 1)).or_insert(0) += 1;
        if j + 1 < h.len() - 1 {
            let (mask, t) = (num(f[0]), num(f[1]));
            let p = survivors(mask, t as i32);
            assert_eq!(p.len(), n);
            c.push(Case { mask, t, p, j });
        }
    }
    println!("Bounds {counts:?}");
    c.sort_by_key(|c| std::cmp::Reverse(c.p.len()));
    c
}
// Generate degree <= j by products of j entries from (1,u,v,r,z,w).
fn full(c: &Case, [a, b, h, d, e]: Q) -> bool {
    assert_eq!(c.j, 3);
    let values: Vec<_> =
        c.p.iter()
            .map(|&[u, v, r]| {
                [
                    1,
                    u,
                    v,
                    r,
                    m(v * v + 6 * v * r + 3 * r * r),
                    m(a * u * u + b * r * r + h * u * v + d * u * r + e * v * r),
                ]
            })
            .collect();
    let n = values.len();
    let mut rows = vec![vec![]; n];
    let mut rank = 0;
    for i in 0..6 {
        for j in i..6 {
            for k in j..6 {
                let mut w: Vec<_> = values.iter().map(|x| m(x[i] * x[j] * x[k])).collect();
                for l in 0..n {
                    let t = w[l];
                    if t == 0 {
                        continue;
                    }
                    if rows[l].is_empty() {
                        let inv = (1..13).find(|x| m(x * t) == 1).unwrap();
                        for x in &mut w[l..] {
                            *x = m(*x * inv);
                        }
                        rows[l] = w;
                        rank += 1;
                        if rank == n {
                            return true;
                        }
                        break;
                    }
                    for p in l..n {
                        w[p] = m(w[p] - t * rows[l][p]);
                    }
                }
            }
        }
    }
    false
}
fn main() {
    let c = cases();
    let mut choices = vec![];
    for i in 0..5 {
        for mut t in 0..13i32.pow(4 - i) {
            let mut q = [0; 5];
            q[i as usize] = 1;
            for x in q[i as usize + 1..].iter_mut().rev() {
                *x = t % 13;
                t /= 13;
            }
            choices.push(q);
        }
    }
    choices.sort_by_key(|q| (q.iter().filter(|&&x| x != 0).count(), *q));
    assert_eq!(choices.len(), 30941);
    let mut found = false;
    let mut remaining: BTreeSet<_> = (0..c.len()).collect();
    for (i, q) in choices.into_iter().enumerate() {
        if i >= 5 && found {
            break;
        }
        let mut misses = vec![];
        for (idx, x) in c.iter().enumerate() {
            if full(x, q) {
                remaining.remove(&idx);
            } else {
                misses.push((x.mask, x.t));
                if i >= 5 {
                    break;
                }
            }
        }
        if i < 5 {
            println!(
                "Single {q:?} misses {} first {:?}",
                misses.len(),
                misses.first()
            );
        }
        if misses.is_empty() {
            println!("Winner {i} {q:?}");
            found = true;
        }
    }
    println!("Uncovered {}", remaining.len());
}
