#[allow(dead_code)]
mod input {
    include!("../s4_bucket_check_20261213/main.rs");
    pub(super) fn test(x: i32, y: i32, z: i32, t: i32) -> bool {
        s4(x, y, z, t) == 0
    }
}
#[allow(dead_code)]
mod study {
    include!("../s4_threshold_20261213/main.rs");
    const FORMS: [[i32; 6]; 10] = [
        [0; 6],
        [1, 0, 0, 0, 0, 0],
        [0, 1, 0, 0, 0, 0],
        [0, 0, 1, 0, 0, 0],
        [0, 0, 0, 1, 0, 0],
        [0, 0, 0, 0, 1, 0],
        [0, 0, 0, 0, 0, 1],
        [0, 0, 1, 1, 0, 0],
        [0, -1, 0, 0, 1, 0],
        [1, 2, 3, 1, 2, 3],
    ];
    const PAIRS: [(usize, usize); 6] = [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)];
    type Point = [i32; 4];
    fn graph(p: Point, f: usize, c: &mut Cost) -> i32 {
        let mut z = 0;
        for ((i, j), b) in PAIRS.into_iter().zip(FORMS[f]) {
            if b != 0 {
                z = mod13(z + b * p[i] * p[j]);
                c.mul += 1 + usize::from(b.abs() != 1);
                c.sub += 1;
            }
        }
        z
    }
    fn eval(p: Point, e: E, c: &mut Cost) -> i32 {
        let mut x = 1;
        for j in 0..4 {
            for _ in 0..e[j] {
                x = x * p[j] % 13;
                c.mul += 1;
            }
        }
        x
    }
    fn divides(a: E, b: E) -> bool {
        (0..4).all(|j| a[j] <= b[j])
    }
    fn mons(n: usize, d: usize) -> Vec<E> {
        let mut a = vec![];
        for k in 0..=d {
            for i in 0..=k {
                for j in 0..=k - i {
                    for r in 0..=k - i - j {
                        let z = k - i - j - r;
                        if n == 4 || z == 0 {
                            a.push([i, j, r, z]);
                        }
                    }
                }
            }
        }
        a
    }
    fn grid(xs: &[i32], t: i32) -> Vec<Point> {
        let mut s = BTreeSet::new();
        for (i, &x) in xs.iter().enumerate() {
            for (j, &y) in xs.iter().enumerate().skip(i) {
                for &z in &xs[j..] {
                    if super::input::test(x, y, z, t) {
                        assert!(s.insert([
                            mod13(x + y + z),
                            mod13(x * y + x * z + y * z),
                            mod13(x * y * z),
                            0
                        ]));
                    }
                }
            }
        }
        s.into_iter().collect()
    }
    // Unpruned rank check with independently substituted graph values and
    // descending monomial order within each layer.
    fn confirm(points: &[Point], f: usize, exps: &[E], profile: &[usize]) {
        let mut b = Matrix::new(points.len());
        for (d, &gain) in profile.iter().enumerate() {
            let before = b.rank;
            for e in exps.iter().rev().filter(|&&e| deg(e) == d) {
                b.insert(
                    points
                        .iter()
                        .map(|&[u, v, r, _]| {
                            let z = mod13(
                                [
                                    0,
                                    u * u,
                                    v * v,
                                    r * r,
                                    u * v,
                                    u * r,
                                    v * r,
                                    u * v + r * r,
                                    u * r - v * v,
                                    u * u + 2 * v * v + 3 * r * r + u * v + 2 * u * r + 3 * v * r,
                                ][f],
                            );
                            [u, v, r, z].into_iter().zip(e).fold(1, |mut a, (x, &k)| {
                                for _ in 0..k {
                                    a = mod13(a * x);
                                }
                                a
                            })
                        })
                        .collect(),
                );
            }
            assert_eq!(b.rank - before, gain);
        }
        assert_eq!(b.rank, points.len());
    }
    fn run_form(points: &[Point], a: &[&str], f: usize, prior: &[usize]) {
        let mut cost = Cost::default();
        let pts: Vec<_> = points
            .iter()
            .map(|&p| [p[0], p[1], p[2], graph(p, f, &mut cost)])
            .collect();
        let exps = mons(if f == 0 { 3 } else { 4 }, prior.len() - 1);
        let n = exps.len();
        let mut m = Matrix::new(n + pts.len());
        let mut leads = Vec::<E>::new();
        let mut profile = vec![];
        let mut standard = vec![];
        let mut tested = 0;
        for (i, &e) in exps.iter().enumerate() {
            let d = deg(e);
            if d == profile.len() {
                if profile.last() == Some(&0) {
                    break;
                }
                profile.push(0);
            }
            if leads.iter().any(|&p| divides(p, e)) {
                continue;
            }
            tested += 1;
            let mut row = vec![0; n + pts.len()];
            row[i] = 1;
            for (j, &p) in pts.iter().enumerate() {
                row[n + j] = eval(p, e, &mut cost);
            }
            m.insert(row);
            if m.rows[i].is_empty() {
                standard.push(i);
                profile[d] += 1;
                continue;
            }
            let poly = &m.rows[i];
            assert_eq!(poly[i], 1);
            for (k, &x) in poly[..i].iter().enumerate() {
                assert!(x == 0 || standard.contains(&k));
            }
            for &p in &pts {
                let value: i32 = poly
                    .iter()
                    .zip(&exps)
                    .filter(|(&x, _)| x != 0)
                    .map(|(&x, &u)| x * eval(p, u, &mut Cost::default()))
                    .sum();
                assert_eq!(mod13(value), 0);
            }
            if a[0] == "2047" && a[1] == "1" && f == 7 {
                let terms = poly
                    .iter()
                    .zip(&exps)
                    .rev()
                    .filter(|(&x, _)| x != 0)
                    .map(|(&x, exp)| {
                        let mut term = vec![];
                        for (v, &k) in ["u", "v", "r", "z"].iter().zip(exp) {
                            if k > 0 {
                                term.push(if k == 1 {
                                    v.to_string()
                                } else {
                                    format!("{v}^{k}")
                                });
                            }
                        }
                        if x != 1 || term.is_empty() {
                            term.insert(0, x.to_string());
                        }
                        term.join("*")
                    })
                    .collect::<Vec<_>>();
                println!("EXAMPLE {}", terms.join(" + "));
            }
            leads.push(e);
        }
        assert_eq!(profile.last(), Some(&0));
        assert_eq!(standard.len(), pts.len());
        let d = profile.len() - 1;
        let plain = prior.len() - 1;
        assert!(d <= plain && plain <= 2 * d - 1);
        let mut normal = vec![0; d + 1];
        for &e in exps.iter().filter(|&&e| deg(e) <= d) {
            if !leads.iter().any(|&p| divides(p, e)) {
                normal[deg(e)] += 1;
            }
        }
        assert_eq!(normal, profile);
        confirm(points, f, &exps, &profile);
        if f == 0 {
            assert_eq!(profile, prior);
        }
        let layer = exps.iter().filter(|&&e| deg(e) == d).count();
        let through = exps.iter().filter(|&&e| deg(e) <= d).count();
        let qlayer = layer
            - if f == 0 {
                0
            } else {
                exps.iter().filter(|&&e| deg(e) + 2 == d).count()
            };
        let qthrough = through
            - if f == 0 {
                0
            } else {
                exps.iter().filter(|&&e| deg(e) + 2 <= d).count()
            };
        println!(
            "{},{},{f},{plain},{d},{layer},{through},{qlayer},{qthrough},{tested},{},{},{},{},{}",
            a[0],
            a[1],
            leads.len(),
            cost.mul + m.cost.mul,
            cost.sub + m.cost.sub,
            m.cost.inv,
            list(&profile)
        );
    }
    pub(super) fn panel() {
        println!("mask,t,form,plain,cutoff,layer,through,q_layer,q_through,tested,relations,mul,sub,inv,profile");
        let mut count = 0;
        for line in include_str!("panel.csv").lines().skip(1) {
            let a: Vec<_> = line.split(',').collect();
            let mask = a[0].parse::<u32>().unwrap();
            let xs: Vec<_> = (0..13).filter(|&i| mask & (1 << i) != 0).collect();
            let pts = grid(&xs, a[1].parse().unwrap());
            assert_eq!(pts.len(), a[2].parse().unwrap());
            let prior: Vec<usize> = a[5].split(':').map(|x| x.parse().unwrap()).collect();
            for f in 0..10 {
                run_form(&pts, &a, f, &prior);
                count += 1;
            }
        }
        assert_eq!(count, 8910);
    }
}
#[test]
fn graphs() {
    study::panel()
}
