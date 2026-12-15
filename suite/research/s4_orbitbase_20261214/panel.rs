include!("algebra.rs");
include!("audit.rs");
use std::io::Write;
include!("control.rs");
fn resultant(x: u8, y: u8, z: u8, t: u8) -> u8 {
    let triple = |a: u8, b: u8| {
        let (a, b) = (a as i64, b as i64);
        [
            (a - b).pow(2),
            -2 * (a + b) * (a * b + 1) - 4,
            (a * b - 1).pow(2) - 4 * (a + b),
        ]
    };
    let [a, b, c] = triple(x, y);
    let [d, e, f] = triple(z, t);
    ((a * f - c * d).pow(2) - (a * e - b * d) * (b * f - c * e)).rem_euclid(13) as u8
}
fn cases(f: &Field, p: usize) -> Vec<(String, Poly)> {
    if f.q == 13 {
        return (0..13)
            .map(|t| (t.to_string(), control::input(t)))
            .collect();
    }
    let alpha = if f.q == p { 1 } else { p as u8 };
    let [mut u, v, r] = elementary();
    u.insert(ONE, f.minus(alpha));
    let mut mixed = Poly::from([(ONE, 1), ([1; 3], alpha)]);
    for perm in PERMS {
        mixed.insert(perm.map(|k| [0, 1, 2][k]), 1);
    }
    vec![
        ("zero".into(), Poly::new()),
        ("unit".into(), Poly::from([(ONE, 1)])),
        ("slice".into(), u),
        ("second".into(), v),
        ("product".into(), r),
        ("mixed".into(), mixed),
    ]
}
fn main() {
    let root = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    let mut out = std::io::BufWriter::new(std::fs::File::create(root.join("cases.csv")).unwrap());
    let mut dims = std::io::BufWriter::new(std::fs::File::create(root.join("dims.csv")).unwrap());
    writeln!(out, "q,input,mask,n,k,slots,rows,closure,bytes").unwrap();
    writeln!(dims, "mask,t,n").unwrap();
    for (p, h) in [
        (2, vec![0]),
        (3, vec![0]),
        (2, vec![1, 1]),
        (2, vec![1, 1, 0]),
        (3, vec![1, 0]),
        (13, vec![0]),
    ] {
        let f = Field::new(p, &h);
        let a = Check::new(&f, p, &h);
        let q = f.q;
        for (name, poly) in cases(&f, p) {
            let mut family = Family::new(&f, poly);
            let mut roots = vec![];
            let alpha = if p == q { 1 } else { p as u8 };
            for x in 0..q as u8 {
                for y in x..q as u8 {
                    for z in y..q as u8 {
                        let xyz = a.coordinates(x, y, z);
                        let [u, v, r] = xyz;
                        let value = match name.as_str() {
                            "zero" => 0,
                            "unit" => 1,
                            "slice" => a.sub(u, alpha),
                            "second" => v,
                            "product" => r,
                            "mixed" => a.add(
                                1,
                                a.add(a.sub(a.mul(u, v), a.add(r, a.add(r, r))), a.mul(alpha, r)),
                            ),
                            _ => resultant(x, y, z, name.parse().unwrap()),
                        };
                        if value == 0 {
                            roots.push(((1usize << x) | (1usize << y) | (1usize << z), xyz))
                        }
                    }
                }
            }
            for mask in 1usize..1 << q {
                let table =
                    family.construct((0..q as u8).filter(|&x| mask >> x & 1 != 0).collect());
                let points: Vec<_> = roots
                    .iter()
                    .filter(|(need, _)| mask & need == *need)
                    .map(|(_, p)| *p)
                    .collect();
                let k = a.verify(&table, &points);
                let n = points.len();
                let s = table.map.len();
                let rows = table.rhs.len();
                writeln!(
                    out,
                    "{q},{name},{mask},{n},{k},{s},{rows},{},{}",
                    if k == 4 { 2 } else { 3 },
                    s * (s + rows)
                )
                .unwrap();
                if q == 13 {
                    writeln!(dims, "{mask},{name},{n}").unwrap()
                }
            }
            println!("checked {q} {name} {}", family.cache.len());
        }
    }
    out.flush().unwrap();
    dims.flush().unwrap();
}
