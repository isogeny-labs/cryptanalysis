//! **MARS** (Burwick, Coppersmith, D'Avignon, Gostin, Hoyme, Le,
//! Mana, Shur, Yassin 1998–1999 — IBM's AES finalist) as a
//! [`Primitive`], matching `symmetric::mars::Mars` exactly (128-bit
//! block, 128-bit key — the canonical registration, 32 rounds; the
//! reference also accepts 192/256-bit keys).
//!
//! The "sandwich": whitening + 8 forward mixing rounds (unkeyed) +
//! 16 keyed-core rounds + 8 backwards mixing rounds + unwhitening, on
//! the four-word state `(A, B, C, D)` (`word_bits = 32`,
//! `Codec::little(32)` — the IBM `ecb_tbl.txt` LE convention).
//!
//! **Mixing rounds.** `f_mix`/`b_mix` drive four S-box lookups per
//! round from the **byte offsets** of the `a`-role's register
//! (offsets 0/8/16/24 = bytes b0..b3 — no extraction ops; the LO
//! table `SBOX[0..256]` and the HI table `SBOX[256..512]` are two
//! 8→32 [`SboxId`]s, and the E-function's 9-bit index a third 9→32
//! one). The `a` role rotates with the round counter; `a = a >>> 24`
//! (f_mix) / `a = a <<< 24` (b_mix) are `Rotl 8` / `Rotl 24` after
//! the lookups read the old bytes. Subtraction (`c -= …`, `d -= …`,
//! the unwhitening) is `Add` of the negation — `Mul` by the
//! all-ones register (the IR has no Sub).
//!
//! **Keyed core.** `f_ktr`: `m = a + K[i]`, `a <<< 13`, `r0 = a *
//! K[i+1]` (**[`ArxOp::Mul`]**, mod `2^32`), `l = SBOX[m & 0x1ff]`
//! (9→32), `r1 = r0 <<< 5`, `c += m <<< (r1 & 31)` and `b += l <<<
//! (r2 & 31)` (**[`ArxOp::RotlReg`]**, amount mod w = the low 5
//! bits). The key operands load via the zeroed-scratch `Xor` +
//! `AddKey` idiom. The forward half rotates the argument tuple
//! `(A,B,C,D)` left per round; the backward half rotates `(A,D,C,B)`
//! right (the c↔d mirror).
//!
//! **Key schedule** ([`KeySchedule::Nonlinear`], round-2 spec,
//! 1408-bit state, word_bits 32): the 15-word working array `t` at
//! registers 0-14 (the 16-byte key loads as `t[0..4]`, `t[4] = m = 4`
//! via `AddConst`, the rest zero). Steps 1-4 are the four iteration
//! mega-steps: the 15-step linear stir (two accumulators, `rotl3` +
//! the `iter + 4j` constant, the neighbour read from the *live*
//! `t[(j+8) mod 15]`), the 4×15 S-box stir (`t[j] = rotl(t[j] +
//! SBOX[t1 & 511], 9)` — `SboxLookup` chaining), then the 10-slot
//! round-key pick (order `0,4,8,12,1,5,9,13,2,6`) with the
//! **branchless** `fix_mult_key` on the group's odd indices — the
//! reference's `if mm == 0` early return is redundant (the
//! post-branch code computes `w ^ (B_TAB[…] & 0) = w`): the run
//! detector is `Xor`/`XorConst`/`Shr`/`And`, `<<k` repeated `Add`,
//! `|=` via `a|b = a⊕b⊕(a&b)`, the `0−x` masks via `Mul` by the
//! all-ones register, the 4-way `B_TAB[(raw&3)]` select a two-level
//! mask mux, the `rotate_left(prev & 31)` a `RotlReg`.
//!
//! rk0 and rk1 are zero dummies (step 0 loads the key; the window
//! first fills in step 1); `rk_{j+2}` = group `j` (l_key[10j..10j+10],
//! 320 bits). The cipher references rk2 (whitening + E rounds 0-2),
//! rk3 (E rounds 3-7), rk4 (E rounds 8-12), rk5 (E rounds 13-15 +
//! unwhitening). 34 round entries. Decryption is out of scope, as for
//! every Primitive in this module.

use super::round;
use crate::cryptanalysis::sbox::Sbox;
use crate::cryptanalysis::sym_ir::{
    ArxOp, Codec, FeedForward, KeySchedule, Kind, Layer, Primitive, SboxId,
};
use crate::symmetric::mars::SBOX;

/// S-box ids: LO = `SBOX[0..256]` (8→32), HI = `SBOX[256..512]`
/// (8→32), FULL = the whole table (9→32).
mod sb {
    use crate::cryptanalysis::sym_ir::SboxId;
    pub const LO: SboxId = SboxId(0);
    pub const HI: SboxId = SboxId(1);
    pub const FULL: SboxId = SboxId(2);
}

/// Key-schedule register indices (word_bits = 32).
mod k {
    pub const T: usize = 0; // t[0..15] at regs 0-14
    pub const T1: usize = 15; // linear-stir accumulator 1 / S-box-stir chain
    pub const T2: usize = 16; // linear-stir accumulator 2
    pub const SB: usize = 17; // S-box stir output scratch
    pub const C7F: usize = 18; // 0x7fffffff
    pub const CFFFC: usize = 19; // 0xffff_fffc
    pub const CONES: usize = 20; // 0xffffffff (the negation multiplier)
    pub const ONE: usize = 21; // 1
    pub const B0: usize = 22; // B_TAB[0] = SBOX[265]
    pub const B1: usize = 23; // B_TAB[1] = SBOX[266]
    pub const B2: usize = 24; // B_TAB[2] = SBOX[267]
    pub const B3: usize = 25; // B_TAB[3] = SBOX[268]
                              // fix_mult_key scratch.
    pub const W: usize = 26;
    pub const MM: usize = 27;
    pub const N1: usize = 28;
    pub const N2: usize = 29;
    pub const N3: usize = 30;
    pub const N4: usize = 31;
    pub const N5: usize = 32;
    pub const SEL: usize = 33;
    pub const WIN: usize = 34; // window words 0-9 (regs 34-43, bits 1088..1408)
    pub const THREE: usize = 44; // the constant 3 (for `raw | 3`)
    pub const STATE_BITS: usize = 45 * 32;
    /// The round-key pick order within each iteration.
    pub const PICK: [usize; 10] = [0, 4, 8, 12, 1, 5, 9, 13, 2, 6];
}

/// Cipher register indices (word_bits = 32).
mod c {
    pub const A: usize = 0;
    pub const B: usize = 1;
    pub const C: usize = 2;
    pub const D: usize = 3;
    pub const K1: usize = 4; // key[i] load (zeroed-scratch idiom)
    pub const K2: usize = 5; // key[i+1] load
    pub const M: usize = 6; // f_ktr: m
    pub const L: usize = 7; // f_ktr: l
    pub const R0: usize = 8; // f_ktr: r0
    pub const R1: usize = 9; // f_ktr: r1
    pub const R2: usize = 10; // f_ktr: r2
    pub const T: usize = 11; // general temp / negation
    pub const SB0: usize = 12; // mixing S-box output scratch (four,
    pub const SB1: usize = 13; // one per lookup — the Arx layer reads
    pub const SB2: usize = 14; // all four after the lookups)
    pub const SB3: usize = 15;
    pub const ONES: usize = 16; // 0xffffffff (initialized in round 1)
    pub const STATE_BITS: usize = 17 * 32;
}

/// One Arx layer (word_bits = 32).
fn arx(ops: Vec<ArxOp>) -> Layer {
    Layer::Arx { word_bits: 32, ops }
}

/// One SboxLookup layer.
fn lookup(sbox: SboxId, in_offset: usize, out_offset: usize) -> Layer {
    Layer::SboxLookup {
        sbox,
        in_offset: in_offset * 32,
        out_offset: out_offset * 32,
    }
}

/// The branchless `fix_mult_key(raw, prev)`: `w = raw | 3`; the run
/// detector collapses runs of ≥ 10 equal bits to their bottom; the
/// mask expansion re-blooms each run bottom into 8 bits; the masked
/// `B_TAB[(raw & 3)] rotate_left(prev & 31)` clears them. The
/// reference's `if mm == 0 { return w; }` early return is redundant —
/// with `mm = 0` the post-branch code computes `w ^ (… & 0) = w`.
fn fix_mult_key(raw: usize, prev: usize) -> Vec<ArxOp> {
    let mut ops = vec![
        // w = raw | 3 — bitwise OR, not addition (the carry differs):
        // a | b = a ⊕ b ⊕ (a & b) with the constant-3 register.
        ArxOp::Copy {
            dst: k::W,
            src: raw,
        },
        ArxOp::XorConst {
            dst: k::W,
            value: 3,
        },
        ArxOp::Copy {
            dst: k::N1,
            src: raw,
        },
        ArxOp::And {
            dst: k::N1,
            a: k::N1,
            b: k::THREE,
        },
        ArxOp::Xor {
            dst: k::W,
            a: k::W,
            b: k::N1,
        },
        // mm = (!w ^ (w >> 1)) & 0x7fffffff
        ArxOp::Copy {
            dst: k::N1,
            src: k::W,
        },
        ArxOp::XorConst {
            dst: k::N1,
            value: 0xffff_ffff,
        },
        ArxOp::Shr {
            dst: k::N2,
            src: k::W,
            k: 1,
        },
        ArxOp::Xor {
            dst: k::N1,
            a: k::N1,
            b: k::N2,
        },
        ArxOp::And {
            dst: k::MM,
            a: k::N1,
            b: k::C7F,
        },
        // mm &= (mm >> 1) & (mm >> 2)
        ArxOp::Shr {
            dst: k::N2,
            src: k::MM,
            k: 1,
        },
        ArxOp::Shr {
            dst: k::N3,
            src: k::MM,
            k: 2,
        },
        ArxOp::And {
            dst: k::N2,
            a: k::N2,
            b: k::N3,
        },
        ArxOp::And {
            dst: k::MM,
            a: k::MM,
            b: k::N2,
        },
        // mm &= (mm >> 3) & (mm >> 6)
        ArxOp::Shr {
            dst: k::N2,
            src: k::MM,
            k: 3,
        },
        ArxOp::Shr {
            dst: k::N3,
            src: k::MM,
            k: 6,
        },
        ArxOp::And {
            dst: k::N2,
            a: k::N2,
            b: k::N3,
        },
        ArxOp::And {
            dst: k::MM,
            a: k::MM,
            b: k::N2,
        },
        // mm <<= 1 (mod 2^32 drops bit 31)
        ArxOp::Add {
            dst: k::MM,
            a: k::MM,
            b: k::MM,
        },
        // mm |= mm << 1
        ArxOp::Add {
            dst: k::N2,
            a: k::MM,
            b: k::MM,
        },
        ArxOp::Xor {
            dst: k::N3,
            a: k::MM,
            b: k::N2,
        },
        ArxOp::And {
            dst: k::N4,
            a: k::MM,
            b: k::N2,
        },
        ArxOp::Xor {
            dst: k::N3,
            a: k::N3,
            b: k::N4,
        },
        ArxOp::Copy {
            dst: k::MM,
            src: k::N3,
        },
        // mm |= mm << 2
        ArxOp::Add {
            dst: k::N2,
            a: k::MM,
            b: k::MM,
        },
        ArxOp::Add {
            dst: k::N2,
            a: k::N2,
            b: k::N2,
        },
        ArxOp::Xor {
            dst: k::N3,
            a: k::MM,
            b: k::N2,
        },
        ArxOp::And {
            dst: k::N4,
            a: k::MM,
            b: k::N2,
        },
        ArxOp::Xor {
            dst: k::N3,
            a: k::N3,
            b: k::N4,
        },
        ArxOp::Copy {
            dst: k::MM,
            src: k::N3,
        },
        // mm |= mm << 4
        ArxOp::Add {
            dst: k::N2,
            a: k::MM,
            b: k::MM,
        },
        ArxOp::Add {
            dst: k::N2,
            a: k::N2,
            b: k::N2,
        },
        ArxOp::Add {
            dst: k::N2,
            a: k::N2,
            b: k::N2,
        },
        ArxOp::Add {
            dst: k::N2,
            a: k::N2,
            b: k::N2,
        },
        ArxOp::Xor {
            dst: k::N3,
            a: k::MM,
            b: k::N2,
        },
        ArxOp::And {
            dst: k::N4,
            a: k::MM,
            b: k::N2,
        },
        ArxOp::Xor {
            dst: k::N3,
            a: k::N3,
            b: k::N4,
        },
        ArxOp::Copy {
            dst: k::MM,
            src: k::N3,
        },
        // mm &= 0xffff_fffc
        ArxOp::And {
            dst: k::MM,
            a: k::MM,
            b: k::CFFFC,
        },
    ];
    // B_TAB[(raw & 3)]: the two index-bit masks (0−x via Mul by
    // all-ones), then the two-level mux — index = bit0 + 2·bit1, so
    // the inner pairs select by bit0 ((B0,B1) and (B2,B3)) and the
    // outer by bit1 (disjoint masks, so XOR = OR).
    ops.extend(vec![
        ArxOp::Copy {
            dst: k::N1,
            src: raw,
        },
        ArxOp::And {
            dst: k::N1,
            a: k::N1,
            b: k::ONE,
        },
        ArxOp::Mul {
            dst: k::N1,
            a: k::CONES,
            b: k::N1,
        },
        ArxOp::Shr {
            dst: k::N2,
            src: raw,
            k: 1,
        },
        ArxOp::And {
            dst: k::N2,
            a: k::N2,
            b: k::ONE,
        },
        ArxOp::Mul {
            dst: k::N2,
            a: k::CONES,
            b: k::N2,
        },
        // g0 = B0 or B1 (by bit0)
        ArxOp::Xor {
            dst: k::N3,
            a: k::N1,
            b: k::CONES,
        },
        ArxOp::And {
            dst: k::N3,
            a: k::B0,
            b: k::N3,
        },
        ArxOp::And {
            dst: k::N4,
            a: k::B1,
            b: k::N1,
        },
        ArxOp::Xor {
            dst: k::N3,
            a: k::N3,
            b: k::N4,
        },
        // g1 = B2 or B3 (by bit0)
        ArxOp::Xor {
            dst: k::N4,
            a: k::N1,
            b: k::CONES,
        },
        ArxOp::And {
            dst: k::N4,
            a: k::B2,
            b: k::N4,
        },
        ArxOp::And {
            dst: k::N5,
            a: k::B3,
            b: k::N1,
        },
        ArxOp::Xor {
            dst: k::N4,
            a: k::N4,
            b: k::N5,
        },
        // sel = g0 or g1 (by bit1)
        ArxOp::Xor {
            dst: k::N5,
            a: k::N2,
            b: k::CONES,
        },
        ArxOp::And {
            dst: k::N5,
            a: k::N3,
            b: k::N5,
        },
        ArxOp::And {
            dst: k::N2,
            a: k::N4,
            b: k::N2,
        },
        ArxOp::Xor {
            dst: k::N5,
            a: k::N5,
            b: k::N2,
        },
        // w ^= B_TAB[…] rotate_left(prev & 31) & mm
        ArxOp::Copy {
            dst: k::SEL,
            src: k::N5,
        },
        ArxOp::RotlReg {
            dst: k::SEL,
            src: k::SEL,
            amt: prev,
        },
        ArxOp::And {
            dst: k::SEL,
            a: k::SEL,
            b: k::MM,
        },
        ArxOp::Xor {
            dst: k::W,
            a: k::W,
            b: k::SEL,
        },
    ]);
    ops
}

/// MARS-32/32/128 (128-bit block, 128-bit key, 32 rounds) as a
/// [`Primitive`].
pub fn mars() -> Primitive {
    // ── key schedule ────────────────────────────────────────────────
    let mut steps: Vec<Vec<Layer>> = Vec::with_capacity(5);
    // Step 0: t[4] = m = 4 (the 16-byte key loads as t[0..4]); the
    // constant registers.
    steps.push(vec![arx(vec![
        ArxOp::AddConst {
            dst: k::T + 4,
            value: 4,
        },
        ArxOp::AddConst {
            dst: k::C7F,
            value: 0x7fff_ffff,
        },
        ArxOp::AddConst {
            dst: k::CFFFC,
            value: 0xffff_fffc,
        },
        ArxOp::AddConst {
            dst: k::CONES,
            value: 0xffff_ffff,
        },
        ArxOp::AddConst {
            dst: k::ONE,
            value: 1,
        },
        ArxOp::AddConst {
            dst: k::THREE,
            value: 3,
        },
        ArxOp::AddConst {
            dst: k::B0,
            value: SBOX[265] as u64,
        },
        ArxOp::AddConst {
            dst: k::B1,
            value: SBOX[266] as u64,
        },
        ArxOp::AddConst {
            dst: k::B2,
            value: SBOX[267] as u64,
        },
        ArxOp::AddConst {
            dst: k::B3,
            value: SBOX[268] as u64,
        },
    ])]);
    // Steps 1-4: the four iteration mega-steps.
    for it in 0..4usize {
        let mut layers: Vec<Layer> = Vec::with_capacity(135);
        // ── Linear stir: 15 steps over two accumulators.
        let mut stir: Vec<ArxOp> = vec![
            ArxOp::Copy {
                dst: k::T1,
                src: k::T + 13,
            },
            ArxOp::Copy {
                dst: k::T2,
                src: k::T + 14,
            },
        ];
        for jx in 0..15usize {
            let acc = if jx % 2 == 0 { k::T1 } else { k::T2 };
            let nbr = k::T + (jx + 8) % 15;
            stir.push(ArxOp::Xor {
                dst: acc,
                a: acc,
                b: nbr,
            });
            stir.push(ArxOp::Rotl {
                dst: acc,
                src: acc,
                k: 3,
            });
            stir.push(ArxOp::XorConst {
                dst: acc,
                value: (it + 4 * jx) as u64,
            });
            stir.push(ArxOp::Xor {
                dst: k::T + jx,
                a: k::T + jx,
                b: acc,
            });
            stir.push(ArxOp::Copy {
                dst: acc,
                src: k::T + jx,
            });
        }
        layers.push(arx(stir));
        // ── S-box stir: 4 passes over all 15 slots,
        // t[j] = rotl(t[j] + SBOX[t1 & 511], 9); t1 = new.
        layers.push(arx(vec![ArxOp::Copy {
            dst: k::T1,
            src: k::T + 14,
        }]));
        for _ in 0..4u32 {
            for jx in 0..15usize {
                layers.push(lookup(sb::FULL, k::T1, k::SB));
                layers.push(arx(vec![
                    ArxOp::Add {
                        dst: k::T + jx,
                        a: k::T + jx,
                        b: k::SB,
                    },
                    ArxOp::Rotl {
                        dst: k::T + jx,
                        src: k::T + jx,
                        k: 9,
                    },
                    ArxOp::Copy {
                        dst: k::T1,
                        src: k::T + jx,
                    },
                ]));
            }
        }
        // ── The 10-slot round-key pick + the branchless
        // fix_mult_key on the group's odd indices.
        let mut pick: Vec<ArxOp> = (0..10)
            .map(|p| ArxOp::Copy {
                dst: k::WIN + p,
                src: k::T + k::PICK[p],
            })
            .collect();
        // The odd l_key indices in 5..37 within group `it`:
        // 10·it + p odd, 5 ≤ 10·it + p < 37. The fix lands in the W
        // scratch — copy it back into the window word.
        for p in 0..10usize {
            let q = 10 * it + p;
            if (5..37).contains(&q) && q % 2 == 1 {
                pick.extend(fix_mult_key(k::WIN + p, k::WIN + (p - 1)));
                pick.push(ArxOp::Copy {
                    dst: k::WIN + p,
                    src: k::W,
                });
            }
        }
        layers.push(arx(pick));
        steps.push(layers);
    }

    // ── cipher rounds ───────────────────────────────────────────────
    let mut rounds: Vec<_> = Vec::with_capacity(34);
    // Round 1: the whitening (group 0 = rk2, words 0-3) + the
    // all-ones register for the negations.
    rounds.push(round(vec![arx(vec![
        ArxOp::XorConst {
            dst: c::ONES,
            value: 0xffff_ffff,
        },
        ArxOp::AddKey {
            dst: c::A,
            round_key: 2,
            word: 0,
        },
        ArxOp::AddKey {
            dst: c::B,
            round_key: 2,
            word: 1,
        },
        ArxOp::AddKey {
            dst: c::C,
            round_key: 2,
            word: 2,
        },
        ArxOp::AddKey {
            dst: c::D,
            round_key: 2,
            word: 3,
        },
    ])]));

    // Rounds 2-9: the forward mixing (8 rounds). The a-role rotates
    // left with the round; the feedback `A += D` / `B += C` (the
    // reference's actual registers) in rounds 0,1,4,5.
    for i in 0..8usize {
        let (ar, br, cr, dr) = (
            c::A + i % 4,
            c::A + (i + 1) % 4,
            c::A + (i + 2) % 4,
            c::A + (i + 3) % 4,
        );
        // The four lookups read the OLD a-bytes: b0 (LO → b), b1
        // (HI → b), b2 (LO → c), b3 (HI → d) — the in-offsets are
        // byte offsets of the a-role's register; each lookup lands in
        // its own scratch (the Arx layer reads all four after).
        let mut layers = vec![
            Layer::SboxLookup {
                sbox: sb::LO,
                in_offset: ar * 32,
                out_offset: c::SB0 * 32,
            },
            Layer::SboxLookup {
                sbox: sb::HI,
                in_offset: ar * 32 + 8,
                out_offset: c::SB1 * 32,
            },
            Layer::SboxLookup {
                sbox: sb::LO,
                in_offset: ar * 32 + 16,
                out_offset: c::SB2 * 32,
            },
            Layer::SboxLookup {
                sbox: sb::HI,
                in_offset: ar * 32 + 24,
                out_offset: c::SB3 * 32,
            },
        ];
        let mut ops = vec![
            ArxOp::Xor {
                dst: br,
                a: br,
                b: c::SB0,
            },
            ArxOp::Add {
                dst: br,
                a: br,
                b: c::SB1,
            },
            ArxOp::Add {
                dst: cr,
                a: cr,
                b: c::SB2,
            },
            ArxOp::Xor {
                dst: dr,
                a: dr,
                b: c::SB3,
            },
            ArxOp::Rotl {
                dst: ar,
                src: ar,
                k: 8,
            },
        ];
        // The feedback steps (the reference's actual registers:
        // rounds 0, 4: A += D; rounds 1, 5: B += C).
        if i % 4 == 0 {
            ops.push(ArxOp::Add {
                dst: c::A,
                a: c::A,
                b: c::D,
            });
        } else if i % 4 == 1 {
            ops.push(ArxOp::Add {
                dst: c::B,
                a: c::B,
                b: c::C,
            });
        }
        layers.push(arx(ops));
        rounds.push(round(layers));
    }

    // Rounds 10-25: the keyed core (16 rounds). The forward half
    // rotates (A,B,C,D) left; the backward half rotates (A,D,C,B)
    // right (the c↔d mirror).
    for r in 0..16usize {
        let (i, roles): (usize, [usize; 4]) = if r < 8 {
            let s = r % 4;
            (
                4 + 2 * r,
                [
                    c::A + s % 4,
                    c::A + (s + 1) % 4,
                    c::A + (s + 2) % 4,
                    c::A + (s + 3) % 4,
                ],
            )
        } else {
            let s = (r - 8) % 4;
            let bwd = [c::A, c::D, c::C, c::B];
            // rotate_right by s: element j of the result = bwd[(j - s) mod 4]
            (
                20 + 2 * (r - 8),
                [
                    bwd[(4 - s) % 4],
                    bwd[(5 - s) % 4],
                    bwd[(6 - s) % 4],
                    bwd[(7 - s) % 4],
                ],
            )
        };
        let [ar, br, cr, dr] = roles;
        let rk = i / 10 + 2; // group i/10 → rk_{group+2}
        let w1 = i % 10;
        let w2 = (i + 1) % 10;
        rounds.push(round(vec![
            // The key loads, m = a + key[i], a <<< 13, r0 = a *
            // key[i+1], r1 = r0 <<< 5.
            arx(vec![
                // K1 = key[i], K2 = key[i+1] (zeroed-scratch idiom).
                ArxOp::Xor {
                    dst: c::K1,
                    a: c::K1,
                    b: c::K1,
                },
                ArxOp::AddKey {
                    dst: c::K1,
                    round_key: rk,
                    word: w1,
                },
                ArxOp::Xor {
                    dst: c::K2,
                    a: c::K2,
                    b: c::K2,
                },
                ArxOp::AddKey {
                    dst: c::K2,
                    round_key: rk,
                    word: w2,
                },
                ArxOp::Add {
                    dst: c::M,
                    a: ar,
                    b: c::K1,
                },
                ArxOp::Rotl {
                    dst: ar,
                    src: ar,
                    k: 13,
                },
                ArxOp::Mul {
                    dst: c::R0,
                    a: ar,
                    b: c::K2,
                },
                ArxOp::Rotl {
                    dst: c::R1,
                    src: c::R0,
                    k: 5,
                },
            ]),
            // l = SBOX[m & 0x1ff] (the 9-bit index = the low 9 bits
            // of m) — between the m-write and the first l-read.
            Layer::SboxLookup {
                sbox: sb::FULL,
                in_offset: c::M * 32,
                out_offset: c::L * 32,
            },
            // c += m <<< (r1 & 31); l ^= r1; r2 = r1 <<< 5; l ^= r2;
            // d ^= r2; b += l <<< (r2 & 31).
            arx(vec![
                ArxOp::RotlReg {
                    dst: c::T,
                    src: c::M,
                    amt: c::R1,
                },
                ArxOp::Add {
                    dst: cr,
                    a: cr,
                    b: c::T,
                },
                ArxOp::Xor {
                    dst: c::L,
                    a: c::L,
                    b: c::R1,
                },
                ArxOp::Rotl {
                    dst: c::R2,
                    src: c::R1,
                    k: 5,
                },
                ArxOp::Xor {
                    dst: c::L,
                    a: c::L,
                    b: c::R2,
                },
                ArxOp::Xor {
                    dst: dr,
                    a: dr,
                    b: c::R2,
                },
                ArxOp::RotlReg {
                    dst: c::T,
                    src: c::L,
                    amt: c::R2,
                },
                ArxOp::Add {
                    dst: br,
                    a: br,
                    b: c::T,
                },
            ]),
        ]));
    }

    // Rounds 26-33: the backwards mixing (8 rounds). The feedback
    // `c -= b` / `d -= a` after rounds 1, 2, 5, 6 (the negation via
    // Mul by all-ones).
    for i in 0..8usize {
        let (ar, br, cr, dr) = (
            c::A + i % 4,
            c::A + (i + 1) % 4,
            c::A + (i + 2) % 4,
            c::A + (i + 3) % 4,
        );
        let layers = vec![
            // The four lookups read the OLD a-bytes: b0 (HI → b),
            // b3 (LO → c), b2 (HI → d), b1 (LO → d, after a <<< 24) —
            // each into its own scratch.
            Layer::SboxLookup {
                sbox: sb::HI,
                in_offset: ar * 32,
                out_offset: c::SB0 * 32,
            },
            Layer::SboxLookup {
                sbox: sb::LO,
                in_offset: ar * 32 + 24,
                out_offset: c::SB1 * 32,
            },
            Layer::SboxLookup {
                sbox: sb::HI,
                in_offset: ar * 32 + 16,
                out_offset: c::SB2 * 32,
            },
            Layer::SboxLookup {
                sbox: sb::LO,
                in_offset: ar * 32 + 8,
                out_offset: c::SB3 * 32,
            },
            arx({
                let mut ops = vec![
                    // b ^= HI[b0]
                    ArxOp::Xor {
                        dst: br,
                        a: br,
                        b: c::SB0,
                    },
                    // c -= LO[b3]
                    ArxOp::Mul {
                        dst: c::T,
                        a: c::ONES,
                        b: c::SB1,
                    },
                    ArxOp::Add {
                        dst: cr,
                        a: cr,
                        b: c::T,
                    },
                    // d -= HI[b2]
                    ArxOp::Mul {
                        dst: c::T,
                        a: c::ONES,
                        b: c::SB2,
                    },
                    ArxOp::Add {
                        dst: dr,
                        a: dr,
                        b: c::T,
                    },
                    // d ^= LO[b1]
                    ArxOp::Xor {
                        dst: dr,
                        a: dr,
                        b: c::SB3,
                    },
                    // a = a <<< 24
                    ArxOp::Rotl {
                        dst: ar,
                        src: ar,
                        k: 24,
                    },
                ];
                // The feedback (the reference's actual registers:
                // rounds 1, 5: C -= B; rounds 2, 6: D -= A).
                if i % 4 == 1 {
                    ops.push(ArxOp::Mul {
                        dst: c::T,
                        a: c::ONES,
                        b: c::B,
                    });
                    ops.push(ArxOp::Add {
                        dst: c::C,
                        a: c::C,
                        b: c::T,
                    });
                } else if i % 4 == 2 {
                    ops.push(ArxOp::Mul {
                        dst: c::T,
                        a: c::ONES,
                        b: c::A,
                    });
                    ops.push(ArxOp::Add {
                        dst: c::D,
                        a: c::D,
                        b: c::T,
                    });
                }
                ops
            }),
        ];
        rounds.push(round(layers));
    }

    // Round 34: the unwhitening (A -= K[36], B -= K[37], C -= K[38],
    // D -= K[39] — group 3 = rk5, words 6-9).
    let mut unwhiten: Vec<ArxOp> = Vec::with_capacity(16);
    for (idx, (reg, word)) in [(c::A, 6usize), (c::B, 7), (c::C, 8), (c::D, 9)]
        .into_iter()
        .enumerate()
    {
        let _ = idx;
        unwhiten.push(ArxOp::Xor {
            dst: c::K1,
            a: c::K1,
            b: c::K1,
        });
        unwhiten.push(ArxOp::AddKey {
            dst: c::K1,
            round_key: 5,
            word,
        });
        unwhiten.push(ArxOp::Mul {
            dst: c::T,
            a: c::ONES,
            b: c::K1,
        });
        unwhiten.push(ArxOp::Add {
            dst: reg,
            a: reg,
            b: c::T,
        });
    }
    rounds.push(round(vec![arx(unwhiten)]));

    Primitive {
        name: "MARS-32/32/128".into(),
        block_bits: 128,
        key_bits: 128,
        scratch_bits: c::STATE_BITS - 128,
        block_codec: Codec::little(32),
        key_codec: Codec::little(32),
        sboxes: vec![
            Sbox::new(8, 32, SBOX[0..256].to_vec()).expect("LO S-box"),
            Sbox::new(8, 32, SBOX[256..512].to_vec()).expect("HI S-box"),
            Sbox::new(9, 32, SBOX.to_vec()).expect("FULL S-box"),
        ],
        rounds,
        key_schedule: KeySchedule::Nonlinear {
            state_bits: k::STATE_BITS,
            steps,
            extract_offset: k::WIN * 32,
            round_key_bits: 320,
        },
        feed_forward: FeedForward::None,
        kind: Kind::Spn,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::cryptanalysis::sym_ir::primitives::testutil::{h, rand_vec, rng, RANDOM_PAIRS};
    use crate::cryptanalysis::sym_ir::{eval, expand_key_count};
    use crate::symmetric::mars::{expand_key, Mars};

    /// The two 128-bit vectors documented in `symmetric/mars.rs`
    /// (IBM `ecb_tbl.txt` convention).
    #[test]
    fn mars_known_vectors() {
        let p = mars();
        p.validate().expect("primitive validates");
        // Zero key, zero plaintext.
        assert_eq!(
            eval(&p, &h(&"0".repeat(32)), &h(&"0".repeat(32))),
            h("dcc07b8dfb0738d6e30a22dfcf27e886"),
            "MARS-128 zero KAT"
        );
        // Structured: key 00..0f, pt 10..1f.
        let key: Vec<u8> = (0..16u8).collect();
        let pt: Vec<u8> = (0x10..0x20u8).collect();
        assert_eq!(
            eval(&p, &key, &pt),
            h("3f60ae8146985265cf8a7e26c9143c0a"),
            "MARS-128 structured KAT"
        );
    }

    /// The subkey KAT: the expanded round keys must equal the
    /// reference's 40-word expansion regrouped ten per round key
    /// (rk0/rk1 dummies, `rk_{j+2}` = group `j`).
    #[test]
    fn mars_subkeys_match_reference_schedule() {
        let p = mars();
        let key: Vec<u8> = (0..16u8).collect();
        let want_all = expand_key(&key[..]);
        let rks = expand_key_count(&p, &key, 6);
        assert_eq!(rks.len(), 6, "2 dummies + 4 groups");
        for dummy in 0..2 {
            assert!(rks[dummy].iter().all(|&w| w == 0), "rk{dummy} dummy");
        }
        for it in 0..4usize {
            let mut want = [0u64; 5]; // 320 bits = 5 u64 words
            for pos in 0..10usize {
                let v = want_all[10 * it + pos] as u64;
                want[pos / 2] |= v << (32 * (pos % 2));
            }
            assert_eq!(rks[2 + it], want, "group {it}");
        }
    }

    /// Fidelity gate: `RANDOM_PAIRS` seeded random (16-byte key,
    /// block) pairs against the reference implementation.
    #[test]
    fn mars_matches_reference_on_random_pairs() {
        let p = mars();
        let mut r = rng(0x4d4a);
        for i in 0..RANDOM_PAIRS {
            let key = rand_vec(&mut r, 16);
            let pt = rand_vec(&mut r, 16);
            let k16: &[u8; 16] = key[0..16].try_into().unwrap();
            let mut block = [0u8; 16];
            block.copy_from_slice(&pt);
            Mars::new(k16).unwrap().encrypt_block(&mut block);
            let got = eval(&p, &key, &pt);
            assert_eq!(got, block, "reference mismatch on pair {i}");
        }
    }

    /// Deterministic spot checks beyond the random loop (fixed keys).
    #[test]
    fn mars_matches_reference_on_fixed_keys() {
        let p = mars();
        for key_hex in [
            "0".repeat(32),
            "f".repeat(32),
            "000102030405060708090a0b0c0d0e0f".to_string(),
        ] {
            let key = h(&key_hex);
            for pt_hex in ["0".repeat(32), "f".repeat(32)] {
                let pt = h(&pt_hex);
                let k16: &[u8; 16] = key[0..16].try_into().unwrap();
                let mut block = [0u8; 16];
                block.copy_from_slice(&pt);
                Mars::new(k16).unwrap().encrypt_block(&mut block);
                assert_eq!(eval(&p, &key, &pt), block, "pt {pt_hex}");
            }
        }
    }

    /// Structure and registry integration: the registered name resolves,
    /// the metadata matches, and the registry default key encrypts
    /// exactly like the reference implementation.
    #[test]
    fn mars_registry_entry_works() {
        use crate::cryptanalysis::cipher_registry::{primitive_by_name, RegisteredCipher};
        let p = mars();
        assert_eq!(p.name, "MARS-32/32/128");
        assert_eq!(p.block_bytes(), 16);
        assert_eq!(p.key_bytes(), 16);
        assert_eq!(p.num_rounds(), 34, "whitening + 8 + 16 + 8 + unwhitening");
        assert_eq!(p.sboxes.len(), 3, "LO/HI/FULL tables");

        let (rp, key) = primitive_by_name("mars").expect("mars registered");
        assert_eq!(rp.name, "MARS-32/32/128");
        let rc = RegisteredCipher::from_name("mars").expect("from_name");
        let pt = h("00112233445566778899aabbccddeeff");
        let k16: &[u8; 16] = key[0..16].try_into().unwrap();
        let mut block = [0u8; 16];
        block.copy_from_slice(&pt);
        Mars::new(k16).unwrap().encrypt_block(&mut block);
        assert_eq!(
            rc.encrypt(&pt),
            block,
            "registry default key matches reference"
        );
    }
}

#[cfg(test)]
mod fix_sweep_tests {
    use super::*;
    use crate::cryptanalysis::sym_ir::eval;

    /// Test-local copy of the reference `fix_mult_key`.
    fn ref_fix(raw: u32, prev: u32) -> u32 {
        let b_tab = [SBOX[265], SBOX[266], SBOX[267], SBOX[268]];
        let mut w = raw | 3;
        let mut mm = (!w ^ (w >> 1)) & 0x7fff_ffff;
        mm &= (mm >> 1) & (mm >> 2);
        mm &= (mm >> 3) & (mm >> 6);
        if mm == 0 {
            return w;
        }
        mm <<= 1;
        mm |= mm << 1;
        mm |= mm << 2;
        mm |= mm << 4;
        mm &= 0xffff_fffc;
        w ^= b_tab[(raw & 3) as usize].rotate_left(prev & 31) & mm;
        w
    }

    /// A primitive that runs `fix_mult_key(raw, prev)` with raw/prev
    /// loaded from the block words, the constant registers
    /// initialized in-round, and the result copied back to word 0.
    pub(super) fn fix_debug_primitive() -> Primitive {
        let mut ops: Vec<ArxOp> = vec![
            ArxOp::AddConst {
                dst: k::C7F,
                value: 0x7fff_ffff,
            },
            ArxOp::AddConst {
                dst: k::CFFFC,
                value: 0xffff_fffc,
            },
            ArxOp::AddConst {
                dst: k::CONES,
                value: 0xffff_ffff,
            },
            ArxOp::AddConst {
                dst: k::ONE,
                value: 1,
            },
            ArxOp::AddConst {
                dst: k::THREE,
                value: 3,
            },
            ArxOp::AddConst {
                dst: k::B0,
                value: SBOX[265] as u64,
            },
            ArxOp::AddConst {
                dst: k::B1,
                value: SBOX[266] as u64,
            },
            ArxOp::AddConst {
                dst: k::B2,
                value: SBOX[267] as u64,
            },
            ArxOp::AddConst {
                dst: k::B3,
                value: SBOX[268] as u64,
            },
        ];
        ops.extend(fix_mult_key(0, 1));
        ops.push(ArxOp::Copy { dst: 0, src: k::W });
        // Debug dumps: MM and the pre-rotation select into the free
        // block words 2-3.
        ops.push(ArxOp::Copy { dst: 2, src: k::MM });
        ops.push(ArxOp::Copy { dst: 3, src: k::N5 });
        Primitive {
            name: "FIX-DEBUG".into(),
            block_bits: 128,
            key_bits: 0,
            scratch_bits: 45 * 32 - 128,
            block_codec: Codec::little(32),
            key_codec: Codec::little(32),
            sboxes: vec![],
            rounds: vec![round(vec![arx(ops)])],
            key_schedule: KeySchedule::Independent {
                round_keys: 0,
                round_key_bits: 0,
            },
            feed_forward: FeedForward::None,
            kind: Kind::Permutation,
        }
    }

    /// Detector-only variant: runs just the run detector and dumps MM.
    #[allow(dead_code)]
    fn detector_debug_primitive() -> Primitive {
        let ops = vec![
            ArxOp::AddConst {
                dst: k::C7F,
                value: 0x7fff_ffff,
            },
            ArxOp::AddConst {
                dst: k::THREE,
                value: 3,
            },
            ArxOp::Copy { dst: k::W, src: 0 },
            ArxOp::XorConst {
                dst: k::W,
                value: 3,
            },
            ArxOp::Copy { dst: k::N1, src: 0 },
            ArxOp::And {
                dst: k::N1,
                a: k::N1,
                b: k::THREE,
            },
            ArxOp::Xor {
                dst: k::W,
                a: k::W,
                b: k::N1,
            },
            ArxOp::Copy {
                dst: k::N1,
                src: k::W,
            },
            ArxOp::XorConst {
                dst: k::N1,
                value: 0xffff_ffff,
            },
            ArxOp::Shr {
                dst: k::N2,
                src: k::W,
                k: 1,
            },
            ArxOp::Xor {
                dst: k::N1,
                a: k::N1,
                b: k::N2,
            },
            ArxOp::And {
                dst: k::MM,
                a: k::N1,
                b: k::C7F,
            },
            ArxOp::Shr {
                dst: k::N2,
                src: k::MM,
                k: 1,
            },
            ArxOp::Shr {
                dst: k::N3,
                src: k::MM,
                k: 2,
            },
            ArxOp::And {
                dst: k::N2,
                a: k::N2,
                b: k::N3,
            },
            ArxOp::And {
                dst: k::MM,
                a: k::MM,
                b: k::N2,
            },
            ArxOp::Shr {
                dst: k::N2,
                src: k::MM,
                k: 3,
            },
            ArxOp::Shr {
                dst: k::N3,
                src: k::MM,
                k: 6,
            },
            ArxOp::And {
                dst: k::N2,
                a: k::N2,
                b: k::N3,
            },
            ArxOp::And {
                dst: k::MM,
                a: k::MM,
                b: k::N2,
            },
            ArxOp::Copy { dst: 2, src: k::MM },
        ];
        Primitive {
            name: "DET-DEBUG".into(),
            block_bits: 128,
            key_bits: 0,
            scratch_bits: 45 * 32 - 128,
            block_codec: Codec::little(32),
            key_codec: Codec::little(32),
            sboxes: vec![],
            rounds: vec![round(vec![arx(ops)])],
            key_schedule: KeySchedule::Independent {
                round_keys: 0,
                round_key_bits: 0,
            },
            feed_forward: FeedForward::None,
            kind: Kind::Permutation,
        }
    }

    /// Sweep `fix_mult_key` over structured + pseudorandom inputs to
    /// find the input class where the IR construction diverges.
    #[test]
    fn fix_mult_key_sweep() {
        let p = fix_debug_primitive();
        // A tiny splitmix-style LCG (test-local, deterministic).
        let mut state = 0x1234_5678_9abc_def0u64;
        let mut next = || {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (state >> 33) as u32
        };
        let mut fails = 0;
        for iter in 0..20000u32 {
            let raw = if iter < 200 {
                // structured edge cases
                [
                    0u32,
                    3,
                    0xffff_fffc,
                    0xffff_ffff,
                    1,
                    2,
                    0x5555_5555,
                    0xaaaa_aaaa,
                    0x0000_0004,
                    0x0000_0007,
                    0x007f_ffff,
                    0x0080_0000,
                ][(iter % 12) as usize]
            } else {
                next()
            };
            let prev = next();
            let mut block = Vec::new();
            block.extend_from_slice(&raw.to_le_bytes());
            block.extend_from_slice(&prev.to_le_bytes());
            block.extend_from_slice(&[0u8; 8]);
            let out = eval(&p, &[], &block);
            let got = u32::from_le_bytes(out[0..4].try_into().unwrap());
            let want = ref_fix(raw, prev);
            if got != want {
                if fails < 3 {
                    let mm_ir = u32::from_le_bytes(out[8..12].try_into().unwrap());
                    let n5_ir = u32::from_le_bytes(out[12..16].try_into().unwrap());
                    println!("COUNTEREXAMPLE raw={raw:#010x} prev={prev:#010x}: got {got:#010x} want {want:#010x}");
                    println!(
                        "  IR MM={mm_ir:#010x} N5={n5_ir:#010x} B_TAB[raw&3]={:#010x}",
                        [SBOX[265], SBOX[266], SBOX[267], SBOX[268]][(raw & 3) as usize]
                    );
                    let w = raw | 3;
                    let mut mm = (!w ^ (w >> 1)) & 0x7fff_ffff;
                    mm &= (mm >> 1) & (mm >> 2);
                    mm &= (mm >> 3) & (mm >> 6);
                    println!("  ref pre-expand mm={mm:#010x}");
                }
                fails += 1;
            }
        }
        println!("sweep fails: {fails}/20000");
        assert_eq!(fails, 0, "fix_mult_key sweep");
    }
}
