import json
import os
import random
import subprocess

import pytest

from eccbias.core import curves, der, features, table, classifier, dataset
from eccbias.core.key import ECKey, truncate_hash

HERE = os.path.dirname(__file__)
TRANS = os.path.join(HERE, '..', 'eccbias', 'model', 'transformations')


def trans(name):
    return features.Transformation.load(os.path.join(TRANS, name + '.json'))


def is_probable_prime(n, rounds=16):
    if n < 4:
        return n in (2, 3)
    d, s = n - 1, 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for a in (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)[:rounds]:
        x = pow(a, d, n)
        if x in (1, n - 1):
            continue
        for _ in range(s - 1):
            x = x * x % n
            if x == n - 1:
                break
        else:
            return False
    return True


# --- curves ------------------------------------------------------------------------------------

def test_curve_orders_are_prime_and_sized():
    for c in curves.known_curves():
        assert is_probable_prime(c.order), c.name
        if c.kind == 'weierstrass':
            assert c.order.bit_length() == c.width, c.name
        else:
            assert c.order.bit_length() < c.width


def test_curve_orders_match_python_ecdsa():
    ecdsa = pytest.importorskip('ecdsa')
    for name, attr in (('P-256', 'NIST256p'), ('P-384', 'NIST384p'), ('P-521', 'NIST521p'),
                       ('P-224', 'NIST224p'), ('secp256k1', 'SECP256k1'), ('brainpoolP256r1', 'BRAINPOOLP256r1')):
        if hasattr(ecdsa, attr):  # old python-ecdsa has no Brainpool curves
            assert curves.get_curve(name).order == getattr(ecdsa, attr).order


def test_wrap_bound_is_tiny_on_standard_curves():
    for name in ('P-256', 'secp256k1', 'P-384', 'P-521'):
        c = curves.get_curve(name)
        assert c.wrap_bound / c.order < 2 ** -30


# --- DER / key import --------------------------------------------------------------------------

def openssl(*args, input=None):
    return subprocess.run(['openssl'] + list(args), check=True, capture_output=True, input=input).stdout


def test_import_pkcs8_and_sec1_agree_on_the_scalar():
    pem_sec1 = openssl('ecparam', '-genkey', '-name', 'prime256v1', '-noout')
    pem_pkcs8 = openssl('pkcs8', '-topk8', '-nocrypt', input=pem_sec1)
    a = ECKey.import_standard_format(pem_sec1)
    b = ECKey.import_standard_format(pem_pkcs8)
    assert a['d'] == b['d'] and a['x'] == b['x'] and a['curve'] == 'P-256'
    assert a['enc']['container'] == 'sec1' and a['enc']['sec1_params'] is True and a['enc']['sec1_pubkey'] is True
    assert b['enc']['container'] == 'pkcs8' and b['enc']['params'] == 'named' and b['enc']['sec1_params'] is False
    assert a['enc']['priv_len'] == 32 and b['enc']['priv_len'] == 32
    assert a['enc']['point_prefix'] == 4
    # DER input works too
    der_bytes = openssl('ec', '-outform', 'DER', input=pem_sec1)
    c = ECKey.import_standard_format(der_bytes)
    assert c['d'] == a['d']


def test_import_compressed_point_and_explicit_params():
    pem = openssl('ec', '-conv_form', 'compressed', input=openssl('ecparam', '-genkey', '-name', 'prime256v1', '-noout'))
    k = ECKey.import_standard_format(pem)
    assert k['enc']['point_prefix'] in (2, 3)
    pem2 = openssl('ecparam', '-genkey', '-name', 'prime256v1', '-noout', '-param_enc', 'explicit')
    k2 = ECKey.import_standard_format(pem2)
    assert k2['enc']['params'] == 'explicit' and k2['curve'] == 'P-256'


def test_import_x25519_reads_raw_little_endian():
    pem = openssl('genpkey', '-algorithm', 'X25519')
    k = ECKey.import_standard_format(pem)
    assert k['curve'] == 'X25519' and k['enc']['algorithm'] == 'x25519' and k['enc']['priv_len'] == 32
    t = trans('scalar_v1')
    vec = dict(zip(t.feature_names, t.apply(k)))
    # OpenSSL stores the clamped scalar: low 3 bits clear, bit 254 set, bit 255 clear
    assert vec['clamped'] is True and vec['lsb3'] == 0 and vec['msb5'] in range(8, 16)


def test_ecdsa_signature_description_and_nonce_recovery():
    ecdsa = pytest.importorskip('ecdsa')
    from ecdsa.util import sigencode_der
    import hashlib
    sk = ecdsa.SigningKey.from_secret_exponent(12345678901234567890, curve=ecdsa.NIST256p)
    key = ECKey(curve='P-256', d=12345678901234567890)
    digest = hashlib.sha256(b'msg').digest()
    k_true = 0x5555_0000_1234_5678_9abc_def0_1234_5678_9abc_def0_1234_5678_9abc_def0_1234
    sig = sk.sign_digest(digest, sigencode=sigencode_der, k=k_true)
    info = key.add_signature(sig, digest, 'sha256', msg_id=0)
    assert info['k'] == k_true
    assert info['kc'] == min(k_true, curves.get_curve('P-256').order - k_true)
    assert info['r_len'] in (32, 33) and info['s_len'] in (32, 33) and not info['r_nonminimal']
    # the raw r||s form gives the same nonce
    key2 = ECKey(curve='P-256', d=12345678901234567890)
    raw = sk.sign_digest(digest, k=k_true)
    assert key2.add_signature(raw, digest, 'sha256', raw=True)['k'] == k_true


def test_truncate_hash_takes_leftmost_bits():
    assert truncate_hash(b'\xff' * 32, curves.get_curve('P-256').order) == (1 << 256) - 1
    assert truncate_hash(b'\xff' * 32, curves.get_curve('P-224').order) == (1 << 224) - 1
    assert truncate_hash(b'\xff' * 32, curves.get_curve('P-384').order) == (1 << 256) - 1


def test_json_roundtrip():
    key = ECKey(curve='P-256', d=3, x=5, y=7, id=1, enc={'container': 'sec1'},
                sigs=[{'r': 1, 's': 2, 'z': 3, 'k': 4, 'kc': 4, 'r_len': 32, 's_len': 32}])
    back = ECKey.import_json(key.export_json())
    assert back == key


# --- features ----------------------------------------------------------------------------------

def test_scalar_features_on_known_values():
    c = curves.get_curve('P-256')
    t = trans('scalar_v1')
    key = ECKey(curve='P-256', d=1 << 255)
    assert dict(zip(t.feature_names, t.apply(key))) == {'msb5': 16, 'deficit': 0, 'lsb3': 0, 'wrap': False,
                                                        'clamped': False}
    key = ECKey(curve='P-256', d=(1 << 250) + 7)
    assert dict(zip(t.feature_names, t.apply(key))) == {'msb5': 0, 'deficit': 4, 'lsb3': 7, 'wrap': False,
                                                        'clamped': False}
    # 2^256 - n for P-256 is about 2^224, so only scalars below that are in the wrap region
    assert t.apply(ECKey(curve='P-256', d=(1 << 200) + 1))[3] is True
    clamped = (1 << 254) | (0xABCDEF << 100)
    assert dict(zip(t.feature_names, t.apply(ECKey(curve='P-256', d=clamped))))['clamped'] is True
    assert c.wrap_bound == (1 << 256) - c.order


def test_feature_value_sets_cover_outputs():
    t = trans('scalar_v1')
    rng = random.Random(1)
    c = curves.get_curve('P-256')
    values = t.values()
    for _ in range(500):
        vec = t.apply(ECKey(curve='P-256', d=rng.randrange(1, c.order)))
        for v, allowed in zip(vec, values):
            assert v in allowed


def test_uniform_expectation_matches_simulation():
    t = trans('scalar_v1')
    c = curves.get_curve('P-256')
    exp = table.uniform_expectation(t, c)
    assert abs(sum(exp['msb5'].values()) - 1) < 1e-12
    assert abs(exp['deficit'][0] - 0.5) < 1e-9 and abs(exp['deficit'][1] - 0.25) < 1e-9
    assert abs(sum(exp['deficit'].values()) - 1) < 1e-12
    rng = random.Random(7)
    vecs = [t.apply(ECKey(curve='P-256', d=rng.randrange(1, c.order))) for _ in range(20000)]
    d = features.Distribution.tally(t, vecs)
    g = table.log_likelihood_vs_uniform(d, exp)
    for name, r in g.items():
        assert r['p'] > 1e-4, (name, r)


def test_distribution_io_and_distance(tmp_path):
    t = trans('scalar_v1')
    a = features.Distribution.tally(t, [(1, 0, 0, False, False)] * 3 + [(2, 0, 0, False, False)])
    b = features.Distribution.tally(t, [(1, 0, 0, False, False)] * 4)
    assert abs(a.tvd(b) - 0.25) < 1e-12
    p = tmp_path / 'dist.json'
    a.save(p)
    assert features.Distribution.load(p).counts == a.counts
    assert a.marginal(0).counts == {(1,): 3, (2,): 1}
    assert a.add(b).total == 8


# --- synthetic controls, clustering, classification -------------------------------------------

def _synthetic_dist(variant, n=600, seed=1, curve='P-256', sign=False, trans_name='scalar_v1', **opts):
    from eccbias.harness.synthetic import Synthetic
    g = Synthetic('synthetic', variant=variant, seed=seed, **opts)
    t = trans(trans_name)
    vecs = []
    for key in g.generate(curve, n, sign=sign):
        vecs.extend(t.vectors(key))
    return features.Distribution.tally(t, vecs)


def test_positive_controls_show_their_feature():
    c = curves.get_curve('P-256')
    t = trans('scalar_v1')
    exp = table.uniform_expectation(t, c)
    u = _synthetic_dist('uniform')
    for name, r in table.log_likelihood_vs_uniform(u, exp).items():
        assert r['p'] > 1e-4 and r['unexpected_values'] == 0, name
    checks = {'topbit': ('deficit', {0}), 'halfrange': ('msb5', set(range(16))), 'clamp': ('clamped', {True}),
              'lsbzero': ('lsb3', {0, 2, 4, 6}), 'short': ('deficit', {4})}
    for variant, (feature, allowed) in checks.items():
        d = _synthetic_dist(variant)
        i = t.feature_names.index(feature)
        seen = {k[0] for k in d.marginal(i).counts}
        assert seen <= allowed, (variant, seen)
        g = table.log_likelihood_vs_uniform(d, exp)
        assert g[feature]['p'] < 1e-12 or g[feature]['unexpected_values'] > 0, variant


def test_modred_bias_visible_on_toy_order_only():
    from eccbias.harness.synthetic import Synthetic
    t = trans('scalar_v1')
    toy = 'a000000000000000000000000000000000000000000000000000000000000001'
    for variant, expect_wrap in (('modred', True), ('uniform', False)):
        g = Synthetic('synthetic', variant=variant, seed=3, order=toy)
        d = features.Distribution.tally(t, [t.apply(k) for k in g.generate('toy', 2000, sign=False)])
        wrap = d.marginal(3).normalized().get((True,), 0.0)
        c = curves.get_curve('toy', toy)
        p_uniform = (c.wrap_bound - 1) / (c.order - 1)
        # under mod reduction the wrap region has double mass: 2 * (2^W - n) / 2^W
        p_modred = 2 * c.wrap_bound / (1 << c.width)
        target = p_modred if expect_wrap else p_uniform
        assert abs(wrap - target) < 0.04, (variant, wrap, target)


def test_nonce_controls_show_their_feature():
    pytest.importorskip('ecdsa')
    t = trans('nonce_v1')
    exp_uniform = _synthetic_dist('uniform+k_uniform', n=200, sign=True, trans_name='nonce_v1')
    # kc = min(k, n-k) < n/2 so the deficit is at least 1 for every nonce
    assert {k[0] for k in exp_uniform.marginal(1).counts} <= {1, 2, 3, 4}
    top8 = _synthetic_dist('uniform+k_top8zero', n=200, sign=True, trans_name='nonce_v1')
    assert {k[0] for k in top8.marginal(0).counts} == {0}
    assert {k[0] for k in top8.marginal(1).counts} == {4}
    lsb = _synthetic_dist('uniform+k_lsbzero', n=200, sign=True, trans_name='nonce_v1')
    n = curves.get_curve('P-256').order
    assert {k[0] for k in lsb.marginal(2).counts} <= {0, n & 7}
    highs = _synthetic_dist('uniform+k_highs', n=200, sign=True, trans_name='nonce_v1')
    low_s = highs.marginal(3).normalized().get((True,), 0)
    assert 0.35 < low_s < 0.65
    normalised = top8.marginal(3).normalized().get((True,), 0)
    assert normalised == 1.0
    # low_s=0 keeps the planted nonce bias but leaves s signed, matching PuTTY's and OpenSSL's storage
    top8_highs = _synthetic_dist('uniform+k_top8zero', n=200, sign=True, trans_name='nonce_v1', low_s='0')
    assert {k[0] for k in top8_highs.marginal(0).counts} == {0}
    assert 0.35 < top8_highs.marginal(3).normalized().get((True,), 0) < 0.65


def test_deterministic_feature():
    pytest.importorskip('ecdsa')
    from eccbias.harness.synthetic import Synthetic
    t = trans('encoding_v1')
    i = t.feature_names.index('deterministic')
    det = next(Synthetic('synthetic', variant='uniform+k_rfc6979', seed=1).generate('P-256', 1, sign=True))
    rnd = next(Synthetic('synthetic', variant='uniform+k_uniform', seed=1).generate('P-256', 1, sign=True))
    assert t.apply(det)[i] is True and t.apply(rnd)[i] is False


def test_clustering_separates_controls_and_joins_replicates():
    labels = ['uniform seed1', 'uniform seed2', 'topbit', 'clamp', 'short']
    dists = [_synthetic_dist('uniform', seed=1), _synthetic_dist('uniform', seed=2), _synthetic_dist('topbit'),
             _synthetic_dist('clamp'), _synthetic_dist('short')]
    groups, _, dm = table.cluster(labels, dists, threshold=1.0)
    by_label = {lab: g for g, members in groups.items() for lab in members}
    assert by_label['uniform seed1'] == by_label['uniform seed2']
    assert len({by_label[l] for l in ('uniform seed1', 'topbit', 'clamp', 'short')}) == 4
    # control feature carries no signal: every arm is one group
    cd = [_synthetic_dist(v, trans_name='control_mod3') for v in ('uniform', 'topbit', 'clamp', 'short')]
    cgroups, _, _ = table.cluster(['u', 't', 'c', 's'], cd, threshold=0.2)
    assert len(cgroups) == 1


def test_bayes_table_build_classify_evaluate(tmp_path):
    t = trans('scalar_v1')
    groups = {'1': ['uniform'], '2': ['topbit'], '3': ['clamp']}
    bt = classifier.BayesTable(t, groups, 'complex', alpha=0.0)
    for name in groups.values():
        bt.add_distribution(name[0], _synthetic_dist(name[0], n=800, seed=11))
    bt.build()
    bt.save(tmp_path / 'table.json')
    bt = classifier.BayesTable.load(tmp_path / 'table.json')
    # fresh keys from another seed
    test_sets = []
    for g, (name,) in groups.items():
        from eccbias.harness.synthetic import Synthetic
        vecs = [t.apply(k) for k in Synthetic('synthetic', variant=name, seed=99).generate('P-256', 200, sign=False)]
        test_sets.append((g, vecs))
    res = classifier.evaluate(bt, test_sets, batch_sizes=(1, 10), top_n=(1,))
    assert res[10]['top'][1] / res[10]['n'] > 0.95
    assert res[1]['top'][1] / res[1]['n'] > 0.6
    # a clamped key rules out the uniform-only groups that never produced the clamp... but uniform
    # produces the clamp with probability 1/32, so check the ranking instead
    ranked = bt.classify([(9, 1, 0, False, True)])
    assert ranked[0][0] == '3'
    naive = classifier.BayesTable(t, groups, 'naive', alpha=0.5)
    for name in groups.values():
        naive.add_distribution(name[0], _synthetic_dist(name[0], n=800, seed=11))
    naive.build()
    assert naive.classify([(9, 1, 0, False, True)])[0][0] == '3'


def test_dataset_writer_reader_roundtrip(tmp_path):
    src = dataset.Source(category='Synthetic', name='synthetic', version='v', generator='synthetic', curve='P-256')
    w = dataset.Writer(tmp_path, src)
    keys = [ECKey(curve='P-256', d=i + 1, id=i) for i in range(5)]
    for k in keys:
        w.write(k)
    ds = w.close()
    found = dataset.DataSet.find(tmp_path)
    assert len(found) == 1 and found[0].records() == 5
    assert [k['d'] for k in found[0].iterator(verify=True)] == [1, 2, 3, 4, 5]
    assert ds.source.full_name() == 'Synthetic synthetic v synthetic P-256'


def test_compare_report_formats():
    a = _synthetic_dist('uniform', seed=1)
    b = _synthetic_dist('topbit', seed=1)
    rep = table.compare(a, b)
    deficit = [f for f in rep['features'] if f['name'] == 'deficit'][0]
    assert deficit['chi2_p'] < 1e-12
    txt = table.format_compare(rep)
    assert 'deficit' in txt and 'total variation' in txt


def test_naf_weight_and_weight_features():
    from eccbias.core.features import naf_weight
    assert naf_weight(0) == 0 and naf_weight(1) == 1 and naf_weight(3) == 2 and naf_weight(7) == 2  # 7 = 8 - 1
    assert naf_weight((1 << 255) - 1) == 2          # 2^255 - 1 = 2^255 - 2^0
    t = trans('weight_v1')
    c = curves.get_curve('P-256')
    rng = random.Random(9)
    vecs = [t.apply(ECKey(curve='P-256', d=rng.randrange(1, c.order))) for _ in range(3000)]
    d = features.Distribution.tally(t, vecs)
    # Bouncy Castle's rejection region (NAF weight < W/4) is about 5e-7 of uniform scalars
    assert d.marginal(1).counts.get((True,), 0) == 0
    zs = d.marginal(0).normalized()
    assert 0.25 < zs.get((0,), 0) < 0.50                   # most mass within half a standard deviation
    low = ECKey(curve='P-256', d=(1 << 255) + 1)           # NAF weight 2
    assert dict(zip(t.feature_names, t.apply(low)))['naf_low'] is True
