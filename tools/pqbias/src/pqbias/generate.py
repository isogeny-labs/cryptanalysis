"""Drive each available library to produce keys (and ML-DSA signatures).

Every source is asked for its *default* behaviour: default keygen entry point,
default private-key export, default signing call.  Defaults are what ends up
in the field, and they are where implementations actually differ.
"""
from __future__ import annotations

import json
import os
import shutil
import subprocess
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from .keyformat import parse_public
from .params import PARAMS

ROOT = Path(__file__).resolve().parents[2]


def _rec(source, alg, pk, priv, msg=None, sig=None):
    r = {"source": source, "alg": alg, "pk": pk.hex(), "priv": priv.hex()}
    if sig is not None:
        r["msg"], r["sig"] = msg.hex(), sig.hex()
    return r


# ---------------------------------------------------------------- OpenSSL CLI
def find_openssl() -> dict[str, str]:
    """Map 'openssl-<version>' -> binary for every distinct OpenSSL >= 3.5 found."""
    cands = [shutil.which("openssl")] + [
        str(p) for p in sorted(Path("/opt/homebrew/opt").glob("openssl@*/bin/openssl"))
    ] + [str(p) for p in sorted(Path("/usr/local/opt").glob("openssl@*/bin/openssl"))]
    out = {}
    for c in filter(None, cands):
        try:
            v = subprocess.check_output([c, "version"], text=True).split()
            ok = subprocess.run([c, "genpkey", "-algorithm", "ML-KEM-768", "-outform", "DER"],
                                capture_output=True).returncode == 0
        except Exception:
            continue
        if v[0] == "OpenSSL" and ok:
            out.setdefault(f"openssl-{v[1]}", c)
    return out


def gen_openssl(binary: str, source: str, alg: str, n: int):
    is_dsa = PARAMS[alg].kind == "dsa"

    def one(i):
        with tempfile.TemporaryDirectory() as d:
            key, msgf = os.path.join(d, "k.der"), os.path.join(d, "m")
            priv = subprocess.check_output([binary, "genpkey", "-algorithm", alg, "-outform", "DER"])
            Path(key).write_bytes(priv)
            spki = subprocess.check_output(
                [binary, "pkey", "-inform", "DER", "-in", key, "-pubout", "-outform", "DER"])
            pk = parse_public(spki)[1]
            if not is_dsa:
                return _rec(source, alg, pk, priv)
            msg = os.urandom(32)
            Path(msgf).write_bytes(msg)
            sig = subprocess.check_output(
                [binary, "pkeyutl", "-sign", "-keyform", "DER", "-inkey", key, "-in", msgf])
            return _rec(source, alg, pk, priv, msg, sig)

    with ThreadPoolExecutor(8) as ex:
        yield from ex.map(one, range(n))


# ---------------------------------------------------------- pyca/cryptography
def gen_pyca(alg: str, n: int):
    import cryptography
    from cryptography.hazmat.primitives import serialization as s
    from cryptography.hazmat.primitives.asymmetric import mldsa, mlkem

    name = alg.replace("-", "") + "PrivateKey"
    cls = getattr(mlkem if PARAMS[alg].kind == "kem" else mldsa, name, None)
    if cls is None:
        return
    source = f"pyca-cryptography-{cryptography.__version__}"
    for _ in range(n):
        k = cls.generate()
        priv = k.private_bytes(s.Encoding.DER, s.PrivateFormat.PKCS8, s.NoEncryption())
        pk = k.public_key().public_bytes_raw()
        if PARAMS[alg].kind == "dsa":
            msg = os.urandom(32)
            yield _rec(source, alg, pk, priv, msg, k.sign(msg))
        else:
            yield _rec(source, alg, pk, priv)


# ------------------------------------------- pure-Python reference (FIPS, r3)
def gen_purepy(alg: str, n: int, round3: bool = False):
    from importlib.metadata import version

    from . import reference as ref

    inst = (ref.ROUND3 if round3 else ref.FIPS)[alg]
    lib = "dilithium-py" if PARAMS[alg].kind == "dsa" else "kyber-py"
    source = f"{lib}-{version(lib)}" + ("-round3" if round3 else "")
    for _ in range(n):
        pk, sk = inst.keygen()
        if PARAMS[alg].kind == "dsa":
            msg = os.urandom(32)
            yield _rec(source, alg, pk, sk, msg, inst.sign(sk, msg))
        else:
            yield _rec(source, alg, pk, sk)


# ------------------------------------------------------- external drivers
def external_drivers() -> dict[str, Path]:
    """Every generators/<name>/run.sh that answers `info` (see generators/README.md)."""
    out = {}
    for run in sorted((ROOT / "generators").glob("*/run.sh")):
        try:
            p = subprocess.run([str(run), "info"], capture_output=True, text=True, timeout=1800)
            info = json.loads(p.stdout)
        except Exception:
            continue
        if p.returncode == 0:
            out[run.parent.name] = (run, info)
    return out


def _external_gen(run, alg, n):
    p = subprocess.run([str(run), "gen", alg, str(n)], capture_output=True, text=True)
    if p.returncode != 0:
        return
    for line in p.stdout.splitlines():
        if line.strip():
            yield json.loads(line)


def generate(alg: str, n: int, log=print):
    """Yield records from every source available on this machine."""
    jobs = [(name, lambda b=b, name=name: gen_openssl(b, name, alg, n)) for name, b in find_openssl().items()]
    jobs.append(("pyca-cryptography", lambda: gen_pyca(alg, n)))
    for name, (run, info) in external_drivers().items():
        if alg in info.get("algs", []):
            jobs.append((info["source"], lambda run=run: _external_gen(run, alg, n)))
        else:
            log(f"  {info['source']}: does not offer {alg}, skipped")
    jobs.append(("pure-python FIPS", lambda: gen_purepy(alg, n)))
    jobs.append(("pure-python round-3", lambda: gen_purepy(alg, n, round3=True)))
    for name, job in jobs:
        count = 0
        for r in job():
            count += 1
            yield r
        log(f"  {name}: {count} records" + ("" if count else " (unsupported, skipped)"))


# ------------------------------------------------------------------- probing
def _probe_openssl(binary, alg, cases):
    from .keyformat import spki

    def run(args, **kw):
        return subprocess.run([binary, *args], capture_output=True, **kw).returncode == 0

    for c in cases:
        with tempfile.TemporaryDirectory() as d:
            f = lambda name, data: (Path(d, name).write_bytes(data), os.path.join(d, name))[1]
            pub = f("pub.der", spki(alg, bytes.fromhex(c["pk"]))) if "pk" in c else None
            if c["op"] == "import_pub":
                ok = run(["pkey", "-pubin", "-inform", "DER", "-in", pub, "-noout"])
            elif c["op"] == "encap":
                ok = run(["pkeyutl", "-encap", "-pubin", "-keyform", "DER", "-inkey", pub,
                          "-out", os.path.join(d, "ct"), "-secret", os.path.join(d, "ss")])
            elif c["op"] == "verify":
                ok = run(["pkeyutl", "-verify", "-pubin", "-keyform", "DER", "-inkey", pub,
                          "-in", f("m", bytes.fromhex(c["msg"])), "-sigfile", f("s", bytes.fromhex(c["sig"]))])
            else:
                priv = bytes.fromhex(c["priv"])
                if priv[:1] != b"\x30":
                    yield c["id"], "unsupported"  # the CLI imports PKCS#8 only
                    continue
                ok = run(["pkey", "-inform", "DER", "-in", f("k.der", priv), "-noout"])
        yield c["id"], "accept" if ok else "reject"


def _probe_pyca(alg, cases):
    from cryptography.hazmat.primitives import serialization as s
    from cryptography.hazmat.primitives.asymmetric import mldsa, mlkem

    mod = mlkem if PARAMS[alg].kind == "kem" else mldsa
    pub = getattr(mod, alg.replace("-", "") + "PublicKey", None)
    prv = getattr(mod, alg.replace("-", "") + "PrivateKey", None)
    if pub is None:
        return
    for c in cases:
        try:
            if c["op"] == "import_pub":
                pub.from_public_bytes(bytes.fromhex(c["pk"]))
            elif c["op"] == "encap":
                pub.from_public_bytes(bytes.fromhex(c["pk"])).encapsulate()
            elif c["op"] == "verify":
                pub.from_public_bytes(bytes.fromhex(c["pk"])).verify(bytes.fromhex(c["sig"]), bytes.fromhex(c["msg"]))
            else:
                priv = bytes.fromhex(c["priv"])
                if priv[:1] == b"\x30":
                    s.load_der_private_key(priv, None)
                elif len(priv) == PARAMS[alg].seed_len:
                    prv.from_seed_bytes(priv)
                else:
                    yield c["id"], "unsupported"  # no expanded-key import
                    continue
            yield c["id"], "accept"
        except Exception:
            yield c["id"], "reject"


def _probe_purepy(alg, cases):
    from . import reference as ref

    inst = ref.FIPS[alg]
    for c in cases:
        try:
            if c["op"] == "encap":
                inst.encaps(bytes.fromhex(c["pk"]))
                yield c["id"], "accept"
            elif c["op"] == "verify":
                ok = inst.verify(bytes.fromhex(c["pk"]), bytes.fromhex(c["msg"]), bytes.fromhex(c["sig"]))
                yield c["id"], "accept" if ok else "reject"
            else:
                yield c["id"], "unsupported"  # keys are plain bytes; there is no import step
        except Exception:
            yield c["id"], "reject"


def probe(alg: str, log=print) -> dict[str, dict[str, str]]:
    """source -> {case id -> accept | reject | unsupported} for every library here."""
    import cryptography
    from importlib.metadata import version

    from .probe import build_cases

    cases = build_cases(alg)
    out = {name: dict(_probe_openssl(b, alg, cases)) for name, b in find_openssl().items()}
    out[f"pyca-cryptography-{cryptography.__version__}"] = dict(_probe_pyca(alg, cases))
    lib = "dilithium-py" if PARAMS[alg].kind == "dsa" else "kyber-py"
    out[f"{lib}-{version(lib)}"] = dict(_probe_purepy(alg, cases))
    stdin = "\n".join(json.dumps(c) for c in cases) + "\n"
    for name, (run, info) in external_drivers().items():
        if alg not in info.get("algs", []):
            continue
        p = subprocess.run([str(run), "probe", alg], input=stdin, capture_output=True, text=True)
        rows = [json.loads(line) for line in p.stdout.splitlines() if line.strip()]
        if p.returncode != 0 or len(rows) != len(cases):
            log(f"  {info['source']}: probe failed ({len(rows)}/{len(cases)} answers), skipped")
            continue
        out[info["source"]] = {r["id"]: r["result"] for r in rows}
    return {k: v for k, v in out.items() if v}
