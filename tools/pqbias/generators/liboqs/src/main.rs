// Driver for liboqs through the `oqs` crate (vendored liboqs, built by cmake).
// Implements the generator contract in ../README.md: info | gen <ALG> <N> | probe <ALG>.
//
// "priv" is liboqs's native secret key as returned by `keypair()`: the FIPS
// 203 expanded decapsulation key or the FIPS 204 expanded signing key.
// liboqs has no PKCS#8. "sig" comes from `Sig::sign` (OQS_SIG_sign: pure
// ML-DSA, NULL context, hedged: the vendored pqcrystals code is built with
// DILITHIUM_RANDOMIZED_SIGNING).
//
// Every `*_from_bytes` call in the crate checks the buffer length against
// the algorithm's fixed length before the C code sees the pointer.
use oqs::kem::{Algorithm as KemAlg, Kem};
use oqs::sig::{Algorithm as SigAlg, Sig};
use serde_json::Value;
use std::ffi::CStr;
use std::io::{BufRead, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

// The crate version is pinned by Cargo.lock; run.sh builds with --locked.
const OQS_CRATE: &str = "0.11.0";
const ALGS: [&str; 6] = [
    "ML-KEM-512",
    "ML-KEM-768",
    "ML-KEM-1024",
    "ML-DSA-44",
    "ML-DSA-65",
    "ML-DSA-87",
];

/// `liboqs-<linked library version>-via-oqs-<crate version>`.
fn source() -> String {
    // SAFETY: OQS_version returns a static NUL-terminated string.
    let v = unsafe { CStr::from_ptr(oqs::ffi::common::OQS_version()) };
    format!("liboqs-{}-via-oqs-{}", v.to_string_lossy(), OQS_CRATE)
}

enum Scheme {
    Kem(Kem),
    Sig(Sig),
}

fn scheme(alg: &str) -> Scheme {
    let r = match alg {
        "ML-KEM-512" => Kem::new(KemAlg::MlKem512).map(Scheme::Kem),
        "ML-KEM-768" => Kem::new(KemAlg::MlKem768).map(Scheme::Kem),
        "ML-KEM-1024" => Kem::new(KemAlg::MlKem1024).map(Scheme::Kem),
        "ML-DSA-44" => Sig::new(SigAlg::MlDsa44).map(Scheme::Sig),
        "ML-DSA-65" => Sig::new(SigAlg::MlDsa65).map(Scheme::Sig),
        "ML-DSA-87" => Sig::new(SigAlg::MlDsa87).map(Scheme::Sig),
        _ => {
            eprintln!("unsupported alg {alg}");
            std::process::exit(1)
        }
    };
    r.unwrap_or_else(|e| {
        eprintln!("liboqs: {alg} not available: {e}");
        std::process::exit(1)
    })
}

fn emit(src: &str, alg: &str, pk: &[u8], sk: &[u8], msg: Option<&[u8]>, sig: Option<&[u8]>) {
    let mut s = format!(
        "{{\"source\":\"{}\",\"alg\":\"{}\",\"pk\":\"{}\",\"priv\":\"{}\"",
        src,
        alg,
        hex::encode(pk),
        hex::encode(sk)
    );
    if let (Some(m), Some(g)) = (msg, sig) {
        s.push_str(&format!(",\"msg\":\"{}\",\"sig\":\"{}\"", hex::encode(m), hex::encode(g)));
    }
    s.push('}');
    println!("{s}");
}

fn gen(src: &str, alg: &str, n: usize) {
    match scheme(alg) {
        Scheme::Kem(kem) => {
            for _ in 0..n {
                let (pk, sk) = kem.keypair().expect("keypair");
                emit(src, alg, pk.as_ref(), sk.as_ref(), None, None);
            }
        }
        Scheme::Sig(sig) => {
            for _ in 0..n {
                let (pk, sk) = sig.keypair().expect("keypair");
                let mut msg = [0u8; 32];
                getrandom::fill(&mut msg).unwrap();
                let s = sig.sign(&msg, &sk).expect("sign");
                emit(src, alg, pk.as_ref(), sk.as_ref(), Some(&msg), Some(s.as_ref()));
            }
        }
    }
}

const ACCEPT: &str = "accept";
const REJECT: &str = "reject";
const UNSUPPORTED: &str = "unsupported";

fn field(case: &Value, name: &str) -> Option<Vec<u8>> {
    hex::decode(case.get(name)?.as_str()?).ok()
}

fn verdict(ok: bool) -> &'static str {
    if ok {
        ACCEPT
    } else {
        REJECT
    }
}

fn probe_kem(kem: &Kem, case: &Value) -> &'static str {
    match case.get("op").and_then(Value::as_str) {
        Some("import_pub") => match field(case, "pk") {
            Some(pk) => verdict(kem.public_key_from_bytes(&pk).is_some()),
            None => REJECT,
        },
        Some("encap") => match field(case, "pk") {
            Some(pk) => match kem.public_key_from_bytes(&pk) {
                Some(pk) => verdict(kem.encapsulate(pk).is_ok()),
                None => REJECT,
            },
            None => REJECT,
        },
        Some("import_priv") => match field(case, "priv") {
            Some(sk) => {
                if sk.len() == kem.length_secret_key() {
                    verdict(kem.secret_key_from_bytes(&sk).is_some())
                } else if kem.length_keypair_seed() > 0 && sk.len() == kem.length_keypair_seed() {
                    // Seed form (d || z): liboqs's only seed entry point is
                    // derandomized key generation, OQS_KEM_keypair_derand.
                    match kem.keypair_seed_from_bytes(&sk) {
                        Some(seed) => verdict(kem.keypair_derand(seed).is_ok()),
                        None => REJECT,
                    }
                } else if sk.first() == Some(&0x30) {
                    UNSUPPORTED // PKCS#8 DER: no such import in liboqs
                } else {
                    verdict(kem.secret_key_from_bytes(&sk).is_some())
                }
            }
            None => REJECT,
        },
        _ => UNSUPPORTED,
    }
}

fn probe_sig(sig: &Sig, case: &Value) -> &'static str {
    match case.get("op").and_then(Value::as_str) {
        Some("import_pub") => match field(case, "pk") {
            Some(pk) => verdict(sig.public_key_from_bytes(&pk).is_some()),
            None => REJECT,
        },
        Some("verify") => match (field(case, "pk"), field(case, "msg"), field(case, "sig")) {
            (Some(pk), Some(msg), Some(s)) => {
                match (sig.public_key_from_bytes(&pk), sig.signature_from_bytes(&s)) {
                    (Some(pk), Some(s)) => verdict(sig.verify(&msg, s, pk).is_ok()),
                    _ => REJECT,
                }
            }
            _ => REJECT,
        },
        Some("import_priv") => match field(case, "priv") {
            Some(sk) => {
                if sk.len() == sig.length_secret_key() {
                    verdict(sig.secret_key_from_bytes(&sk).is_some())
                } else if sk.len() == 32 || sk.first() == Some(&0x30) {
                    // No seed (xi) import and no PKCS#8 import for signatures.
                    UNSUPPORTED
                } else {
                    verdict(sig.secret_key_from_bytes(&sk).is_some())
                }
            }
            None => REJECT,
        },
        _ => UNSUPPORTED,
    }
}

fn probe(src: &str, alg: &str) {
    let sch = scheme(alg);
    std::panic::set_hook(Box::new(|_| {}));
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let (id, result) = match serde_json::from_str::<Value>(&line) {
            Ok(case) => {
                let id = case.get("id").cloned().unwrap_or(Value::Null);
                let r = catch_unwind(AssertUnwindSafe(|| match &sch {
                    Scheme::Kem(k) => probe_kem(k, &case),
                    Scheme::Sig(s) => probe_sig(s, &case),
                }))
                .unwrap_or(REJECT);
                (id, r)
            }
            Err(_) => (Value::Null, REJECT),
        };
        let _ = writeln!(
            out,
            "{{\"source\":\"{src}\",\"alg\":\"{alg}\",\"id\":{id},\"result\":\"{result}\"}}"
        );
        let _ = out.flush();
    }
}

fn usage() -> ! {
    eprintln!("usage: info | gen <ALG> <N> | probe <ALG>");
    std::process::exit(2)
}

fn main() {
    oqs::init();
    let src = source();
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("info") => {
            let algs: Vec<String> = ALGS.iter().map(|a| format!("\"{a}\"")).collect();
            println!("{{\"source\":\"{src}\",\"algs\":[{}]}}", algs.join(","));
        }
        Some("gen") => {
            let (Some(alg), Some(n)) = (args.get(2), args.get(3).and_then(|s| s.parse::<usize>().ok()))
            else {
                usage()
            };
            gen(&src, alg, n);
        }
        Some("probe") => {
            let Some(alg) = args.get(2) else { usage() };
            probe(&src, alg);
        }
        _ => usage(),
    }
}
