//! Structural descriptions of concrete primitives, written once each.
//!
//! Every constructor returns a [`Primitive`](super::Primitive) that
//! [`eval`](super::eval) can run; the regression tests in
//! `sym_ir/tests.rs` compare each against the existing implementation.
//! Reduced-round and reduced-width variants are constructors on the same
//! description, not separate code.

pub mod aegis256;
pub mod aegis128l;
pub mod aes128;
pub mod aes_ext;
pub mod aes_round;
pub mod aria;
pub mod ascon;
pub mod blake2b;
pub mod blake2s;
pub mod blowfish;
pub mod camellia;
pub mod cast5;
pub mod chacha;
pub mod des;
pub mod des3;
pub mod feal8;
pub mod gift;
pub mod grain;
pub mod hight;
pub mod idea;
pub mod kasumi;
pub mod keccak;
pub mod kuznyechik;
pub mod lucifer;
pub mod magma;
pub mod mars;
pub mod md4_compress;
pub mod md5_compress;
pub mod misty1;
pub mod present128;
pub mod present80;
pub mod rc4;
pub mod rc5;
pub mod rc6;
pub mod safer;
pub mod salsa20;
pub mod seed;
pub mod serpent;
pub mod sha1_compress;
pub mod sha256_compress;
pub mod sha512_compress;
pub mod simon;
pub mod skinny;
pub mod skipjack;
pub mod sm4;
pub mod speck;
pub mod square;
pub mod threefish256;
pub mod threefish1024;
pub mod threefish512;
pub mod tea;
pub mod toyspn;
pub mod trivium;
pub mod twofish;
pub mod xtea;

#[cfg(test)]
pub(crate) mod testutil;

use super::{Layer, Round};
use crate::cryptanalysis::sbox::Sbox;

/// Build an `bits`-in / `bits`-out S-box from a byte-valued table.
pub(crate) fn sbox_from_u8(bits: u32, table: &[u8]) -> Sbox {
    Sbox::new(bits, bits, table.iter().map(|&v| v as u32).collect())
        .expect("sym_ir: invalid S-box table")
}

/// A round made of the given layers.
pub(crate) fn round(layers: Vec<Layer>) -> Round {
    Round { layers }
}
