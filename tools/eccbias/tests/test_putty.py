"""PuTTY driver: SSH blob parsing (no PuTTY needed) and, where ECCBIAS_PUTTY points at a build, generation."""

import os
import struct

import pytest

from eccbias import harness
from eccbias.harness import putty


def _s(b):
    return struct.pack('>I', len(b)) + b


def _mpint(v):
    n = (v.bit_length() + 8) // 8  # one spare bit, as SSH mpint does
    return _s(v.to_bytes(n, 'big'))


def test_ssh_strings_roundtrip():
    assert putty.ssh_strings(_s(b'abc') + _s(b'') + _s(b'\x00\x01')) == [b'abc', b'', b'\x00\x01']


def test_parse_private_blob_lengths():
    d, n = putty.parse_private_blob(_mpint(0x7f))
    assert (d, n) == (0x7f, 1)
    d, n = putty.parse_private_blob(_mpint(0x80))
    assert (d, n) == (0x80, 2)  # sign byte, as PuTTY's put_mp_ssh2 writes it


def test_parse_public_and_signature_blobs():
    x, y = 3, 5
    q = b'\x04' + x.to_bytes(66, 'big') + y.to_bytes(66, 'big')
    alg, curve, px, py, prefix = putty.parse_public_blob(_s(b'ecdsa-sha2-nistp521') + _s(b'nistp521') + _s(q))
    assert (alg, curve, px, py, prefix) == ('ecdsa-sha2-nistp521', 'nistp521', 3, 5, 4)
    r, s = 0x1234, 0x80
    blob = _s(b'ecdsa-sha2-nistp521') + _s(_mpint(r) + _mpint(s))
    assert putty.parse_signature_blob(blob) == (r, s, 2, 2)


def test_seeded_generators_include_putty():
    from eccbias import scale
    assert 'putty' in scale.SEEDED_GENERATORS and 'synthetic' in scale.SEEDED_GENERATORS


@pytest.mark.skipif(not os.path.exists(os.path.join(os.environ.get('ECCBIAS_PUTTY', '/opt/putty'), 'testcrypt')),
                    reason='no PuTTY testcrypt build')
@pytest.mark.parametrize('curve', ['P-256', 'P-521'])
def test_putty_generate(curve):
    gen = harness.get_generator('putty', seed=7)
    keys = list(gen.generate(curve, 3, sign=True))
    assert len(keys) == 3 and all(harness.verify_key(k) for k in keys)
    assert all(len(k['sigs']) == 3 and all('kc' in s and s['format'] == 'ssh' for s in k['sigs']) for k in keys)
    # the same seed gives the same scalars: the run is reproducible from its recorded seed
    again = list(harness.get_generator('putty', seed=7).generate(curve, 3, sign=False))
    assert [k['d'] for k in again] == [k['d'] for k in keys]
