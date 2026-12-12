// pqbias generator for the Cryspen `libcrux-ml-kem` and `libcrux-ml-dsa` crates.
//
// Subcommands (see ../README.md): `info`, `gen <ALG> <N>`, `probe <ALG>`.
//
// Key export: libcrux has no PKCS#8; "priv" is the raw native private key as
// returned by keygen (ML-KEM: expanded `dk`, 1632/2400/3168 bytes; ML-DSA:
// expanded `sk`, 2560/4032/4896 bytes).
//
// RNG: libcrux-ml-kem keygen uses its `rand` module with the OS `SysRng`.
// libcrux-ml-dsa has no RNG path: keygen and sign both take a caller-supplied
// 32-byte randomness array, filled here from the OS via getrandom. Signing is
// therefore always hedged (FIPS 204 rnd = fresh OS randomness).
use std::io::{self, BufRead, Write};

const SOURCE: &str = concat!(
    "libcrux-ml-kem",
    "0.0.13",
    "-ml-dsa",
    "0.0.13"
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
        let mut rng = rand::rngs::SysRng;
        for _ in 0..$n {
            let kp = libcrux_ml_kem::$m::rand::generate_key_pair(&mut rng).expect("OS RNG");
            emit($alg, kp.pk(), kp.sk(), None, None);
        }
    }};
}

macro_rules! dsa_gen {
    ($m:ident, $alg:expr, $n:expr) => {{
        for _ in 0..$n {
            let kp = libcrux_ml_dsa::$m::generate_key_pair(os_random::<32>());
            let msg = os_random::<32>();
            // Hedged: the API requires caller randomness; we pass fresh OS bytes.
            let sig = libcrux_ml_dsa::$m::sign(&kp.signing_key, &msg, &[], os_random::<32>())
                .expect("sign");
            emit(
                $alg,
                kp.verification_key.as_slice(),
                kp.signing_key.as_slice(),
                Some(&msg),
                Some(sig.as_slice()),
            );
        }
    }};
}

fn gen(alg: &str, n: usize) {
    match alg {
        "ML-KEM-512" => kem_gen!(mlkem512, alg, n),
        "ML-KEM-768" => kem_gen!(mlkem768, alg, n),
        "ML-KEM-1024" => kem_gen!(mlkem1024, alg, n),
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
    ($m:ident, $pkt:ident, $skt:ident, $op:expr, $line:expr) => {{
        use libcrux_ml_kem::$m as p;
        match $op {
            "import_pub" => {
                // libcrux has no parse step beyond a length-checked TryFrom;
                // its import-time check is `validate_public_key` (FIPS 203 7.2).
                let Some(pk) = hexf($line, "pk") else { return R::Reject };
                match p::$pkt::try_from(pk.as_slice()) {
                    Ok(pk) => b(p::validate_public_key(&pk)),
                    Err(_) => R::Reject,
                }
            }
            "encap" => {
                let Some(pk) = hexf($line, "pk") else { return R::Reject };
                match p::$pkt::try_from(pk.as_slice()) {
                    Ok(pk) => {
                        if !p::validate_public_key(&pk) {
                            return R::Reject;
                        }
                        let mut rng = rand::rngs::SysRng;
                        b(p::rand::encapsulate(&pk, &mut rng).is_ok())
                    }
                    Err(_) => R::Reject,
                }
            }
            "import_priv" => {
                let Some(sk) = hexf($line, "priv") else { return R::Reject };
                if is_der_sequence(&sk) {
                    // DER SEQUENCE: libcrux has no PKCS#8 import.
                    return R::Unsupported;
                }
                match p::$skt::try_from(sk.as_slice()) {
                    // validate_private_key ignores the ciphertext and checks
                    // H(ek) stored in dk (FIPS 203 7.3 check 3).
                    Ok(sk) => b(p::validate_private_key(&sk, &Default::default())),
                    Err(_) => R::Reject,
                }
            }
            "verify" => R::Unsupported,
            _ => R::Unsupported,
        }
    }};
}

macro_rules! dsa_probe {
    ($m:ident, $vk:ident, $sk:ident, $sig:ident, $op:expr, $line:expr) => {{
        use libcrux_ml_dsa::$m as p;
        use libcrux_ml_dsa::$m::{$sig, $sk, $vk};
        match $op {
            "import_pub" => {
                // libcrux has no public-key parse/validate call; only a
                // fixed-size constructor. Length check is all it offers.
                let Some(pk) = hexf($line, "pk") else { return R::Reject };
                b(pk.len() == $vk::len())
            }
            "verify" => {
                let (Some(pk), Some(msg), Some(sig)) =
                    (hexf($line, "pk"), hexf($line, "msg"), hexf($line, "sig"))
                else {
                    return R::Reject;
                };
                let (Ok(pk), Ok(sig)) = (
                    <[u8; $vk::len()]>::try_from(pk.as_slice()),
                    <[u8; $sig::len()]>::try_from(sig.as_slice()),
                ) else {
                    return R::Reject;
                };
                let vk = $vk::new(pk);
                let sig = $sig::new(sig);
                b(p::verify(&vk, &msg, &[], &sig).is_ok())
            }
            "import_priv" => {
                let Some(sk) = hexf($line, "priv") else { return R::Reject };
                if is_der_sequence(&sk) {
                    return R::Unsupported;
                }
                // Only a fixed-size constructor exists; no validation call.
                b(sk.len() == $sk::len())
            }
            "encap" => R::Unsupported,
            _ => R::Unsupported,
        }
    }};
}

fn probe_one(alg: &str, op: &str, line: &str) -> R {
    match alg {
        "ML-KEM-512" => kem_probe!(mlkem512, MlKem512PublicKey, MlKem512PrivateKey, op, line),
        "ML-KEM-768" => kem_probe!(mlkem768, MlKem768PublicKey, MlKem768PrivateKey, op, line),
        "ML-KEM-1024" => kem_probe!(mlkem1024, MlKem1024PublicKey, MlKem1024PrivateKey, op, line),
        "ML-DSA-44" => dsa_probe!(
            ml_dsa_44,
            MLDSA44VerificationKey,
            MLDSA44SigningKey,
            MLDSA44Signature,
            op,
            line
        ),
        "ML-DSA-65" => dsa_probe!(
            ml_dsa_65,
            MLDSA65VerificationKey,
            MLDSA65SigningKey,
            MLDSA65Signature,
            op,
            line
        ),
        "ML-DSA-87" => dsa_probe!(
            ml_dsa_87,
            MLDSA87VerificationKey,
            MLDSA87SigningKey,
            MLDSA87Signature,
            op,
            line
        ),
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
