// Only the coefficient adapter and ordinary shift functions from #2835.
include!("ordinary.inc");
fn main() {
    let args: Vec<_> = std::env::args().collect();
    let mask: usize = args[1].parse().unwrap();
    let t: usize = args[2].parse().unwrap();
    assert!(mask < 8192 && mask.count_ones() >= 12 && t < 13);
    let mon = mons();
    let id: BTreeMap<_, _> = mon.iter().enumerate().map(|(i, &e)| (e, i)).collect();
    let mut out = BufWriter::new(std::io::stdout().lock());
    let q = input::quartic(t as i32);
    for (m, &h) in mon[..size(12)].iter().enumerate() {
        emit(&mut out, "Q", t, 0, m, &shifted(&q, h, &id));
    }
    let xs: Vec<_> = (0..13).filter(|i| mask & (1 << i) != 0).collect();
    let w = xs.len();
    let g = input::on(&xs);
    for (i, f) in g.iter().enumerate() {
        let single = (0..=w).any(|k| i + 1 == (k + 1) * (2 * w + 2 - k) / 2);
        for (m, &h) in mon[..size(16 - w)].iter().enumerate() {
            if h[1] + h[2] == 0 || (h[2] == 0 && single) || i + 1 == g.len() {
                emit(&mut out, "G", mask, i, m, &shifted(f, h, &id))
            }
        }
    }
    out.flush().unwrap()
}
