"""Reference oracles: re-derive keys from seeds, verify and re-sign.

Uses kyber-py / dilithium-py (pure Python, readable, and they implement both
the final FIPS algorithms and the CRYSTALS round-3 ones) plus pyca/cryptography
for fast FIPS 204 verification.
"""
from __future__ import annotations

import copy
from functools import lru_cache

from dilithium_py.dilithium import Dilithium2, Dilithium3, Dilithium5
from dilithium_py.ml_dsa import ML_DSA_44, ML_DSA_65, ML_DSA_87
from kyber_py.kyber import Kyber512, Kyber768, Kyber1024
from kyber_py.ml_kem import ML_KEM_512, ML_KEM_768, ML_KEM_1024

FIPS = {
    "ML-KEM-512": ML_KEM_512, "ML-KEM-768": ML_KEM_768, "ML-KEM-1024": ML_KEM_1024,
    "ML-DSA-44": ML_DSA_44, "ML-DSA-65": ML_DSA_65, "ML-DSA-87": ML_DSA_87,
}
ROUND3 = {
    "ML-KEM-512": Kyber512, "ML-KEM-768": Kyber768, "ML-KEM-1024": Kyber1024,
    "ML-DSA-44": Dilithium2, "ML-DSA-65": Dilithium3, "ML-DSA-87": Dilithium5,
}


def derive_fips(alg: str, seed: bytes) -> tuple[bytes, bytes]:
    """(pk, expanded sk) per FIPS 203 ML-KEM.KeyGen_internal / FIPS 204 ML-DSA.KeyGen_internal."""
    return FIPS[alg].key_derive(seed)


def derive_round3(alg: str, seed: bytes) -> tuple[bytes, bytes]:
    """(pk, sk) as the round-3 CRYSTALS reference code would derive from the same coins."""
    inst = copy.copy(ROUND3[alg])
    chunks = [seed[i : i + 32] for i in range(0, len(seed), 32)]
    inst.random_bytes = lambda n: chunks.pop(0)
    return inst.keygen()


@lru_cache(maxsize=None)
def _pyca_pub(alg: str):
    from cryptography.hazmat.primitives.asymmetric import mldsa

    return getattr(mldsa, alg.replace("-", "") + "PublicKey", None)


def verify_fips204(alg: str, pk: bytes, msg: bytes, sig: bytes) -> bool:
    cls = _pyca_pub(alg)
    if cls is not None:
        try:
            cls.from_public_bytes(pk).verify(sig, msg)
            return True
        except Exception:
            return False
    try:
        return bool(FIPS[alg].verify(pk, msg, sig))
    except Exception:
        return False


def verify_round3(alg: str, pk: bytes, msg: bytes, sig: bytes) -> bool:
    try:
        return bool(ROUND3[alg].verify(pk, msg, sig))
    except Exception:
        return False


def sign_deterministic(alg: str, sk: bytes, msg: bytes) -> bytes:
    return FIPS[alg].sign(sk, msg, deterministic=True)


def sign_round3(alg: str, sk: bytes, msg: bytes) -> bytes:
    return ROUND3[alg].sign(sk, msg)
