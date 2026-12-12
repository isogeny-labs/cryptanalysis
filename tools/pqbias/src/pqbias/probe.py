"""Active probing: how does each library treat malformed or unusual inputs?

Unlike the passive views this needs to call the library, so it fingerprints an
implementation you can run or query, not a key you found.  Every case is
built from one fixed reference key, so a library's answers are deterministic
and one run per library is the whole dataset.

Cases marked `spec` have an answer required by FIPS 203 / FIPS 204; a library
that answers otherwise is non-conforming on that input.  The rest are choices
the standards leave open (which private-key encodings to import, whether to
cross-check redundant fields).
"""
from __future__ import annotations

import hashlib

from . import reference as ref
from .keyformat import pkcs8
from .params import PARAMS, Q_KEM

REF_SEED = hashlib.shake_256(b"pqbias probe reference key").digest(64)
OTHER_SEED = hashlib.shake_256(b"pqbias probe other key").digest(64)
MSG = b"pqbias probe message"

# id -> (description, answer required by the standard or None)
CASES = {
    "k1": ("encapsulate to a valid key (control)", "accept"),
    "k2": ("encapsulate to a key with a coefficient equal to q", "reject"),
    "k3": ("encapsulate to a key with a coefficient of 4095", "reject"),
    "k4": ("encapsulate to a key one byte short", "reject"),
    "k5": ("encapsulate to a key one byte long", "reject"),
    "d1": ("verify a valid signature (control)", "accept"),
    "d2": ("verify a signature made with context 'x' under the empty context", "reject"),
    "d3": ("verify with two hint indices swapped (non-canonical hint order)", "reject"),
    "d4": ("verify with a non-zero byte in the unused hint padding", "reject"),
    "d5": ("verify a signature one byte short", "reject"),
    "d6": ("import a public key one byte short", "reject"),
    "p1": ("import PKCS#8 seed", None),
    "p2": ("import PKCS#8 expandedKey", None),
    "p3": ("import PKCS#8 both", None),
    "p4": ("import PKCS#8 both where the seed belongs to another key", None),
    "p5": ("import PKCS#8 expandedKey with a corrupted public-key hash", None),
    "p6": ("import PKCS#8 expandedKey with an out-of-range secret coefficient", None),
    "p7": ("import PKCS#8 with a bare seed (no inner tag, pre-standard)", None),
    "p8": ("import raw seed", None),
    "p9": ("import raw expanded key", None),
    "p10": ("import raw expanded key with a corrupted public-key hash", None),
}


def _set_bits(buf: bytes, bit_off: int, width: int, value: int) -> bytes:
    n = int.from_bytes(buf, "little")
    n &= ~(((1 << width) - 1) << bit_off)
    n |= value << bit_off
    return n.to_bytes(len(buf), "little")


def _swap_hint(alg: str, sig: bytes) -> bytes | None:
    """Swap two hint indices inside one polynomial; the hint set is unchanged."""
    p = PARAMS[alg]
    h = bytearray(sig[-(p.omega + p.k):])
    start = 0
    for i in range(p.k):
        end = h[p.omega + i]
        if end - start >= 2:
            h[start], h[start + 1] = h[start + 1], h[start]
            return sig[: -(p.omega + p.k)] + bytes(h)
        start = end
    return None


def _pad_hint(alg: str, sig: bytes) -> bytes | None:
    p = PARAMS[alg]
    h = bytearray(sig[-(p.omega + p.k):])
    total = h[p.omega + p.k - 1]
    if total >= p.omega:
        return None
    h[p.omega - 1] = 1
    return sig[: -(p.omega + p.k)] + bytes(h)


def build_cases(alg: str) -> list[dict]:
    p = PARAMS[alg]
    seed, other = REF_SEED[: p.seed_len], OTHER_SEED[: p.seed_len]
    pk, sk = ref.derive_fips(alg, seed)
    out = []

    def add(cid, op, **fields):
        out.append({"id": cid, "op": op, **{k: v.hex() for k, v in fields.items()}})

    if p.kind == "kem":
        add("k1", "encap", pk=pk)
        add("k2", "encap", pk=_set_bits(pk, 0, 12, Q_KEM))
        add("k3", "encap", pk=_set_bits(pk, 0, 12, 4095))
        add("k4", "encap", pk=pk[:-1])
        add("k5", "encap", pk=pk + b"\0")
        hash_off = 384 * p.k + p.pk_len
        bad_hash = sk[:hash_off] + bytes([sk[hash_off] ^ 1]) + sk[hash_off + 1:]
        bad_coeff = _set_bits(sk, 0, 12, 4095)
    else:
        inst = ref.FIPS[alg]
        sig = None
        for ctr in range(64):  # find a signature that has two hints in one polynomial
            m = MSG + bytes([ctr])
            s = inst.sign(sk, m, deterministic=True)
            if _swap_hint(alg, s) and _pad_hint(alg, s):
                sig, msg = s, m
                break
        assert sig is not None
        add("d1", "verify", pk=pk, msg=msg, sig=sig)
        add("d2", "verify", pk=pk, msg=msg, sig=inst.sign(sk, msg, ctx=b"x", deterministic=True))
        add("d3", "verify", pk=pk, msg=msg, sig=_swap_hint(alg, sig))
        add("d4", "verify", pk=pk, msg=msg, sig=_pad_hint(alg, sig))
        add("d5", "verify", pk=pk, msg=msg, sig=sig[:-1])
        add("d6", "import_pub", pk=pk[:-1])
        # sk = rho(32) || K(32) || tr(64) || s1 || s2 || t0
        bad_hash = sk[:64] + bytes([sk[64] ^ 1]) + sk[65:]
        eta_bits = 3 if alg != "ML-DSA-65" else 4
        bad_coeff = _set_bits(sk, 128 * 8, eta_bits, (1 << eta_bits) - 1)
    add("p1", "import_priv", priv=pkcs8(alg, "seed", seed=seed))
    add("p2", "import_priv", priv=pkcs8(alg, "expanded", expanded=sk))
    add("p3", "import_priv", priv=pkcs8(alg, "both", seed=seed, expanded=sk))
    add("p4", "import_priv", priv=pkcs8(alg, "both", seed=other, expanded=sk))
    add("p5", "import_priv", priv=pkcs8(alg, "expanded", expanded=bad_hash))
    add("p6", "import_priv", priv=pkcs8(alg, "expanded", expanded=bad_coeff))
    add("p7", "import_priv", priv=pkcs8(alg, "bare-seed", seed=seed))
    add("p8", "import_priv", priv=seed)
    add("p9", "import_priv", priv=sk)
    add("p10", "import_priv", priv=bad_hash)
    return out


def group_by_vector(results: dict[str, dict[str, str]]) -> list[tuple[list[str], dict[str, str]]]:
    """results: source -> {case id -> answer}. Groups sources with identical answers."""
    groups: dict[tuple, list[str]] = {}
    for src, vec in sorted(results.items()):
        groups.setdefault(tuple(sorted(vec.items())), []).append(src)
    return [(srcs, dict(key)) for key, srcs in sorted(groups.items(), key=lambda kv: kv[1])]


def nonconforming(vec: dict[str, str]) -> list[str]:
    return [cid for cid, ans in sorted(vec.items())
            if CASES[cid][1] and ans not in (CASES[cid][1], "unsupported")]
