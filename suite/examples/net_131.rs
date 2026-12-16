//! Emit deterministic, full-width fixtures for cuda/net_131/check.cu.
use cryptanalysis_suite::binary_ecc::{BinaryPoint, F2mElement};
use cryptanalysis_suite::cryptanalysis::ecc2k130_index_calculus;
use cryptanalysis_suite::ecc::certicom;
use cryptanalysis_suite::net_131::{Curve, Normalizer};
use num_bigint::BigUint;
use num_traits::{One, Zero};
use std::io::{self, Write};

/// W(2,0) = 2y + a1*x + a3 at the published generator, scaled by a^4 for a=2.
fn generator_sample(f: Curve) -> (BigUint, BigUint) {
    if f == Curve::Eccp131 {
        let (curve, _) = certicom::prime_challenge(f.name()).unwrap();
        assert!(curve.is_on_curve(&curve.generator()));
        let entry = (&curve.gy << 1u32) % &curve.p;
        return ((&entry << 4u32) % &curve.p, entry);
    }
    let curve = match f {
        Curve::Ecc2k130 => ecc2k130_index_calculus::curve().unwrap().curve,
        _ => certicom::binary_challenge(f.name()).unwrap().0,
    };
    assert!(curve.is_on_curve(&curve.generator));
    let BinaryPoint::Affine { x, .. } = &curve.generator else {
        unreachable!()
    };
    let raw = x.mul(&F2mElement::from_hex("10", curve.m), &curve.irreducible);
    (raw.to_biguint(), x.to_biguint())
}

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let f = args
        .next()
        .as_deref()
        .and_then(Curve::from_name)
        .filter(|_| args.next().is_none())
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "expected ECC2K-130, ECC2-131 or ECCp-131",
            )
        })?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    let one = BigUint::one();
    let max = if f == Curve::Eccp131 {
        certicom::prime_challenge(f.name()).unwrap().0.p - &one
    } else {
        (&one << 131u32) - &one
    };
    let values = [
        BigUint::zero(),
        one.clone(),
        2u8.into(),
        (&one << 64u32) - &one,
        &one << 64u32,
        &one << 127u32,
        &one << 128u32,
        &one << 130u32,
        (&one << 130u32) + (&one << 65u32) + 13u8,
        max,
    ];
    let indices = [
        (1, 0),
        (0, 1),
        (1, 1),
        (0, 0),
        (1, -1),
        (2, 0),
        (0, 2),
        (-2, 1),
        (1, -2),
        (15, 16),
        (-128, 127),
        (-128, -128),
        (127, 127),
    ];
    // A separate first row uses a known result independent of the normalizer.
    let (raw, expected) = generator_sample(f);
    let check = Normalizer::new(f, &2u8.into(), &one, &one).unwrap();
    assert_eq!(check.normalize(2, 0, &raw).as_ref(), Some(&expected));
    writeln!(
        out,
        "{} {}",
        f.name(),
        1 + values.len().pow(3) * indices.len()
    )?;
    writeln!(out, "2 1 1 2 0 {raw:x} {expected:x}")?;
    for (i, a) in values.iter().enumerate() {
        for (j, b) in values.iter().enumerate() {
            for (k, c) in values.iter().enumerate() {
                let scale = Normalizer::new(f, a, b, c);
                for (t, (m, n)) in indices.iter().enumerate() {
                    let v = &values[(i + j + k + t) % values.len()];
                    write!(out, "{a:x} {b:x} {c:x} {m} {n} {v:x} ")?;
                    match &scale {
                        Some(s) => writeln!(out, "{:x}", s.normalize(*m, *n, v).unwrap())?,
                        None => writeln!(out, "invalid")?,
                    }
                }
            }
        }
    }
    out.flush()
}
