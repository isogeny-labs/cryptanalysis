// pqbias driver for the `boring` crate (BoringSSL). Contract: ../README.md.
// boring::mlkem exposes ML-KEM-768 and ML-KEM-1024 only (no ML-KEM-512);
// boring::mldsa exposes ML-DSA-44/65/87. Neither module has a PKCS#8 or an
// expanded-key export: "priv" is seed_bytes(), the raw seed (64 bytes d||z
// for ML-KEM, 32 bytes xi for ML-DSA). "sig" is MlDsaPrivateKey::sign (no
// options exist; empty context).
use boring::mldsa::{self, MlDsaPrivateKey, MlDsaPublicKey};
use boring::mlkem::{self, MlKemPrivateKey, MlKemPublicKey};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

const SOURCE: &str = "boring-5.6.1";
const ALGS: [&str; 5] = ["ML-KEM-768", "ML-KEM-1024", "ML-DSA-44", "ML-DSA-65", "ML-DSA-87"];

#[derive(Clone, Copy)]
enum Alg {
    Kem(mlkem::Algorithm, usize), // expanded dk length (no import for it)
    Dsa(mldsa::Algorithm, usize), // expanded sk length (no import for it)
}

fn alg(name: &str) -> Option<Alg> {
    Some(match name {
        "ML-KEM-768" => Alg::Kem(mlkem::Algorithm::MlKem768, 2400),
        "ML-KEM-1024" => Alg::Kem(mlkem::Algorithm::MlKem1024, 3168),
        "ML-DSA-44" => Alg::Dsa(mldsa::Algorithm::MlDsa44, 2560),
        "ML-DSA-65" => Alg::Dsa(mldsa::Algorithm::MlDsa65, 4032),
        "ML-DSA-87" => Alg::Dsa(mldsa::Algorithm::MlDsa87, 4896),
        _ => return None,
    })
}

fn gen(name: &str, a: Alg, n: usize) {
    let out = std::io::stdout();
    let mut out = out.lock();
    for _ in 0..n {
        let v = match a {
            Alg::Kem(k, _) => {
                let (pk, sk) = MlKemPrivateKey::generate(k).expect("keygen");
                json!({"source": SOURCE, "alg": name,
                    "pk": hex::encode(pk.as_bytes()),
                    "priv": hex::encode(sk.seed_bytes())})
            }
            Alg::Dsa(d, _) => {
                let (pk, sk) = MlDsaPrivateKey::generate(d).expect("keygen");
                let mut msg = [0u8; 32];
                boring::rand::rand_bytes(&mut msg).expect("rand");
                let sig = sk.sign(&msg).expect("sign");
                json!({"source": SOURCE, "alg": name,
                    "pk": hex::encode(pk.to_bytes().expect("pk bytes")),
                    "priv": hex::encode(sk.seed_bytes()),
                    "msg": hex::encode(msg), "sig": hex::encode(sig)})
            }
        };
        writeln!(out, "{v}").unwrap();
    }
}

fn field(c: &Value, k: &str) -> Result<Vec<u8>, ()> {
    hex::decode(c.get(k).and_then(Value::as_str).ok_or(())?).map_err(|_| ())
}

const ACCEPT: &str = "accept";
const REJECT: &str = "reject";
const UNSUPPORTED: &str = "unsupported";

fn ar<T, E>(r: Result<T, E>) -> &'static str {
    if r.is_ok() { ACCEPT } else { REJECT }
}

// import_priv routing: only the raw seed has an import (from_seed, which
// takes a fixed-size array). PKCS#8 DER and the expanded key have none.
fn import_priv(p: &[u8], seed_len: usize, expanded_len: usize, from_seed: impl Fn(&[u8]) -> bool) -> &'static str {
    if p.len() == seed_len {
        if from_seed(p) { ACCEPT } else { REJECT }
    } else if p.first() == Some(&0x30) || p.len() == expanded_len {
        UNSUPPORTED
    } else {
        REJECT // no native import accepts this length
    }
}

fn probe_case(a: Alg, c: &Value) -> Result<&'static str, ()> {
    let op = c.get("op").and_then(Value::as_str).ok_or(())?;
    Ok(match (a, op) {
        (Alg::Kem(k, _), "import_pub") => ar(MlKemPublicKey::from_slice(k, &field(c, "pk")?)),
        (Alg::Kem(k, _), "encap") => ar(MlKemPublicKey::from_slice(k, &field(c, "pk")?)
            .and_then(|pk| pk.encapsulate())),
        (Alg::Kem(k, exp), "import_priv") => {
            import_priv(&field(c, "priv")?, mlkem::PRIVATE_KEY_SEED_BYTES, exp, |p| {
                p.try_into().ok().is_some_and(|s| MlKemPrivateKey::from_seed(k, s).is_ok())
            })
        }
        (Alg::Dsa(d, _), "import_pub") => ar(MlDsaPublicKey::from_slice(d, &field(c, "pk")?)),
        (Alg::Dsa(d, _), "verify") => {
            let (pk, msg, sig) = (field(c, "pk")?, field(c, "msg")?, field(c, "sig")?);
            ar(MlDsaPublicKey::from_slice(d, &pk).and_then(|k| k.verify(&msg, &sig)))
        }
        (Alg::Dsa(d, exp), "import_priv") => {
            import_priv(&field(c, "priv")?, mldsa::PRIVATE_KEY_SEED_BYTES, exp, |p| {
                p.try_into().ok().is_some_and(|s| MlDsaPrivateKey::from_seed(d, s).is_ok())
            })
        }
        _ => UNSUPPORTED,
    })
}

fn probe(name: &str, a: Alg) {
    std::panic::set_hook(Box::new(|_| {}));
    let out = std::io::stdout();
    let mut out = out.lock();
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let c: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let id = c.get("id").cloned().unwrap_or(Value::Null);
        let r = catch_unwind(AssertUnwindSafe(|| probe_case(a, &c)))
            .unwrap_or(Err(()))
            .unwrap_or(REJECT);
        writeln!(out, "{}", json!({"source": SOURCE, "alg": name, "id": id, "result": r})).unwrap();
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let get_alg = |i: usize| {
        let name = args.get(i).map(String::as_str).unwrap_or("");
        match alg(name) {
            Some(a) => (name.to_string(), a),
            None => {
                eprintln!("boringssl: unsupported alg {name:?}");
                std::process::exit(1)
            }
        }
    };
    match args.get(1).map(String::as_str) {
        Some("info") => println!("{}", json!({"source": SOURCE, "algs": ALGS})),
        Some("gen") => {
            let (name, a) = get_alg(2);
            let Some(n) = args.get(3).and_then(|s| s.parse().ok()) else {
                eprintln!("usage: gen <ALG> <N>");
                std::process::exit(2)
            };
            gen(&name, a, n)
        }
        Some("probe") => {
            let (name, a) = get_alg(2);
            probe(&name, a)
        }
        _ => {
            eprintln!("usage: info | gen <ALG> <N> | probe <ALG>");
            std::process::exit(2)
        }
    }
}
