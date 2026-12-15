include!("points.rs");
type F = [usize; 12];
type Forms = bool;
fn eval(p: P, e: F, seed: &Forms) -> i32 {
    let [u, v, r] = p;
    let [a, b, c] = p.map(|x| m(x * x));
    let t = i32::from(*seed);
    let x = [
        u,
        v,
        r,
        a,
        b,
        c,
        a * a + 3 * t * b,
        b * (b - 2 * t * u),
        c * c + 2 * t * v * b,
        a * b + t * v * r,
        b * c + t * v * r,
        a * (c + u),
    ];
    x.into_iter()
        .zip(e)
        .fold(1, |s, (x, n)| m(s * m(x).pow(n as u32)))
}
include!("rank.inc");

fn main() {
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = data.lines().skip(1);
    println!("mask,t,graph,linear,free,quadratic,rank2,rank3,syz,dreg");
    let mut count = 0;
    for parent in include_str!("frontier.csv").lines().skip(1) {
        let old: Vec<_> = parent.split(',').collect();
        let p = survivors(num(old[0]), old[1].parse().unwrap());
        assert_eq!(p.len(), num(old[2]));
        for name in ["seed", "simple"] {
            let seed = name == "seed";
            let f: Vec<_> = lines.next().unwrap().split(',').collect();
            assert_eq!(f.len(), 14);
            assert_eq!(&f[..6], &old[..6]);
            assert_eq!(f[6], name);
            assert_eq!((num(f[9]), num(f[10]), num(f[13])), (91, 82, p.len()));
            let mut rows = vec![vec![]; 4];
            for _ in 0..num(f[8]) {
                let (d, row) = parse(lines.next().unwrap(), 12, &p, &seed);
                assert!(d <= 2);
                rows[d].push(row);
            }
            let mut piv = vec![vec![]; p.len()];
            let mut gains = vec![];
            for d in 0..=2 {
                let mut gain = 0;
                for e in layer(12, d) {
                    gain += usize::from(insert(
                        p.iter().map(|&x| eval(x, e, &seed)).collect(),
                        &mut piv,
                    ));
                }
                gains.push(gain);
            }
            assert_eq!(gains.iter().sum::<usize>(), p.len());
            if gains[2] != 0 {
                gains.push(0);
            }
            assert_eq!(gains, f[7].split(':').map(num).collect::<Vec<_>>());
            let mut ranks_out = vec![];
            for d in 1..=3 {
                let (width, lower, rank) = ranks(&rows, 12, d);
                assert_eq!(width - rank, gains.get(d).copied().unwrap_or(0));
                assert_eq!(rank - lower, rows[d].len());
                ranks_out.push(rank);
            }
            let [l, t, c] = ranks_out[..] else {
                unreachable!()
            };
            assert_eq!(c, 364);
            let r = 12 - l;
            let q = rows[2].len();
            assert_eq!(p.len() + q, (r + 1) * (r + 2) / 2);
            let s = r * q - r * (r + 1) * (r + 2) / 6;
            println!(
                "{},{},{name},{l},{r},{q},{t},{c},{s},{}",
                f[0],
                f[1],
                gains.len() - 1
            );
            count += 1;
        }
    }
    assert!(lines.next().is_none());
    assert_eq!(count, 1782);
    eprintln!("Verified 1782 quadratic presentations and full cubic spans");
}
