// pqbias driver for aws-lc-rs (AWS-LC). Contract: ../README.md.
// ML-KEM: aws_lc_rs::kem. "priv" is DecapsulationKey::key_bytes(), the raw
// expanded FIPS 203 dk (the kem module has no PKCS#8 or seed export).
// ML-DSA: aws_lc_rs::signature::PqdsaKeyPair. "priv" is to_pkcs8v1() (PKCS#8,
// seed form); "sig" is PqdsaKeyPair::sign (no options exist).
use aws_lc_rs::kem::{self, DecapsulationKey, EncapsulationKey};
use aws_lc_rs::signature::{
    self, KeyPair, ParsedPublicKey, PqdsaKeyPair, PqdsaSigningAlgorithm,
    PqdsaVerificationAlgorithm,
};
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

const SOURCE: &str = "aws-lc-rs-1.19.0";
const ALGS: [&str; 6] = [
    "ML-KEM-512", "ML-KEM-768", "ML-KEM-1024", "ML-DSA-44", "ML-DSA-65", "ML-DSA-87",
];

enum Alg {
    Kem(&'static kem::Algorithm, usize), // expanded dk length
    Dsa(&'static PqdsaSigningAlgorithm, &'static PqdsaVerificationAlgorithm, usize), // expanded sk length
}

fn alg(name: &str) -> Option<Alg> {
    Some(match name {
        "ML-KEM-512" => Alg::Kem(&kem::ML_KEM_512, 1632),
        "ML-KEM-768" => Alg::Kem(&kem::ML_KEM_768, 2400),
        "ML-KEM-1024" => Alg::Kem(&kem::ML_KEM_1024, 3168),
        "ML-DSA-44" => Alg::Dsa(&signature::ML_DSA_44_SIGNING, &signature::ML_DSA_44, 2560),
        "ML-DSA-65" => Alg::Dsa(&signature::ML_DSA_65_SIGNING, &signature::ML_DSA_65, 4032),
        "ML-DSA-87" => Alg::Dsa(&signature::ML_DSA_87_SIGNING, &signature::ML_DSA_87, 4896),
        _ => return None,
    })
}

fn gen(name: &str, a: &Alg, n: usize) {
    let out = std::io::stdout();
    let mut out = out.lock();
    for _ in 0..n {
        let v = match a {
            Alg::Kem(k, _) => {
                let dk = DecapsulationKey::generate(k).expect("keygen");
                let ek = dk.encapsulation_key().expect("ek");
                json!({"source": SOURCE, "alg": name,
                    "pk": hex::encode(ek.key_bytes().expect("ek bytes").as_ref()),
                    "priv": hex::encode(dk.key_bytes().expect("dk bytes").as_ref())})
            }
            Alg::Dsa(s, _, _) => {
                let kp = PqdsaKeyPair::generate(s).expect("keygen");
                let mut msg = [0u8; 32];
                aws_lc_rs::rand::fill(&mut msg).expect("rand");
                let mut sig = vec![0u8; s.signature_len()];
                let l = kp.sign(&msg, &mut sig).expect("sign");
                sig.truncate(l);
                json!({"source": SOURCE, "alg": name,
                    "pk": hex::encode(kp.public_key().as_ref()),
                    "priv": hex::encode(kp.to_pkcs8v1().expect("pkcs8").as_ref()),
                    "msg": hex::encode(msg), "sig": hex::encode(sig)})
            }
        };
        writeln!(out, "{v}").unwrap();
    }
}

fn field(c: &Value, k: &str) -> Result<Vec<u8>, ()> {
    hex::decode(c.get(k).and_then(Value::as_str).ok_or(())?).map_err(|_| ())
}

// True when the bytes should go to the PKCS#8 import: a leading SEQUENCE tag,
// unless the length is exactly a native raw length and the DER length header
// does not cover the input (a raw key that happens to start with 0x30).
fn is_der(b: &[u8], native: &[usize]) -> bool {
    if b.first() != Some(&0x30) {
        return false;
    }
    if !native.contains(&b.len()) {
        return true;
    }
    match b.get(1) {
        Some(&l) if l < 0x80 => 2 + l as usize == b.len(),
        Some(&l) => {
            let n = (l & 0x7f) as usize;
            n >= 1 && n <= 4 && b.len() >= 2 + n
                && 2 + n + b[2..2 + n].iter().fold(0usize, |a, &x| (a << 8) | x as usize) == b.len()
        }
        None => false,
    }
}

const ACCEPT: &str = "accept";
const REJECT: &str = "reject";
const UNSUPPORTED: &str = "unsupported";

fn ar<T, E>(r: Result<T, E>) -> &'static str {
    if r.is_ok() { ACCEPT } else { REJECT }
}

fn probe_case(a: &Alg, c: &Value) -> Result<&'static str, ()> {
    let op = c.get("op").and_then(Value::as_str).ok_or(())?;
    Ok(match (a, op) {
        (Alg::Kem(k, _), "import_pub") => ar(EncapsulationKey::new(k, &field(c, "pk")?)),
        (Alg::Kem(k, _), "encap") => {
            ar(EncapsulationKey::new(k, &field(c, "pk")?).map_err(|_| ()).and_then(|ek| ek.encapsulate().map_err(|_| ())))
        }
        (Alg::Kem(k, dk_len), "import_priv") => {
            let p = field(c, "priv")?;
            // No PKCS#8 and no 64-byte seed import in aws_lc_rs::kem.
            if is_der(&p, &[*dk_len, 64]) || p.len() == 64 {
                UNSUPPORTED
            } else {
                ar(DecapsulationKey::new(k, &p))
            }
        }
        (Alg::Dsa(_, v, _), "import_pub") => ar(ParsedPublicKey::new(*v, field(c, "pk")?)),
        (Alg::Dsa(_, v, _), "verify") => {
            let (pk, msg, sig) = (field(c, "pk")?, field(c, "msg")?, field(c, "sig")?);
            ar(ParsedPublicKey::new(*v, pk).map_err(|_| ()).and_then(|k| k.verify_sig(&msg, &sig).map_err(|_| ())))
        }
        (Alg::Dsa(s, _, sk_len), "import_priv") => {
            let p = field(c, "priv")?;
            if is_der(&p, &[*sk_len, 32]) {
                ar(PqdsaKeyPair::from_pkcs8(s, &p))
            } else if p.len() == 32 {
                ar(PqdsaKeyPair::from_seed(s, &p))
            } else {
                ar(PqdsaKeyPair::from_raw_private_key(s, &p))
            }
        }
        (Alg::Kem(..), "verify") | (Alg::Dsa(..), "encap") => UNSUPPORTED,
        _ => UNSUPPORTED,
    })
}

fn probe(name: &str, a: &Alg) {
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
                eprintln!("aws-lc: unsupported alg {name:?}");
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
            gen(&name, &a, n)
        }
        Some("probe") => {
            let (name, a) = get_alg(2);
            probe(&name, &a)
        }
        _ => {
            eprintln!("usage: info | gen <ALG> <N> | probe <ALG>");
            std::process::exit(2)
        }
    }
}
