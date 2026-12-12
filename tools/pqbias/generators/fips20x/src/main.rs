// pqbias generator for the integritychain `fips203` and `fips204` crates.
//
// Subcommands (see ../README.md): `info`, `gen <ALG> <N>`, `probe <ALG>`.
//
// Key export: neither crate has PKCS#8; "priv" is `SerDes::into_bytes()` of the
// key returned by `KG::try_keygen()` (ML-KEM: expanded `dk`, 1632/2400/3168
// bytes; ML-DSA: expanded `sk`, 2560/4032/4896 bytes).
//
// RNG: `try_keygen()` and `try_sign()` are the crates' default entry points and
// use `rand_core::OsRng` internally. `try_sign` is hedged (draws 32 bytes rnd
// from the OS RNG per signature).
use std::io::{self, BufRead, Write};

use fips203::traits::{Encaps, KeyGen as KemKeyGen, SerDes as KemSerDes};
use fips204::traits::{KeyGen as DsaKeyGen, SerDes as DsaSerDes, Signer, Verifier};

const SOURCE: &str = concat!(
    "integritychain-fips203-",
    "0.5.0",
    "-fips204-",
    "0.5.0"
);
const ALGS: [&str; 6] = [
    "ML-KEM-512",
    "ML-KEM-768",
    "ML-KEM-1024",
    "ML-DSA-44",
    "ML-DSA-65",
    "ML-DSA-87",
];

fn os_random<const N: usize>() -> [u8; N] {
    let mut b = [0u8; N];
    getrandom::fill(&mut b).expect("OS RNG");
    b
}

fn emit(alg: &str, pk: &[u8], sk: &[u8], msg: Option<&[u8]>, sig: Option<&[u8]>) {
    let mut s = format!(
        "{{\"source\":\"{}\",\"alg\":\"{}\",\"pk\":\"{}\",\"priv\":\"{}\"",
        SOURCE,
        alg,
        hex::encode(pk),
        hex::encode(sk)
    );
    if let (Some(m), Some(g)) = (msg, sig) {
        s.push_str(&format!(
            ",\"msg\":\"{}\",\"sig\":\"{}\"",
            hex::encode(m),
            hex::encode(g)
        ));
    }
    s.push('}');
    println!("{s}");
}

// ---------------------------------------------------------------- gen

macro_rules! kem_gen {
    ($m:ident, $alg:expr, $n:expr) => {{
        for _ in 0..$n {
            let (ek, dk) = fips203::$m::KG::try_keygen().expect("keygen");
            emit($alg, &ek.into_bytes(), &dk.into_bytes(), None, None);
        }
    }};
}

macro_rules! dsa_gen {
    ($m:ident, $alg:expr, $n:expr) => {{
        for _ in 0..$n {
            let (pk, sk) = fips204::$m::KG::try_keygen().expect("keygen");
            let msg = os_random::<32>();
            // Default signing call: hedged with the crate's own OsRng, empty ctx.
            let sig = sk.try_sign(&msg, &[]).expect("sign");
            emit(
                $alg,
                &pk.into_bytes(),
                &sk.into_bytes(),
                Some(&msg),
                Some(&sig),
            );
        }
    }};
}

fn gen(alg: &str, n: usize) {
    match alg {
        "ML-KEM-512" => kem_gen!(ml_kem_512, alg, n),
        "ML-KEM-768" => kem_gen!(ml_kem_768, alg, n),
        "ML-KEM-1024" => kem_gen!(ml_kem_1024, alg, n),
        "ML-DSA-44" => dsa_gen!(ml_dsa_44, alg, n),
        "ML-DSA-65" => dsa_gen!(ml_dsa_65, alg, n),
        "ML-DSA-87" => dsa_gen!(ml_dsa_87, alg, n),
        _ => unsupported_alg(alg),
    }
}

// ---------------------------------------------------------------- probe

/// Minimal JSON-line reader: extracts flat string fields `"key":"value"`.
fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{key}\"");
    let i = line.find(&pat)? + pat.len();
    let rest = line[i..].trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn hexf(line: &str, key: &str) -> Option<Vec<u8>> {
    hex::decode(field(line, key)?).ok()
}

/// True when `b` is a DER SEQUENCE whose encoded length matches the buffer
/// (a PKCS#8 blob). A raw key starting with 0x30 does not match unless its
/// next bytes also spell out exactly its own length.
fn is_der_sequence(b: &[u8]) -> bool {
    if b.len() < 2 || b[0] != 0x30 {
        return false;
    }
    let (len, hdr) = match b[1] {
        l @ 0..=0x7f => (l as usize, 2),
        0x81 if b.len() >= 3 => (b[2] as usize, 3),
        0x82 if b.len() >= 4 => (((b[2] as usize) << 8) | b[3] as usize, 4),
        _ => return false,
    };
    hdr + len == b.len()
}

enum R {
    Accept,
    Reject,
    Unsupported,
}

fn b(ok: bool) -> R {
    if ok {
        R::Accept
    } else {
        R::Reject
    }
}

macro_rules! kem_probe {
    ($m:ident, $op:expr, $line:expr) => {{
        use fips203::$m as p;
        match $op {
            "import_pub" => {
                let Some(pk) = hexf($line, "pk") else { return R::Reject };
                let Ok(pk) = <[u8; p::EK_LEN]>::try_from(pk.as_slice()) else {
                    return R::Reject;
                };
                b(p::EncapsKey::try_from_bytes(pk).is_ok())
            }
            "encap" => {
                let Some(pk) = hexf($line, "pk") else { return R::Reject };
                let Ok(pk) = <[u8; p::EK_LEN]>::try_from(pk.as_slice()) else {
                    return R::Reject;
                };
                match p::EncapsKey::try_from_bytes(pk) {
                    Ok(ek) => b(ek.try_encaps().is_ok()),
                    Err(_) => R::Reject,
                }
            }
            "import_priv" => {
                let Some(sk) = hexf($line, "priv") else { return R::Reject };
                if is_der_sequence(&sk) {
                    // DER SEQUENCE: fips203 has no PKCS#8 import.
                    return R::Unsupported;
                }
                let Ok(sk) = <[u8; p::DK_LEN]>::try_from(sk.as_slice()) else {
                    return R::Reject;
                };
                b(p::DecapsKey::try_from_bytes(sk).is_ok())
            }
            _ => R::Unsupported,
        }
    }};
}

macro_rules! dsa_probe {
    ($m:ident, $op:expr, $line:expr) => {{
        use fips204::$m as p;
        match $op {
            "import_pub" => {
                let Some(pk) = hexf($line, "pk") else { return R::Reject };
                let Ok(pk) = <[u8; p::PK_LEN]>::try_from(pk.as_slice()) else {
                    return R::Reject;
                };
                b(p::PublicKey::try_from_bytes(pk).is_ok())
            }
            "verify" => {
                let (Some(pk), Some(msg), Some(sig)) =
                    (hexf($line, "pk"), hexf($line, "msg"), hexf($line, "sig"))
                else {
                    return R::Reject;
                };
                let (Ok(pk), Ok(sig)) = (
                    <[u8; p::PK_LEN]>::try_from(pk.as_slice()),
                    <[u8; p::SIG_LEN]>::try_from(sig.as_slice()),
                ) else {
                    return R::Reject;
                };
                match p::PublicKey::try_from_bytes(pk) {
                    Ok(pk) => b(pk.verify(&msg, &sig, &[])),
                    Err(_) => R::Reject,
                }
            }
            "import_priv" => {
                let Some(sk) = hexf($line, "priv") else { return R::Reject };
                if is_der_sequence(&sk) {
                    return R::Unsupported;
                }
                let Ok(sk) = <[u8; p::SK_LEN]>::try_from(sk.as_slice()) else {
                    return R::Reject;
                };
                b(p::PrivateKey::try_from_bytes(sk).is_ok())
            }
            _ => R::Unsupported,
        }
    }};
}

fn probe_one(alg: &str, op: &str, line: &str) -> R {
    match alg {
        "ML-KEM-512" => kem_probe!(ml_kem_512, op, line),
        "ML-KEM-768" => kem_probe!(ml_kem_768, op, line),
        "ML-KEM-1024" => kem_probe!(ml_kem_1024, op, line),
        "ML-DSA-44" => dsa_probe!(ml_dsa_44, op, line),
        "ML-DSA-65" => dsa_probe!(ml_dsa_65, op, line),
        "ML-DSA-87" => dsa_probe!(ml_dsa_87, op, line),
        _ => R::Unsupported,
    }
}

fn probe(alg: &str) {
    if !ALGS.contains(&alg) {
        unsupported_alg(alg);
    }
    // Silence panic messages; a panic on malformed input is answered `reject`.
    std::panic::set_hook(Box::new(|_| {}));
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        if line.trim().is_empty() {
            continue;
        }
        let id = field(&line, "id").unwrap_or("").to_string();
        // A line without an `op` is malformed input: `reject`, not `unsupported`.
        let r = match field(&line, "op").map(str::to_string) {
            None => R::Reject,
            Some(op) => {
                std::panic::catch_unwind(|| probe_one(alg, &op, &line)).unwrap_or(R::Reject)
            }
        };
        let r = match r {
            R::Accept => "accept",
            R::Reject => "reject",
            R::Unsupported => "unsupported",
        };
        writeln!(
            out,
            "{{\"source\":\"{SOURCE}\",\"alg\":\"{alg}\",\"id\":\"{id}\",\"result\":\"{r}\"}}"
        )
        .ok();
    }
}

// ---------------------------------------------------------------- main

fn unsupported_alg(alg: &str) -> ! {
    eprintln!("unsupported alg {alg}");
    std::process::exit(2)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("info") => {
            let algs: Vec<String> = ALGS.iter().map(|a| format!("\"{a}\"")).collect();
            println!("{{\"source\":\"{SOURCE}\",\"algs\":[{}]}}", algs.join(","));
        }
        Some("gen") => {
            let alg = args.get(2).map(String::as_str).unwrap_or("");
            if !ALGS.contains(&alg) {
                unsupported_alg(alg);
            }
            let n: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(1);
            gen(alg, n);
        }
        Some("probe") => probe(args.get(2).map(String::as_str).unwrap_or("")),
        _ => {
            eprintln!("usage: info | gen <ALG> <N> | probe <ALG>");
            std::process::exit(1)
        }
    }
}
