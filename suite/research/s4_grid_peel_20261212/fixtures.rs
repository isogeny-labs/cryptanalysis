//! Materialize the prefixes declared in protocol.txt. No arithmetic measurement.
fn main() {
    println!("family\tq\tt\tw\tdomain");
    for (family, q, start, step, widths) in [
        ("sumline", 43, 3, 11, &[12, 20, 28, 32][..]),
        ("prodline", 47, 0, 13, &[16, 24, 28, 32]),
        ("pairplane", 53, 5, 23, &[16, 24, 28, 32]),
        ("oneslice", 59, 9, 19, &[12, 20, 28, 32]),
        ("binary", 16, 1, 5, &[13, 16]),
        ("ternary", 27, 4, 7, &[17, 23]),
    ] {
        for &w in widths {
            let domain = (0..w)
                .map(|i| ((start + step * i) % q).to_string())
                .collect::<Vec<_>>()
                .join(",");
            println!("{family}\t{q}\t0\t{w}\t{domain}");
        }
    }
}
