use super::Crt;
use crate::{Error, Result};

struct Digit {
    lo: i128,
    hi: i128,
    radix: i128,
}

/// Exact packing for a sequence of inclusive integer intervals.
/// Lane zero is the least significant digit.
pub struct MixedRadix {
    digits: Vec<Digit>,
    range_size: i128,
}

impl MixedRadix {
    pub fn new(intervals: &[(i128, i128)]) -> Result<Self> {
        let mut digits = Vec::with_capacity(intervals.len());
        let mut range_size = 1i128;
        for &(lo, hi) in intervals {
            if lo > hi {
                return Err(Error::InvalidBound);
            }
            let radix = hi
                .checked_sub(lo)
                .and_then(|span| span.checked_add(1))
                .ok_or(Error::Overflow)?;
            range_size = range_size.checked_mul(radix).ok_or(Error::Overflow)?;
            digits.push(Digit { lo, hi, radix });
        }
        Ok(Self { digits, range_size })
    }

    /// Number of valid words, also the minimum modulus product for full coverage.
    pub fn range_size(&self) -> i128 {
        self.range_size
    }

    pub fn bit_width(&self) -> u32 {
        i128::BITS - (self.range_size - 1).leading_zeros()
    }

    pub fn pack(&self, values: &[i128]) -> Result<i128> {
        if values.len() != self.digits.len() {
            return Err(Error::Dimension);
        }
        let mut word = 0;
        for (&value, digit) in values.iter().zip(&self.digits).rev() {
            if !(digit.lo..=digit.hi).contains(&value) {
                return Err(Error::OutOfRange);
            }
            // The constructor proved that every such word fits in i128.
            word = word * digit.radix + (value - digit.lo);
        }
        Ok(word)
    }

    pub fn unpack(&self, mut word: i128) -> Result<Vec<i128>> {
        if !(0..self.range_size).contains(&word) {
            return Err(Error::OutOfRange);
        }
        Ok(self
            .digits
            .iter()
            .map(|digit| {
                let value = digit.lo + word % digit.radix;
                word /= digit.radix;
                value
            })
            .collect())
    }

    pub fn recover(&self, crt: &Crt, residues: &[i128]) -> Result<Vec<i128>> {
        if crt.modulus() < self.range_size {
            return Err(Error::InvalidBound);
        }
        self.unpack(crt.combine(residues)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_intervals_fill_the_exact_range() {
        let layout = MixedRadix::new(&[(-3, 1), (9, 9), (-1, 2)]).unwrap();
        assert_eq!(layout.range_size(), 20);
        assert_eq!(layout.bit_width(), 5);
        let exact = Crt::new(&[4, 5]).unwrap();
        let mut seen = Vec::new();
        for c in -1..=2 {
            for a in -3..=1 {
                let lanes = [a, 9, c];
                let word = layout.pack(&lanes).unwrap();
                assert_eq!(layout.recover(&exact, &[word, word]), Ok(lanes.to_vec()));
                seen.push(word);
            }
        }
        assert_eq!(seen, (0..20).collect::<Vec<_>>());
        assert_eq!(
            layout.recover(&Crt::new(&[3, 5]).unwrap(), &[0, 0]),
            Err(Error::InvalidBound)
        );
        assert_eq!(
            layout.recover(&Crt::new(&[3, 7]).unwrap(), &[20, 20]),
            Err(Error::OutOfRange)
        );
        assert_eq!(layout.pack(&[-3, 8, -1]), Err(Error::OutOfRange));
    }

    #[test]
    fn singleton_and_overflow_cases() {
        let fixed = MixedRadix::new(&[(i128::MIN, i128::MIN), (i128::MAX, i128::MAX)]).unwrap();
        assert_eq!(fixed.bit_width(), 0);
        assert_eq!(fixed.pack(&[i128::MIN, i128::MAX]), Ok(0));
        assert_eq!(fixed.unpack(0), Ok(vec![i128::MIN, i128::MAX]));
        assert_eq!(fixed.pack(&[0]), Err(Error::Dimension));
        assert!(matches!(
            MixedRadix::new(&[(2, 1)]),
            Err(Error::InvalidBound)
        ));
        assert!(matches!(
            MixedRadix::new(&[(i128::MIN, i128::MAX)]),
            Err(Error::Overflow)
        ));
        assert!(matches!(
            MixedRadix::new(&[(0, i128::MAX / 2), (0, 2)]),
            Err(Error::Overflow)
        ));
    }
}
