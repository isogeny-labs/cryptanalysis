"""Feature extraction.

Every feature is categorical, as in RSABias (which used small bit masks of
the modulus).  Features fall in two views:

  public   what a passive observer of public keys / signatures sees
  private  what the key owner (or a forensic examiner holding the private
           key file) sees: container layout, seed derivation, signing mode
"""
from __future__ import annotations

import hashlib

from . import reference as ref
from .keyformat import parse_private
from .params import PARAMS, Q_KEM

PUBLIC_PREFIXES = ("pub.", "sig.")
PRIVATE_PREFIXES = ("priv.", "deriv.", "sign.")


def view_of(name: str) -> str:
    return "public" if name.startswith(PUBLIC_PREFIXES) else "private"


def _unpack(data: bytes, bits: int) -> list[int]:
    n = int.from_bytes(data, "little")
    mask = (1 << bits) - 1
    return [(n >> (bits * i)) & mask for i in range(len(data) * 8 // bits)]


def _bucket(x: float, lo: float, hi: float) -> str:
    return "lo" if x < lo else ("hi" if x > hi else "mid")


def public_features(alg: str, pk: bytes) -> dict:
    p = PARAMS[alg]
    f = {}
    if len(pk) != p.pk_len:
        return {"pub.valid": "bad-len"}
    if p.kind == "kem":
        rho, coeffs = pk[-32:], _unpack(pk[:-32], 12)
        f["pub.valid"] = "ok" if max(coeffs) < Q_KEM else "noncanonical"
        n = len(coeffs)
        # mean of a uniform coefficient is (q-1)/2, sd q/sqrt(12); bucket at +-1 sigma of the mean
        sd = Q_KEM / 12**0.5 / n**0.5
        f["pub.t_mean"] = _bucket(sum(coeffs) / n, (Q_KEM - 1) / 2 - sd, (Q_KEM - 1) / 2 + sd)
        f["pub.t0_q4"] = str(min(coeffs[0], Q_KEM - 1) * 4 // Q_KEM)
    else:
        rho, coeffs = pk[:32], _unpack(pk[32:], 10)
        f["pub.valid"] = "ok"
        n = len(coeffs)
        sd = 1024 / 12**0.5 / n**0.5
        f["pub.t_mean"] = _bucket(sum(coeffs) / n, 511.5 - sd, 511.5 + sd)
        f["pub.t0_q4"] = str(coeffs[0] >> 8)
    f["pub.t0_mod3"] = str(coeffs[0] % 3)
    f["pub.tlast_mod3"] = str(coeffs[-1] % 3)
    f["pub.rho_hi3"] = str(rho[0] >> 5)
    f["pub.rho_lo2"] = str(rho[-1] & 3)
    return f


def signature_features(alg: str, pk: bytes, msg: bytes, sig: bytes) -> dict:
    p = PARAMS[alg]
    f = {}
    if len(sig) == p.sig_len:
        f["sig.len"] = "fips204"
    elif len(sig) == p.r3_sig_len:
        f["sig.len"] = "round3"
    else:
        f["sig.len"] = "other"
    if ref.verify_fips204(alg, pk, msg, sig):
        f["sig.verify"] = "fips204-pure-emptyctx"
    elif ref.verify_round3(alg, pk, msg, sig):
        f["sig.verify"] = "round3"
    else:
        f["sig.verify"] = "fail"
    ct_len = p.ctilde_len if f["sig.len"] == "fips204" else 32
    f["sig.ct_hi3"] = str(sig[0] >> 5)
    hint_w = sig[-1]  # last byte of the hint encoding is the total hint weight
    f["sig.hint_w"] = str(min(hint_w * 4 // (p.omega + 1), 3))
    z = _unpack(sig[ct_len : ct_len + 16], p.gamma1_bits)
    f["sig.z0_sign"] = str(int(z[0] > (1 << (p.gamma1_bits - 1))))
    return f


def private_features(alg: str, pk: bytes, priv: bytes, msg: bytes | None, sig: bytes | None,
                     deep: bool = True) -> dict:
    p = PARAMS[alg]
    k = parse_private(priv, alg)
    f = {
        "priv.container": k.container,
        "priv.format": k.fmt,
        "priv.p8": "n/a",
    }
    if k.container == "pkcs8":
        m = k.meta
        f["priv.p8"] = f"v{m['version']}/params-{m['algid_params']}/pub-{int(m['pubkey'])}/attrs-{int(m['attrs'])}"
    exp = k.expanded
    f["deriv.seed"] = "no-seed"
    if k.seed is not None and deep:
        d_pk, d_sk = ref.derive_fips(alg, k.seed)
        if d_pk == pk:
            f["deriv.seed"] = "fips"
            f["priv.both_consistent"] = "n/a" if exp is None else str(exp == d_sk)
            exp = exp or d_sk
        else:
            r_pk, r_sk = ref.derive_round3(alg, k.seed)
            f["deriv.seed"] = "round3" if r_pk == pk else "mismatch"
            if r_pk == pk:
                exp = exp or r_sk
    if p.kind == "kem" and k.expanded is not None and len(k.expanded) == p.sk_len:
        ek = k.expanded[384 * p.k : 384 * p.k + p.pk_len]
        h = k.expanded[384 * p.k + p.pk_len :][:32]
        f["priv.dk_check"] = "ok" if ek == pk and h == hashlib.sha3_256(ek).digest() else "bad"
    if p.kind == "dsa" and sig is not None and msg is not None:
        f["sign.mode"] = "unknown"
        if exp is not None and deep:
            if len(exp) == p.sk_len and ref.sign_deterministic(alg, exp, msg) == sig:
                f["sign.mode"] = "deterministic"
            elif len(exp) == p.r3_sk_len and ref.sign_round3(alg, exp, msg) == sig:
                f["sign.mode"] = "round3-deterministic"
            else:
                f["sign.mode"] = "randomized"
    return f


def extract(rec: dict, deep: bool = True) -> dict:
    """rec: {source, alg, pk, priv?, msg?, sig?} with hex values -> flat feature dict."""
    alg = rec["alg"]
    pk = bytes.fromhex(rec["pk"])
    msg = bytes.fromhex(rec["msg"]) if rec.get("msg") else None
    sig = bytes.fromhex(rec["sig"]) if rec.get("sig") else None
    f = {"source": rec.get("source", "?"), "alg": alg}
    f.update(public_features(alg, pk))
    if sig is not None:
        f.update(signature_features(alg, pk, msg, sig))
    if rec.get("priv"):
        f.update(private_features(alg, pk, bytes.fromhex(rec["priv"]), msg, sig, deep))
    return f
