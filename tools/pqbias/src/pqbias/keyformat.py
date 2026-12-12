"""Private/public key container parsing (PKCS#8, SPKI, PEM, raw).

Only the structure matters here: which of the three private-key encodings
allowed by the LAMPS ML-KEM / ML-DSA certificate profiles a library emits
(seed, expandedKey, or both), and the surrounding PKCS#8 details.
"""
from __future__ import annotations

import base64
import re
from dataclasses import dataclass, field

from .params import BY_OID, PARAMS, Params


class DerError(ValueError):
    pass


def _tlv(buf: bytes, off: int = 0):
    """Return (tag, value, next_offset) for the DER TLV at off."""
    if off + 2 > len(buf):
        raise DerError("truncated")
    tag = buf[off]
    ln = buf[off + 1]
    off += 2
    if ln & 0x80:
        n = ln & 0x7F
        if n == 0 or n > 4 or off + n > len(buf):
            raise DerError("bad length")
        ln = int.from_bytes(buf[off : off + n], "big")
        off += n
    if off + ln > len(buf):
        raise DerError("truncated value")
    return tag, buf[off : off + ln], off + ln


def _children(buf: bytes):
    out, off = [], 0
    while off < len(buf):
        tag, val, off = _tlv(buf, off)
        out.append((tag, val))
    return out


def _oid(val: bytes) -> str:
    parts = [val[0] // 40, val[0] % 40]
    n = 0
    for b in val[1:]:
        n = (n << 7) | (b & 0x7F)
        if not b & 0x80:
            parts.append(n)
            n = 0
    return ".".join(map(str, parts))


def unpem(data: bytes) -> bytes:
    m = re.search(rb"-----BEGIN ([A-Z0-9 ]+)-----(.*?)-----END \1-----", data, re.S)
    if not m:
        return data
    return base64.b64decode(m.group(2))


@dataclass
class PrivateKey:
    params: Params | None
    container: str  # "pkcs8" | "raw"
    fmt: str  # "seed" | "expanded" | "both" | "bare-seed" | "bare-expanded" | "r3-expanded" | "unknown"
    seed: bytes | None = None
    expanded: bytes | None = None
    meta: dict = field(default_factory=dict)


def _classify_raw(body: bytes, p: Params | None, prefix: str = ""):
    """Classify an untagged private-key blob by length."""
    cands = [p] if p else list(PARAMS.values())
    for c in cands:
        if len(body) == c.sk_len:
            return c, prefix + "expanded", None, body
        if c.kind == "dsa" and len(body) == c.r3_sk_len:
            return c, "r3-expanded", None, body
    for c in cands:
        if len(body) == c.seed_len:
            return (p, prefix + "seed", body, None)
    return p, "unknown", None, None


def parse_private(data: bytes, alg: str | None = None) -> PrivateKey:
    data = unpem(data)
    hint = PARAMS.get(alg) if alg else None
    try:
        tag, outer, end = _tlv(data)
        if tag != 0x30 or end != len(data):
            raise DerError("not a single SEQUENCE")
        kids = _children(outer)
        if len(kids) < 3 or kids[0][0] != 0x02 or kids[1][0] != 0x30 or kids[2][0] != 0x04:
            raise DerError("not PKCS#8")
        algid = _children(kids[1][1])
        p = BY_OID.get(_oid(algid[0][1]))
        if p is None:
            raise DerError("unknown OID")
    except (DerError, IndexError):
        p, fmt, seed, exp = _classify_raw(data, hint)
        return PrivateKey(p, "raw", fmt, seed, exp, {"len": len(data)})

    meta = {
        "version": int.from_bytes(kids[0][1], "big"),
        "algid_params": "absent" if len(algid) == 1 else ("null" if algid[1][0] == 0x05 else "other"),
        "attrs": any(t == 0xA0 for t, _ in kids[3:]),
        "pubkey": any(t in (0x81, 0xA1) for t, _ in kids[3:]),
        "len": len(data),
    }
    body = kids[2][1]
    seed = exp = None
    fmt = "unknown"
    try:
        t, v, e = _tlv(body)
        whole = e == len(body)
    except DerError:
        t, v, whole = None, b"", False
    if whole and t == 0x80 and len(v) == p.seed_len:
        fmt, seed = "seed", v
    elif whole and t == 0x04 and len(v) == p.sk_len:
        fmt, exp = "expanded", v
    elif whole and t == 0x30:
        inner = _children(v)
        if len(inner) == 2 and inner[0][0] == 0x04 and inner[1][0] == 0x04:
            fmt, seed, exp = "both", inner[0][1], inner[1][1]
    if fmt == "unknown":
        # pre-LAMPS encodings: the OCTET STRING holds the key with no inner tag
        _, fmt, seed, exp = _classify_raw(body, p, prefix="bare-")
        if fmt == "unknown" and whole and t == 0x04:
            _, fmt, seed, exp = _classify_raw(v, p, prefix="bare-")
    return PrivateKey(p, "pkcs8", fmt, seed, exp, meta)


def parse_public(data: bytes, alg: str | None = None) -> tuple[Params | None, bytes, str]:
    """Return (params, raw public key, container)."""
    data = unpem(data)
    try:
        tag, outer, end = _tlv(data)
        kids = _children(outer)
        if tag == 0x30 and end == len(data) and len(kids) == 2 and kids[0][0] == 0x30 and kids[1][0] == 0x03:
            p = BY_OID.get(_oid(_children(kids[0][1])[0][1]))
            if p:
                return p, kids[1][1][1:], "spki"
    except (DerError, IndexError):
        pass
    if alg:
        return PARAMS[alg], data, "raw"
    for p in PARAMS.values():
        if len(data) == p.pk_len:
            return p, data, "raw"
    return None, data, "raw"


# ------------------------------------------------------------------ encoding
def der(tag: int, body: bytes) -> bytes:
    n = len(body)
    if n < 128:
        return bytes([tag, n]) + body
    ln = n.to_bytes((n.bit_length() + 7) // 8, "big")
    return bytes([tag, 0x80 | len(ln)]) + ln + body


def oid_der(dotted: str) -> bytes:
    parts = list(map(int, dotted.split(".")))
    out = bytes([parts[0] * 40 + parts[1]])
    for p in parts[2:]:
        chunk = [p & 0x7F]
        while p > 0x7F:
            p >>= 7
            chunk.append(0x80 | (p & 0x7F))
        out += bytes(reversed(chunk))
    return der(0x06, out)


def spki(alg: str, pk: bytes) -> bytes:
    return der(0x30, der(0x30, oid_der(PARAMS[alg].oid)) + der(0x03, b"\0" + pk))


def pkcs8(alg: str, fmt: str, seed: bytes | None = None, expanded: bytes | None = None) -> bytes:
    """PKCS#8 with the private key in one of the LAMPS encodings, or the
    pre-LAMPS 'bare-seed' / 'bare-expanded' (no inner tag)."""
    inner = {
        "seed": lambda: der(0x80, seed),
        "expanded": lambda: der(0x04, expanded),
        "both": lambda: der(0x30, der(0x04, seed) + der(0x04, expanded)),
        "bare-seed": lambda: seed,
        "bare-expanded": lambda: expanded,
    }[fmt]()
    return der(0x30, der(0x02, b"\0") + der(0x30, oid_der(PARAMS[alg].oid)) + der(0x04, inner))
