// Driver for the RustCrypto `ml-kem` and `ml-dsa` crates.
// Implements the contract in ../README.md: info | gen <ALG> <N> | probe <ALG>.
// "priv" is the crate's default PKCS#8 export; the signature comes from the
// default `Signer::sign` path.
use ml_dsa::pkcs8::EncodePrivateKey as _;
use ml_dsa::signature::{Keypair, SignatureEncoding, Signer};
use ml_dsa::{MlDsa44, MlDsa65, MlDsa87, SigningKey};
use ml_kem::kem::Kem;
use ml_kem::{KeyExport, MlKem1024, MlKem512, MlKem768};

const SOURCE: &str = "rustcrypto-ml-kem0.3-ml-dsa0.1";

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

macro_rules! kem {
    ($p:ty, $alg:expr, $n:expr) => {
        for _ in 0..$n {
            let (dk, ek) = <$p>::generate_keypair();
            let der = dk.to_pkcs8_der().expect("pkcs8");
            emit($alg, ek.to_bytes().as_slice(), der.as_bytes(), None, None);
        }
    };
}

macro_rules! dsa {
    ($p:ty, $alg:expr, $n:expr) => {
        for _ in 0..$n {
            use ml_dsa::Generate;
            let sk = SigningKey::<$p>::generate();
            let mut msg = [0u8; 32];
            getrandom::fill(&mut msg).unwrap();
            let sig = sk.sign(&msg);
            let der = sk.to_pkcs8_der().expect("pkcs8");
            let vk = sk.verifying_key();
            emit($alg, vk.encode().as_slice(), der.as_bytes(), Some(&msg), Some(sig.to_bytes().as_ref()));
        }
    };
}

fn field(line: &str, key: &str) -> Vec<u8> {
    let pat = format!("\"{key}\": \"");
    let pat2 = format!("\"{key}\":\"");
    let start = line
        .find(&pat)
        .map(|i| i + pat.len())
        .or_else(|| line.find(&pat2).map(|i| i + pat2.len()));
    match start {
        Some(s) => {
            let end = line[s..].find('"').map(|e| s + e).unwrap_or(line.len());
            hex::decode(&line[s..end]).unwrap_or_default()
        }
        None => Vec::new(),
    }
}

fn text(line: &str, key: &str) -> String {
    for pat in [format!("\"{key}\": \""), format!("\"{key}\":\"")] {
        if let Some(i) = line.find(&pat) {
            let s = i + pat.len();
            let e = line[s..].find('"').map(|e| s + e).unwrap_or(line.len());
            return line[s..e].to_string();
        }
    }
    String::new()
}

fn verdict(ok: bool) -> &'static str {
    if ok { "accept" } else { "reject" }
}

macro_rules! kem_probe {
    ($p:ty, $op:expr, $line:expr) => {{
        use ml_kem::pkcs8::DecodePrivateKey;
        use ml_kem::{DecapsulationKey, EncapsulationKey};
        let pk = field($line, "pk");
        let sk = field($line, "priv");
        match $op {
            "import_pub" | "encap" => match pk.as_slice().try_into() {
                Ok(arr) => match EncapsulationKey::<$p>::new(&arr) {
                    Ok(ek) => {
                        if $op == "encap" {
                            use ml_kem::kem::Encapsulate;
                            let _ = ek.encapsulate();
                        }
                        "accept"
                    }
                    Err(_) => "reject",
                },
                Err(_) => "reject",
            },
            "import_priv" => {
                if sk.first() == Some(&0x30) {
                    verdict(DecapsulationKey::<$p>::from_pkcs8_der(&sk).is_ok())
                } else if sk.len() == 64 {
                    let seed: ml_kem::Seed = sk.as_slice().try_into().unwrap();
                    let _ = DecapsulationKey::<$p>::from_seed(seed);
                    "accept"
                } else {
                    match sk.as_slice().try_into() {
                        #[allow(deprecated)]
                        Ok(arr) => verdict(DecapsulationKey::<$p>::from_expanded(&arr).is_ok()),
                        Err(_) => "reject",
                    }
                }
            }
            _ => "unsupported",
        }
    }};
}

macro_rules! dsa_probe {
    ($p:ty, $op:expr, $line:expr) => {{
        use ml_dsa::pkcs8::DecodePrivateKey;
        use ml_dsa::signature::Verifier;
        use ml_dsa::{EncodedVerifyingKey, ExpandedSigningKey, Signature, VerifyingKey};
        let pk = field($line, "pk");
        let sk = field($line, "priv");
        let vk = EncodedVerifyingKey::<$p>::try_from(pk.as_slice())
            .ok()
            .map(|e| VerifyingKey::<$p>::decode(&e));
        match $op {
            "import_pub" => verdict(vk.is_some()),
            "verify" => {
                let msg = field($line, "msg");
                let sig = field($line, "sig");
                match (vk, Signature::<$p>::try_from(sig.as_slice())) {
                    (Some(vk), Ok(sig)) => verdict(vk.verify(&msg, &sig).is_ok()),
                    _ => "reject",
                }
            }
            "import_priv" => {
                if sk.first() == Some(&0x30) {
                    verdict(SigningKey::<$p>::from_pkcs8_der(&sk).is_ok())
                } else if sk.len() == 32 {
                    let seed: ml_dsa::Seed = sk.as_slice().try_into().unwrap();
                    let _ = SigningKey::<$p>::from_seed(&seed);
                    "accept"
                } else {
                    match sk.as_slice().try_into() {
                        #[allow(deprecated)]
                        Ok(arr) => {
                            let _ = ExpandedSigningKey::<$p>::from_expanded(&arr);
                            "accept"
                        }
                        Err(_) => "reject",
                    }
                }
            }
            _ => "unsupported",
        }
    }};
}

fn answer(alg: &str, line: &str) -> &'static str {
    let op = text(line, "op");
    let op = op.as_str();
    match alg {
        "ML-KEM-512" => kem_probe!(MlKem512, op, line),
        "ML-KEM-768" => kem_probe!(MlKem768, op, line),
        "ML-KEM-1024" => kem_probe!(MlKem1024, op, line),
        "ML-DSA-44" => dsa_probe!(MlDsa44, op, line),
        "ML-DSA-65" => dsa_probe!(MlDsa65, op, line),
        _ => dsa_probe!(MlDsa87, op, line),
    }
}

const ALGS: [&str; 6] = ["ML-KEM-512", "ML-KEM-768", "ML-KEM-1024", "ML-DSA-44", "ML-DSA-65", "ML-DSA-87"];

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("");
    let alg = args.get(2).map(String::as_str).unwrap_or("");
    if cmd != "info" && !ALGS.contains(&alg) {
        eprintln!("unsupported alg {alg}");
        std::process::exit(1)
    }
    match cmd {
        "info" => println!(
            "{{\"source\":\"{SOURCE}\",\"algs\":[{}]}}",
            ALGS.map(|a| format!("\"{a}\"")).join(",")
        ),
        "gen" => {
            let n: usize = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(100);
            match alg {
                "ML-KEM-512" => kem!(MlKem512, alg, n),
                "ML-KEM-768" => kem!(MlKem768, alg, n),
                "ML-KEM-1024" => kem!(MlKem1024, alg, n),
                "ML-DSA-44" => dsa!(MlDsa44, alg, n),
                "ML-DSA-65" => dsa!(MlDsa65, alg, n),
                _ => dsa!(MlDsa87, alg, n),
            }
        }
        "probe" => {
            std::panic::set_hook(Box::new(|_| {}));
            for line in std::io::stdin().lines().map_while(Result::ok) {
                let id = text(&line, "id");
                let res = std::panic::catch_unwind(|| answer(alg, &line)).unwrap_or("reject");
                println!("{{\"source\":\"{SOURCE}\",\"alg\":\"{alg}\",\"id\":\"{id}\",\"result\":\"{res}\"}}");
            }
        }
        _ => {
            eprintln!("usage: info | gen <ALG> <N> | probe <ALG>");
            std::process::exit(1)
        }
    }
}
