//! **Generic hash-function attack framework**.
//!
//! Parallels what `cryptanalysis::boomerang` does for block ciphers:
//! a `HashFunction` trait + generic attack drivers that work against
//! any implementor.
//!
//! ## What's here
//!
//! 1. [`HashFunction`] — minimal trait every hash exposes: name,
//!    output bytes, block bytes (compression-function input width),
//!    and `hash(&[u8]) -> Vec<u8>`.  Hashes with a Merkle–Damgård
//!    structure additionally implement [`MerkleDamgardHash`] to
//!    expose the state and compression function used by length-
//!    extension / Joux multicollision.
//!
//! 2. [`length_extension_attack`] — given `H(secret || m)` and `len(secret)`,
//!    forge `H(secret || m || pad || suffix)` without knowing `secret`.
//!    The current adapters support MD4, MD5, SHA-1, and SHA-256 without
//!    HMAC-style wrapping. Other Merkle-Damgård hashes need adapters.
//!
//! 3. [`birthday_collision_search`] — generic √n collision finder
//!    over an `n`-bit-truncated hash.  Useful for falsifying claims
//!    about reduced-output hashes (truncation to 32, 40, 48 bits is
//!    practical on a laptop).
//!
//! 4. [`joux_multicollision`] — Antoine Joux's CRYPTO 2004
//!    multicollision: chain `t` independent collisions in an MD
//!    construction to produce `2^t` messages with the same digest at
//!    cost `t · birthday`.  Demonstrates that an `n`-bit MD hash
//!    does **not** provide `2^(n/2)` security against
//!    multicollisions, only against single collisions.
//!
//! 5. [`differential_bias`] — XOR `Δ` into the input and measure
//!    `|Pr[byte_i(H(x)) = byte_i(H(x⊕Δ))] − 1/256|` per output byte.
//!    An ideal hash gives bias near zero at sufficient sample count.
//!
//! For model-based differential/linear cryptanalysis of hash compression
//! functions and bit-level full-hash parity/differential scans with fresh
//! confirmations, see [`sym_techniques::hash::diff_linear`](crate::cryptanalysis::sym_techniques::hash::diff_linear)
//! and the `hash-diff-linear` command; [`unkeyed_hash_by_name`] exposes the
//! same adapter set to that engine.

use rand::rngs::StdRng;
use rand::{Rng, RngCore, SeedableRng};
use std::collections::HashMap;

/// Generic hash interface that every attack here consumes.
pub trait HashFunction: Send + Sync {
    fn name(&self) -> &'static str;
    /// Digest length in bytes.
    fn output_bytes(&self) -> usize;
    /// Compression-function block width in bytes (typically 64 for
    /// MD-class, 128 for SHA-512-class).
    fn block_bytes(&self) -> usize;
    /// Hash an arbitrary-length message.
    fn hash(&self, message: &[u8]) -> Vec<u8>;
}

/// Additional capability for Merkle–Damgård hashes — exposes the
/// internal compression state so length-extension / Joux can drive
/// the chain from a custom starting point.
pub trait MerkleDamgardHash: HashFunction {
    /// State element type after decoding the digest into the
    /// compression-function state.  Most MD hashes use `[u32; n]` or
    /// `[u64; n]`; we erase to `Vec<u8>` for uniformity.
    fn state_bytes(&self) -> usize {
        self.output_bytes()
    }
    /// Compress one block from a given state (encoded as bytes).
    /// `state.len()` must equal `self.state_bytes()`, `block.len()`
    /// must equal `self.block_bytes()`.
    fn compress(&self, state: &mut [u8], block: &[u8]);
    /// MD-Damgård padding for a message of total length
    /// `message_bytes`.  Returns the padding bytes only (not the
    /// message).  Most MD hashes use the same trailer:
    /// `0x80 || zeros || length-encoding`.
    fn padding_for_length(&self, message_bytes: usize) -> Vec<u8>;
}

// ── Concrete impls for our hash zoo ──────────────────────────────────

/// MD4 as a `HashFunction` + `MerkleDamgardHash`.
pub struct Md4;
impl HashFunction for Md4 {
    fn name(&self) -> &'static str {
        "MD4"
    }
    fn output_bytes(&self) -> usize {
        16
    }
    fn block_bytes(&self) -> usize {
        64
    }
    fn hash(&self, message: &[u8]) -> Vec<u8> {
        crate::hash::md4::md4(message).to_vec()
    }
}
impl MerkleDamgardHash for Md4 {
    fn compress(&self, state: &mut [u8], block: &[u8]) {
        let mut s = [0u32; 4];
        for i in 0..4 {
            s[i] = u32::from_le_bytes([
                state[4 * i],
                state[4 * i + 1],
                state[4 * i + 2],
                state[4 * i + 3],
            ]);
        }
        let mut b = [0u8; 64];
        b.copy_from_slice(block);
        crate::hash::md4::md4_compress(&mut s, &b);
        for i in 0..4 {
            state[4 * i..4 * i + 4].copy_from_slice(&s[i].to_le_bytes());
        }
    }
    fn padding_for_length(&self, message_bytes: usize) -> Vec<u8> {
        crate::hash::md4::md4_pad(&vec![0u8; message_bytes])[message_bytes..].to_vec()
    }
}

/// MD5 as a `HashFunction` + `MerkleDamgardHash`.
pub struct Md5;
impl HashFunction for Md5 {
    fn name(&self) -> &'static str {
        "MD5"
    }
    fn output_bytes(&self) -> usize {
        16
    }
    fn block_bytes(&self) -> usize {
        64
    }
    fn hash(&self, message: &[u8]) -> Vec<u8> {
        crate::hash::md5::md5(message).to_vec()
    }
}
impl MerkleDamgardHash for Md5 {
    fn compress(&self, state: &mut [u8], block: &[u8]) {
        let mut s = [0u32; 4];
        for i in 0..4 {
            s[i] = u32::from_le_bytes([
                state[4 * i],
                state[4 * i + 1],
                state[4 * i + 2],
                state[4 * i + 3],
            ]);
        }
        let mut b = [0u8; 64];
        b.copy_from_slice(block);
        crate::cryptanalysis::md5_differential::md5_compress(&mut s, &b, 64);
        for i in 0..4 {
            state[4 * i..4 * i + 4].copy_from_slice(&s[i].to_le_bytes());
        }
    }
    fn padding_for_length(&self, message_bytes: usize) -> Vec<u8> {
        crate::hash::md5::md5_pad(message_bytes)
    }
}

/// SHA-1 (from the reduced-round-capable cryptanalysis module, used
/// at the full 80 rounds) as a `HashFunction`.  The internal state is
/// `[u32; 5]` big-endian — different byte order than MD4/MD5.
pub struct Sha1;
impl HashFunction for Sha1 {
    fn name(&self) -> &'static str {
        "SHA-1"
    }
    fn output_bytes(&self) -> usize {
        20
    }
    fn block_bytes(&self) -> usize {
        64
    }
    fn hash(&self, message: &[u8]) -> Vec<u8> {
        crate::cryptanalysis::sha1_differential::sha1(message, 80).to_vec()
    }
}
impl MerkleDamgardHash for Sha1 {
    fn compress(&self, state: &mut [u8], block: &[u8]) {
        let mut s = [0u32; 5];
        for i in 0..5 {
            s[i] = u32::from_be_bytes([
                state[4 * i],
                state[4 * i + 1],
                state[4 * i + 2],
                state[4 * i + 3],
            ]);
        }
        let mut b = [0u8; 64];
        b.copy_from_slice(block);
        crate::cryptanalysis::sha1_differential::sha1_compress(&mut s, &b, 80);
        for i in 0..5 {
            state[4 * i..4 * i + 4].copy_from_slice(&s[i].to_be_bytes());
        }
    }
    fn padding_for_length(&self, message_bytes: usize) -> Vec<u8> {
        // SHA-1 padding: 0x80 || zeros || 8-byte big-endian bit-length.
        let bit_len = (message_bytes as u64).wrapping_mul(8);
        let mut out = vec![0x80u8];
        while (message_bytes + out.len()) % 64 != 56 {
            out.push(0);
        }
        out.extend_from_slice(&bit_len.to_be_bytes());
        out
    }
}

/// SHA-256 with its full digest exposed as the big-endian chaining state.
pub struct Sha256;
impl HashFunction for Sha256 {
    fn name(&self) -> &'static str {
        "SHA-256"
    }
    fn output_bytes(&self) -> usize {
        32
    }
    fn block_bytes(&self) -> usize {
        64
    }
    fn hash(&self, message: &[u8]) -> Vec<u8> {
        crate::hash::sha256(message).to_vec()
    }
}
impl MerkleDamgardHash for Sha256 {
    fn compress(&self, state: &mut [u8], block: &[u8]) {
        let mut words = [0u32; 8];
        for (i, word) in words.iter_mut().enumerate() {
            *word = u32::from_be_bytes(state[4 * i..4 * i + 4].try_into().unwrap());
        }
        crate::hash::sha256::compress(&mut words, block);
        for (i, word) in words.iter().enumerate() {
            state[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
        }
    }
    fn padding_for_length(&self, message_bytes: usize) -> Vec<u8> {
        let bit_len = (message_bytes as u64).wrapping_mul(8);
        let mut padding = vec![0x80];
        while (message_bytes + padding.len()) % 64 != 56 {
            padding.push(0);
        }
        padding.extend_from_slice(&bit_len.to_be_bytes());
        padding
    }
}

/// SHA-3 sponges support generic measurements here, with no
/// Merkle-Damgård length-extension step.
macro_rules! fixed_hash_adapter {
    ($name:ident, $label:literal, $output:expr, $rate:expr, $hash:path) => {
        pub struct $name;
        impl HashFunction for $name {
            fn name(&self) -> &'static str {
                $label
            }
            fn output_bytes(&self) -> usize {
                $output
            }
            fn block_bytes(&self) -> usize {
                $rate
            }
            fn hash(&self, message: &[u8]) -> Vec<u8> {
                $hash(message).to_vec()
            }
        }
    };
}
fixed_hash_adapter!(Sha3_224, "SHA-3-224", 28, 144, crate::hash::sha3_224);
fixed_hash_adapter!(Sha3_256, "SHA-3-256", 32, 136, crate::hash::sha3_256);
fixed_hash_adapter!(Sha3_384, "SHA-3-384", 48, 104, crate::hash::sha3_384);
fixed_hash_adapter!(Sha3_512, "SHA-3-512", 64, 72, crate::hash::sha3_512);

fixed_hash_adapter!(Sha224, "SHA-224", 28, 64, crate::hash::sha224);
fixed_hash_adapter!(Sha384, "SHA-384", 48, 128, crate::hash::sha384);
fixed_hash_adapter!(Sha512, "SHA-512", 64, 128, crate::hash::sha512);
fixed_hash_adapter!(Sha512_224, "SHA-512/224", 28, 128, crate::hash::sha512_224);
fixed_hash_adapter!(Sha512_256, "SHA-512/256", 32, 128, crate::hash::sha512_256);
fixed_hash_adapter!(Blake3, "BLAKE3", 32, 64, crate::hash::blake3_hash);
fixed_hash_adapter!(Sm3, "SM3", 32, 64, crate::hash::sm3);
fixed_hash_adapter!(Ripemd160, "RIPEMD-160", 20, 64, crate::hash::ripemd160);
fixed_hash_adapter!(
    Streebog256,
    "Streebog-256",
    32,
    64,
    crate::hash::streebog_256
);
fixed_hash_adapter!(
    Streebog512,
    "Streebog-512",
    64,
    64,
    crate::hash::streebog_512
);
fixed_hash_adapter!(Whirlpool, "Whirlpool", 64, 64, crate::hash::whirlpool);
fixed_hash_adapter!(Tiger, "Tiger", 24, 64, crate::hash::tiger);
fixed_hash_adapter!(Tiger2, "Tiger2", 24, 64, crate::hash::tiger2);

macro_rules! variable_hash_adapter {
    ($name:ident, $label:literal, $block:expr, $hash:path) => {
        pub struct $name(pub usize);
        impl HashFunction for $name {
            fn name(&self) -> &'static str {
                $label
            }
            fn output_bytes(&self) -> usize {
                self.0
            }
            fn block_bytes(&self) -> usize {
                $block
            }
            fn hash(&self, message: &[u8]) -> Vec<u8> {
                $hash(message, self.0)
            }
        }
    };
}
variable_hash_adapter!(Blake2b, "BLAKE2b", 128, crate::hash::blake2b);
variable_hash_adapter!(Blake2s, "BLAKE2s", 64, crate::hash::blake2s);
variable_hash_adapter!(Skein256, "Skein-256", 32, crate::hash::skein256);
variable_hash_adapter!(Skein512, "Skein-512", 64, crate::hash::skein512);
variable_hash_adapter!(Skein1024, "Skein-1024", 128, crate::hash::skein1024);

pub struct Cshake128 {
    pub output_bytes: usize,
    pub function_name: Vec<u8>,
    pub customization: Vec<u8>,
}
impl HashFunction for Cshake128 {
    fn name(&self) -> &'static str {
        "cSHAKE128"
    }
    fn output_bytes(&self) -> usize {
        self.output_bytes
    }
    fn block_bytes(&self) -> usize {
        168
    }
    fn hash(&self, message: &[u8]) -> Vec<u8> {
        crate::hash::cshake128(
            message,
            &self.function_name,
            &self.customization,
            self.output_bytes,
        )
    }
}

pub struct Cshake256 {
    pub output_bytes: usize,
    pub function_name: Vec<u8>,
    pub customization: Vec<u8>,
}
impl HashFunction for Cshake256 {
    fn name(&self) -> &'static str {
        "cSHAKE256"
    }
    fn output_bytes(&self) -> usize {
        self.output_bytes
    }
    fn block_bytes(&self) -> usize {
        136
    }
    fn hash(&self, message: &[u8]) -> Vec<u8> {
        crate::hash::cshake256(
            message,
            &self.function_name,
            &self.customization,
            self.output_bytes,
        )
    }
}

impl MerkleDamgardHash for Sha512 {
    fn compress(&self, state: &mut [u8], block: &[u8]) {
        let mut words = [0u64; 8];
        for (i, word) in words.iter_mut().enumerate() {
            *word = u64::from_be_bytes(state[8 * i..8 * i + 8].try_into().unwrap());
        }
        let block: &[u8; 128] = block.try_into().expect("SHA-512 block has 128 bytes");
        crate::hash::sha512::compress(&mut words, block);
        for (i, word) in words.iter().enumerate() {
            state[8 * i..8 * i + 8].copy_from_slice(&word.to_be_bytes());
        }
    }
    fn padding_for_length(&self, message_bytes: usize) -> Vec<u8> {
        let bit_len = (message_bytes as u128) * 8;
        let mut padding = vec![0x80];
        while (message_bytes + padding.len()) % 128 != 112 {
            padding.push(0);
        }
        padding.extend_from_slice(&bit_len.to_be_bytes());
        padding
    }
}

/// `MerkleDamgardHash` for the existing `fixed_hash_adapter!` RIPEMD-160
/// struct: the digest IS the compression state (five little-endian u32
/// words, the module's own finalize encoding), so the length-extension,
/// Joux and differential-bias attacks become reachable for it. Padding is
/// delegated to the module's shared `ripemd160_pad`.
impl MerkleDamgardHash for Ripemd160 {
    fn compress(&self, state: &mut [u8], block: &[u8]) {
        let mut s = [0u32; 5];
        for i in 0..5 {
            s[i] = u32::from_le_bytes([
                state[4 * i],
                state[4 * i + 1],
                state[4 * i + 2],
                state[4 * i + 3],
            ]);
        }
        let mut b = [0u8; 64];
        b.copy_from_slice(block);
        crate::hash::ripemd160::compress(&mut s, &b);
        for i in 0..5 {
            state[4 * i..4 * i + 4].copy_from_slice(&s[i].to_le_bytes());
        }
    }
    fn padding_for_length(&self, message_bytes: usize) -> Vec<u8> {
        crate::hash::ripemd160::ripemd160_pad(message_bytes)
    }
}

/// `MerkleDamgardHash` for the existing `fixed_hash_adapter!` Tiger struct
/// (original variant, pad byte 0x01): the digest IS the compression state
/// (three little-endian u64 words, the module's own finalize encoding).
/// Padding is delegated to the module's shared `tiger_pad`. Tiger2 is a
/// different padding (zeroed length field) and stays
/// `run_fixed_without_extension`.
impl MerkleDamgardHash for Tiger {
    fn compress(&self, state: &mut [u8], block: &[u8]) {
        let mut s = [0u64; 3];
        for i in 0..3 {
            let mut w = [0u8; 8];
            w.copy_from_slice(&state[8 * i..8 * i + 8]);
            s[i] = u64::from_le_bytes(w);
        }
        let mut b = [0u8; 64];
        b.copy_from_slice(block);
        crate::hash::tiger::compress(&mut s, &b);
        for i in 0..3 {
            state[8 * i..8 * i + 8].copy_from_slice(&s[i].to_le_bytes());
        }
    }
    fn padding_for_length(&self, message_bytes: usize) -> Vec<u8> {
        crate::hash::tiger::tiger_pad(message_bytes)
    }
}

/// A SHAKE XOF fixed at one output length for bounded generic analysis.
pub struct Shake128(pub usize);
impl HashFunction for Shake128 {
    fn name(&self) -> &'static str {
        "SHAKE128"
    }
    fn output_bytes(&self) -> usize {
        self.0
    }
    fn block_bytes(&self) -> usize {
        168
    }
    fn hash(&self, message: &[u8]) -> Vec<u8> {
        crate::hash::shake128(message, self.0)
    }
}

pub struct Shake256(pub usize);
impl HashFunction for Shake256 {
    fn name(&self) -> &'static str {
        "SHAKE256"
    }
    fn output_bytes(&self) -> usize {
        self.0
    }
    fn block_bytes(&self) -> usize {
        136
    }
    fn hash(&self, message: &[u8]) -> Vec<u8> {
        crate::hash::shake256(message, self.0)
    }
}

// ── Empirical adapter registry ────────────────────────────────────────

/// Canonical names of the unkeyed hashes reachable through [`unkeyed_hash_by_name`].
pub const UNKEYED_HASH_NAMES: &[&str] = &[
    "md4",
    "md5",
    "sha1",
    "sha224",
    "sha256",
    "sha384",
    "sha512",
    "sha512-224",
    "sha512-256",
    "sha3-224",
    "sha3-256",
    "sha3-384",
    "sha3-512",
    "shake128",
    "shake256",
    "cshake128",
    "cshake256",
    "blake2b",
    "blake2s",
    "blake3",
    "skein256",
    "skein512",
    "skein1024",
    "sm3",
    "ripemd160",
    "streebog-256",
    "streebog-512",
    "whirlpool",
    "tiger",
    "tiger2",
];

/// Build the [`HashFunction`] adapter for a normalized unkeyed hash name.
/// Variable-output hashes take `output_bytes` (required for SHAKE, cSHAKE
/// and Skein, optional for BLAKE2 as in `hash-auto`); cSHAKE also accepts
/// the function-name and customization byte strings. The name spellings
/// match `hash-auto` (lowercase with `_` normalized to `-`).
pub fn unkeyed_hash_by_name(
    name: &str,
    output_bytes: Option<usize>,
    function_name: &[u8],
    customization: &[u8],
) -> Result<Box<dyn HashFunction>, String> {
    let normalized = name.trim().to_ascii_lowercase().replace('_', "-");
    let key: &str = match normalized.as_str() {
        "sha-1" => "sha1",
        "sha-224" => "sha224",
        "sha-256" => "sha256",
        "sha-384" => "sha384",
        "sha-512" => "sha512",
        "sha-512-224" => "sha512-224",
        "sha-512-256" => "sha512-256",
        "sha-3-224" => "sha3-224",
        "sha-3-256" => "sha3-256",
        "sha-3-384" => "sha3-384",
        "sha-3-512" => "sha3-512",
        "shake-128" => "shake128",
        "shake-256" => "shake256",
        "cshake-128" => "cshake128",
        "cshake-256" => "cshake256",
        "skein-256" => "skein256",
        "skein-512" => "skein512",
        "skein-1024" => "skein1024",
        "ripemd-160" => "ripemd160",
        "streebog256" => "streebog-256",
        "streebog512" => "streebog-512",
        other => other,
    };
    let cshake = matches!(key, "cshake128" | "cshake256");
    if !cshake && (!function_name.is_empty() || !customization.is_empty()) {
        return Err("function name and customization apply only to cSHAKE".into());
    }
    let variable = matches!(
        key,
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
    if !variable && output_bytes.is_some() {
        return Err(format!(
            "--output-bytes applies only to variable-output hashes, not '{key}'"
        ));
    }
    let len = output_bytes.unwrap_or(match key {
        "blake2b" => 64,
        "blake2s" => 32,
        "skein256" => 32,
        "skein512" => 64,
        "skein1024" => 128,
        _ => 0,
    });
    let check = |range: std::ops::RangeInclusive<usize>, what: &str| -> Result<usize, String> {
        if range.contains(&len) {
            Ok(len)
        } else {
            Err(format!(
                "{what} output length must be in {}..={}, got {len}",
                range.start(),
                range.end()
            ))
        }
    };
    let boxed: Box<dyn HashFunction> = match key {
        "md4" => Box::new(Md4),
        "md5" => Box::new(Md5),
        "sha1" => Box::new(Sha1),
        "sha224" => Box::new(Sha224),
        "sha256" => Box::new(Sha256),
        "sha384" => Box::new(Sha384),
        "sha512" => Box::new(Sha512),
        "sha512-224" => Box::new(Sha512_224),
        "sha512-256" => Box::new(Sha512_256),
        "sha3-224" => Box::new(Sha3_224),
        "sha3-256" => Box::new(Sha3_256),
        "sha3-384" => Box::new(Sha3_384),
        "sha3-512" => Box::new(Sha3_512),
        "shake128" => Box::new(Shake128(check(1..=64, "SHAKE128")?)),
        "shake256" => Box::new(Shake256(check(1..=64, "SHAKE256")?)),
        "cshake128" => Box::new(Cshake128 {
            output_bytes: check(1..=64, "cSHAKE128")?,
            function_name: function_name.to_vec(),
            customization: customization.to_vec(),
        }),
        "cshake256" => Box::new(Cshake256 {
            output_bytes: check(1..=64, "cSHAKE256")?,
            function_name: function_name.to_vec(),
            customization: customization.to_vec(),
        }),
        "blake2b" => Box::new(Blake2b(check(1..=64, "BLAKE2b")?)),
        "blake2s" => Box::new(Blake2s(check(1..=32, "BLAKE2s")?)),
        "blake3" => Box::new(Blake3),
        "skein256" => Box::new(Skein256(check(1..=64, "Skein-256")?)),
        "skein512" => Box::new(Skein512(check(1..=64, "Skein-512")?)),
        "skein1024" => Box::new(Skein1024(check(1..=64, "Skein-1024")?)),
        "sm3" => Box::new(Sm3),
        "ripemd160" => Box::new(Ripemd160),
        "streebog-256" => Box::new(Streebog256),
        "streebog-512" => Box::new(Streebog512),
        "whirlpool" => Box::new(Whirlpool),
        "tiger" => Box::new(Tiger),
        "tiger2" => Box::new(Tiger2),
        _ => {
            return Err(format!(
                "unknown unkeyed hash '{name}' (see unkeyed_hash_names / hash-auto)"
            ))
        }
    };
    Ok(boxed)
}

// ── Attack 1: length extension ───────────────────────────────────────

/// **Length-extension attack** on an MD-Damgård hash.  Given
/// `digest = H(secret || message)` and the length of `secret || message`
/// in bytes, forge `H(secret || message || pad || suffix)` without
/// knowing `secret`.
///
/// Returns `(forged_digest, glue_padding)`.  The attacker's effective
/// extended message that produces `forged_digest` is
/// `message || glue_padding || suffix`.
///
/// Works against any [`MerkleDamgardHash`] without HMAC-style wrapping
/// — i.e., the bare hash used as `H(secret || data)` MAC, which is
/// broken by design.
pub fn length_extension_attack<H: MerkleDamgardHash>(
    hash: &H,
    digest_after_prefix: &[u8],
    prefix_bytes: usize,
    suffix: &[u8],
) -> (Vec<u8>, Vec<u8>) {
    assert_eq!(digest_after_prefix.len(), hash.output_bytes());
    // Glue padding: the bytes that the hash would have appended to
    // `prefix` to complete the block before processing `suffix`.
    let glue = hash.padding_for_length(prefix_bytes);
    let mut state = digest_after_prefix.to_vec();
    // Process `suffix` through the compression function, with a fake
    // "prefix length" of `prefix_bytes + glue.len() + suffix.len()`
    // baked into the final padding.
    let virtual_prefix = prefix_bytes + glue.len();
    let mut padded_suffix = suffix.to_vec();
    let new_total = virtual_prefix + suffix.len();
    padded_suffix.extend_from_slice(&hash.padding_for_length(new_total));
    for chunk in padded_suffix.chunks(hash.block_bytes()) {
        hash.compress(&mut state, chunk);
    }
    (state, glue)
}

// ── Attack 2: birthday collision search ──────────────────────────────

/// **Birthday-paradox collision search** over a hash truncated to
/// `truncate_bits` bits.  Expected `≈ √(2^truncate_bits) ≈ 2^(b/2)`
/// trials.  Practical for `truncate_bits ≤ 48` on a laptop.
///
/// Returns `Some((m1, m2, digest))` on collision, `None` on giving up.
pub fn birthday_collision_search<H: HashFunction>(
    hash: &H,
    truncate_bits: u32,
    max_trials: usize,
    seed: u64,
) -> Option<(Vec<u8>, Vec<u8>, Vec<u8>)> {
    assert!(truncate_bits as usize <= hash.output_bytes() * 8);
    let truncate_bytes = (truncate_bits as usize).div_ceil(8);
    let mut rng = StdRng::seed_from_u64(seed);
    let mut seen: HashMap<Vec<u8>, Vec<u8>> = HashMap::new();
    for _ in 0..max_trials {
        let msg_len = 16 + (rng.gen::<u32>() % 32) as usize;
        let mut m = vec![0u8; msg_len];
        rng.fill_bytes(&mut m);
        let mut d = hash.hash(&m);
        d.truncate(truncate_bytes);
        // Mask off any leftover bits in the final byte if truncate_bits
        // isn't a multiple of 8.
        let leftover = (truncate_bytes * 8) as u32 - truncate_bits;
        if leftover > 0 {
            if let Some(last) = d.last_mut() {
                *last &= 0xFFu8 >> leftover;
            }
        }
        if let Some(prev) = seen.get(&d) {
            if prev != &m {
                return Some((prev.clone(), m, d));
            }
        }
        seen.insert(d, m);
    }
    None
}

// ── Attack 3: Joux multicollision (CRYPTO 2004) ──────────────────────

/// **Joux multicollision in a reduced-state MD construction**. The
/// compression output is truncated to `truncate_bits` after *every* block,
/// with the remaining state bits cleared before the next compression.
/// Chains `t` block-level collisions to produce `2^t` paths with the same
/// reduced state at every merge. This does not produce a multicollision for
/// the full-width hash or for a hash truncated only after finalization.
///
/// Returns the chain of `t` `(block_a, block_b)` colliding pairs.
/// Any combination of choosing one from each pair reaches the same final
/// reduced state when replayed from the reduced `H(empty)` starting state.
///
/// A 16-bit state makes a short chain practical in a bounded demonstration.
pub fn joux_multicollision<H: MerkleDamgardHash>(
    hash: &H,
    truncate_bits: u32,
    chain_length: usize,
    max_trials_per_block: usize,
    seed: u64,
) -> Option<Vec<(Vec<u8>, Vec<u8>)>> {
    assert!(truncate_bits as usize <= hash.state_bytes() * 8);
    let bb = hash.block_bytes();
    let mut state = hash.hash(&[])[..hash.state_bytes()].to_vec();
    truncate_compression_state(&mut state, truncate_bits);

    let mut rng = StdRng::seed_from_u64(seed);
    let mut chain = Vec::with_capacity(chain_length);
    for _ in 0..chain_length {
        let mut seen: HashMap<Vec<u8>, Vec<u8>> = HashMap::new();
        let mut found: Option<(Vec<u8>, Vec<u8>)> = None;
        for _ in 0..max_trials_per_block {
            let mut b = vec![0u8; bb];
            rng.fill_bytes(&mut b);
            let mut key = state.clone();
            hash.compress(&mut key, &b);
            truncate_compression_state(&mut key, truncate_bits);
            if let Some(prev) = seen.get(&key) {
                if prev != &b {
                    found = Some((prev.clone(), b));
                    break;
                }
            }
            seen.insert(key, b);
        }
        let (a, b) = found?;
        // Both branches now produce precisely the same reduced state.
        hash.compress(&mut state, &a);
        truncate_compression_state(&mut state, truncate_bits);
        chain.push((a, b));
    }
    Some(chain)
}

fn truncate_compression_state(state: &mut [u8], bits: u32) {
    let bytes = (bits as usize).div_ceil(8);
    if bytes > 0 && !bits.is_multiple_of(8) {
        state[bytes - 1] &= 0xFFu8 >> (8 - bits % 8);
    }
    state[bytes..].fill(0);
}

// ── Attack 4: differential bias ──────────────────────────────────────

/// **Differential bias** measurement.  For each output byte,
/// estimate `Pr[H(x)_i = H(x ⊕ Δ)_i]` over `n_samples` random `x`.
/// Returns one bias-per-byte vector.  An ideal hash gives all biases
/// ≈ 0; reduced-round MD4/MD5/SHA-1 give a non-zero signature.
///
/// Used by the auto-hash-attack runner to flag "obviously broken at
/// round count r" cipher variants.
pub fn differential_bias<H: HashFunction>(
    hash: &H,
    delta: &[u8],
    message_len: usize,
    n_samples: usize,
    seed: u64,
) -> Vec<f64> {
    assert!(delta.len() <= message_len);
    let mut rng = StdRng::seed_from_u64(seed);
    let mut matches = vec![0u64; hash.output_bytes()];
    for _ in 0..n_samples {
        let mut x = vec![0u8; message_len];
        rng.fill_bytes(&mut x);
        let mut y = x.clone();
        for i in 0..delta.len() {
            y[i] ^= delta[i];
        }
        let hx = hash.hash(&x);
        let hy = hash.hash(&y);
        for i in 0..hash.output_bytes() {
            if hx[i] == hy[i] {
                matches[i] += 1;
            }
        }
    }
    matches
        .iter()
        .map(|&m| {
            let p = m as f64 / n_samples as f64;
            (p - 1.0 / 256.0).abs()
        })
        .collect()
}

// ── Auto-hash-attack runner ──────────────────────────────────────────

/// Auto-run all generic attacks against the named hash.  Mirrors
/// `cryptanalysis::auto_attack` for block ciphers.  Returns a Markdown
/// report.
pub fn auto_hash_attack(hash_name: &str) -> Result<String, String> {
    auto_hash_attack_with_output_bytes(hash_name, None)
}

/// Configurable digests require a bounded output length for generic analysis.
pub fn auto_hash_attack_with_output_bytes(
    hash_name: &str,
    output_bytes: Option<usize>,
) -> Result<String, String> {
    auto_hash_attack_with_options(hash_name, output_bytes, &[], &[])
}

pub fn auto_hash_attack_with_options(
    hash_name: &str,
    output_bytes: Option<usize>,
    function_name: &[u8],
    customization: &[u8],
) -> Result<String, String> {
    let normalized = hash_name.to_ascii_lowercase().replace('_', "-");
    let hash_name = normalized.as_str();
    let cshake = matches!(hash_name, "cshake128" | "cshake256");
    if !cshake && (!function_name.is_empty() || !customization.is_empty()) {
        return Err("function name and customization apply only to cSHAKE".into());
    }
    let configured_len = match hash_name {
        "shake128" | "shake-128" | "shake256" | "shake-256" | "cshake128" | "cshake256"
        | "skein256" | "skein512" | "skein1024" => match output_bytes {
            Some(length @ 1..=64) => length,
            _ => {
                return Err(
                    "SHAKE, cSHAKE, and Skein hash-auto require --output-bytes in 1..=64".into(),
                )
            }
        },
        "blake2b" => match output_bytes {
            None => 64,
            Some(length @ 1..=64) => length,
            _ => return Err("BLAKE2b hash-auto --output-bytes must be in 1..=64".into()),
        },
        "blake2s" => match output_bytes {
            None => 32,
            Some(length @ 1..=32) => length,
            _ => return Err("BLAKE2s hash-auto --output-bytes must be in 1..=32".into()),
        },
        _ => {
            if output_bytes.is_some() {
                return Err(
                    "--output-bytes applies only to SHAKE, cSHAKE, BLAKE2, and Skein".into(),
                );
            }
            0
        }
    };
    let variable = matches!(
        hash_name,
        "shake128"
            | "shake-128"
            | "shake256"
            | "shake-256"
            | "cshake128"
            | "cshake256"
            | "blake2b"
            | "blake2s"
            | "skein256"
            | "skein512"
            | "skein1024"
    );
    let mut md = String::new();
    md.push_str(&format!(
        "# Auto-hash-cryptanalysis: `{}`{}\n\n",
        hash_name,
        if variable {
            format!(" ({} output bytes)", configured_len)
        } else {
            String::new()
        }
    ));
    if cshake {
        md.push_str(&format!(
            "- cSHAKE function name (hex): `{}`\n- customization (hex): `{}`\n\n",
            hex(function_name),
            hex(customization)
        ));
    }

    // ── Length-extension (MD-Damgård only) ────────────────────────
    let lex_result: String;
    match hash_name {
        "md4" => {
            lex_result = run_length_extension(&Md4);
            md.push_str(&lex_result);
            md.push_str(&run_birthday(&Md4, 32, 200_000));
            md.push_str(&run_differential(&Md4));
        }
        "md5" => {
            lex_result = run_length_extension(&Md5);
            md.push_str(&lex_result);
            md.push_str(&run_birthday(&Md5, 32, 200_000));
            md.push_str(&run_differential(&Md5));
        }
        "sha1" => {
            lex_result = run_length_extension(&Sha1);
            md.push_str(&lex_result);
            md.push_str(&run_birthday(&Sha1, 32, 200_000));
            md.push_str(&run_differential(&Sha1));
        }
        "sha256" | "sha-256" => {
            md.push_str(&run_length_extension(&Sha256));
            md.push_str(&run_birthday(&Sha256, 32, 200_000));
            md.push_str(&run_differential(&Sha256));
        }
        "sha224" | "sha-224" => md.push_str(&run_fixed_without_extension(&Sha224)),
        "sha384" | "sha-384" => md.push_str(&run_fixed_without_extension(&Sha384)),
        "sha512" | "sha-512" => {
            md.push_str(&run_length_extension(&Sha512));
            md.push_str(&run_birthday(&Sha512, 32, 200_000));
            md.push_str(&run_differential(&Sha512));
        }
        "sha512-224" | "sha-512-224" => md.push_str(&run_fixed_without_extension(&Sha512_224)),
        "sha512-256" | "sha-512-256" => md.push_str(&run_fixed_without_extension(&Sha512_256)),
        "blake3" => md.push_str(&run_fixed_without_extension(&Blake3)),
        "sha3-224" | "sha-3-224" => md.push_str(&run_sponge(&Sha3_224)),
        "sha3" | "sha-3" | "sha3-256" | "sha-3-256" => md.push_str(&run_sponge(&Sha3_256)),
        "sha3-384" | "sha-3-384" => md.push_str(&run_sponge(&Sha3_384)),
        "sha3-512" | "sha-3-512" => md.push_str(&run_sponge(&Sha3_512)),
        "shake128" | "shake-128" => md.push_str(&run_sponge(&Shake128(configured_len))),
        "shake256" | "shake-256" => md.push_str(&run_sponge(&Shake256(configured_len))),
        "cshake128" => md.push_str(&run_sponge(&Cshake128 {
            output_bytes: configured_len,
            function_name: function_name.to_vec(),
            customization: customization.to_vec(),
        })),
        "cshake256" => md.push_str(&run_sponge(&Cshake256 {
            output_bytes: configured_len,
            function_name: function_name.to_vec(),
            customization: customization.to_vec(),
        })),
        "blake2b" => md.push_str(&run_fixed_without_extension(&Blake2b(configured_len))),
        "blake2s" => md.push_str(&run_fixed_without_extension(&Blake2s(configured_len))),
        "skein256" => md.push_str(&run_fixed_without_extension(&Skein256(configured_len))),
        "skein512" => md.push_str(&run_fixed_without_extension(&Skein512(configured_len))),
        "skein1024" => md.push_str(&run_fixed_without_extension(&Skein1024(configured_len))),
        "sm3" => md.push_str(&run_fixed_without_extension(&Sm3)),
        "ripemd160" | "ripemd-160" => {
            md.push_str(&run_length_extension(&Ripemd160));
            md.push_str(&run_birthday(&Ripemd160, 32, 200_000));
            md.push_str(&run_differential(&Ripemd160));
        }
        "streebog-256" => md.push_str(&run_fixed_without_extension(&Streebog256)),
        "streebog-512" => md.push_str(&run_fixed_without_extension(&Streebog512)),
        "whirlpool" => md.push_str(&run_fixed_without_extension(&Whirlpool)),
        "tiger" => {
            md.push_str(&run_length_extension(&Tiger));
            md.push_str(&run_birthday(&Tiger, 32, 200_000));
            md.push_str(&run_differential(&Tiger));
        }
        "tiger2" => md.push_str(&run_fixed_without_extension(&Tiger2)),
        _ => {
            return Err(format!(
                "unknown hash '{}'; use a name accepted by crax hash (except keyed modes)",
                hash_name
            ));
        }
    }
    Ok(md)
}

fn run_fixed_without_extension<H: HashFunction>(hash: &H) -> String {
    let mut report = format!(
        "## Length extension\n\n{} has no length-extension adapter in this command. This does not establish resistance to length extension.\n\n",
        hash.name()
    );
    report.push_str(&run_birthday(
        hash,
        (hash.output_bytes() * 8).min(32) as u32,
        200_000,
    ));
    report.push_str(&run_differential(hash));
    report
}

fn run_sponge<H: HashFunction>(hash: &H) -> String {
    let mut report = format!(
        "## Length extension\n\n{} uses a sponge construction; Merkle-Damgård length extension does not apply.\n\n",
        hash.name()
    );
    report.push_str(&run_birthday(
        hash,
        (hash.output_bytes() * 8).min(32) as u32,
        200_000,
    ));
    report.push_str(&run_differential(hash));
    report
}

fn run_length_extension<H: MerkleDamgardHash>(hash: &H) -> String {
    let mut md = String::from("## Length-extension attack\n\n");
    let secret = b"secret-key-the-attacker-doesnt-know";
    let original_message = b":user=alice&role=guest";
    let suffix = b"&role=admin";
    let combined = [&secret[..], &original_message[..]].concat();
    let target_digest = hash.hash(&combined);
    let (forged_digest, glue) =
        length_extension_attack(hash, &target_digest, combined.len(), suffix);
    // Verify: the forged extended message is original_message || glue || suffix,
    // and its hash under (secret || ·) should equal forged_digest.
    let mut full = Vec::new();
    full.extend_from_slice(&secret[..]);
    full.extend_from_slice(&original_message[..]);
    full.extend_from_slice(&glue);
    full.extend_from_slice(&suffix[..]);
    let actual = hash.hash(&full);
    let ok = actual == forged_digest;
    md.push_str(&format!(
        "- original H(secret || msg) = {}\n\
         - forged H(secret || msg || pad || \"{}\") = {}\n\
         - actual H of forged message = {}\n\
         - **attack succeeds**: {}\n\n",
        hex(&target_digest),
        String::from_utf8_lossy(suffix),
        hex(&forged_digest),
        hex(&actual),
        if ok { "✓" } else { "✗" },
    ));
    md
}

fn run_birthday<H: HashFunction>(hash: &H, truncate_bits: u32, max_trials: usize) -> String {
    let mut md = format!(
        "## Birthday-collision search (truncate to {} bits)\n\n- seed: `0xC0FFEE`; maximum trials: {}\n\n",
        truncate_bits, max_trials
    );
    let t0 = std::time::Instant::now();
    let result = birthday_collision_search(hash, truncate_bits, max_trials, 0xC0FFEE);
    let elapsed = t0.elapsed().as_millis();
    match result {
        Some((m1, m2, d)) => {
            md.push_str(&format!(
                "- found collision in {} ms\n\
                 - m1 ({} B) hex: `{}`\n\
                 - m2 ({} B) hex: `{}`\n\
                 - shared {}-bit digest prefix: `{}`\n\n",
                elapsed,
                m1.len(),
                hex(&m1),
                m2.len(),
                hex(&m2),
                truncate_bits,
                hex(&d),
            ));
        }
        None => {
            md.push_str(&format!(
                "- no collision in {} trials ({} ms)\n\n",
                max_trials, elapsed
            ));
        }
    }
    md
}

fn run_differential<H: HashFunction>(hash: &H) -> String {
    let mut md = String::from("## Differential bias\n\n");
    // Single-bit flip at position 0.
    let delta = vec![0x01u8];
    let biases = differential_bias(hash, &delta, 16, 4096, 1);
    let mean_bias = biases.iter().sum::<f64>() / biases.len() as f64;
    let max_bias = biases.iter().cloned().fold(0.0f64, f64::max);
    md.push_str(&format!(
        "- delta = 0x01 (single-bit flip at byte 0)\n\
         - mean per-byte bias over 4096 trials: {:.4}\n\
         - max per-byte bias: {:.4}\n\
         - ideal hash baseline: ≈ 0\n\n",
        mean_bias, max_bias,
    ));
    md
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

// ── Tests ────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    /// Length extension works on MD4.
    #[test]
    fn length_extension_md4() {
        let h = Md4;
        let secret = b"secret123";
        let msg = b"&q=hello";
        let suffix = b"&admin=1";
        let combined = [&secret[..], &msg[..]].concat();
        let target = h.hash(&combined);
        let (forged, glue) = length_extension_attack(&h, &target, combined.len(), suffix);
        let mut actual_input = Vec::new();
        actual_input.extend_from_slice(secret);
        actual_input.extend_from_slice(msg);
        actual_input.extend_from_slice(&glue);
        actual_input.extend_from_slice(suffix);
        assert_eq!(h.hash(&actual_input), forged);
    }

    /// Length extension works on MD5.
    #[test]
    fn length_extension_md5() {
        let h = Md5;
        let secret = b"key";
        let msg = b"&user=bob";
        let suffix = b"&admin=true";
        let combined = [&secret[..], &msg[..]].concat();
        let target = h.hash(&combined);
        let (forged, glue) = length_extension_attack(&h, &target, combined.len(), suffix);
        let mut actual_input = Vec::new();
        actual_input.extend_from_slice(secret);
        actual_input.extend_from_slice(msg);
        actual_input.extend_from_slice(&glue);
        actual_input.extend_from_slice(suffix);
        assert_eq!(h.hash(&actual_input), forged);
    }

    /// Length extension works on SHA-1.
    #[test]
    fn length_extension_sha1() {
        let h = Sha1;
        let secret = b"sha1-secret";
        let msg = b"data";
        let suffix = b"extra";
        let combined = [&secret[..], &msg[..]].concat();
        let target = h.hash(&combined);
        let (forged, glue) = length_extension_attack(&h, &target, combined.len(), suffix);
        let mut actual_input = Vec::new();
        actual_input.extend_from_slice(secret);
        actual_input.extend_from_slice(msg);
        actual_input.extend_from_slice(&glue);
        actual_input.extend_from_slice(suffix);
        assert_eq!(h.hash(&actual_input), forged);
    }

    #[test]
    fn length_extension_sha256() {
        let h = Sha256;
        let secret = b"sha256-secret";
        let msg = b"data";
        let suffix = b"&admin=1";
        let combined = [&secret[..], &msg[..]].concat();
        let target = h.hash(&combined);
        let (forged, glue) = length_extension_attack(&h, &target, combined.len(), suffix);
        let actual_input = [&combined[..], &glue[..], &suffix[..]].concat();
        assert_eq!(h.hash(&actual_input), forged);
    }

    /// Length extension works on RIPEMD-160 through the new
    /// `MerkleDamgardHash` impl, cross-checked against the module's own
    /// one-shot chaining (the independent ground truth for the digest).
    #[test]
    fn length_extension_ripemd160() {
        let h = Ripemd160;
        let secret = b"ripemd-secret";
        let msg = b"data";
        let suffix = b"&admin=1";
        let combined = [&secret[..], &msg[..]].concat();
        let target = h.hash(&combined);
        assert_eq!(
            target,
            crate::hash::ripemd160::ripemd160(&combined).to_vec(),
            "adapter hash equals the module one-shot"
        );
        let (forged, glue) = length_extension_attack(&h, &target, combined.len(), suffix);
        let actual_input = [&combined[..], &glue[..], &suffix[..]].concat();
        assert_eq!(h.hash(&actual_input), forged);
        assert_eq!(
            forged,
            crate::hash::ripemd160::ripemd160(&actual_input).to_vec(),
            "forged digest equals the module one-shot of the forged message"
        );
    }

    /// Length extension works on Tiger (original variant) through the new
    /// `MerkleDamgardHash` impl, cross-checked against the module one-shot.
    #[test]
    fn length_extension_tiger() {
        let h = Tiger;
        let secret = b"tiger-secret";
        let msg = b"data";
        let suffix = b"&admin=1";
        let combined = [&secret[..], &msg[..]].concat();
        let target = h.hash(&combined);
        assert_eq!(
            target,
            crate::hash::tiger::tiger(&combined).to_vec(),
            "adapter hash equals the module one-shot"
        );
        let (forged, glue) = length_extension_attack(&h, &target, combined.len(), suffix);
        let actual_input = [&combined[..], &glue[..], &suffix[..]].concat();
        assert_eq!(h.hash(&actual_input), forged);
        assert_eq!(
            forged,
            crate::hash::tiger::tiger(&actual_input).to_vec(),
            "forged digest equals the module one-shot of the forged message"
        );
    }

    /// The Joux multicollision search reaches both new adapters through the
    /// same compress/state contract (bounded 16-bit truncated search).
    #[test]
    fn joux_multicollision_reaches_ripemd160_and_tiger() {
        let chain =
            joux_multicollision(&Ripemd160, 16, 2, 200_000, 7).expect("2-chain on 16-bit state");
        assert_eq!(chain.len(), 2);
        let chain =
            joux_multicollision(&Tiger, 16, 2, 200_000, 7).expect("2-chain on 16-bit state");
        assert_eq!(chain.len(), 2);
    }

    #[test]
    fn sha3_generic_adapter_matches_known_digest() {
        assert_eq!(Sha3_224.block_bytes(), 144);
        assert_eq!(Sha3_256.block_bytes(), 136);
        assert_eq!(Sha3_384.block_bytes(), 104);
        assert_eq!(Sha3_512.block_bytes(), 72);
        assert_eq!(
            hex(&Sha3_224.hash(b"abc")),
            "e642824c3f8cf24ad09234ee7d3c766fc9a3a5168d0c94ad73b46fdf"
        );
        assert_eq!(
            hex(&Sha3_256.hash(b"abc")),
            "3a985da74fe225b2045c172d6bd390bd855f086e3e9d525b46bfe24511431532"
        );
        assert_eq!(hex(&Sha3_384.hash(b"abc")), "ec01498288516fc926459f58e2c6ad8df9b473cb0fc08c2596da7cf0e49be4b298d88cea927ac7f539f1edf228376d25");
        assert_eq!(hex(&Sha3_512.hash(b"abc")), "b751850b1a57168a5693cd924b6b096e08f621827444f70d884f5d0240d2712e10e116e9192af3c91a7ec57647e3934057340b4cf408d5a56592f8274eec53f0");
    }

    /// Birthday-attack on 24-bit-truncated MD5 finds a collision in
    /// well under 200k trials (expected ~4k).
    #[test]
    fn birthday_collision_truncated_md5() {
        let h = Md5;
        let result = birthday_collision_search(&h, 24, 200_000, 42);
        let (m1, m2, d) = result.expect("24-bit MD5 collision should be findable");
        assert_ne!(m1, m2);
        assert_eq!(h.hash(&m1)[..3], d[..3]);
        assert_eq!(h.hash(&m2)[..3], d[..3]);
    }

    /// Every branch must merge after each reduced-state compression.
    #[test]
    fn joux_multicollision_md5_chain_of_3() {
        let h = Md5;
        let chain = joux_multicollision(&h, 16, 3, 100_000, 7);
        let chain = chain.expect("3-chain collision should be findable on 16-bit MD5");
        assert_eq!(chain.len(), 3);
        for (a, b) in &chain {
            assert_eq!(a.len(), 64);
            assert_eq!(b.len(), 64);
            assert_ne!(a, b);
        }
        let mut final_states = Vec::new();
        for choices in 0..(1 << chain.len()) {
            let mut state = h.hash(&[])[..h.state_bytes()].to_vec();
            truncate_compression_state(&mut state, 16);
            for (index, (a, b)) in chain.iter().enumerate() {
                h.compress(&mut state, if choices & (1 << index) == 0 { a } else { b });
                truncate_compression_state(&mut state, 16);
            }
            final_states.push(state);
        }
        assert!(final_states.iter().all(|state| state == &final_states[0]));
    }

    /// Differential-bias measurement runs end-to-end and returns the
    /// expected number of per-byte readings.
    #[test]
    fn differential_bias_returns_per_byte_vector() {
        let h = Md5;
        let biases = differential_bias(&h, &[0x01], 16, 256, 1);
        assert_eq!(biases.len(), 16);
        // Each bias should be in [0, 1].
        for b in &biases {
            assert!(*b >= 0.0 && *b <= 1.0);
        }
    }

    /// Auto-hash-attack runner produces a non-empty Markdown report.
    #[test]
    fn auto_hash_attack_md5_renders() {
        let md = auto_hash_attack("md5").expect("md5 should be registered");
        assert!(md.contains("Length-extension attack"));
        assert!(md.contains("Birthday-collision search"));
        assert!(md.contains("Differential bias"));
    }

    /// Auto-hash-attack rejects unknown hash names.
    #[test]
    fn auto_hash_attack_rejects_unknown() {
        assert!(auto_hash_attack("not-a-hash").is_err());
    }

    #[test]
    fn shake_and_blake3_adapters_match_public_vectors() {
        assert_eq!(
            hex(&Shake128(32).hash(b"")),
            "7f9c2ba4e88f827d616045507605853ed73b8093f6efbc88eb1a6eacfa66ef26"
        );
        assert_eq!(
            hex(&Shake256(32).hash(b"abc")),
            "483366601360a8771c6863080cc4114d8db44530f8f1e1ee4f94ea37e78b5739"
        );
        assert_eq!(
            hex(&Blake3.hash(b"")),
            "af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262"
        );
    }

    #[test]
    fn sha512_length_extension_replays_against_hidden_prefix() {
        let hash = Sha512;
        let secret = b"hidden-prefix";
        let message = b"&role=reader";
        let suffix = b"&role=admin";
        let original = [&secret[..], &message[..]].concat();
        let digest = hash.hash(&original);
        let (forged, glue) = length_extension_attack(&hash, &digest, original.len(), suffix);
        let actual = [&original[..], &glue[..], &suffix[..]].concat();
        assert_eq!(hash.hash(&actual), forged);
    }

    #[test]
    fn shake_auto_requires_bounded_explicit_output() {
        assert!(auto_hash_attack("shake128").is_err());
        assert!(auto_hash_attack_with_output_bytes("shake256", Some(0)).is_err());
        assert!(auto_hash_attack_with_output_bytes("shake256", Some(65)).is_err());
        assert!(auto_hash_attack_with_output_bytes("sha3-256", Some(32)).is_err());
        let report = auto_hash_attack_with_output_bytes("shake-256", Some(1)).unwrap();
        assert!(report.contains("truncate to 8 bits"));
        assert!(report.contains("Differential bias"));
    }

    #[test]
    fn expanded_adapters_match_hash_implementations() {
        let message = b"abc";
        assert_eq!(Sm3.hash(message), crate::hash::sm3(message));
        assert_eq!(
            Streebog256.hash(message),
            crate::hash::streebog_256(message)
        );
        assert_eq!(Blake2s(13).hash(message), crate::hash::blake2s(message, 13));
        assert_eq!(
            Skein256(13).hash(message),
            crate::hash::skein256(message, 13)
        );
        let cshake = Cshake256 {
            output_bytes: 13,
            function_name: b"F".to_vec(),
            customization: b"C".to_vec(),
        };
        assert_eq!(
            cshake.hash(message),
            crate::hash::cshake256(message, b"F", b"C", 13)
        );
    }

    #[test]
    fn expanded_auto_enforces_output_and_customization_contract() {
        assert!(auto_hash_attack_with_options("blake2s", Some(33), &[], &[]).is_err());
        assert!(auto_hash_attack_with_options("skein256", None, &[], &[]).is_err());
        assert!(auto_hash_attack_with_options("sha256", None, b"F", &[]).is_err());
        let blake = auto_hash_attack_with_options("blake2s", Some(1), &[], &[]).unwrap();
        assert!(blake.contains("truncate to 8 bits"));
        let cshake = auto_hash_attack_with_options("cshake256", Some(1), b"F", b"C").unwrap();
        assert!(cshake.contains("function name (hex): `46`"));
        assert!(cshake.contains("customization (hex): `43`"));
    }

    // ── The same attacks against IR-described compression functions ──────
    //
    // `sym_techniques::hash::md_adaptor::IrMdHash` wraps a `sym_ir`
    // `Primitive`; the hand-written impls above are untouched and serve as
    // the reference.

    use crate::cryptanalysis::sym_techniques::hash::md_adaptor::IrMdHash;

    #[test]
    fn ir_adaptor_digests_match_hand_written_impls() {
        let msgs: [&[u8]; 6] = [
            b"",
            b"abc",
            &[0x5au8; 55],
            &[0xa5u8; 56],
            &[7u8; 64],
            &[9u8; 300],
        ];
        for m in msgs {
            assert_eq!(
                IrMdHash::sha256().hash(m),
                Sha256.hash(m),
                "sha256 len {}",
                m.len()
            );
            assert_eq!(IrMdHash::md5().hash(m), Md5.hash(m), "md5 len {}", m.len());
            assert_eq!(
                IrMdHash::sha512().hash(m),
                Sha512.hash(m),
                "sha512 len {}",
                m.len()
            );
        }
        assert_eq!(IrMdHash::sha256().block_bytes(), 64);
        assert_eq!(IrMdHash::sha512().block_bytes(), 128);
        assert_eq!(IrMdHash::sha512().output_bytes(), 64);
    }

    fn length_extension_roundtrip<H: MerkleDamgardHash, R: MerkleDamgardHash>(
        h: &H,
        reference: &R,
    ) {
        let combined = [&b"key"[..], &b"&user=bob"[..]].concat();
        let target = h.hash(&combined);
        let (forged, glue) = length_extension_attack(h, &target, combined.len(), b"&admin=true");
        let mut actual = combined.clone();
        actual.extend_from_slice(&glue);
        actual.extend_from_slice(b"&admin=true");
        assert_eq!(h.hash(&actual), forged);
        // identical to the hand-written implementation's forgery
        assert_eq!(
            length_extension_attack(reference, &target, combined.len(), b"&admin=true"),
            (forged, glue)
        );
    }

    #[test]
    fn length_extension_against_ir_sha256_sha512_md5() {
        length_extension_roundtrip(&IrMdHash::sha256(), &Sha256);
        length_extension_roundtrip(&IrMdHash::sha512(), &Sha512);
        length_extension_roundtrip(&IrMdHash::md5(), &Md5);
    }

    #[test]
    fn birthday_against_ir_md5_equals_hand_written_run() {
        let ir = IrMdHash::md5();
        let got = birthday_collision_search(&ir, 24, 200_000, 42).expect("24-bit collision");
        assert_ne!(got.0, got.1);
        assert_eq!(ir.hash(&got.0)[..3], got.2[..3]);
        assert_eq!(ir.hash(&got.1)[..3], got.2[..3]);
        assert_eq!(Some(got), birthday_collision_search(&Md5, 24, 200_000, 42));
    }

    #[test]
    fn joux_against_ir_md5_and_sha256_merges_every_branch() {
        for ir in [IrMdHash::md5(), IrMdHash::sha256()] {
            let chain =
                joux_multicollision(&ir, 16, 3, 200_000, 7).expect("3-chain on 16-bit state");
            assert_eq!(chain.len(), 3);
            let mut finals = Vec::new();
            for choices in 0..(1 << chain.len()) {
                let mut state = ir.hash(&[])[..ir.state_bytes()].to_vec();
                truncate_compression_state(&mut state, 16);
                for (index, (a, b)) in chain.iter().enumerate() {
                    assert_ne!(a, b);
                    ir.compress(&mut state, if choices & (1 << index) == 0 { a } else { b });
                    truncate_compression_state(&mut state, 16);
                }
                finals.push(state);
            }
            assert!(finals.iter().all(|s| s == &finals[0]), "{}", ir.name());
        }
        // same chain as the hand-written MD5 under the same seed
        assert_eq!(
            joux_multicollision(&IrMdHash::md5(), 16, 3, 100_000, 7),
            joux_multicollision(&Md5, 16, 3, 100_000, 7)
        );
    }
}
