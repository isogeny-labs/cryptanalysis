#![allow(dead_code)]
mod projection {
    include!("screen.rs");
    pub fn probe(full: &str, compact: &str) {
        let mut lines = full.lines().skip(1);
        let mut other = compact.lines().skip(1);
        println!("mask,t,code,loss,trace");
        for _ in 0..891 {
            let f: Vec<_> = lines.next().unwrap().split(',').collect();
            let c: Vec<_> = other.next().unwrap().split(',').collect();
            assert_eq!(&f[..10], &c[..10]);
            let n = number(f[2]);
            let q = number(f[10]);
            let m = number(c[10]);
            let r = 3 + number(f[8]);
            let raw: Vec<_> = lines.by_ref().take(q).collect();
            let baseline: Vec<_> = other.by_ref().take(m).collect();
            if q == m || r * m != r * (r + 1) * (r + 2) / 6 {
                continue;
            }
            let s = Space::new(r);
            let parse = |line: &&str| {
                let mut row = vec![0; s.low];
                for term in line.strip_prefix("R ").unwrap().split_whitespace() {
                    let v: Vec<_> = term.split(',').map(number).collect();
                    let e: E = v[1..].try_into().unwrap();
                    row[s.index[&e]] = v[0] as i32;
                }
                row
            };
            let mut out: Vec<_> = baseline.iter().map(parse).collect();
            let tail: Vec<_> = raw[m..].iter().map(parse).collect();
            let mut found = false;
            for z in 0..tail.len() + 64 {
                let extra = if z < tail.len() {
                    tail[z].clone()
                } else {
                    let mut v = vec![0; s.low];
                    for (j, g) in tail.iter().enumerate() {
                        let c = coefficient(z - tail.len(), 0, j);
                        for (x, &y) in v.iter_mut().zip(g) {
                            *x = (*x + c * y) % 13;
                        }
                    }
                    if v.iter().all(|&x| x == 0) {
                        continue;
                    }
                    v
                };
                out.push(extra);
                let (loss, trace) = test(&s, &out, n);
                println!(
                    "{},{},{z},{loss},{}",
                    f[0],
                    f[1],
                    trace
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(":")
                );
                if trace[0] == 0 {
                    found = true;
                    break;
                }
                out.pop();
            }
            if !found {
                eprintln!("missing {} {}", f[0], f[1]);
            }
        }
        assert!(lines.next().is_none() && other.next().is_none());
    }
}
fn main() {
    let read = |i| std::fs::read_to_string(std::env::args().nth(i).unwrap()).unwrap();
    projection::probe(&read(1), &read(2));
}
