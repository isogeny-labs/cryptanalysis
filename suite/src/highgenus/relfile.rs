//! Relation files: append-only JSON lines for resumable, multi-process
//! relation collection on any [`IndexCalculusCurve`].
//!
//! `ca-ic hec --relations-file` covers only the fast walk over `F_2^k`; for
//! odd characteristic the generic walk of [`crate::highgenus::ic`] runs on
//! one core and keeps its relations in memory, so a time cap or a restart
//! loses them. This module adds what that case lacks: workers write each
//! chunk of relations to their own file as soon as it is found, a file can
//! be extended after a stop, and a merge step reads every file, drops
//! duplicates and **re-verifies each relation in the curve group** before
//! it enters a linear system (`Σ c_i P_i = α D₁ + β D₂`).
//!
//! Format (`highgenus.relfile/v1`): the first line is a JSON header naming
//! the curve, factor-base bound, factor-base digest, mode (`order` or
//! `dlp`) and, for `dlp`, the instance; every further line is
//! `{"c":[[place,coeff],...],"a":"α","b":"β"}`. A file whose header differs
//! from the one supplied is refused, and an unreadable last line (a write
//! cut short by a kill) is skipped, never an error.

use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::Path;

use num_bigint::BigUint;
use num_traits::Zero;
use serde_json::{json, Value};

use super::ic::{FactorBase, IndexCalculusCurve, Relation};

/// Schema tag of the header line.
pub const RELFILE_SCHEMA: &str = "highgenus.relfile/v1";

/// Header keys that must agree between a file and the run that extends it.
const IDENTITY_KEYS: [&str; 8] = [
    "schema",
    "description",
    "mode",
    "bound",
    "fb_size",
    "fb_digest",
    "n",
    "d1d2",
];

/// A header for a relation file. `n` and `d1d2` are `null` in order mode.
pub fn header(
    description: &str,
    mode: &str,
    bound: usize,
    fb_size: usize,
    fb_digest: &str,
    n: Option<&BigUint>,
    d1d2: Option<&Value>,
) -> Value {
    json!({
        "schema": RELFILE_SCHEMA,
        "description": description,
        "mode": mode,
        "bound": bound,
        "fb_size": fb_size,
        "fb_digest": fb_digest,
        "n": n.map(|n| n.to_string()),
        "d1d2": d1d2.cloned().unwrap_or(Value::Null),
    })
}

/// A digest of the factor base's ordered place keys, so two processes that
/// enumerate the places differently cannot mix their relation indices.
pub fn fb_digest<E>(fb: &FactorBase<E>) -> String {
    let mut limbs: Vec<u64> = Vec::new();
    for pl in &fb.places {
        limbs.push(pl.key.pi.c.len() as u64);
        for c in &pl.key.pi.c {
            limbs.extend_from_slice(&c.0);
        }
        limbs.push(0xff);
        for c in &pl.key.r.c {
            limbs.extend_from_slice(&c.0);
        }
        limbs.push(0xfe);
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in limbs {
        h ^= x;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}:{}", fb.places.len())
}

/// One relation as a JSON line (no trailing newline).
pub fn relation_line(r: &Relation) -> String {
    let c: Vec<Value> = r.coeffs.iter().map(|&(i, c)| json!([i, c])).collect();
    json!({"c": c, "a": r.alpha.to_string(), "b": r.beta.to_string()}).to_string()
}

/// Parse a relation line.
pub fn parse_relation_line(line: &str) -> Result<Relation, String> {
    let v: Value = serde_json::from_str(line).map_err(|e| e.to_string())?;
    let arr = v
        .get("c")
        .and_then(|c| c.as_array())
        .ok_or("missing coefficient list")?;
    let mut coeffs = Vec::with_capacity(arr.len());
    for item in arr {
        let pair = item.as_array().ok_or("coefficient is not a pair")?;
        let i = pair
            .first()
            .and_then(|x| x.as_u64())
            .ok_or("bad place index")?;
        let c = pair
            .get(1)
            .and_then(|x| x.as_i64())
            .ok_or("bad coefficient")?;
        coeffs.push((i as usize, c));
    }
    let big = |key: &str| -> Result<BigUint, String> {
        v.get(key)
            .and_then(|x| x.as_str())
            .ok_or_else(|| format!("missing {key}"))?
            .parse::<BigUint>()
            .map_err(|e| e.to_string())
    };
    Ok(Relation {
        coeffs,
        alpha: big("a")?,
        beta: big("b")?,
    })
}

/// Whether two headers describe the same run (curve, bound, factor base, mode and instance).
pub fn same_identity(a: &Value, b: &Value) -> bool {
    IDENTITY_KEYS.iter().all(|k| a.get(k) == b.get(k))
}

/// Open `path` for appending. A new or empty file gets `header` as its
/// first line; an existing file must carry a header with the same identity.
pub fn open_append(path: &Path, header: &Value) -> Result<File, String> {
    let existing = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if existing > 0 {
        let first = BufReader::new(File::open(path).map_err(|e| e.to_string())?)
            .lines()
            .next()
            .ok_or("empty relation file")?
            .map_err(|e| e.to_string())?;
        let have: Value =
            serde_json::from_str(&first).map_err(|e| format!("unreadable header: {e}"))?;
        if !same_identity(&have, header) {
            return Err(format!(
                "{} is a relation file of another run (header differs)",
                path.display()
            ));
        }
    }
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .map_err(|e| e.to_string())?;
    if existing == 0 {
        writeln!(f, "{header}").map_err(|e| e.to_string())?;
        f.flush().map_err(|e| e.to_string())?;
    } else {
        // A killed writer may have left a partial last line; start fresh.
        writeln!(f).map_err(|e| e.to_string())?;
    }
    Ok(f)
}

/// Append relations and flush, so a kill loses at most the chunk in flight.
pub fn append(f: &mut File, rels: &[Relation]) -> Result<(), String> {
    for r in rels {
        writeln!(f, "{}", relation_line(r)).map_err(|e| e.to_string())?;
    }
    f.flush().map_err(|e| e.to_string())?;
    f.sync_data().map_err(|e| e.to_string())
}

/// Read a relation file: its header, its relations and the number of
/// unreadable lines skipped.
pub fn load(path: &Path) -> Result<(Value, Vec<Relation>, usize), String> {
    let f = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut lines = BufReader::new(f).lines();
    let first = lines
        .next()
        .ok_or("empty relation file")?
        .map_err(|e| e.to_string())?;
    let head: Value =
        serde_json::from_str(&first).map_err(|e| format!("unreadable header: {e}"))?;
    if head.get("schema").and_then(|s| s.as_str()) != Some(RELFILE_SCHEMA) {
        return Err("not a highgenus.relfile/v1 file".into());
    }
    let mut rels = Vec::new();
    let mut skipped = 0;
    for line in lines {
        let line = line.map_err(|e| e.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        match parse_relation_line(&line) {
            Ok(r) => rels.push(r),
            Err(_) => skipped += 1,
        }
    }
    Ok((head, rels, skipped))
}

/// Number of relations already in `path` (0 if it does not exist).
pub fn count(path: &Path) -> usize {
    load(path).map(|(_, r, _)| r.len()).unwrap_or(0)
}

/// Drop duplicates, keeping first occurrences. In order mode relations are
/// equal when their coefficient lists are; in DLP mode `α` and `β` count
/// too, since the same combination with other targets is new information.
pub fn dedupe(rels: Vec<Relation>, with_targets: bool) -> Vec<Relation> {
    let mut seen: HashSet<(Vec<(usize, i64)>, BigUint, BigUint)> = HashSet::new();
    let mut out = Vec::with_capacity(rels.len());
    for r in rels {
        let key = if with_targets {
            (r.coeffs.clone(), r.alpha.clone(), r.beta.clone())
        } else {
            (r.coeffs.clone(), BigUint::zero(), BigUint::zero())
        };
        if seen.insert(key) {
            out.push(r);
        }
    }
    out
}

/// Check `Σ c_i P_i = α D₁ + β D₂` in the curve group (`α = β = 0` in order
/// mode, where `d1d2` is `None`): the independent verification that every
/// relation passes before it is used.
pub fn verify_relation<C: IndexCalculusCurve>(
    curve: &C,
    fb: &FactorBase<C::Elem>,
    d1d2: Option<(&C::Elem, &C::Elem)>,
    r: &Relation,
) -> bool {
    let mut lhs = curve.identity();
    for &(i, c) in &r.coeffs {
        let Some(place) = fb.places.get(i) else {
            return false;
        };
        let mag = BigUint::from(c.unsigned_abs());
        let term = curve.scalar_mul(&mag, &place.elem);
        let term = if c < 0 { curve.neg(&term) } else { term };
        lhs = curve.add(&lhs, &term);
    }
    let rhs = match d1d2 {
        Some((d1, d2)) => curve.add(
            &curve.scalar_mul(&r.alpha, d1),
            &curve.scalar_mul(&r.beta, d2),
        ),
        None => {
            if !r.alpha.is_zero() || !r.beta.is_zero() {
                return false;
            }
            curve.identity()
        }
    };
    lhs == rhs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::highgenus::cantor::HyperellipticCurve;
    use crate::highgenus::fp::Fp;
    use crate::highgenus::ic::{build_factor_base, collect_relations, IcParams};
    use crate::highgenus::poly::Poly;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    fn toy() -> (
        HyperellipticCurve,
        FactorBase<crate::highgenus::cantor::Divisor>,
    ) {
        let k = Fp::new(23).unwrap();
        let c = HyperellipticCurve::new(k, Poly::from_coeffs(vec![1, 1, 2, 3, 0, 1], &k)).unwrap();
        let mut rng = StdRng::seed_from_u64(11);
        let fb = build_factor_base(&c, 1, &mut rng).unwrap();
        (c, fb)
    }

    fn tmp(name: &str) -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("highgenus-relfile-{}-{name}", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    #[test]
    fn lines_round_trip_and_bad_lines_are_rejected() {
        let r = Relation {
            coeffs: vec![(0, -1), (7, 3)],
            alpha: BigUint::from(5u32),
            beta: BigUint::from(0u32),
        };
        let back = parse_relation_line(&relation_line(&r)).unwrap();
        assert_eq!(back.coeffs, r.coeffs);
        assert_eq!(back.alpha, r.alpha);
        assert!(parse_relation_line("{\"c\":[[1]],\"a\":\"0\",\"b\":\"0\"}").is_err());
        assert!(parse_relation_line("not json").is_err());
    }

    #[test]
    fn collected_relations_survive_a_file_and_verify_in_the_group() {
        let (c, fb) = toy();
        let mut rng = StdRng::seed_from_u64(3);
        let params = IcParams::default();
        let (rels, _) = collect_relations(&c, &fb, None, 40, &params, &mut rng).unwrap();
        let path = tmp("a.jsonl");
        let h = header("toy", "order", 1, fb.len(), &fb_digest(&fb), None, None);
        let mut f = open_append(&path, &h).unwrap();
        append(&mut f, &rels).unwrap();
        drop(f);
        let (head, loaded, skipped) = load(&path).unwrap();
        assert_eq!(skipped, 0);
        assert_eq!(head["fb_digest"], h["fb_digest"]);
        assert_eq!(loaded.len(), rels.len());
        assert!(loaded.iter().all(|r| verify_relation(&c, &fb, None, r)));
        // A corrupted coefficient must fail the independent check.
        let mut bad = loaded[0].clone();
        bad.coeffs[0].1 += 1;
        assert!(!verify_relation(&c, &fb, None, &bad));
        // In order mode a nonzero target is refused outright.
        let mut tgt = loaded[0].clone();
        tgt.alpha = BigUint::from(1u32);
        assert!(!verify_relation(&c, &fb, None, &tgt));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn resume_appends_a_partial_last_line_is_skipped_and_a_foreign_header_is_refused() {
        let (c, fb) = toy();
        let mut rng = StdRng::seed_from_u64(4);
        let params = IcParams::default();
        let (rels, _) = collect_relations(&c, &fb, None, 10, &params, &mut rng).unwrap();
        let path = tmp("b.jsonl");
        let h = header("toy", "order", 1, fb.len(), &fb_digest(&fb), None, None);
        let mut f = open_append(&path, &h).unwrap();
        append(&mut f, &rels[..5]).unwrap();
        // Simulate a kill in the middle of a line.
        write!(f, "{{\"c\":[[0,1],[").unwrap();
        drop(f);
        assert_eq!(count(&path), 5);
        let mut f = open_append(&path, &h).unwrap();
        append(&mut f, &rels[5..]).unwrap();
        drop(f);
        let (_, loaded, skipped) = load(&path).unwrap();
        assert_eq!(loaded.len(), rels.len());
        assert_eq!(skipped, 1);
        let other = header("toy", "order", 2, fb.len(), &fb_digest(&fb), None, None);
        assert!(open_append(&path, &other).is_err());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn dedupe_respects_targets_in_dlp_mode() {
        let a = Relation {
            coeffs: vec![(1, 1)],
            alpha: BigUint::from(1u32),
            beta: BigUint::from(2u32),
        };
        let mut b = a.clone();
        b.beta = BigUint::from(3u32);
        let both = vec![a.clone(), a.clone(), b.clone()];
        assert_eq!(dedupe(both.clone(), true).len(), 2);
        assert_eq!(dedupe(both, false).len(), 1);
    }
}
