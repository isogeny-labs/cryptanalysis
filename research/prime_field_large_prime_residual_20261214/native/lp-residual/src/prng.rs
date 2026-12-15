//! splitmix64, the frozen PRNG of `SEEDS.json` (`prng.name = "splitmix64"`,
//! `prng.version = "1"`).
//!
//! Every logical child stream is seeded by the first 8 bytes (big endian) of
//! `SHA256("<stream-name>" || root)`, where `root` is the 32-byte hex root
//! written into `SEEDS.json` before any measurement. Per-cell streams add the
//! cell label and replicate index to the same hash input, so scheduling order,
//! worker identity and machine count cannot change a cell's random inputs.

use crate::sha256::sha256;

/// splitmix64 state.
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    /// A stream seeded directly by a 64-bit value.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    /// The derived 64-bit seed for a per-cell stream; recorded in the receipts.
    pub fn cell_seed(name: &str, root: &[u8], cell: &str, replicate: u32) -> u64 {
        let mut input = name.as_bytes().to_vec();
        input.extend_from_slice(root);
        input.extend_from_slice(b"|");
        input.extend_from_slice(cell.as_bytes());
        input.extend_from_slice(b"|");
        input.extend_from_slice(replicate.to_string().as_bytes());
        let d = sha256(&input);
        u64::from_be_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]])
    }

    /// Next 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, n)` by rejection (no modulo bias). `n == 0` panics.
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n > 0, "below(0)");
        let zone = u64::MAX - (u64::MAX % n);
        loop {
            let v = self.next_u64();
            if v < zone {
                return v % n;
            }
        }
    }

    /// Uniform in `[1, n)`.
    pub fn in_range_nonzero(&mut self, n: u64) -> u64 {
        assert!(n > 1, "in_range_nonzero needs n > 1");
        1 + self.below(n - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_reference_stream() {
        // Reference outputs of splitmix64 seeded with 0, as published with the
        // generator; pins the constants and the shift schedule.
        let mut r = SplitMix64::new(0);
        assert_eq!(r.next_u64(), 0xE220A8397B1DCDAF);
        assert_eq!(r.next_u64(), 0x6E789E6AA1B965F4);
        assert_eq!(r.next_u64(), 0x06C45D188009454F);
    }

    #[test]
    fn streams_are_domain_separated_and_deterministic() {
        let root = [7u8; 32];
        // Cell seeds are deterministic and separate streams, cells and
        // replicates.
        assert_eq!(
            SplitMix64::cell_seed("targets", &root, "c", 0),
            SplitMix64::cell_seed("targets", &root, "c", 0)
        );
        assert_ne!(
            SplitMix64::cell_seed("targets", &root, "c", 0),
            SplitMix64::cell_seed("stream", &root, "c", 0)
        );
        assert_ne!(
            SplitMix64::cell_seed("stream", &root, "m3-p16-slp-k2", 0),
            SplitMix64::cell_seed("stream", &root, "m3-p16-slp-k2", 1)
        );
        assert_ne!(
            SplitMix64::cell_seed("stream", &root, "m3-p16-slp-k2", 0),
            SplitMix64::cell_seed("stream", &root, "m3-p16-dlp-k2", 0)
        );
    }

    #[test]
    fn below_is_in_range_and_unbiased_enough() {
        let mut r = SplitMix64::new(42);
        let mut hist = [0u32; 7];
        for _ in 0..7000 {
            let v = r.below(7);
            assert!(v < 7);
            hist[v as usize] += 1;
            let w = r.in_range_nonzero(11);
            assert!((1..11).contains(&w));
        }
        // Every residue must appear; this is a plumbing check, not a
        // randomness test.
        assert!(hist.iter().all(|&c| c > 700), "{hist:?}");
    }
}
