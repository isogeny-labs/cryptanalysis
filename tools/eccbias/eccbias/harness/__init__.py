"""Key-generation harness: produce labelled datasets from the implementations installed here.

Every generator yields ECKey records for one curve, each with the private scalar as the library
stored it, the encoding facts of the library's own serialisation, and (for Weierstrass curves) ECDSA
signatures over fixed public messages: message 0 twice (to detect deterministic nonces) and message 1
once. Signatures are made by the library itself, so the recovered nonces describe its nonce generator.

Synthetic generators are positive controls with a known bias (see synthetic.py). They use a seeded
PRNG and are labelled category "Synthetic"; they never stand in for a real implementation.

Authorized scope: keys are generated locally by the operator from public libraries; nothing here reads
or targets anyone else's keys.
"""

import hashlib
import importlib

MESSAGES = [b'eccbias test message 0', b'eccbias test message 1']
# (message id, repeat) pairs signed per key
SIGN_PLAN = [(0, 0), (0, 1), (1, 0)]


def digest(msg_id, algorithm='sha256'):
    return hashlib.new(algorithm, MESSAGES[msg_id]).digest()


GENERATORS = {
    # name: (module, class)
    'synthetic': ('eccbias.harness.synthetic', 'Synthetic'),
    'openssl-genpkey': ('eccbias.harness.openssl_cli', 'OpenSSLGenpkey'),
    'openssl-ecparam': ('eccbias.harness.openssl_cli', 'OpenSSLEcparam'),
    'python-cryptography': ('eccbias.harness.pylibs', 'PythonCryptography'),
    'python-ecdsa': ('eccbias.harness.pylibs', 'PythonEcdsa'),
    'python-ecdsa-rfc6979': ('eccbias.harness.pylibs', 'PythonEcdsaDeterministic'),
    'pycryptodome': ('eccbias.harness.pylibs', 'PyCryptodome'),
    'pycryptodome-rfc6979': ('eccbias.harness.pylibs', 'PyCryptodomeDeterministic'),
    'pynacl': ('eccbias.harness.pylibs', 'PyNaCl'),
    'coincurve': ('eccbias.harness.pylibs', 'Coincurve'),
    'go': ('eccbias.harness.golang', 'Go'),
    'gpg': ('eccbias.harness.gnupg', 'GnuPG'),
    'java-sunec': ('eccbias.harness.programs', 'JavaSunEC'),
    'java-bc': ('eccbias.harness.programs', 'JavaBC'),
    'rust-crypto': ('eccbias.harness.programs', 'RustCrypto'),
    'mbedtls': ('eccbias.harness.programs', 'MbedTLS'),
    'wolfssl': ('eccbias.harness.programs', 'WolfSSL'),
    'boringssl': ('eccbias.harness.programs', 'BoringSSL'),
    'putty': ('eccbias.harness.putty', 'PuTTY'),
}


def verify_key(key):
    """Check that the recorded public part matches d (d*G == Q), independently of the generator.

    Weierstrass curves use python-ecdsa; X25519/Ed25519 use `cryptography` on the raw bytes. Returns
    True, False, or None when no independent check is available for the curve.
    """
    curve = key.curve
    if curve.kind == 'weierstrass' and 'x' in key and 'y' in key:
        try:
            from eccbias.harness.synthetic import _ecdsa_curves
            c = _ecdsa_curves().get(curve.name)
        except ImportError:
            return None
        if c is None:
            return None
        P = key['d'] * c.generator
        return P.x() == key['x'] and P.y() == key['y']
    if curve.name in ('X25519', 'Ed25519') and 'pub' in key:
        from cryptography.hazmat.primitives import serialization
        from cryptography.hazmat.primitives.asymmetric import x25519, ed25519
        raw = key['d'].to_bytes(32, 'little')
        cls = x25519.X25519PrivateKey if curve.name == 'X25519' else ed25519.Ed25519PrivateKey
        pub = cls.from_private_bytes(raw).public_key().public_bytes(serialization.Encoding.Raw,
                                                                     serialization.PublicFormat.Raw)
        recorded = key['pub']
        if len(recorded) == 33 and recorded[0] == 0x40:  # OpenPGP native point prefix
            recorded = recorded[1:]
        return pub == recorded
    return None


def get_generator(name, **options):
    if name not in GENERATORS:
        raise KeyError('Unknown generator "{}"; known: {}'.format(name, ', '.join(sorted(GENERATORS))))
    module, cls = GENERATORS[name]
    return getattr(importlib.import_module(module), cls)(name, **options)


class Generator:
    """Base class. Subclasses set `category`, `library`, implement `version()`, `curves()` and
    `generate(curve, count, sign)`; they must document how the scalar is obtained."""

    category = 'Library'
    library = None

    def __init__(self, name, **options):
        self.name = name
        self.options = options

    def version(self):
        raise NotImplementedError

    def curves(self):
        raise NotImplementedError

    def available(self):
        try:
            self.version()
            return True
        except Exception:
            return False

    def generate(self, curve, count, sign=True):
        raise NotImplementedError

    def source(self, curve):
        from eccbias.core.dataset import Source
        return Source(category=self.category, name=self.library, version=str(self.version()),
                      curve=curve, generator=self.name, **self.source_extra())

    def source_extra(self):
        return {}
