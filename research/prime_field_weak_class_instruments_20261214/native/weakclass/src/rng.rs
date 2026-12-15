//! Frozen seed derivation (SEEDS.json, schema `experiment-seeds/v1`).
//!
//! `root = SHA256(root_preimage)`; `stream_root(name) = SHA256(name || root)`;
//! a labelled draw is `SHA256(name || root || "|" || label)` expanded by splitmix64.
//! A draw depends only on its logical label, never on worker identity, scheduling
//! order or wall clock.

use crate::sha256::{hex, sha256};

pub const ROOT_PREIMAGE: &[u8] = b"isogeny-labs/cryptanalysis|PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214|LEAD-EXO-weak-class-instrument-calibration|frozen-2026-12-14";
pub const ROOT_HEX: &str = "037fdf140894c0a88710f3d3d30d19542cd74fc8420080cfe4c271613c6b904a";

/// The frozen 32-byte study root.
pub fn root() -> [u8; 32] {
    let r = sha256(ROOT_PREIMAGE);
    assert_eq!(hex(&r), ROOT_HEX, "study root does not match SEEDS.json");
    r
}

/// splitmix64, the PRNG named in `SEEDS.json` (`prng.name`, version 1).
#[derive(Clone, Debug)]
pub struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub fn new(state: u64) -> Self {
        Self { state }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, n)` by rejection (no modulo bias).
    pub fn below(&mut self, n: u64) -> u64 {
        assert!(n > 0);
        let zone = u64::MAX - (u64::MAX % n);
        loop {
            let v = self.next_u64();
            if v < zone {
                return v % n;
            }
        }
    }
}

/// A named child stream of the frozen root.
#[derive(Clone, Debug)]
pub struct Stream {
    name: &'static str,
    root: [u8; 32],
}

impl Stream {
    pub fn new(name: &'static str, root: [u8; 32]) -> Self {
        Self { name, root }
    }

    /// `SHA256(name || root)`, the stream root recorded in `SEEDS.json`.
    pub fn stream_root(&self) -> [u8; 32] {
        let mut buf = Vec::with_capacity(self.name.len() + 32);
        buf.extend_from_slice(self.name.as_bytes());
        buf.extend_from_slice(&self.root);
        sha256(&buf)
    }

    pub fn stream_root_hex(&self) -> String {
        hex(&self.stream_root())
    }

    /// A deterministic generator for one logical label.
    pub fn at(&self, label: &str) -> SplitMix64 {
        let mut buf = Vec::with_capacity(self.name.len() + 32 + 1 + label.len());
        buf.extend_from_slice(self.name.as_bytes());
        buf.extend_from_slice(&self.root);
        buf.push(b'|');
        buf.extend_from_slice(label.as_bytes());
        let d = sha256(&buf);
        SplitMix64::new(u64::from_le_bytes([
            d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7],
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_is_the_frozen_one() {
        assert_eq!(hex(&root()), ROOT_HEX);
    }

    #[test]
    fn labels_are_independent_and_reproducible() {
        let s = Stream::new("curve", root());
        let a1: Vec<u64> = (0..4).map(|_| s.at("prime|b=16|j=0").next_u64()).collect();
        let a2: Vec<u64> = (0..4).map(|_| s.at("prime|b=16|j=0").next_u64()).collect();
        assert_eq!(a1, a2, "same label must replay identically");
        let b = s.at("prime|b=16|j=1").next_u64();
        assert_ne!(a1[0], b, "different labels must differ");
        let other = Stream::new("targets", root());
        assert_ne!(
            s.stream_root_hex(),
            other.stream_root_hex(),
            "streams must be domain separated"
        );
    }

    #[test]
    fn below_is_in_range() {
        let s = Stream::new("targets", root());
        let mut g = s.at("k|test");
        for _ in 0..1000 {
            let v = g.below(7);
            assert!(v < 7);
        }
    }
}
