// Driver for PQClean through the `pqcrypto-mlkem` and `pqcrypto-mldsa` crates.
// Implements the generator contract in ../README.md: info | gen <ALG> <N> | probe <ALG>.
//
// "priv" is the crate's native secret key (`SecretKey::as_bytes`): the FIPS
// 203 expanded decapsulation key or the FIPS 204 expanded signing key. The
// crates have no PKCS#8 and no seed import or export. "sig" comes from
// `detached_sign` (pure ML-DSA, empty context, hedged: PQClean draws rnd from
// randombytes).
use pqcrypto_mldsa::{mldsa44, mldsa65, mldsa87};
use pqcrypto_mlkem::{mlkem1024, mlkem512, mlkem768};
use pqcrypto_traits::kem::{Ciphertext as _, PublicKey as _, SecretKey as _};
use pqcrypto_traits::sign::{DetachedSignature as _, PublicKey as _, SecretKey as _};
use serde_json::Value;
use std::io::{BufRead, Write};
use std::panic::catch_unwind;

// Versions are pinned by Cargo.lock; run.sh builds with --locked.
const SOURCE: &str = "pqclean-via-pqcrypto-mlkem0.1.1-mldsa0.1.2";
const ALGS: [&str; 6] = [
    "ML-KEM-512",
    "ML-KEM-768",
    "ML-KEM-1024",
    "ML-DSA-44",
    "ML-DSA-65",
    "ML-DSA-87",
];

fn emit(alg: &str, pk: &[u8], sk: &[u8], msg: Option<&[u8]>, sig: Option<&[u8]>) {
    let mut s = format!(
        "{{\"source\":\"{}\",\"alg\":\"{}\",\"pk\":\"{}\",\"priv\":\"{}\"",
        SOURCE,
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

/// `import_priv` dispatch shared by all sets. The only private-key import is
/// `SecretKey::from_bytes` on the expanded key; there is no seed import and
/// no PKCS#8 import.
fn import_priv(b: &[u8], expanded: usize, seed: usize, native: impl Fn(&[u8]) -> bool) -> &'static str {
    if b.len() == expanded {
        verdict(native(b))
    } else if b.len() == seed || b.first() == Some(&0x30) {
        UNSUPPORTED
    } else {
        verdict(native(b))
    }
}

macro_rules! kem_gen {
    ($m:ident, $alg:expr, $n:expr) => {
        for _ in 0..$n {
            let (pk, sk) = $m::keypair();
            emit($alg, pk.as_bytes(), sk.as_bytes(), None, None);
        }
    };
}

macro_rules! dsa_gen {
    ($m:ident, $alg:expr, $n:expr) => {
        for _ in 0..$n {
            let (pk, sk) = $m::keypair();
            let mut msg = [0u8; 32];
            getrandom::fill(&mut msg).unwrap();
            let sig = $m::detached_sign(&msg, &sk);
            emit($alg, pk.as_bytes(), sk.as_bytes(), Some(&msg), Some(sig.as_bytes()));
        }
    };
}

macro_rules! kem_probe {
    ($m:ident, $case:expr) => {{
        let case: &Value = $case;
        match case.get("op").and_then(Value::as_str) {
            Some("import_pub") => match field(case, "pk") {
                Some(pk) => verdict($m::PublicKey::from_bytes(&pk).is_ok()),
                None => REJECT,
            },
            Some("encap") => match field(case, "pk") {
                // from_bytes enforces the length; encapsulate asserts on a
                // non-zero return from the C code, hence the caller's
                // catch_unwind.
                Some(pk) => match $m::PublicKey::from_bytes(&pk) {
                    Ok(pk) => {
                        let (_ss, ct) = $m::encapsulate(&pk);
                        verdict(ct.as_bytes().len() == $m::ciphertext_bytes())
                    }
                    Err(_) => REJECT,
                },
                None => REJECT,
            },
            Some("import_priv") => match field(case, "priv") {
                Some(sk) => import_priv(&sk, $m::secret_key_bytes(), 64, |b| {
                    $m::SecretKey::from_bytes(b).is_ok()
                }),
                None => REJECT,
            },
            _ => UNSUPPORTED,
        }
    }};
}

macro_rules! dsa_probe {
    ($m:ident, $case:expr) => {{
        let case: &Value = $case;
        match case.get("op").and_then(Value::as_str) {
            Some("import_pub") => match field(case, "pk") {
                Some(pk) => verdict($m::PublicKey::from_bytes(&pk).is_ok()),
                None => REJECT,
            },
            Some("verify") => match (field(case, "pk"), field(case, "msg"), field(case, "sig")) {
                (Some(pk), Some(msg), Some(sig)) => {
                    match ($m::PublicKey::from_bytes(&pk), $m::DetachedSignature::from_bytes(&sig)) {
                        (Ok(pk), Ok(sig)) => {
                            verdict($m::verify_detached_signature(&sig, &msg, &pk).is_ok())
                        }
                        _ => REJECT,
                    }
                }
                _ => REJECT,
            },
            Some("import_priv") => match field(case, "priv") {
                Some(sk) => import_priv(&sk, $m::secret_key_bytes(), 32, |b| {
                    $m::SecretKey::from_bytes(b).is_ok()
                }),
                None => REJECT,
            },
            _ => UNSUPPORTED,
        }
    }};
}

fn probe_one(alg: &str, case: &Value) -> &'static str {
    match alg {
        "ML-KEM-512" => kem_probe!(mlkem512, case),
        "ML-KEM-768" => kem_probe!(mlkem768, case),
        "ML-KEM-1024" => kem_probe!(mlkem1024, case),
        "ML-DSA-44" => dsa_probe!(mldsa44, case),
        "ML-DSA-65" => dsa_probe!(mldsa65, case),
        "ML-DSA-87" => dsa_probe!(mldsa87, case),
        _ => unreachable!(),
    }
}

fn probe(alg: &str) {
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
                let r = catch_unwind(|| probe_one(alg, &case)).unwrap_or(REJECT);
                (id, r)
            }
            Err(_) => (Value::Null, REJECT),
        };
        let _ = writeln!(
            out,
            "{{\"source\":\"{SOURCE}\",\"alg\":\"{alg}\",\"id\":{id},\"result\":\"{result}\"}}"
        );
        let _ = out.flush();
    }
}

fn check_alg(alg: &str) {
    if !ALGS.contains(&alg) {
        eprintln!("unsupported alg {alg}");
        std::process::exit(1);
    }
}

fn usage() -> ! {
    eprintln!("usage: info | gen <ALG> <N> | probe <ALG>");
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
            let (Some(alg), Some(n)) = (args.get(2), args.get(3).and_then(|s| s.parse::<usize>().ok()))
            else {
                usage()
            };
            let alg = alg.as_str();
            check_alg(alg);
            match alg {
                "ML-KEM-512" => kem_gen!(mlkem512, alg, n),
                "ML-KEM-768" => kem_gen!(mlkem768, alg, n),
                "ML-KEM-1024" => kem_gen!(mlkem1024, alg, n),
                "ML-DSA-44" => dsa_gen!(mldsa44, alg, n),
                "ML-DSA-65" => dsa_gen!(mldsa65, alg, n),
                "ML-DSA-87" => dsa_gen!(mldsa87, alg, n),
                _ => unreachable!(),
            }
        }
        Some("probe") => {
            let Some(alg) = args.get(2) else { usage() };
            check_alg(alg);
            probe(alg);
        }
        _ => usage(),
    }
}
