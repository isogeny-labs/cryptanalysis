//! Arithmetic for synthetic rank-two elliptic-net samples over GF(16).
//! This normalizes supplied entries. It does not generate or validate a net.
//! See Stange, Elliptic Nets and Elliptic Curves, Proposition 6.2.

/// Polynomial coefficients in ascending bit order modulo X^4 + X + 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Element(u8);

impl Element {
    pub fn new(bits: u8) -> Option<Self> {
        (bits < 16).then_some(Self(bits))
    }

    pub fn bits(self) -> u8 {
        self.0
    }

    pub fn plus(self, rhs: Self) -> Self {
        Self(self.0 ^ rhs.0)
    }

    pub fn times(self, rhs: Self) -> Self {
        let mut product = 0;
        for i in 0..4 {
            if rhs.0 & (1 << i) != 0 {
                product ^= self.0 << i;
            }
        }
        for i in (4..=6).rev() {
            if product & (1 << i) != 0 {
                product ^= 0x13 << (i - 4);
            }
        }
        Self(product)
    }

    pub fn square(self) -> Self {
        self.times(self)
    }

    fn pow(self, mut n: u8) -> Self {
        let mut result = Self(1);
        let mut base = self;
        while n != 0 {
            if n & 1 != 0 {
                result = result.times(base);
            }
            base = base.square();
            n >>= 1;
        }
        result
    }

    pub fn inverse(self) -> Option<Self> {
        (self.0 != 0).then(|| self.pow(14))
    }
}

/// Nonzero coefficients for the quadratic change of scale.
#[derive(Clone, Copy, Debug)]
pub struct Normalizer {
    x: Element,
    y: Element,
    mixed: Element,
}

impl Normalizer {
    /// Use W(1,0), W(0,1), W(1,1) in that order. A vanishing anchor
    /// cannot be rescaled to one. No limiting value is inferred.
    pub fn new(a: Element, b: Element, c: Element) -> Option<Self> {
        Some(Self {
            x: a.inverse()?,
            y: b.inverse()?,
            mixed: a.times(b).times(c.inverse()?),
        })
    }

    /// Multiply W(m,n) by x^(m²) y^(n²) mixed^(mn).
    pub fn normalize(self, m: i8, n: i8, value: Element) -> Element {
        // Only the three nonzero coefficients use the period 15.
        let m = m.rem_euclid(15) as u8;
        let n = n.rem_euclid(15) as u8;
        value
            .times(self.x.pow(m * m))
            .times(self.y.pow(n * n))
            .times(self.mixed.pow(m * n))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arithmetic_matches_generator_cycle() {
        // Successive powers of the residue class of X.
        let cycle = [1, 2, 4, 8, 3, 6, 12, 11, 5, 10, 7, 14, 15, 13, 9];
        for (i, &x) in cycle.iter().enumerate() {
            let a = Element(x);
            assert_eq!(a.plus(a), Element(0));
            assert_eq!(a.times(Element(0)), Element(0));
            assert_eq!(a.times(a.inverse().unwrap()), Element(1));
            for (j, &y) in cycle.iter().enumerate() {
                assert_eq!(a.times(Element(y)), Element(cycle[(i + j) % 15]));
            }
        }
        assert_eq!(Element(0).inverse(), None);
        assert_eq!(Element::new(16), None);
    }

    #[test]
    fn all_anchor_triples_and_zero_samples() {
        for a in (0..16).map(Element) {
            for b in (0..16).map(Element) {
                for c in (0..16).map(Element) {
                    let scale = Normalizer::new(a, b, c);
                    if [a, b, c].contains(&Element(0)) {
                        assert!(scale.is_none());
                        continue;
                    }
                    let scale = scale.unwrap();
                    for (m, n, value) in [(1, 0, a), (0, 1, b), (1, 1, c)] {
                        assert_eq!(scale.normalize(m, n, value), Element(1));
                    }
                    assert_eq!(scale.normalize(-1, 2, Element(0)), Element(0));
                }
            }
        }
    }

    #[test]
    fn known_binary_net_entries() {
        // On y² + xy = x³ + 1, take P=(1,0), Q=(6,0). Here 6²+6=1.
        // Their chord has slope zero, so x(P+Q)=7. The mixed entries
        // follow from the x-coordinate differences (Stange, Lemma 4.2).
        // Raw values use the scale 2^(m²) 3^(n²) 5^(mn).
        let scale = Normalizer::new(Element(2), Element(3), Element(13)).unwrap();
        for (m, n, raw, expected) in [
            (2, 0, 3, 1),
            (0, 2, 12, 6),
            (1, -1, 11, 7),
            (2, 1, 9, 6),
            (1, 2, 8, 1),
        ] {
            assert_eq!(scale.normalize(m, n, Element(raw)), Element(expected));
        }
    }

    #[test]
    fn restores_a_quadratically_scaled_signed_sample() {
        // Scale a normalized entry by 2^(m²) 3^(n²) 5^(mn) at (-2,1).
        let (x, y, z) = (Element(2), Element(3), Element(5));
        let scale = Normalizer::new(x, y, x.times(y).times(z)).unwrap();
        let factor = x
            .square()
            .square()
            .times(y)
            .times(z.square().inverse().unwrap());
        for v in (0..16).map(Element) {
            let raw = factor.times(v);
            assert_eq!(scale.normalize(-2, 1, raw), v);
            assert_eq!(
                scale.normalize(-2, 1, raw).square(),
                Normalizer::new(x.square(), y.square(), x.times(y).times(z).square())
                    .unwrap()
                    .normalize(-2, 1, raw.square())
            );
        }
    }
}
