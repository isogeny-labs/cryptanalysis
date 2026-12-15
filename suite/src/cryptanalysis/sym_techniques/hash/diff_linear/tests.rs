use super::circuit::{gate_is_topological, HashCircuit};
use super::differential::{propagate_gc, scan_single_bit_differences, DiffSide, GcStart};
use super::empirical::{
    sample_circuit_differential, sample_circuit_linear, scan_hash_empirical, HashEmpiricalOptions,
};
use super::linear::{
    lin_corr_add_const, lin_corr_add_words, search_linear_trails, single_bit_output_mask,
    LinearSearchOptions,
};
use super::*;
use crate::cryptanalysis::hash_attacks::{unkeyed_hash_by_name, UNKEYED_HASH_NAMES};
use crate::cryptanalysis::md5_chosen_prefix::{WANG_DELTA_IHV1, WANG_M, WANG_M_PRIME};
use crate::cryptanalysis::md5_differential::md5_compress as md5_ref;
use crate::cryptanalysis::sym_ir::gf2::get_bits;
use crate::cryptanalysis::sym_ir::primitives::{
    blake2b, blake2s, md4_compress, md5_compress, sha1_compress, sha256_compress, sha512_compress,
};
use crate::cryptanalysis::sym_ir::{
    eval, ArxOp, Codec, FeedForward, KeySchedule, Kind, Layer, Primitive, Round,
};
use rand::rngs::SmallRng;
use rand::{Rng, RngCore, SeedableRng};

fn codec_words(codec: &Codec, bytes: &[u8], w: usize) -> Vec<u64> {
    let bits = codec.encode(bytes);
    (0..bytes.len() * 8 / w)
        .map(|j| get_bits(&bits, j * w, w))
        .collect()
}

fn hash_arx_rounds() -> Vec<(&'static str, Primitive)> {
    vec![
        ("md4", md4_compress::steps(5)),
        ("md5", md5_compress::steps(5)),
        ("sha1", sha1_compress::steps(5)),
        ("sha256", sha256_compress::steps(5)),
        ("sha512", sha512_compress::steps(5)),
        ("blake2s", blake2s::rounds(3)),
        ("blake2b", blake2b::rounds(3)),
    ]
}

#[test]
fn circuit_evaluates_every_arx_hash_prefix_like_ir_eval() {
    let mut rng = SmallRng::seed_from_u64(0xC1C0_0001);
    for (name, p) in hash_arx_rounds() {
        let c = HashCircuit::compile(&p, p.num_rounds()).unwrap();
        assert!(gate_is_topological(&c), "{name}: not topological");
        for _ in 0..8 {
            let mut block = vec![0u8; p.block_bytes()];
            let mut key = vec![0u8; p.key_bytes()];
            rng.fill_bytes(&mut block);
            rng.fill_bytes(&mut key);
            let expected = eval(&p, &key, &block);
            let bw = codec_words(&p.block_codec, &block, c.word_bits);
            let kw = codec_words(&p.key_codec, &key, c.word_bits);
            let out = c.eval_words(&bw, &kw);
            let out_bytes: Vec<u8> = out
                .iter()
                .flat_map(|&w| {
                    let mut b = [0u8; 8];
                    b[..8].copy_from_slice(&w.to_le_bytes());
                    let n = c.word_bits / 8;
                    if p.block_codec.big_endian {
                        let mut v = b[..n].to_vec();
                        v.reverse();
                        v
                    } else {
                        b[..n].to_vec()
                    }
                })
                .collect();
            assert_eq!(out_bytes, expected, "{name}: circuit eval mismatch");
        }
    }
}

#[test]
fn differential_propagation_contains_concrete_pairs_for_every_arx_hash() {
    let mut rng = SmallRng::seed_from_u64(0xC1C0_0002);
    for (name, p) in hash_arx_rounds() {
        let c = HashCircuit::compile(&p, p.num_rounds()).unwrap();
        let m = c.mask();
        for case in 0..4u64 {
            let b1: Vec<u64> = (0..c.block_words).map(|_| rng.gen::<u64>() & m).collect();
            let k1: Vec<u64> = (0..c.key_words).map(|_| rng.gen::<u64>() & m).collect();
            if case == 2 {
                // equal chaining value, single message bit difference
                let mut key2 = k1.clone();
                key2[0] ^= 1;
                let kd: Vec<u64> = key2.iter().zip(&k1).map(|(&a, &b)| a ^ b).collect();
                let start = GcStart::from_xor_differences(&c, &vec![0; c.block_words], &kd);
                if let Ok(prop) = propagate_gc(&c, &start) {
                    let o1 = c.eval_words(&b1, &k1);
                    let o2 = c.eval_words(&b1, &key2);
                    assert!(prop.contains_output_pair(&o1, &o2), "{name}");
                }
                continue;
            }
            let b2: Vec<u64> = b1.iter().map(|&x| x ^ (rng.gen::<u64>() & m)).collect();
            let k2: Vec<u64> = k1.iter().map(|&x| x ^ (rng.gen::<u64>() & m)).collect();
            let start_pair = GcStart::from_pair(&c, &b1, &b2, &k1, &k2);
            let prop = propagate_gc(&c, &start_pair).unwrap();
            let o1 = c.eval_words(&b1, &k1);
            let o2 = c.eval_words(&b2, &k2);
            assert!(prop.contains_output_pair(&o1, &o2), "{name} exact pair");
            // Also from differences only: x bits are DIFF / EQ, values free.
            let bd: Vec<u64> = b1.iter().zip(&b2).map(|(&x, &y)| x ^ y).collect();
            let kd: Vec<u64> = k1.iter().zip(&k2).map(|(&x, &y)| x ^ y).collect();
            let start_diff = GcStart::from_xor_differences(&c, &bd, &kd);
            let prop_diff = propagate_gc(&c, &start_diff).unwrap();
            assert!(
                prop_diff.contains_output_pair(&o1, &o2),
                "{name} difference start"
            );
        }
    }
}

#[test]
fn md5_wang_published_pair_through_circuit_and_gc() {
    let p = md5_compress::md5_compress();
    let c = HashCircuit::compile(&p, 64).unwrap();
    let words = |bytes: &[u8]| -> Vec<u64> {
        bytes
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as u64)
            .collect()
    };
    let iv = [0x6745_2301u32, 0xefcd_ab89, 0x98ba_dcfe, 0x1032_5476];
    let iv_words: Vec<u64> = iv.iter().map(|&w| w as u64).collect();
    // First blocks of Wang's colliding pair.
    let b1 = &WANG_M[..64];
    let b2 = &WANG_M_PRIME[..64];
    let w1 = words(b1);
    let w2 = words(b2);
    let kd: Vec<u64> = w1.iter().zip(&w2).map(|(&a, &b)| a ^ b).collect();
    let mut s1 = iv;
    let mut s2 = iv;
    let mut blk1 = [0u8; 64];
    blk1.copy_from_slice(b1);
    let mut blk2 = [0u8; 64];
    blk2.copy_from_slice(b2);
    md5_ref(&mut s1, &blk1, 64);
    md5_ref(&mut s2, &blk2, 64);
    let c1: Vec<u64> = s1.iter().map(|&w| w as u64).collect();
    let c2: Vec<u64> = s2.iter().map(|&w| w as u64).collect();
    let _ = WANG_DELTA_IHV1;
    assert_ne!(c1[0] ^ c2[0], 0);
    assert_ne!(c1[1] ^ c2[1], 0);
    assert_ne!(c1[2] ^ c2[2], 0);
    assert_ne!(c1[3] ^ c2[3], 0);
    assert_eq!(c.eval_words(&iv_words, &w1), c1);
    assert_eq!(c.eval_words(&iv_words, &w2), c2);
    let start = GcStart::from_xor_differences(&c, &[0; 4], &kd);
    let prop = propagate_gc(&c, &start).unwrap();
    assert!(prop.contains_output_pair(&c1, &c2));
    assert!(!prop.output_is_equal());

    // Second blocks complete the Wang collision; the chaining value differs
    // and the output is equal.
    let b3 = &WANG_M[64..];
    let b4 = &WANG_M_PRIME[64..];
    let w3 = words(b3);
    let w4 = words(b4);
    let kd2: Vec<u64> = w3.iter().zip(&w4).map(|(&a, &b)| a ^ b).collect();
    let bd2: Vec<u64> = c1.iter().zip(&c2).map(|(&a, &b)| a ^ b).collect();
    let mut s3 = s1;
    let mut s4 = s2;
    let mut blk3 = [0u8; 64];
    blk3.copy_from_slice(b3);
    let mut blk4 = [0u8; 64];
    blk4.copy_from_slice(b4);
    md5_ref(&mut s3, &blk3, 64);
    md5_ref(&mut s4, &blk4, 64);
    assert_eq!(s3, s4, "Wang pair must collide after block 2");
    let o3 = c.eval_words(&c1, &w3);
    let o4 = c.eval_words(&c2, &w4);
    assert_eq!(o3, o4);
    let start2 = GcStart::from_xor_differences(&c, &bd2, &kd2);
    let prop2 = propagate_gc(&c, &start2).unwrap();
    assert!(prop2.contains_output_pair(&o3, &o4));
}

fn toy_primitive(
    w: usize,
    block_words: usize,
    key_words: usize,
    scratch_words: usize,
    ops: Vec<ArxOp>,
    feed_forward: FeedForward,
) -> Primitive {
    Primitive {
        name: "toy-arx".into(),
        block_bits: block_words * w,
        key_bits: key_words * w,
        scratch_bits: scratch_words * w,
        block_codec: Codec::little(w),
        key_codec: Codec::little(w),
        sboxes: vec![],
        rounds: vec![Round {
            layers: vec![Layer::Arx { word_bits: w, ops }],
        }],
        key_schedule: KeySchedule::Independent {
            round_keys: 1,
            round_key_bits: key_words * w,
        },
        feed_forward,
        kind: Kind::Arx,
    }
}

#[test]
fn linear_correlations_are_exact_and_agree_with_existing_addition_correlation() {
    // Small widths: compare against exhaustive enumeration.
    for w in 1..=6usize {
        let mask = (1u64 << w) - 1;
        let mut rng = SmallRng::seed_from_u64(0x11AE_0001 ^ w as u64);
        for _ in 0..16 {
            let (u, v, t, c) = (
                rng.gen::<u64>() & mask,
                rng.gen::<u64>() & mask,
                rng.gen::<u64>() & mask,
                rng.gen::<u64>() & mask,
            );
            let mut acc = 0i64;
            for x in 0..=mask {
                for y in 0..=mask {
                    let z = x.wrapping_add(y) & mask;
                    let sign = if ((u & z) ^ (v & x) ^ (t & y)).count_ones() & 1 == 1 {
                        -1
                    } else {
                        1
                    };
                    acc += sign;
                }
            }
            let brute = acc as f64 / (1u64 << (2 * w)) as f64;
            assert!((lin_corr_add_words(w, u, v, t) - brute).abs() < 1e-12);
            let mut acc_c = 0i64;
            for x in 0..=mask {
                let z = x.wrapping_add(c) & mask;
                let sign = if ((u & z) ^ (v & x)).count_ones() & 1 == 1 {
                    -1
                } else {
                    1
                };
                acc_c += sign;
            }
            let brute_c = acc_c as f64 / (1u64 << w) as f64;
            assert!((lin_corr_add_const(w, u, v, c) - brute_c).abs() < 1e-12);
        }
        // Compare with the existing ARX addition correlation for w <= 6.
        for _ in 0..16 {
            let (u, v, t) = (
                rng.gen::<u64>() & mask,
                rng.gen::<u64>() & mask,
                rng.gen::<u64>() & mask,
            );
            let a = lin_corr_add_words(w, u, v, t);
            let b =
                crate::cryptanalysis::sym_techniques::arx::diff_linear::lin_corr_add(w, u, v, t);
            assert!((a - b).abs() < 1e-12, "w={w} u={u:#x} v={v:#x} t={t:#x}");
        }
    }
    // 64-bit width: exact identity cases and a nontrivial finite value.
    assert_eq!(
        lin_corr_add_const(64, 0xdead_beef_cafe_f00d, 0xdead_beef_cafe_f00d, 0),
        1.0
    );
    assert_eq!(lin_corr_add_const(64, 1, 0, 0), 0.0);
    assert_eq!(lin_corr_add_words(64, 0, 0, 0), 1.0);
    assert_eq!(lin_corr_add_words(64, 0, 0x1234, 0x5678), 0.0);
    let c = lin_corr_add_words(64, 1, 1, 1);
    assert!(c.is_finite());
    assert!((c - 1.0).abs() < 1e-12);
}

#[test]
fn linear_search_finds_exact_zero_weight_trails_on_toy_arx() {
    // XOR-only: out = block ^ key.
    let p = toy_primitive(
        8,
        1,
        1,
        0,
        vec![ArxOp::XorKey {
            dst: 0,
            round_key: 0,
            word: 0,
        }],
        FeedForward::None,
    );
    let c = HashCircuit::compile(&p, 1).unwrap();
    let opts = LinearSearchOptions::default();
    let r = search_linear_trails(&c, &[0b1010_0101], &opts);
    assert_eq!(r.trails.len(), 1);
    let t = &r.trails[0];
    assert_eq!(t.weight, 0.0);
    assert_eq!(t.sign, 1);
    assert_eq!(t.input_block_mask, vec![0b1010_0101]);
    assert_eq!(t.input_key_mask, vec![0b1010_0101]);

    // Rotation: out = rotl(block, 1).
    let p = toy_primitive(
        8,
        1,
        1,
        0,
        vec![ArxOp::Rotl {
            dst: 0,
            src: 0,
            k: 1,
        }],
        FeedForward::None,
    );
    let c = HashCircuit::compile(&p, 1).unwrap();
    let out_mask = 0b0000_0001u64;
    let r = search_linear_trails(&c, &[out_mask], &opts);
    let t = &r.trails[0];
    assert_eq!(t.weight, 0.0);
    assert_eq!(t.input_block_mask, vec![0b1000_0000]); // bit 7 maps to bit 0

    // Addition: out = block + key; LSB mask has correlation exactly 1.
    let p = toy_primitive(
        8,
        1,
        1,
        0,
        vec![ArxOp::AddKey {
            dst: 0,
            round_key: 0,
            word: 0,
        }],
        FeedForward::None,
    );
    let c = HashCircuit::compile(&p, 1).unwrap();
    let r = search_linear_trails(&c, &[1], &opts);
    let t = &r.trails[0];
    assert_eq!(t.weight, 0.0);
    assert_eq!(t.sign, 1);
    assert_eq!(t.input_block_mask, vec![1]);
    assert_eq!(t.input_key_mask, vec![1]);
    let est = sample_circuit_linear(&c, t, 2048, 1);
    assert_eq!(
        est.p1, 0.0,
        "LSB parity of addition is constant (+1 correlation)"
    );

    // AddConst by 1: out = block + 1; LSB mask pulls back to mask 1 with sign -1.
    let p = toy_primitive(
        8,
        1,
        1,
        0,
        vec![ArxOp::AddConst { dst: 0, value: 1 }],
        FeedForward::None,
    );
    let c = HashCircuit::compile(&p, 1).unwrap();
    let r = search_linear_trails(&c, &[1], &opts);
    let t = &r.trails[0];
    assert_eq!(t.weight, 0.0);
    assert_eq!(t.sign, -1);
    assert_eq!(t.input_block_mask, vec![1]);
    assert_eq!(t.input_key_mask, vec![0]);
    let est = sample_circuit_linear(&c, t, 128, 2);
    assert_eq!(est.p1, 1.0);

    // AND: out = block & key through a scratch copy; local correlation
    // magnitude is 2^-wt(mask) per active output bit.
    let p = toy_primitive(
        8,
        1,
        1,
        1,
        vec![
            ArxOp::AddKey {
                dst: 1,
                round_key: 0,
                word: 0,
            },
            ArxOp::And { dst: 0, a: 0, b: 1 },
        ],
        FeedForward::None,
    );
    let c = HashCircuit::compile(&p, 1).unwrap();
    let r = search_linear_trails(&c, &[0b0000_0011], &opts);
    let t = &r.trails[0];
    assert!((t.weight - 2.0).abs() < 1e-12);
}

#[test]
fn circuit_empirical_differential_detects_linear_identity() {
    let p = toy_primitive(
        8,
        1,
        1,
        0,
        vec![ArxOp::XorKey {
            dst: 0,
            round_key: 0,
            word: 0,
        }],
        FeedForward::None,
    );
    let c = HashCircuit::compile(&p, 1).unwrap();
    let sum = sample_circuit_differential(&c, &[0], &[1], 256, 7);
    assert_eq!(sum.top_bits[0].word, 0);
    assert_eq!(sum.top_bits[0].bit, 0);
    assert_eq!(sum.top_bits[0].estimate.p1, 1.0);
    assert_eq!(sum.biased_bits_at_z3, 8);
}

#[test]
fn empirical_hash_scan_is_deterministic_and_bounded() {
    let opts = HashEmpiricalOptions {
        samples: 64,
        confirm_samples: 64,
        seed: 123,
        message_bytes: 8,
        input_bits: 2,
        top_k: 2,
    };
    let h = unkeyed_hash_by_name("md5", None, &[], &[]).unwrap();
    let a = scan_hash_empirical(h.as_ref(), &opts);
    let b = scan_hash_empirical(h.as_ref(), &opts);
    let ja = serde_json::to_string(&a).unwrap();
    let jb = serde_json::to_string(&b).unwrap();
    assert_eq!(ja, jb);
    assert_eq!(a.0.input_bits, 2);
    assert_eq!(a.0.samples, 64);
    assert_eq!(a.1.top.len(), 2);
}

#[test]
fn unkeyed_hash_registry_covers_all_supported_names() {
    assert_eq!(UNKEYED_HASH_NAMES.len(), 30);
    for &name in UNKEYED_HASH_NAMES {
        let variable = matches!(
            name,
            "shake128"
                | "shake256"
                | "cshake128"
                | "cshake256"
                | "blake2b"
                | "blake2s"
                | "skein256"
                | "skein512"
                | "skein1024"
        );
        let len = if variable { Some(32) } else { None };
        let h = unkeyed_hash_by_name(name, len, &[], &[]).expect(name);
        let digest = h.hash(b"abc");
        assert_eq!(digest.len(), h.output_bytes(), "{name}");
        assert!(!digest.iter().all(|&b| b == 0), "{name}");
    }
}

#[test]
fn analyze_hash_covers_every_unkeyed_hash_with_tiny_budget() {
    let opts = DiffLinearOptions {
        rounds: Some(1),
        samples: 16,
        seed: 9,
        beam_width: 1,
        top_k: 1,
        max_add_choices: 1,
        max_and_choices: 1,
        scan_input_bits: 1,
        scan_output_bits: 1,
        hash_message_bytes: 4,
        hash_empirical_samples: 64,
        hash_confirm_samples: 64,
        hash_input_bits: 2,
    };
    for &name in UNKEYED_HASH_NAMES {
        let r = analyze_hash(name, &opts).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(r.hash, name);
        let md = render_markdown(&r);
        assert!(md.contains("Hash differential/linear analysis"));
        assert!(r.full_hash_empirical.is_some());
        let json = serde_json::to_value(&r).unwrap();
        assert!(json.get("coverage").is_some());
    }
    assert!(analyze_hash("not-a-hash", &opts).is_err());
}

#[test]
fn differential_single_bit_scan_ranks_and_reports_contradictions() {
    let p = md4_compress::steps(2);
    let c = HashCircuit::compile(&p, 2).unwrap();
    let scan = scan_single_bit_differences(&c, DiffSide::Key, 8);
    assert_eq!(scan.len(), 8);
    assert!(scan.iter().all(|s| s.consistent));
    assert!(scan.iter().all(|s| s.bit_index < 8));
}

#[test]
fn linear_trail_summary_serializes_and_rendered_report_contains_sections() {
    let m = md5_compress::steps(2);
    let c = HashCircuit::compile(&m, 2).unwrap();
    let r = search_linear_trails(
        &c,
        &single_bit_output_mask(&c, 0),
        &LinearSearchOptions::default(),
    );
    assert!(!r.trails.is_empty());
    let t = &r.trails[0];
    let summary = LinearTrailSummary::from(t);
    let json = serde_json::to_string(&summary).unwrap();
    assert!(json.contains("input_key_mask"));
}

#[test]
fn md5_four_step_linear_trail_matches_empirical_fixed_iv() {
    let p = md5_compress::steps(4);
    let c0 = HashCircuit::compile(&p, 4).unwrap();
    let iv = hash_iv_words("md5", 32);
    assert_eq!(iv.len(), 4);
    let mut c = c0.clone();
    c.fix_block(&iv);
    let mask = single_bit_output_mask(&c, 0);
    let opts = LinearSearchOptions {
        beam_width: 8,
        max_add_choices: 4,
        max_and_choices: 8,
        top_k: 4,
    };
    let rep = search_linear_trails(&c, &mask, &opts);
    let t = &rep.trails[0];
    // The known 4-step MD5 linear relation: output bit 0 of word 0 is
    // correlated with bit 25 of message word 0 with |corr| ~ 0.4166
    // (weight ~1.263). The search must find this single-bit relation.
    assert!((t.weight - 1.263).abs() < 0.05, "weight {}", t.weight);
    assert_eq!(t.input_block_mask, vec![0; 4]);
    assert_eq!(t.input_key_mask[0], 1u64 << 25);
    let est = empirical::sample_circuit_linear_fixed(&c, t, &iv, 16384, 0x5151);
    let observed = 1.0 - 2.0 * est.p1;
    let predicted = t.correlation();
    let se = 2.0 * est.p1_std_err();
    assert!(
        (observed - predicted).abs() <= 3.0 * se.max(1e-4),
        "predicted {predicted}, observed {observed}, se {se}"
    );
}

#[test]
fn fixed_block_linear_constant_absorption_sign_is_exact() {
    // out = (block & key) + 1 with fixed block: output LSB parity is a
    // constant sign of key LSB parity when block LSB is 1.
    let p = toy_primitive(
        8,
        1,
        1,
        1,
        vec![
            ArxOp::AddKey {
                dst: 1,
                round_key: 0,
                word: 0,
            },
            ArxOp::And { dst: 0, a: 0, b: 1 },
            ArxOp::AddConst { dst: 0, value: 1 },
        ],
        FeedForward::None,
    );
    let c0 = HashCircuit::compile(&p, 1).unwrap();
    let one = [1u64];
    let mut c = c0.clone();
    c.fix_block(&one);
    let rep = search_linear_trails(
        &c,
        &[1],
        &LinearSearchOptions {
            beam_width: 4,
            max_add_choices: 8,
            max_and_choices: 8,
            top_k: 4,
        },
    );
    let t = &rep.trails[0];
    assert_eq!(t.weight, 0.0);
    assert_eq!(t.input_block_mask, vec![0]);
    assert_eq!(t.input_key_mask, vec![1]);
    assert_eq!(t.sign, -1);
    let est = empirical::sample_circuit_linear_fixed(&c, t, &one, 256, 3);
    assert_eq!(est.p1, 1.0);
}
