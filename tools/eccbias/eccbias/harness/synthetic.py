"""Synthetic scalar and nonce generators with a known bias: the positive controls.

Each variant states the bias it plants and the feature that must see it. The PRNG is Python's
`random.Random(seed)`, deterministic on purpose; these records calibrate the detector and never
stand in for a real implementation.

Scalar variants (feature in scalar_v1 that sees it):
  uniform      rejection sampling of W bits in [1, n)                         (none: the null arm)
  modred       W random bits mod n: values below 2^W - n get double mass       (wrap; only visible when
               2^W - n is a sizeable fraction of n, i.e. on a toy order)
  modred64     (W + 64) random bits mod (n - 1) + 1, FIPS 186-4 B.4.1          (none: negligible bias)
  topbit       bit W-1 forced to 1                                             (deficit always 0, msb5 >= 16)
  halfrange    W-1 random bits: d < 2^(W-1)                                    (deficit >= 1, msb5 < 16)
  clamp        X25519 clamp on W bits                                          (clamped, lsb3 = 0)
  lsbzero      lowest bit cleared                                              (lsb3 even)
  short        W-8 random bits                                                 (deficit = 4 (cap), msb5 = 0)

Nonce variants (feature in nonce_v1 that sees it), signatures made with python-ecdsa and an explicit k:
  k_uniform    rejection sampling                                               (none)
  k_top8zero   top 8 bits of k zero (the lattice-attack setting)              (k_msb5 = 0, k_deficit = 4)
  k_lsbzero    lowest 3 bits of k zero                                         (k_lsb3 = 0)
  k_rfc6979    deterministic nonce from (d, z) via python-ecdsa                 (deterministic = True)
  k_highs      s left unnormalised (python-ecdsa's default)                     (low_s about 1/2)
Option low_s=0 leaves s unnormalised for any nonce variant (version suffix "-highs"), so a control arm
can match an implementation that stores s as signed, such as PuTTY or OpenSSL.
Scalar variant and nonce variant are combined as "<scalar>+<nonce>", e.g. "uniform+k_top8zero".
"""

import hashlib
import random

from eccbias.core import curves
from eccbias.core.key import ECKey
from eccbias.harness import Generator, SIGN_PLAN, digest

SCALAR_VARIANTS = ['uniform', 'modred', 'modred64', 'topbit', 'halfrange', 'clamp', 'lsbzero', 'short']
NONCE_VARIANTS = ['k_uniform', 'k_top8zero', 'k_lsbzero', 'k_rfc6979', 'k_highs']

_ECDSA_CURVES = None


def _ecdsa_curves():
    global _ECDSA_CURVES
    if _ECDSA_CURVES is None:
        import ecdsa
        # older python-ecdsa (before 0.14) has no Brainpool curves: keep what the installed version has
        names = {'P-256': 'NIST256p', 'P-384': 'NIST384p', 'P-521': 'NIST521p', 'P-224': 'NIST224p',
                 'secp256k1': 'SECP256k1', 'brainpoolP256r1': 'BRAINPOOLP256r1',
                 'brainpoolP384r1': 'BRAINPOOLP384r1', 'brainpoolP512r1': 'BRAINPOOLP512r1'}
        _ECDSA_CURVES = {k: getattr(ecdsa, v) for k, v in names.items() if hasattr(ecdsa, v)}
    return _ECDSA_CURVES


def draw_scalar(rng, curve, variant):
    n, w = curve.order, curve.width
    if variant == 'uniform':
        while True:
            d = rng.getrandbits(w)
            if 0 < d < n:
                return d
    if variant == 'modred':
        return rng.getrandbits(w) % n
    if variant == 'modred64':
        return rng.getrandbits(w + 64) % (n - 1) + 1
    if variant == 'topbit':
        while True:
            d = rng.getrandbits(w) | (1 << (w - 1))
            if d < n:
                return d
    if variant == 'halfrange':
        while True:
            d = rng.getrandbits(w - 1)
            if d:
                return d
    if variant == 'clamp':
        d = rng.getrandbits(w)
        d &= ~7
        d &= ~(1 << (w - 1))
        d |= 1 << (w - 2)
        return d
    if variant == 'lsbzero':
        while True:
            d = rng.getrandbits(w) & ~1
            if 0 < d < n:
                return d
    if variant == 'short':
        while True:
            d = rng.getrandbits(w - 8)
            if d:
                return d
    raise ValueError('Unknown scalar variant "{}"'.format(variant))


def draw_nonce(rng, curve, variant):
    n, w = curve.order, curve.width
    if variant in ('k_uniform', 'k_highs', 'k_rfc6979'):
        while True:
            k = rng.getrandbits(w)
            if 0 < k < n:
                return k
    if variant == 'k_top8zero':
        while True:
            k = rng.getrandbits(w - 8)
            if k:
                return k
    if variant == 'k_lsbzero':
        while True:
            k = rng.getrandbits(w) & ~7
            if 0 < k < n:
                return k
    raise ValueError('Unknown nonce variant "{}"'.format(variant))


class Synthetic(Generator):
    """options: variant='uniform+k_uniform', seed=int, order=hex string for a toy curve,
    low_s=1|0 (default 1: normalise s to the low half; 0 leaves s as signed, like PuTTY and OpenSSL, and
    appends '-highs' to the version so the arm is its own source)."""

    category = 'Synthetic'
    library = 'synthetic'

    def __init__(self, name, **options):
        super().__init__(name, **options)
        variant = options.get('variant', 'uniform+k_uniform')
        parts = variant.split('+')
        self.scalar_variant = parts[0]
        self.nonce_variant = parts[1] if len(parts) > 1 else 'k_uniform'
        if self.scalar_variant not in SCALAR_VARIANTS:
            raise ValueError('scalar variant must be one of {}'.format(SCALAR_VARIANTS))
        if self.nonce_variant not in NONCE_VARIANTS:
            raise ValueError('nonce variant must be one of {}'.format(NONCE_VARIANTS))
        self.seed = int(options.get('seed', 1))
        self.order = options.get('order')
        self.low_s = str(options.get('low_s', '1')).lower() not in ('0', 'false', 'no')

    def version(self):
        v = '{}+{}'.format(self.scalar_variant, self.nonce_variant)
        return v if self.low_s else v + '-highs'

    def curves(self):
        return [c.name for c in curves.known_curves()] + ['toy']

    def source_extra(self):
        extra = {'seed': self.seed}
        if self.order:
            extra['order'] = self.order
        return extra

    def generate(self, curve_name, count, sign=True):
        curve = curves.get_curve(curve_name, self.order)
        rng = random.Random('eccbias-synthetic:{}:{}:{}'.format(self.version(), curve.name, self.seed))
        ec_curve = _ecdsa_curves().get(curve.name) if sign and curve.kind == 'weierstrass' else None
        for i in range(count):
            key = ECKey(curve=curve.name, d=draw_scalar(rng, curve, self.scalar_variant), id=i)
            if curve.kind == 'toy':
                key['order'] = format(curve.order, 'x')
            if ec_curve is not None and 0 < key['d'] < curve.order:
                self._sign(key, curve, ec_curve, rng)
            yield key

    def _sign(self, key, curve, ec_curve, rng):
        import ecdsa
        from ecdsa.util import sigencode_der
        sk = ecdsa.SigningKey.from_secret_exponent(key['d'], curve=ec_curve)
        key['x'] = sk.verifying_key.pubkey.point.x()
        key['y'] = sk.verifying_key.pubkey.point.y()
        for msg_id, _ in SIGN_PLAN:
            dg = digest(msg_id)
            if self.nonce_variant == 'k_rfc6979':
                sig = sk.sign_digest_deterministic(dg, hashfunc=hashlib.sha256, sigencode=sigencode_der)
            else:
                k = draw_nonce(rng, curve, self.nonce_variant)
                sig = sk.sign_digest(dg, sigencode=sigencode_der, k=k)
            if self.low_s and self.nonce_variant != 'k_highs':
                sig = normalize_low_s(sig, curve)
            key.add_signature(sig, dg, 'sha256', msg_id=msg_id)


def normalize_low_s(sig_der, curve):
    """Re-encode a DER signature with s in the low half, as libsecp256k1 and Go do."""
    from eccbias.core import der
    info = der.describe_ecdsa_signature(sig_der)
    r, s = info['r'], info['s']
    if s * 2 > curve.order:
        s = curve.order - s
    return encode_der_signature(r, s)


def encode_der_signature(r, s):
    def integer(v):
        b = v.to_bytes((v.bit_length() + 8) // 8, 'big')  # minimal with sign bit clear
        return b'\x02' + _length(len(b)) + b
    body = integer(r) + integer(s)
    return b'\x30' + _length(len(body)) + body


def _length(n):
    if n < 0x80:
        return bytes([n])
    b = n.to_bytes((n.bit_length() + 7) // 8, 'big')
    return bytes([0x80 | len(b)]) + b
