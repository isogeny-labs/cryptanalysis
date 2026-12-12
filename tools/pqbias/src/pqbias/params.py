"""Parameter-set constants from FIPS 203 / FIPS 204 (and round-3 sizes)."""
from dataclasses import dataclass

Q_KEM = 3329
Q_DSA = 8380417


@dataclass(frozen=True)
class Params:
    name: str
    kind: str  # "kem" | "dsa"
    oid: str
    k: int
    pk_len: int
    sk_len: int  # expanded private key
    seed_len: int
    sig_len: int = 0
    l: int = 0
    omega: int = 0
    ctilde_len: int = 0
    gamma1_bits: int = 0
    # CRYSTALS round-3 sizes, for spotting pre-standard material
    r3_sk_len: int = 0
    r3_sig_len: int = 0


def _kem(name, oid, k):
    return Params(name, "kem", oid, k, 384 * k + 32, 768 * k + 96, 64, r3_sk_len=768 * k + 96)


PARAMS = {
    p.name: p
    for p in [
        _kem("ML-KEM-512", "2.16.840.1.101.3.4.4.1", 2),
        _kem("ML-KEM-768", "2.16.840.1.101.3.4.4.2", 3),
        _kem("ML-KEM-1024", "2.16.840.1.101.3.4.4.3", 4),
        Params("ML-DSA-44", "dsa", "2.16.840.1.101.3.4.3.17", 4, 1312, 2560, 32, 2420, 4, 80, 32, 18, 2528, 2420),
        Params("ML-DSA-65", "dsa", "2.16.840.1.101.3.4.3.18", 6, 1952, 4032, 32, 3309, 5, 55, 48, 20, 4000, 3293),
        Params("ML-DSA-87", "dsa", "2.16.840.1.101.3.4.3.19", 8, 2592, 4896, 32, 4627, 7, 75, 64, 20, 4864, 4595),
    ]
}
BY_OID = {p.oid: p for p in PARAMS.values()}
