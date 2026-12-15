//! The MD4 compression function (RFC 1320) as a [`Primitive`] in
//! Davies-Meyer form.
//!
//! The *block* is the 128-bit chaining value (four little-endian 32-bit
//! words `A, B, C, D`) and the *key* is the 64-byte message block (sixteen
//! little-endian words, one [`KeySchedule::Independent`] round key). Step
//! `r` is one [`Layer::Arx`] layer: the round function (`F`, `G` or `H`
//! written with `And`/`Xor`), the round constant, message word
//! `ROUND_WORDS[r / 16][r % 16]` through `AddKey`, rotation
//! `ROUND_SHIFTS[r / 16][r % 16]`, then the register shuffle. The feed-forward
//! adds the chaining value word by word, so `eval(&steps(n), m, h)` equals
//! `hash::md4::md4_compress_rounds(h, m, n)` for every `n` in `1..=48`;
//! `steps(48)` is RFC 1320 MD4's compression function. Registers 4 and 5
//! are scratch.

use super::round;
use crate::cryptanalysis::sym_ir::{
    ArxOp, Codec, FeedForward, KeySchedule, Kind, Layer, Primitive,
};
use crate::hash::md4::{ROUND_SHIFTS, ROUND_WORDS};

const A: usize = 0;
const B: usize = 1;
const C: usize = 2;
const D: usize = 3;
const T1: usize = 4;
const T2: usize = 5;

fn step_ops(r: usize) -> Vec<ArxOp> {
    let mut ops = Vec::new();
    let xor = |dst, a, b| ArxOp::Xor { dst, a, b };
    let and = |dst, a, b| ArxOp::And { dst, a, b };
    let round = r / 16;
    let j = r % 16;
    match round {
        // F(B, C, D) = (B & C) | (!B & D) = D ^ (B & (C ^ D)).
        0 => {
            ops.push(xor(T1, C, D));
            ops.push(and(T1, B, T1));
            ops.push(xor(T1, T1, D));
        }
        // G(B, C, D) = (B & C) | (B & D) | (C & D)
        //             = (B & C) ^ (D & (B ^ C)).
        1 => {
            ops.push(and(T2, B, C));
            ops.push(xor(T1, B, C));
            ops.push(and(T1, D, T1));
            ops.push(xor(T1, T1, T2));
        }
        // H(B, C, D) = B ^ C ^ D.
        _ => {
            ops.push(xor(T1, B, C));
            ops.push(xor(T1, T1, D));
        }
    }
    // a = (a + f(b, c, d) + K + X[idx]) <<< s.
    ops.push(ArxOp::Add {
        dst: T1,
        a: T1,
        b: A,
    });
    let k = [0u32, 0x5A82_7999, 0x6ED9_EBA1][round];
    if k != 0 {
        ops.push(ArxOp::AddConst {
            dst: T1,
            value: k as u64,
        });
    }
    ops.push(ArxOp::AddKey {
        dst: T1,
        round_key: 0,
        word: ROUND_WORDS[round][j],
    });
    ops.push(ArxOp::Rotl {
        dst: T1,
        src: T1,
        k: ROUND_SHIFTS[round][j] as usize,
    });
    // Rotate the registers (A, B, C, D) <- (D, new, B, C).
    ops.push(ArxOp::Copy { dst: A, src: D });
    ops.push(ArxOp::Copy { dst: D, src: C });
    ops.push(ArxOp::Copy { dst: C, src: B });
    ops.push(ArxOp::Copy { dst: B, src: T1 });
    ops
}

/// The first `n` steps (`1..=48`) of the MD4 compression function,
/// Davies-Meyer feed-forward included.
pub fn steps(n: usize) -> Primitive {
    assert!((1..=48).contains(&n), "n must be in 1..=48");
    let rounds = (0..n)
        .map(|r| {
            round(vec![Layer::Arx {
                word_bits: 32,
                ops: step_ops(r),
            }])
        })
        .collect();
    Primitive {
        name: if n == 48 {
            "MD4-compress".into()
        } else {
            format!("MD4-compress-{n}step")
        },
        block_bits: 128,
        key_bits: 512,
        scratch_bits: 64,
        block_codec: Codec::little(32),
        key_codec: Codec::little(32),
        sboxes: vec![],
        rounds,
        key_schedule: KeySchedule::Independent {
            round_keys: 1,
            round_key_bits: 512,
        },
        feed_forward: FeedForward::AddWords { word_bits: 32 },
        kind: Kind::Arx,
    }
}

/// The full 48-step MD4 compression function.
pub fn md4_compress() -> Primitive {
    steps(48)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::sym_ir::eval;
    use crate::hash::md4::{md4_compress_rounds as reference, INITIAL_STATE};
    use rand::rngs::SmallRng;
    use rand::{Rng, RngCore, SeedableRng};

    fn state_bytes(s: &[u32; 4]) -> Vec<u8> {
        s.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    fn md4_via_ir(msg: &[u8]) -> Vec<u8> {
        let p = md4_compress();
        let mut st = state_bytes(&INITIAL_STATE);
        for blk in crate::hash::md4::md4_pad(msg).chunks_exact(64) {
            st = eval(&p, blk, &st);
        }
        st
    }

    #[test]
    fn validates() {
        md4_compress().validate().unwrap();
        steps(17).validate().unwrap();
    }

    #[test]
    fn rfc1320_known_answers() {
        assert_eq!(
            md4_via_ir(b""),
            super::super::testutil::h("31d6cfe0d16ae931b73c59d7e0c089c0")
        );
        assert_eq!(
            md4_via_ir(b"abc"),
            super::super::testutil::h("a448017aaf21d8525fc10ae87aa6729d")
        );
        assert_eq!(
            md4_via_ir(b"message digest"),
            super::super::testutil::h("d9130a8164549fe818874806e1c7014b")
        );
    }

    #[test]
    fn full_compress_matches_reference_1000_random() {
        let p = md4_compress();
        let mut r = SmallRng::seed_from_u64(0x4d34_0001);
        for _ in 0..1000 {
            let mut st: [u32; 4] = std::array::from_fn(|_| r.gen());
            let mut blk = [0u8; 64];
            r.fill_bytes(&mut blk);
            let got = eval(&p, &blk, &state_bytes(&st));
            reference(&mut st, &blk, 48);
            assert_eq!(got, state_bytes(&st));
        }
    }

    #[test]
    fn every_reduced_step_count_matches_reference() {
        let mut r = SmallRng::seed_from_u64(0x4d34_0002);
        for n in 1..=48usize {
            let p = steps(n);
            for _ in 0..16 {
                let mut st: [u32; 4] = std::array::from_fn(|_| r.gen());
                let mut blk = [0u8; 64];
                r.fill_bytes(&mut blk);
                let got = eval(&p, &blk, &state_bytes(&st));
                reference(&mut st, &blk, n);
                assert_eq!(got, state_bytes(&st), "steps({n})");
            }
        }
    }
}
