import os
import random

from pqbias import analysis as an
from pqbias import reference as ref
from pqbias.features import extract, public_features
from pqbias.keyformat import parse_private, parse_public
from pqbias.params import PARAMS


def der(tag, body):
    n = len(body)
    ln = bytes([n]) if n < 128 else bytes([0x80 | len(n.to_bytes((n.bit_length() + 7) // 8, "big"))]) + n.to_bytes((n.bit_length() + 7) // 8, "big")
    return bytes([tag]) + ln + body


def oid(dotted):
    parts = list(map(int, dotted.split(".")))
    out = bytes([parts[0] * 40 + parts[1]])
    for p in parts[2:]:
        chunk = [p & 0x7F]
        while p > 0x7F:
            p >>= 7
            chunk.append(0x80 | (p & 0x7F))
        out += bytes(reversed(chunk))
    return der(0x06, out)


def pkcs8(alg, inner):
    return der(0x30, der(0x02, b"\0") + der(0x30, oid(PARAMS[alg].oid)) + der(0x04, inner))


def test_pkcs8_three_choices():
    alg = "ML-KEM-768"
    seed = os.urandom(64)
    pk, sk = ref.derive_fips(alg, seed)
    for fmt, inner in [("seed", der(0x80, seed)), ("expanded", der(0x04, sk)),
                       ("both", der(0x30, der(0x04, seed) + der(0x04, sk)))]:
        k = parse_private(pkcs8(alg, inner))
        assert (k.container, k.fmt, k.params.name) == ("pkcs8", fmt, alg)
    assert parse_private(seed, alg).fmt == "seed"
    assert parse_private(sk).fmt == "expanded"
    spki = der(0x30, der(0x30, oid(PARAMS[alg].oid)) + der(0x03, b"\0" + pk))
    assert parse_public(spki)[1:] == (pk, "spki")


def test_seed_derivation_distinguishes_round3_from_fips():
    for alg, n in (("ML-KEM-768", 64), ("ML-DSA-44", 32)):
        seed = os.urandom(n)
        fips_pk, _ = ref.derive_fips(alg, seed)
        r3_pk, _ = ref.derive_round3(alg, seed)
        assert fips_pk != r3_pk
        assert extract({"alg": alg, "pk": fips_pk.hex(), "priv": seed.hex()})["deriv.seed"] == "fips"
        assert extract({"alg": alg, "pk": r3_pk.hex(), "priv": seed.hex()})["deriv.seed"] == "round3"
        assert extract({"alg": alg, "pk": r3_pk.hex(), "priv": os.urandom(n).hex()})["deriv.seed"] == "mismatch"


def test_signing_mode_and_round3_signature():
    alg = "ML-DSA-44"
    pk, sk = ref.FIPS[alg].keygen()
    msg = b"m"
    det = extract({"alg": alg, "pk": pk.hex(), "priv": sk.hex(), "msg": msg.hex(),
                   "sig": ref.FIPS[alg].sign(sk, msg, deterministic=True).hex()})
    rnd = extract({"alg": alg, "pk": pk.hex(), "priv": sk.hex(), "msg": msg.hex(),
                   "sig": ref.FIPS[alg].sign(sk, msg).hex()})
    assert det["sign.mode"] == "deterministic" and rnd["sign.mode"] == "randomized"
    assert det["sig.verify"] == rnd["sig.verify"] == "fips204-pure-emptyctx"
    pk3, sk3 = ref.ROUND3[alg].keygen()
    r3 = extract({"alg": alg, "pk": pk3.hex(), "priv": sk3.hex(), "msg": msg.hex(),
                  "sig": ref.ROUND3[alg].sign(sk3, msg).hex()})
    assert r3["sig.verify"] == "round3" and r3["priv.format"] == "r3-expanded"


def test_noncanonical_kem_key_flagged():
    alg = "ML-KEM-512"
    pk, _ = ref.FIPS[alg].keygen()
    bad = b"\xff\xff" + pk[2:]  # first coefficient = 0xfff >= q
    assert public_features(alg, pk)["pub.valid"] == "ok"
    assert public_features(alg, bad)["pub.valid"] == "noncanonical"


def _fake(source, n, biased=False, alg="ML-KEM-512"):
    out = []
    for _ in range(n):
        pk = bytearray(ref.FIPS[alg].keygen()[0])
        if biased:
            pk[-32] &= 0x7F  # top bit of rho[0] always clear: a 1-bit RNG bias
        out.append({"source": source, "alg": alg, "pk": bytes(pk).hex()})
    return out


def test_grouping_has_power_and_respects_null():
    """Honest sources merge; a planted 1-bit bias in rho is detected and classified."""
    random.seed(0)
    recs = _fake("a", 300) + _fake("b", 300) + _fake("biased", 300, biased=True)
    rows = [extract(r) for r in recs]
    feats = an.feature_names(rows, "public")
    groups, _ = an.group_sources(rows, feats)
    assert groups == [["a", "b"], ["biased"]]
    label = lambda r: "biased" if r["source"] == "biased" else "ab"
    train, test = an.split(rows)
    nb = an.NaiveBayes(feats).fit(train, label)
    assert an.accuracy(nb, test, label, batch=50) == 1.0
    assert 0.6 < an.accuracy(nb, test, label, batch=1) < 0.9  # one key carries ~1 bit at most


def test_audit_finds_duplicates():
    recs = _fake("a", 3)
    recs.append(dict(recs[0]))
    assert [f[0] for f in an.audit(recs)] == ["duplicate-public-key"]


def test_probe_cases_and_reference_answers():
    from pqbias.generate import _probe_purepy, _probe_pyca
    from pqbias.probe import CASES, build_cases, group_by_vector, nonconforming

    for alg in ("ML-KEM-768", "ML-DSA-44"):
        cases = build_cases(alg)
        assert {c["id"] for c in cases} <= set(CASES)
        got = dict(_probe_pyca(alg, cases))
        assert nonconforming(got) == []  # pyca/cryptography gives every answer the standards require
        ctrl = "k1" if "KEM" in alg else "d1"
        assert got[ctrl] == "accept" and dict(_probe_purepy(alg, cases))[ctrl] == "accept"
    lenient = dict(got, d3="accept")
    assert nonconforming(lenient) == ["d3"]
    assert len(group_by_vector({"a": got, "b": dict(got), "c": lenient})) == 2


def test_pkcs8_encoder_round_trips():
    from pqbias.keyformat import pkcs8, spki

    alg = "ML-DSA-44"
    seed = os.urandom(32)
    pk, sk = ref.derive_fips(alg, seed)
    for fmt in ("seed", "expanded", "both", "bare-seed"):
        k = parse_private(pkcs8(alg, fmt, seed=seed, expanded=sk))
        assert k.fmt == fmt and k.container == "pkcs8"
    assert parse_public(spki(alg, pk))[1] == pk
