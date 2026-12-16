//! Emit deterministic normalization fixtures for suite/cuda/net_gf16/check.cu.
//! Each row is a b c m n value expected. A result of 16 means invalid anchors.
use cryptanalysis_suite::cryptanalysis::net_gf16::{Element, Normalizer};
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let indices = [
        (1, 0),
        (0, 1),
        (1, 1),
        (1, -1),
        (2, 0),
        (0, 2),
        (2, 1),
        (1, 2),
        (-2, 1),
        (2, -1),
        (-128, 127),
        (0, 0),
    ];
    writeln!(out, "{}", 4096 * indices.len() * 16)?;
    for a in 0..16 {
        for b in 0..16 {
            for c in 0..16 {
                let scale = Normalizer::new(
                    Element::new(a).unwrap(),
                    Element::new(b).unwrap(),
                    Element::new(c).unwrap(),
                );
                for (m, n) in indices {
                    for value in 0..16 {
                        let result = scale.map_or(16, |s| {
                            s.normalize(m, n, Element::new(value).unwrap()).bits()
                        });
                        writeln!(out, "{a} {b} {c} {m} {n} {value} {result}")?;
                    }
                }
            }
        }
    }
    out.flush()
}
