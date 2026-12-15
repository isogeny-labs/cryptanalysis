// Search on coefficient rows only, retaining each failed rank test.
include!("core.inc");
fn test(s: &Space, rows: &[Row], n: usize) -> (usize, Vec<usize>) {
    let mut piv = vec![vec![]; s.basis.len()];
    for f in rows {
        assert!(insert(f.clone(), &mut piv));
    }
    let mut trace = vec![];
    let mut changed = rows.to_vec();
    loop {
        let old: Vec<_> = piv[..s.low].iter().map(Vec::is_empty).collect();
        for row in &changed {
            for i in 0..s.shift.len() {
                insert(s.product(row, i), &mut piv);
            }
        }
        let gap = piv.iter().filter(|v| v.is_empty()).count() - n;
        let loss = piv[s.low..].iter().filter(|v| v.is_empty()).count();
        trace.push(gap);
        if gap == 0 || loss > 0 {
            return (loss, trace);
        }
        changed = piv[..s.low]
            .iter()
            .zip(old)
            .filter_map(|(row, empty)| (empty && !row.is_empty()).then(|| row.clone()))
            .collect();
        if changed.is_empty() {
            return (0, trace);
        }
    }
}
fn main() {
    let data = std::fs::read_to_string(std::env::args().nth(1).unwrap()).unwrap();
    let mut lines = data.lines().skip(1);
    let mut failures = 0;
    println!("mask,t,count,code,cubic_loss,deficits");
    for _ in 0..891 {
        let h: Vec<_> = lines.next().unwrap().split(',').collect();
        let n = number(h[2]);
        let r = number(h[8]) + 3;
        let q = number(h[10]);
        let raw: Vec<_> = lines.by_ref().take(q).collect();
        if h[9].split(':').count() == 3 {
            continue;
        }
        let s = Space::new(r);
        assert_eq!(s.low, n + q);
        let cubic = s.basis.len() - s.low;
        let minimum = cubic.div_ceil(r);
        let once = (cubic + q).div_ceil(r + 1);
        let iter = minimum + usize::from(minimum < q && minimum * r == cubic);
        assert!(iter <= once && once <= q);
        let rows: Vec<Row> = raw
            .iter()
            .map(|line| {
                let mut row = vec![0; s.low];
                for term in line.strip_prefix("R ").unwrap().split_whitespace() {
                    let v: Vec<_> = term.split(',').map(number).collect();
                    let e: E = v[1..].try_into().unwrap();
                    row[s.index[&e]] = v[0] as i32;
                }
                row
            })
            .collect();
        for m in iter..=once {
            let mut found = false;
            for z in 0..64 {
                let mut out = rows[..m].to_vec();
                for (i, f) in out.iter_mut().enumerate() {
                    for (j, g) in rows[m..].iter().enumerate() {
                        let c = coefficient(z, i, j);
                        for (x, &y) in f.iter_mut().zip(g) {
                            *x = (*x + c * y) % 13;
                        }
                    }
                }
                let (loss, trace) = test(&s, &out, n);
                let encoded = trace
                    .iter()
                    .map(usize::to_string)
                    .collect::<Vec<_>>()
                    .join(":");
                println!("{},{},{m},{z},{loss},{encoded}", h[0], h[1]);
                if loss == 0 && trace[if m == once { 0 } else { trace.len() - 1 }] == 0 {
                    found = true;
                    break;
                }
            }
            if !found {
                eprintln!("miss {} {} {m}", h[0], h[1]);
                failures += 1;
            }
        }
    }
    assert!(lines.next().is_none());
    eprintln!("misses {failures}");
}
