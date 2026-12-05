"""PuTTY generator, through PuTTY's own `testcrypt` test harness.

PuTTY builds `testcrypt`, a line-oriented interpreter over its crypto API, and ships `test/testcrypt.py`,
a Python binding to it. This driver imports that binding from the PuTTY source tree and calls
`ecdsa_generate`, `ssh_key_private_blob`, `ssh_key_public_blob` and `ssh_key_sign`, so every scalar
and signature comes from PuTTY's compiled code (keygen/ecdsa.c, crypto/ecc-ssh.c, crypto/dsa.c).

Layout expected under option `prefix` or ECCBIAS_PUTTY (default /opt/putty):
    testcrypt            the binary
    VERSION              the PuTTY release, e.g. 0.80
    src/test/testcrypt.py, src/test/testcrypt-func.h   (the binding reads the header at import)

Randomness: testcrypt has no system RNG. It serves PuTTY's `random_read` from a PRNG that we seed
(`random_make_prng`), so the private scalars are drawn by PuTTY's own method (mp_random_in_range:
bitlen + 128 random bits reduced mod n - 1, plus 1) from a seeded stream. The seed is recorded. The
nonce needs no randomness in either version: 0.80 derives it with dsa_gen_k (CVE-2024-31497 on
P-521) and 0.81 with RFC 6979.

Signatures are SSH blobs: string(alg) string(mpint r || mpint s). r_len and s_len are the SSH mpint
lengths, which, like DER, add a leading zero byte when the top bit is set.
"""

import hashlib
import os
import struct
import sys

from eccbias.core.key import ECKey
from eccbias.harness import Generator, SIGN_PLAN, MESSAGES

_BITS = {'P-256': 256, 'P-384': 384, 'P-521': 521}
_HASH = {'P-256': 'sha256', 'P-384': 'sha384', 'P-521': 'sha512'}


def ssh_strings(blob):
    """Split an SSH blob into its length-prefixed strings."""
    out, i = [], 0
    while i < len(blob):
        n, = struct.unpack('>I', blob[i:i + 4])
        out.append(blob[i + 4:i + 4 + n])
        i += 4 + n
    return out


def parse_private_blob(blob):
    """mpint d -> (d, stored length)."""
    d, = ssh_strings(blob)
    return int.from_bytes(d, 'big', signed=True), len(d)


def parse_public_blob(blob):
    """string alg, string curve, string Q -> (alg, curve, x, y, prefix byte)."""
    alg, curve, q = ssh_strings(blob)
    half = (len(q) - 1) // 2
    return alg.decode(), curve.decode(), int.from_bytes(q[1:1 + half], 'big'), int.from_bytes(q[1 + half:], 'big'), q[0]


def parse_signature_blob(blob):
    """string alg, string(mpint r, mpint s) -> (r, s, r_len, s_len)."""
    alg, rs = ssh_strings(blob)
    r, s = ssh_strings(rs)
    return int.from_bytes(r, 'big', signed=True), int.from_bytes(s, 'big', signed=True), len(r), len(s)


class PuTTY(Generator):

    library = 'PuTTY'

    def __init__(self, name, **options):
        super().__init__(name, **options)
        self.prefix = options.get('prefix') or os.environ.get('ECCBIAS_PUTTY', '/opt/putty')
        self.seed = int(options.get('seed', 1))
        self._tc = None

    def version(self):
        with open(os.path.join(self.prefix, 'VERSION')) as f:
            return f.read().strip()

    def curves(self):
        return list(_BITS)

    def source_extra(self):
        return {'notes': 'testcrypt harness; scalars from a seeded PRNG (seed {}) through PuTTY mp_random_in_range'
                         .format(self.seed)}

    def _binding(self):
        if self._tc is None:
            test_dir = os.path.join(self.prefix, 'src', 'test')
            os.environ['PUTTY_TESTCRYPT'] = os.path.join(self.prefix, 'testcrypt')
            if test_dir not in sys.path:
                sys.path.insert(0, test_dir)
            import testcrypt  # PuTTY's binding, from the source tree
            self._tc = testcrypt
        return self._tc

    def generate(self, curve, count, sign=True):
        tc = self._binding()
        bits = _BITS[curve]
        seed = hashlib.sha256('eccbias-putty-{}-{}-{}'.format(self.version(), curve, self.seed).encode()).digest()
        tc.random_make_prng('sha256', seed)
        for i in range(count):
            k = tc.ecdsa_generate(bits)
            if k is None:
                raise RuntimeError('ecdsa_generate({}) returned NULL'.format(bits))
            d, d_len = parse_private_blob(tc.ssh_key_private_blob(k))
            alg, cname, x, y, prefix = parse_public_blob(tc.ssh_key_public_blob(k))
            key = ECKey(curve=curve, d=d, x=x, y=y, id=i,
                        enc={'container': 'ssh', 'algorithm': alg, 'params': cname, 'point_prefix': prefix,
                             'priv_len': d_len})
            if sign:
                hash_name = _HASH[curve]
                nbytes = (bits + 7) // 8
                for msg_id, _ in SIGN_PLAN:
                    msg = MESSAGES[msg_id]
                    r, s, r_len, s_len = parse_signature_blob(tc.ssh_key_sign(k, msg, 0))
                    # add_signature recovers k from (r, s, z, d); feed it fixed-width r || s and then record
                    # PuTTY's own mpint lengths and format
                    raw = r.to_bytes(nbytes, 'big') + s.to_bytes(nbytes, 'big')
                    info = key.add_signature(raw, hashlib.new(hash_name, msg).digest(), hash_name, msg_id=msg_id,
                                             raw=True)
                    info['r_len'], info['s_len'], info['format'] = r_len, s_len, 'ssh'
            del k
            yield key
