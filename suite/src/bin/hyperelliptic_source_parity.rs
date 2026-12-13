//! Native replay for the bounded crypto-to-cryptanalysis source mirror.

use clap::Parser;
use cryptanalysis_suite::hash::sha256;
use serde::Deserialize;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, ExitCode};

const SCHEMA_VERSION: &str = "hyperelliptic-cover-source-parity/v4";
const BINARY_ADAPTER_MODE: &str = "binary_module_rustdoc_adapter";
const BINARY_ADAPTER_VERSION: &str =
    "unlinked-private-field-helper-unrelated-module-omission-and-wide-order-rho-exports/v4";
const BINARY_HCDLP_SUCCESSOR_MODE: &str = "binary_hcdlp_wide_order_successor";
const BINARY_HCDLP_SUCCESSOR_VERSION: &str = "wide-order-rho-custody/v1";
const PRIME_MODULE_ADAPTER_MODE: &str = "prime_module_cryptanalysis_adapter";
const PRIME_MODULE_ADAPTER_VERSION: &str =
    "catalog-replay-omission-and-private-noop-pricing-shim/v3";
const PRIME_OPS_ADAPTER_MODE: &str = "prime_operation_pricing_noop_shim";
const PRIME_OPS_ADAPTER_VERSION: &str = "called-operation-noop-compatibility/v1";
const CURVE_TRAITS_PRIMALITY_MODE: &str = "curve_traits_primality_compatibility";
const CURVE_TRAITS_PRIMALITY_VERSION: &str = "probable-prime-forwarder/v1";
const CURVE_TRAITS_ROUTE_MODE: &str = "cryptanalysis_curve_traits_route";
const CURVE_TRAITS_ROUTE_VERSION: &str = "private-primality-route/v1";
const CRATE_IMPORT_ADAPTER_MODE: &str = "crate_import_adapter";
const CRATE_IMPORT_ADAPTER_VERSION: &str = "crypto-lib-to-cryptanalysis-suite/v1";

const REQUIRED_FILE_PAIRS: &[(&str, &str)] = &[
    (
        "src/binary_ecc/hyperelliptic.rs",
        "suite/src/binary_ecc/hyperelliptic.rs",
    ),
    (
        "src/binary_ecc/cover_transfer.rs",
        "suite/src/binary_ecc/cover_transfer.rs",
    ),
    ("src/binary_ecc/mod.rs", "suite/src/binary_ecc/mod.rs"),
    (
        "src/cryptanalysis/curve_traits/arith.rs",
        "suite/src/cryptanalysis/curve_traits.rs",
    ),
    (
        "src/cryptanalysis/isogeny_class_search.rs",
        "suite/src/cryptanalysis/isogeny_class_search.rs",
    ),
    ("src/cryptanalysis/mod.rs", "suite/src/cryptanalysis/mod.rs"),
    (
        "tests/binary_cover_transfer_oracle.rs",
        "suite/tests/binary_cover_transfer_oracle.rs",
    ),
    (
        "tests/prime_extension_balanced_transfer_oracle.rs",
        "suite/tests/prime_extension_balanced_transfer_oracle.rs",
    ),
    (
        "src/prime_hyperelliptic/balanced.rs",
        "suite/src/prime_hyperelliptic/balanced.rs",
    ),
    (
        "src/prime_hyperelliptic/balanced_k2.rs",
        "suite/src/prime_hyperelliptic/balanced_k2.rs",
    ),
    (
        "src/prime_hyperelliptic/cover_transfer.rs",
        "suite/src/prime_hyperelliptic/cover_transfer.rs",
    ),
    (
        "src/prime_hyperelliptic/cover_transfer_k2.rs",
        "suite/src/prime_hyperelliptic/cover_transfer_k2.rs",
    ),
    (
        "src/prime_hyperelliptic/curve.rs",
        "suite/src/prime_hyperelliptic/curve.rs",
    ),
    (
        "src/prime_hyperelliptic/extension_field.rs",
        "suite/src/prime_hyperelliptic/extension_field.rs",
    ),
    (
        "src/prime_hyperelliptic/fp2.rs",
        "suite/src/prime_hyperelliptic/fp2.rs",
    ),
    (
        "src/prime_hyperelliptic/fp_poly.rs",
        "suite/src/prime_hyperelliptic/fp_poly.rs",
    ),
    (
        "src/prime_hyperelliptic/model_transfer.rs",
        "suite/src/prime_hyperelliptic/model_transfer.rs",
    ),
    (
        "src/prime_hyperelliptic/normalized_cover_transfer.rs",
        "suite/src/prime_hyperelliptic/normalized_cover_transfer.rs",
    ),
    (
        "src/prime_hyperelliptic/mod.rs",
        "suite/src/prime_hyperelliptic/mod.rs",
    ),
    (
        "src/prime_hyperelliptic/ops.rs",
        "suite/src/prime_hyperelliptic/ops.rs",
    ),
    (
        "src/prime_hyperelliptic/primality.rs",
        "suite/src/prime_hyperelliptic/primality.rs",
    ),
    (
        "src/prime_hyperelliptic/rational_cover.rs",
        "suite/src/prime_hyperelliptic/rational_cover.rs",
    ),
    ("src/utils/mod.rs", "suite/src/utils/mod.rs"),
];

const PRIME_OPS_NOOP_SHIM: &[u8] =
    br#"//! Compatibility hooks for producer arithmetic that records operation tallies.
//!
//! Cryptanalysis intentionally does not mirror the producer's pricing runtime.
//! These private no-op hooks preserve the arithmetic source bytes without
//! exposing or implying operation-count evidence.

/// No-op guard matching the producer's validation-scope hook.
pub(crate) struct ValidationGuard;

/// Enter a no-op validation scope.
#[inline]
pub(crate) fn validating() -> ValidationGuard {
    ValidationGuard
}

/// Ignore a producer field-addition tally.
#[inline]
pub(crate) fn fp_add(_count: u64) {}

/// Ignore a producer field-multiplication tally.
#[inline]
pub(crate) fn fp_mul(_count: u64) {}

/// Ignore a producer field-squaring tally.
#[inline]
pub(crate) fn fp_sqr(_count: u64) {}

/// Ignore a producer field-inversion tally.
#[inline]
pub(crate) fn fp_inv(_count: u64) {}

/// Ignore a producer word-operation tally.
#[inline]
pub(crate) fn word_op(_count: u64) {}
"#;

const CURVE_TRAITS_PRIMALITY_SHIM: &[u8] =
    br#"//! Minimal compatibility surface for producer arithmetic mirrored elsewhere.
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
"#;

#[derive(Parser, Debug)]
#[command(name = "hyperelliptic-source-parity")]
#[command(about = "Verify the recorded crypto-to-cryptanalysis source mirror")]
struct Cli {
    /// Optional crypto checkout used to recheck source hashes and parity.
    #[arg(long, value_name = "PATH")]
    crypto_root: Option<PathBuf>,
}

#[derive(Debug, Deserialize)]
struct Manifest {
    schema_version: String,
    source_repository: String,
    source_branch: String,
    source_implementation_commit: String,
    source_baseline_commit: String,
    captured_at: String,
    files: Vec<FileRecord>,
}

#[derive(Clone, Debug, Deserialize)]
struct FileRecord {
    source_commit: String,
    source_path: PathBuf,
    mirror_path: PathBuf,
    source_sha256: String,
    mirror_sha256: String,
    mode: String,
    #[serde(default)]
    adapter_version: Option<String>,
    #[serde(default)]
    required_fragments: Vec<String>,
    #[serde(default)]
    source_required_fragments: Vec<String>,
    #[serde(default)]
    mirror_required_fragments: Vec<String>,
}

fn digest(data: &[u8]) -> String {
    hex::encode(sha256(data))
}

fn replace_all(data: &[u8], needle: &[u8], replacement: &[u8]) -> Vec<u8> {
    debug_assert!(!needle.is_empty());
    let mut output = Vec::with_capacity(data.len());
    let mut offset = 0;
    while let Some(relative) = data[offset..]
        .windows(needle.len())
        .position(|candidate| candidate == needle)
    {
        let start = offset + relative;
        output.extend_from_slice(&data[offset..start]);
        output.extend_from_slice(replacement);
        offset = start + needle.len();
    }
    output.extend_from_slice(&data[offset..]);
    output
}

fn binary_module_adapter(data: &[u8]) -> Vec<u8> {
    let normalized = replace_all(data, b"[`f2m::karatsuba_mul`]", b"`f2m::karatsuba_mul`");
    let normalized = replace_all(&normalized, b"[`f2m::flt_inverse`]", b"`f2m::flt_inverse`");
    let normalized = replace_all(&normalized, b"pub mod efd;\n", b"");
    let normalized = replace_all(&normalized, b"pub mod operation_tally;\n", b"");
    let normalized = replace_all(&normalized, b"pub mod trace_zero;\n", b"");
    let normalized = replace_all(
        &normalized,
        b"pub use trace_zero::{\n    TraceZeroAffineMode, TraceZeroAffineSystem, TraceZeroCoordinates, TraceZeroError,\n    TraceZeroFactorBase, TraceZeroKummerMode, TraceZeroKummerSystem, TraceZeroSubspaceProfile,\n    TraceZeroVariety,\n};\n",
        b"",
    );
    replace_all(
        &normalized,
        b"    hcdlp_bsgs, hcdlp_bsgs_counted, hcdlp_pollard_rho, hcdlp_pollard_rho_counted, HcdlpGroupOps,\n    HcdlpSolveOutcome, HyperellipticCurve, HyperellipticError, MumfordDivisor,\n",
        b"    hcdlp_bsgs, hcdlp_bsgs_counted, hcdlp_pollard_rho, hcdlp_pollard_rho_counted,\n    hcdlp_pollard_rho_with_max_steps, hcdlp_rho_default_max_steps, HcdlpGroupOps,\n    HcdlpSolveOutcome, HyperellipticCurve, HyperellipticError, MumfordDivisor,\n",
    )
}

fn prime_module_adapter(data: &[u8]) -> Vec<u8> {
    let normalized = replace_all(data, b"pub mod catalog_replay;\n", b"");
    let normalized = replace_all(&normalized, b"pub mod ops;\n", b"mod ops;\n");
    let normalized = replace_all(
        &normalized,
        b"pub(crate) use rational_cover::genus3_quadratic_source_coefficients;\n",
        b"",
    );
    replace_all(
        &normalized,
        b"pub use catalog_replay::{\n    assess_direct_prime_named_subgroup, bind_direct_prime_named_subgroup,\n    classify_direct_prime_admission, declared_annihilator, parse_catalog_unsigned,\n    parse_hex_coordinate, replay_direct_prime_named_subgroup, representation_ids,\n    CatalogReplayFailure, DirectPrimeAdmission, DirectPrimeFiberKind,\n    DirectPrimeNamedSubgroupAssessment, DirectPrimeNamedSubgroupBinding,\n    DirectPrimeReplayCertificate,\n};\n",
        b"",
    )
}

fn prime_ops_adapter(data: &[u8]) -> Vec<u8> {
    const REQUIRED_HOOKS: &[&[u8]] = &[
        b"pub fn validating() -> ValidationGuard",
        b"pub fn fp_add(n: u64)",
        b"pub fn fp_mul(n: u64)",
        b"pub fn fp_sqr(n: u64)",
        b"pub fn fp_inv(n: u64)",
        b"pub fn word_op(n: u64)",
    ];
    if REQUIRED_HOOKS.iter().all(|hook| contains(data, hook)) {
        PRIME_OPS_NOOP_SHIM.to_vec()
    } else {
        Vec::new()
    }
}

fn curve_traits_primality_adapter(data: &[u8]) -> Vec<u8> {
    const REQUIRED_SOURCE: &[&[u8]] = &[
        b"use crate::cryptanalysis::isogeny_class_search::is_probable_prime;",
        b"pub fn is_prime(n: &BigUint) -> bool",
        b"is_probable_prime(&BigInt::from(n.clone()))",
    ];
    if REQUIRED_SOURCE
        .iter()
        .all(|fragment| contains(data, fragment))
    {
        CURVE_TRAITS_PRIMALITY_SHIM.to_vec()
    } else {
        Vec::new()
    }
}

fn occurrence_count(data: &[u8], needle: &[u8]) -> usize {
    data.windows(needle.len())
        .filter(|candidate| *candidate == needle)
        .count()
}

fn crate_import_adapter(data: &[u8]) -> Vec<u8> {
    const SOURCE_CRATE: &[u8] = b"crypto_lib::";
    if occurrence_count(data, SOURCE_CRATE) != 1 {
        return Vec::new();
    }
    replace_all(data, SOURCE_CRATE, b"cryptanalysis_suite::")
}

fn is_lower_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn is_relative_file_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|component| matches!(component, Component::Normal(_) | Component::CurDir))
}

fn validate_required_file_pairs(manifest: &Manifest, errors: &mut Vec<String>) {
    for &(source, mirror) in REQUIRED_FILE_PAIRS {
        let present = manifest.files.iter().any(|record| {
            record.source_path == Path::new(source) && record.mirror_path == Path::new(mirror)
        });
        if !present {
            errors.push(format!(
                "missing required source-parity record {source} -> {mirror}"
            ));
        }
    }
}

fn validate_manifest(manifest: &Manifest, errors: &mut Vec<String>) {
    if manifest.schema_version != SCHEMA_VERSION {
        errors.push(format!(
            "unsupported schema_version {:?}; expected {SCHEMA_VERSION:?}",
            manifest.schema_version
        ));
    }
    if manifest.source_repository.is_empty() {
        errors.push("source_repository must not be empty".to_string());
    }
    if manifest.source_branch.is_empty() {
        errors.push("source_branch must not be empty".to_string());
    }
    for (field, value) in [
        (
            "source_implementation_commit",
            manifest.source_implementation_commit.as_str(),
        ),
        (
            "source_baseline_commit",
            manifest.source_baseline_commit.as_str(),
        ),
    ] {
        if !is_lower_hex(value, 40) {
            errors.push(format!(
                "{field} must be a 40-character lowercase hex commit"
            ));
        }
    }
    if manifest.captured_at.is_empty() {
        errors.push("captured_at must not be empty".to_string());
    }
    if manifest.files.is_empty() {
        errors.push("files must contain at least one parity record".to_string());
    }

    let mut sources = BTreeSet::new();
    let mut mirrors = BTreeSet::new();
    for record in &manifest.files {
        let mirror = record.mirror_path.display();
        if !is_lower_hex(&record.source_commit, 40) {
            errors.push(format!(
                "{mirror}: source_commit must be a 40-character lowercase hex commit"
            ));
        }
        if !is_relative_file_path(&record.source_path) {
            errors.push(format!(
                "{}: source_path must stay within the crypto checkout",
                record.source_path.display()
            ));
        }
        if !is_relative_file_path(&record.mirror_path) {
            errors.push(format!(
                "{mirror}: mirror_path must stay within the cryptanalysis checkout"
            ));
        }
        if !sources.insert(record.source_path.clone()) {
            errors.push(format!(
                "{}: duplicate source_path",
                record.source_path.display()
            ));
        }
        if !mirrors.insert(record.mirror_path.clone()) {
            errors.push(format!("{mirror}: duplicate mirror_path"));
        }
        if !is_lower_hex(&record.source_sha256, 64) {
            errors.push(format!("{mirror}: source_sha256 must be lowercase SHA-256"));
        }
        if !is_lower_hex(&record.mirror_sha256, 64) {
            errors.push(format!("{mirror}: mirror_sha256 must be lowercase SHA-256"));
        }

        match record.mode.as_str() {
            "exact" => {
                if record.adapter_version.is_some()
                    || !record.required_fragments.is_empty()
                    || !record.source_required_fragments.is_empty()
                    || !record.mirror_required_fragments.is_empty()
                {
                    errors.push(format!(
                        "{mirror}: exact records cannot declare adapter metadata"
                    ));
                }
                if record.source_sha256 != record.mirror_sha256 {
                    errors.push(format!("{mirror}: exact manifest hashes disagree"));
                }
            }
            BINARY_ADAPTER_MODE => {
                if record.adapter_version.as_deref() != Some(BINARY_ADAPTER_VERSION) {
                    errors.push(format!(
                        "{mirror}: unsupported binary-module adapter version {:?}",
                        record.adapter_version
                    ));
                }
                if !record.required_fragments.is_empty()
                    || !record.source_required_fragments.is_empty()
                    || !record.mirror_required_fragments.is_empty()
                {
                    errors.push(format!(
                        "{mirror}: binary-module adapter cannot declare required_fragments"
                    ));
                }
            }
            BINARY_HCDLP_SUCCESSOR_MODE => {
                if record.adapter_version.as_deref() != Some(BINARY_HCDLP_SUCCESSOR_VERSION) {
                    errors.push(format!(
                        "{mirror}: unsupported binary-HCDLP successor version {:?}",
                        record.adapter_version
                    ));
                }
                if !record.required_fragments.is_empty() {
                    errors.push(format!(
                        "{mirror}: binary-HCDLP successor uses source/mirror-specific fragments"
                    ));
                }
                if record.source_required_fragments.is_empty()
                    || record.mirror_required_fragments.is_empty()
                {
                    errors.push(format!(
                        "{mirror}: binary-HCDLP successor needs source and mirror fragments"
                    ));
                }
                if record
                    .source_required_fragments
                    .iter()
                    .chain(&record.mirror_required_fragments)
                    .any(String::is_empty)
                {
                    errors.push(format!(
                        "{mirror}: binary-HCDLP successor fragments must not be empty"
                    ));
                }
            }
            PRIME_MODULE_ADAPTER_MODE => {
                if record.adapter_version.as_deref() != Some(PRIME_MODULE_ADAPTER_VERSION) {
                    errors.push(format!(
                        "{mirror}: unsupported prime-module adapter version {:?}",
                        record.adapter_version
                    ));
                }
                if !record.required_fragments.is_empty()
                    || !record.source_required_fragments.is_empty()
                    || !record.mirror_required_fragments.is_empty()
                {
                    errors.push(format!(
                        "{mirror}: prime-module adapter cannot declare required_fragments"
                    ));
                }
            }
            PRIME_OPS_ADAPTER_MODE => {
                if record.adapter_version.as_deref() != Some(PRIME_OPS_ADAPTER_VERSION) {
                    errors.push(format!(
                        "{mirror}: unsupported prime-operation shim version {:?}",
                        record.adapter_version
                    ));
                }
                if !record.required_fragments.is_empty() {
                    errors.push(format!(
                        "{mirror}: prime-operation shim uses source/mirror-specific fragments"
                    ));
                }
                if record.source_required_fragments.is_empty()
                    || record.mirror_required_fragments.is_empty()
                {
                    errors.push(format!(
                        "{mirror}: prime-operation shim needs source and mirror fragments"
                    ));
                }
                if record
                    .source_required_fragments
                    .iter()
                    .chain(&record.mirror_required_fragments)
                    .any(String::is_empty)
                {
                    errors.push(format!(
                        "{mirror}: prime-operation shim fragments must not be empty"
                    ));
                }
            }
            CURVE_TRAITS_PRIMALITY_MODE => {
                if record.adapter_version.as_deref() != Some(CURVE_TRAITS_PRIMALITY_VERSION) {
                    errors.push(format!(
                        "{mirror}: unsupported curve-traits primality adapter version {:?}",
                        record.adapter_version
                    ));
                }
                if !record.required_fragments.is_empty() {
                    errors.push(format!(
                        "{mirror}: curve-traits primality adapter uses source/mirror-specific fragments"
                    ));
                }
                if record.source_required_fragments.is_empty()
                    || record.mirror_required_fragments.is_empty()
                {
                    errors.push(format!(
                        "{mirror}: curve-traits primality adapter needs source and mirror fragments"
                    ));
                }
                if record
                    .source_required_fragments
                    .iter()
                    .chain(&record.mirror_required_fragments)
                    .any(String::is_empty)
                {
                    errors.push(format!(
                        "{mirror}: curve-traits primality fragments must not be empty"
                    ));
                }
            }
            CURVE_TRAITS_ROUTE_MODE => {
                if record.adapter_version.as_deref() != Some(CURVE_TRAITS_ROUTE_VERSION) {
                    errors.push(format!(
                        "{mirror}: unsupported curve-traits route version {:?}",
                        record.adapter_version
                    ));
                }
                if !record.required_fragments.is_empty() {
                    errors.push(format!(
                        "{mirror}: curve-traits route uses source/mirror-specific fragments"
                    ));
                }
                if record.source_required_fragments.is_empty()
                    || record.mirror_required_fragments.is_empty()
                {
                    errors.push(format!(
                        "{mirror}: curve-traits route needs source and mirror fragments"
                    ));
                }
                if record
                    .source_required_fragments
                    .iter()
                    .chain(&record.mirror_required_fragments)
                    .any(String::is_empty)
                {
                    errors.push(format!(
                        "{mirror}: curve-traits route fragments must not be empty"
                    ));
                }
            }
            CRATE_IMPORT_ADAPTER_MODE => {
                if record.adapter_version.as_deref() != Some(CRATE_IMPORT_ADAPTER_VERSION) {
                    errors.push(format!(
                        "{mirror}: unsupported crate-import adapter version {:?}",
                        record.adapter_version
                    ));
                }
                if !record.required_fragments.is_empty()
                    || !record.source_required_fragments.is_empty()
                    || !record.mirror_required_fragments.is_empty()
                {
                    errors.push(format!(
                        "{mirror}: crate-import adapter cannot declare required_fragments"
                    ));
                }
            }
            mode => errors.push(format!("{mirror}: unsupported parity mode {mode:?}")),
        }
    }
    validate_required_file_pairs(manifest, errors);
}

fn read_recorded_file(path: &Path, errors: &mut Vec<String>) -> Option<Vec<u8>> {
    match fs::read(path) {
        Ok(data) => Some(data),
        Err(error) => {
            errors.push(format!("read {}: {error}", path.display()));
            None
        }
    }
}

fn verify_digest(label: &str, expected: &str, data: &[u8], errors: &mut Vec<String>) -> bool {
    let actual = digest(data);
    if actual == expected {
        true
    } else {
        errors.push(format!("{label}: expected {expected}, got {actual}"));
        false
    }
}

fn verify_source_head_value(expected: &str, actual: &str, errors: &mut Vec<String>) {
    if actual != expected {
        errors.push(format!(
            "crypto checkout HEAD is {actual}; source_implementation_commit is {expected}"
        ));
    }
}

fn verify_source_head(manifest: &Manifest, crypto_root: &Path, errors: &mut Vec<String>) {
    let output = match Command::new("git")
        .arg("-C")
        .arg(crypto_root)
        .args(["rev-parse", "HEAD"])
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            errors.push(format!(
                "read crypto checkout HEAD from {}: {error}",
                crypto_root.display()
            ));
            return;
        }
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        errors.push(format!(
            "read crypto checkout HEAD from {}: {}",
            crypto_root.display(),
            stderr.trim()
        ));
        return;
    }
    let Ok(actual) = std::str::from_utf8(&output.stdout) else {
        errors.push(format!(
            "crypto checkout HEAD from {} is not UTF-8",
            crypto_root.display()
        ));
        return;
    };
    let actual = actual.trim();
    if !is_lower_hex(actual, 40) {
        errors.push(format!(
            "crypto checkout HEAD from {} is not a lowercase 40-character commit: {actual:?}",
            crypto_root.display()
        ));
        return;
    }
    verify_source_head_value(&manifest.source_implementation_commit, actual, errors);
}

fn read_source_revision(
    crypto_root: &Path,
    record: &FileRecord,
    errors: &mut Vec<String>,
) -> Option<Vec<u8>> {
    let source_path = record.source_path.to_string_lossy().replace('\\', "/");
    let revision_path = format!("{}:{source_path}", record.source_commit);
    let output = match Command::new("git")
        .arg("-C")
        .arg(crypto_root)
        .arg("show")
        .arg(&revision_path)
        .output()
    {
        Ok(output) => output,
        Err(error) => {
            errors.push(format!(
                "run git for {} at {}: {error}",
                record.source_path.display(),
                record.source_commit
            ));
            return None;
        }
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        errors.push(format!(
            "read {} at {} from {}: {}",
            record.source_path.display(),
            record.source_commit,
            crypto_root.display(),
            stderr.trim()
        ));
        return None;
    }
    Some(output.stdout)
}

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    !needle.is_empty()
        && haystack
            .windows(needle.len())
            .any(|window| window == needle)
}

fn verify_pair(
    record: &FileRecord,
    source_data: &[u8],
    mirror_data: &[u8],
    errors: &mut Vec<String>,
) {
    let mirror = record.mirror_path.display();
    match record.mode.as_str() {
        "exact" => {
            if source_data != mirror_data {
                errors.push(format!("{mirror}: bytes differ from crypto source"));
            }
        }
        BINARY_ADAPTER_MODE => {
            if binary_module_adapter(source_data) != mirror_data {
                errors.push(format!("{mirror}: unexpected adapter difference"));
            }
        }
        BINARY_HCDLP_SUCCESSOR_MODE => {
            for fragment in &record.source_required_fragments {
                if !contains(source_data, fragment.as_bytes()) {
                    errors.push(format!(
                        "{mirror}: source is missing reviewed predecessor fragment {fragment:?}"
                    ));
                }
            }
            for fragment in &record.mirror_required_fragments {
                if !contains(mirror_data, fragment.as_bytes()) {
                    errors.push(format!(
                        "{mirror}: mirror is missing reviewed wide-order successor fragment {fragment:?}"
                    ));
                }
            }
        }
        PRIME_MODULE_ADAPTER_MODE => {
            if prime_module_adapter(source_data) != mirror_data {
                errors.push(format!(
                    "{mirror}: unexpected prime-module adapter difference"
                ));
            }
        }
        PRIME_OPS_ADAPTER_MODE => {
            for fragment in &record.source_required_fragments {
                if !contains(source_data, fragment.as_bytes()) {
                    errors.push(format!(
                        "{mirror}: producer operation runtime is missing hook {fragment:?}"
                    ));
                }
            }
            for fragment in &record.mirror_required_fragments {
                if !contains(mirror_data, fragment.as_bytes()) {
                    errors.push(format!(
                        "{mirror}: no-op compatibility shim is missing hook {fragment:?}"
                    ));
                }
            }
            if prime_ops_adapter(source_data) != mirror_data {
                errors.push(format!(
                    "{mirror}: unexpected prime-operation compatibility shim"
                ));
            }
        }
        CURVE_TRAITS_PRIMALITY_MODE => {
            for fragment in &record.source_required_fragments {
                if !contains(source_data, fragment.as_bytes()) {
                    errors.push(format!(
                        "{mirror}: producer curve-traits source is missing {fragment:?}"
                    ));
                }
            }
            for fragment in &record.mirror_required_fragments {
                if !contains(mirror_data, fragment.as_bytes()) {
                    errors.push(format!(
                        "{mirror}: primality compatibility shim is missing {fragment:?}"
                    ));
                }
            }
            if curve_traits_primality_adapter(source_data) != mirror_data {
                errors.push(format!(
                    "{mirror}: unexpected curve-traits primality compatibility shim"
                ));
            }
        }
        CURVE_TRAITS_ROUTE_MODE => {
            for fragment in &record.source_required_fragments {
                if !contains(source_data, fragment.as_bytes()) {
                    errors.push(format!(
                        "{mirror}: producer module route is missing {fragment:?}"
                    ));
                }
            }
            for fragment in &record.mirror_required_fragments {
                if !contains(mirror_data, fragment.as_bytes()) {
                    errors.push(format!(
                        "{mirror}: mirror module route is missing {fragment:?}"
                    ));
                }
            }
        }
        CRATE_IMPORT_ADAPTER_MODE => {
            if crate_import_adapter(source_data) != mirror_data {
                errors.push(format!(
                    "{mirror}: unexpected crate-import adapter difference"
                ));
            }
        }
        _ => {}
    }
}

fn verify_files(
    manifest: &Manifest,
    repository: &Path,
    crypto_root: Option<&Path>,
    errors: &mut Vec<String>,
) {
    for record in &manifest.files {
        if !is_relative_file_path(&record.mirror_path) {
            continue;
        }
        let mirror_path = repository.join(&record.mirror_path);
        let Some(mirror_data) = read_recorded_file(&mirror_path, errors) else {
            continue;
        };
        if !verify_digest(
            &record.mirror_path.display().to_string(),
            &record.mirror_sha256,
            &mirror_data,
            errors,
        ) {
            continue;
        }

        let Some(crypto_root) = crypto_root else {
            continue;
        };
        if !is_relative_file_path(&record.source_path) || !is_lower_hex(&record.source_commit, 40) {
            continue;
        }
        let Some(source_data) = read_source_revision(crypto_root, record, errors) else {
            continue;
        };
        if !verify_digest(
            &record.source_path.display().to_string(),
            &record.source_sha256,
            &source_data,
            errors,
        ) {
            continue;
        }
        verify_pair(record, &source_data, &mirror_data, errors);
    }
}

fn run(cli: &Cli) -> Result<String, Vec<String>> {
    let repository = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("suite Cargo manifest must have a repository parent");
    let manifest_path = repository
        .join("experiments")
        .join("hyperelliptic-cover-infrastructure")
        .join("source-parity.json");
    let manifest_bytes = fs::read(&manifest_path)
        .map_err(|error| vec![format!("read {}: {error}", manifest_path.display())])?;
    let manifest: Manifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|error| vec![format!("parse {}: {error}", manifest_path.display())])?;

    let mut errors = Vec::new();
    validate_manifest(&manifest, &mut errors);
    if let Some(crypto_root) = cli.crypto_root.as_deref() {
        verify_source_head(&manifest, crypto_root, &mut errors);
    }
    verify_files(
        &manifest,
        repository,
        cli.crypto_root.as_deref(),
        &mut errors,
    );
    if errors.is_empty() {
        let qualifier = if cli.crypto_root.is_some() {
            " and crypto source"
        } else {
            ""
        };
        Ok(format!(
            "hyperelliptic mirror manifest{qualifier}: source bytes matched"
        ))
    } else {
        Err(errors)
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(errors) => {
            for error in errors {
                eprintln!("error: {error}");
            }
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(mode: &str) -> FileRecord {
        FileRecord {
            source_commit: "0".repeat(40),
            source_path: "source.rs".into(),
            mirror_path: "mirror.rs".into(),
            source_sha256: "0".repeat(64),
            mirror_sha256: "0".repeat(64),
            mode: mode.to_string(),
            adapter_version: None,
            required_fragments: Vec::new(),
            source_required_fragments: Vec::new(),
            mirror_required_fragments: Vec::new(),
        }
    }

    #[test]
    fn binary_adapter_performs_only_the_declared_rewrites_and_omissions() {
        let source = b"//! [`f2m::karatsuba_mul`] x [`f2m::flt_inverse`] [other]\npub mod efd;\npub mod operation_tally;\npub mod trace_zero;\npub mod retained;\npub use trace_zero::{\n    TraceZeroAffineMode, TraceZeroAffineSystem, TraceZeroCoordinates, TraceZeroError,\n    TraceZeroFactorBase, TraceZeroKummerMode, TraceZeroKummerSystem, TraceZeroSubspaceProfile,\n    TraceZeroVariety,\n};\n";
        assert_eq!(
            binary_module_adapter(source),
            b"//! `f2m::karatsuba_mul` x `f2m::flt_inverse` [other]\npub mod retained;\n"
        );
    }

    #[test]
    fn binary_adapter_adds_only_the_reviewed_wide_order_exports() {
        let source = b"pub use hyperelliptic::{\n    hcdlp_bsgs, hcdlp_bsgs_counted, hcdlp_pollard_rho, hcdlp_pollard_rho_counted, HcdlpGroupOps,\n    HcdlpSolveOutcome, HyperellipticCurve, HyperellipticError, MumfordDivisor,\n};\n";
        assert_eq!(
            binary_module_adapter(source),
            b"pub use hyperelliptic::{\n    hcdlp_bsgs, hcdlp_bsgs_counted, hcdlp_pollard_rho, hcdlp_pollard_rho_counted,\n    hcdlp_pollard_rho_with_max_steps, hcdlp_rho_default_max_steps, HcdlpGroupOps,\n    HcdlpSolveOutcome, HyperellipticCurve, HyperellipticError, MumfordDivisor,\n};\n"
        );
    }

    #[test]
    fn binary_hcdlp_successor_checks_predecessor_and_successor_fragments() {
        let mut successor = record(BINARY_HCDLP_SUCCESSOR_MODE);
        successor.source_required_fragments = vec!["old bounded walk".into()];
        successor.mirror_required_fragments = vec!["wide scalar".into(), "scaled budget".into()];
        let mut errors = Vec::new();
        verify_pair(
            &successor,
            b"old bounded walk",
            b"wide scalar only",
            &mut errors,
        );
        assert_eq!(
            errors,
            ["mirror.rs: mirror is missing reviewed wide-order successor fragment \"scaled budget\""]
        );
    }

    #[test]
    fn prime_module_adapter_omits_only_crypto_owned_modules() {
        let source = b"pub mod balanced;\npub mod balanced_k2;\npub mod catalog_replay;\npub mod cover_transfer;\npub mod cover_transfer_k2;\npub mod extension_field;\npub mod model_transfer;\npub mod normalized_cover_transfer;\npub mod ops;\npub mod rational_cover;\n";
        assert_eq!(
            prime_module_adapter(source),
            b"pub mod balanced;\npub mod balanced_k2;\npub mod cover_transfer;\npub mod cover_transfer_k2;\npub mod extension_field;\npub mod model_transfer;\npub mod normalized_cover_transfer;\nmod ops;\npub mod rational_cover;\n"
        );
    }

    #[test]
    fn prime_module_adapter_removes_only_the_catalog_export_block() {
        let source = b"before\npub use catalog_replay::{\n    assess_direct_prime_named_subgroup, bind_direct_prime_named_subgroup,\n    classify_direct_prime_admission, declared_annihilator, parse_catalog_unsigned,\n    parse_hex_coordinate, replay_direct_prime_named_subgroup, representation_ids,\n    CatalogReplayFailure, DirectPrimeAdmission, DirectPrimeFiberKind,\n    DirectPrimeNamedSubgroupAssessment, DirectPrimeNamedSubgroupBinding,\n    DirectPrimeReplayCertificate,\n};\npub use extension_field::{QuadraticElement, QuadraticField};\npub(crate) use rational_cover::genus3_quadratic_source_coefficients;\nafter\n";
        assert_eq!(
            prime_module_adapter(source),
            b"before\npub use extension_field::{QuadraticElement, QuadraticField};\nafter\n"
        );
    }

    #[test]
    fn prime_operation_adapter_emits_only_the_reviewed_private_noop_shim() {
        let source = b"pub fn validating() -> ValidationGuard { todo!() }\npub fn fp_add(n: u64) {}\npub fn fp_mul(n: u64) {}\npub fn fp_sqr(n: u64) {}\npub fn fp_inv(n: u64) {}\npub fn word_op(n: u64) {}\n";
        let adapted = prime_ops_adapter(source);
        assert_eq!(adapted, PRIME_OPS_NOOP_SHIM);
        let adapted = std::str::from_utf8(&adapted).unwrap();
        assert!(!adapted.contains("\npub fn "));
        assert!(!adapted.contains("\npub struct "));
        assert_eq!(adapted.matches("pub(crate) fn ").count(), 6);
        assert_eq!(adapted.matches("pub(crate) struct ").count(), 1);
    }

    #[test]
    fn prime_operation_adapter_fails_closed_when_a_called_hook_is_missing() {
        let source = b"pub fn validating() -> ValidationGuard { todo!() }\npub fn fp_add(n: u64) {}\npub fn fp_mul(n: u64) {}\npub fn fp_sqr(n: u64) {}\npub fn fp_inv(n: u64) {}\n";
        assert!(prime_ops_adapter(source).is_empty());
    }

    #[test]
    fn curve_traits_adapter_emits_only_the_reviewed_private_forwarder() {
        let source = b"use crate::cryptanalysis::isogeny_class_search::is_probable_prime;\npub fn is_prime(n: &BigUint) -> bool {\n    is_probable_prime(&BigInt::from(n.clone()))\n}\n";
        let adapted = curve_traits_primality_adapter(source);
        assert_eq!(adapted, CURVE_TRAITS_PRIMALITY_SHIM);
        let adapted = std::str::from_utf8(&adapted).unwrap();
        assert!(!adapted.contains("\npub fn "));
        assert!(!adapted.contains("\npub mod "));
        assert!(adapted.contains("pub(crate) fn is_prime"));
        assert!(adapted.contains("pub(crate) mod arith"));
    }

    #[test]
    fn curve_traits_adapter_fails_closed_when_the_forwarder_changes() {
        let source = b"pub fn is_prime(n: &BigUint) -> bool { true }\n";
        assert!(curve_traits_primality_adapter(source).is_empty());
    }

    #[test]
    fn crate_import_adapter_requires_one_exact_replacement() {
        assert_eq!(
            crate_import_adapter(b"use crypto_lib::binary_ecc;\n"),
            b"use cryptanalysis_suite::binary_ecc;\n"
        );
        assert!(crate_import_adapter(b"use already_adapted::binary_ecc;\n").is_empty());
        assert!(crate_import_adapter(b"crypto_lib::a(); crypto_lib::b();\n").is_empty());
    }

    #[test]
    fn digest_mutations_fail_before_an_adapter_can_run() {
        let source = b"use crypto_lib::binary_ecc;\n";
        let mirror = b"use cryptanalysis_suite::binary_ecc;\n";
        let mut adapter_calls = 0;
        let mut errors = Vec::new();
        let mutated_source = b"use crypto_lib::binary_ecc; // mutation\n";
        if verify_digest("source.rs", &digest(source), mutated_source, &mut errors) {
            adapter_calls += 1;
            verify_pair(
                &record(CRATE_IMPORT_ADAPTER_MODE),
                mutated_source,
                mirror,
                &mut errors,
            );
        }
        assert_eq!(adapter_calls, 0);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].starts_with("source.rs: expected "));

        errors.clear();
        let mutated_mirror = b"use cryptanalysis_suite::binary_ecc; // mutation\n";
        if verify_digest("mirror.rs", &digest(mirror), mutated_mirror, &mut errors) {
            adapter_calls += 1;
            verify_pair(
                &record(CRATE_IMPORT_ADAPTER_MODE),
                source,
                mutated_mirror,
                &mut errors,
            );
        }
        assert_eq!(adapter_calls, 0);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].starts_with("mirror.rs: expected "));
    }

    #[test]
    fn crypto_checkout_head_must_match_the_manifest_implementation_commit() {
        let expected = "1".repeat(40);
        let mut errors = Vec::new();
        verify_source_head_value(&expected, &expected, &mut errors);
        assert!(errors.is_empty());

        let mutated = "2".repeat(40);
        verify_source_head_value(&expected, &mutated, &mut errors);
        assert_eq!(
            errors,
            [format!(
                "crypto checkout HEAD is {mutated}; source_implementation_commit is {expected}"
            )]
        );
    }

    #[test]
    fn schema_v4_rejects_deleting_a_required_record() {
        let mut files = REQUIRED_FILE_PAIRS
            .iter()
            .map(|(source, mirror)| {
                let mut item = record("exact");
                item.source_path = (*source).into();
                item.mirror_path = (*mirror).into();
                item
            })
            .collect::<Vec<_>>();
        files.retain(|record| {
            record.source_path != Path::new("src/prime_hyperelliptic/balanced_k2.rs")
        });
        let manifest = Manifest {
            schema_version: SCHEMA_VERSION.into(),
            source_repository: "https://example.invalid/source".into(),
            source_branch: "test".into(),
            source_implementation_commit: "0".repeat(40),
            source_baseline_commit: "0".repeat(40),
            captured_at: "test".into(),
            files,
        };
        let mut errors = Vec::new();
        validate_required_file_pairs(&manifest, &mut errors);
        assert_eq!(
            errors,
            ["missing required source-parity record src/prime_hyperelliptic/balanced_k2.rs -> suite/src/prime_hyperelliptic/balanced_k2.rs"]
        );
    }

    #[test]
    fn manifest_rejects_missing_per_file_source_revision() {
        let mut invalid = record("exact");
        invalid.source_commit.clear();
        let manifest = Manifest {
            schema_version: SCHEMA_VERSION.into(),
            source_repository: "https://example.invalid/source".into(),
            source_branch: "test".into(),
            source_implementation_commit: "0".repeat(40),
            source_baseline_commit: "0".repeat(40),
            captured_at: "test".into(),
            files: vec![invalid],
        };
        let mut errors = Vec::new();
        validate_manifest(&manifest, &mut errors);
        assert!(errors
            .iter()
            .any(|error| error.contains("source_commit must be a 40-character")));
    }

    #[test]
    fn missing_crypto_checkout_fails_closed() {
        let mut errors = Vec::new();
        assert!(read_source_revision(
            Path::new("definitely-missing-crypto-checkout"),
            &record("exact"),
            &mut errors,
        )
        .is_none());
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("read source.rs at"));
    }

    #[test]
    fn exact_mode_rejects_a_byte_difference() {
        let mut errors = Vec::new();
        verify_pair(&record("exact"), b"same", b"different", &mut errors);
        assert_eq!(errors, ["mirror.rs: bytes differ from crypto source"]);
    }

    #[test]
    fn repository_paths_cannot_escape_the_checkout() {
        assert!(is_relative_file_path(Path::new("suite/src/file.rs")));
        assert!(!is_relative_file_path(Path::new("../outside")));
        assert!(!is_relative_file_path(Path::new("/absolute")));
    }

    #[test]
    fn invalid_record_paths_are_not_read() {
        let mut invalid = record("exact");
        invalid.source_path = "../outside-source".into();
        invalid.mirror_path = "../outside-mirror".into();
        let manifest = Manifest {
            schema_version: SCHEMA_VERSION.into(),
            source_repository: "https://example.invalid/source".into(),
            source_branch: "test".into(),
            source_implementation_commit: "0".repeat(40),
            source_baseline_commit: "0".repeat(40),
            captured_at: "test".into(),
            files: vec![invalid],
        };
        let mut errors = Vec::new();
        verify_files(
            &manifest,
            Path::new("missing-repository"),
            Some(Path::new("missing-crypto")),
            &mut errors,
        );
        assert!(errors.is_empty());
    }
}
