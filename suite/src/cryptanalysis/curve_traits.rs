//! Minimal compatibility surface for producer arithmetic mirrored elsewhere.
//!
//! The producer's full curve-traits registry remains crypto-owned.  The
//! hyperelliptic one-infinity backend calls only its fixed-base probable-prime
//! predicate, which is forwarded here to the already mirrored implementation.

pub(crate) mod arith {
    use num_bigint::{BigInt, BigUint};

    /// Apply the shared fixed-base Miller--Rabin screen.
    ///
    /// A pass is a proof only below the Sorenson--Webster `psi_13` bound; it
    /// is a probable-prime admission above that bound.
    pub(crate) fn is_prime(n: &BigUint) -> bool {
        super::super::isogeny_class_search::is_probable_prime(&BigInt::from(n.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::arith::is_prime;
    use num_bigint::BigUint;
    use num_traits::One;

    #[test]
    fn forwarded_screen_accepts_wide_primes_and_rejects_wide_composites() {
        let wide_prime = (BigUint::one() << 64usize) + BigUint::from(13u32);
        assert!(is_prime(&wide_prime));
        assert!(!is_prime(&(wide_prime * BigUint::from(3u32))));
    }
}
