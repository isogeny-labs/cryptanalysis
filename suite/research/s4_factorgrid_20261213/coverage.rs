// Standalone audit only. Evaluation is excluded from the constructor binary.
#[allow(dead_code)]
mod audit {
    include!("../s4_powergrid_20261213/main.rs");
    include!("blocks.rs");

    fn quad(x: i64, y: i64) -> [i64; 3] {
        [
            (x - y).pow(2),
            -2 * (x + y) * (x * y + 1) - 4,
            (x * y - 1).pow(2) - 4 * (x + y),
        ]
    }
    fn zero([x, y, z]: E, t: u8) -> bool {
        let [a, b, c] = quad(x as i64, y as i64).map(|u| u.rem_euclid(13));
        let [d, e, f] = quad(z as i64, t as i64).map(|u| u.rem_euclid(13));
        ((a * f - c * d).pow(2) - (a * e - b * d) * (b * f - c * e)) % 13 == 0
    }
    fn eval(e: E, x: E) -> usize {
        (0..3).map(|k| x[k].pow(e[k] as u32)).product::<usize>() % 13
    }
    fn check(key: E, q: &Poly, t: u8) -> usize {
        let factors = key.map(|m| Cost::default().node(m));
        let labels = key.map(|m| key.iter().position(|&k| k == m).unwrap());
        let factors = factors.to_vec();
        let grid = Local::new(labels, &factors);
        let mut cert = vec![];
        let (n, power) = grid.solve(q, &mut cert, &mut Default::default());
        let d = grid.basis.len();
        let nf = &cert[1 + d * d..1 + d * d + n * d];
        // Enumerate function arguments separately from the orbit exponent basis.
        let mut points = vec![];
        for x in 0..13 {
            for y in x..13 {
                for z in y..13 {
                    if key[0] >> x & 1 != 0 && key[1] >> y & 1 != 0 && key[2] >> z & 1 != 0 {
                        points.push([x, y, z]);
                    }
                }
            }
        }
        assert_eq!(points.len(), d);
        points.retain(|&p| zero(p, t));
        assert_eq!(points.len(), n);
        if n == 0 {
            assert!(power.is_empty());
            return n;
        }
        assert_eq!(power.len(), 969);
        let free: Vec<_> = (0..n)
            .map(|k| grid.basis[nf.chunks_exact(n).position(|r| r == unit(n, k)).unwrap()])
            .collect();
        let perms: Vec<_> = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ]
        .into_iter()
        .filter(|p| p.map(|i| key[i]) == key)
        .collect();
        for p in points {
            let weights: Vec<_> = free
                .iter()
                .map(|&e| {
                    perms
                        .iter()
                        .map(|s| eval(e, s.map(|i| p[i])))
                        .sum::<usize>()
                        * INV[perms.len()] as usize
                        % 13
                })
                .collect();
            let [x, y, z] = p;
            let mut values = [[1usize; 17]; 3];
            for (j, u) in [x + y + z, x * y + x * z + y * z, x * y * z]
                .into_iter()
                .enumerate()
            {
                for k in 1..=16 {
                    values[j][k] = values[j][k - 1] * u % 13
                }
            }
            for (&[a, b, c], v) in &power {
                let lhs: usize = v.iter().zip(&weights).map(|(&u, &w)| u as usize * w).sum();
                assert_eq!(lhs % 13, values[0][a] * values[1][b] * values[2][c] % 13);
            }
        }
        n
    }

    pub fn run_all() {
        let mut out =
            std::io::BufWriter::new(fs::File::create(env::args().nth(1).unwrap()).unwrap());
        writeln!(out, "mask,t,n").unwrap();
        let mut total = 0;
        let mut unique = 0;
        for t in 0..13 {
            let q = Cost::default().quartic(t);
            let mut cache = BTreeMap::new();
            for m in 1usize..8192 {
                let parts = groups(m);
                let mut prev = None;
                let mut union = 0;
                for &g in &parts {
                    assert_eq!(union & g, 0);
                    union |= g;
                    assert!((2..=3).contains(&g.count_ones()) || m.count_ones() == 1);
                    for i in 0..13 {
                        if g >> i & 1 != 0 {
                            assert!(prev.is_none_or(|u| u < i));
                            prev = Some(i)
                        }
                    }
                }
                assert_eq!(union, m);
                let mut n = 0;
                for i in 0..parts.len() {
                    for j in i..parts.len() {
                        for k in j..parts.len() {
                            let key = [parts[i], parts[j], parts[k]];
                            n += *cache.entry(key).or_insert_with(|| check(key, &q, t));
                            total += 1;
                        }
                    }
                }
                writeln!(out, "{m},{t},{n}").unwrap();
            }
            unique += cache.len();
        }
        out.flush().unwrap();
        println!("coverage {total} {unique}");
    }
}
fn main() {
    audit::run_all()
}
