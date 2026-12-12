"""pqbias command line."""
from __future__ import annotations

import argparse
import json
import sys
from multiprocessing import Pool
from pathlib import Path

from . import analysis as an
from .features import extract, view_of
from .keyformat import parse_private, parse_public
from .params import PARAMS

DEFAULT_MODEL = Path(__file__).resolve().parents[2] / "models" / "default.json"


def _load(path):
    with open(path) as fh:
        return [json.loads(line) for line in fh if line.strip()]


def _features(records):
    with Pool() as pool:
        return pool.map(extract, records, chunksize=16)


# ------------------------------------------------------------------- gen
def cmd_gen(a):
    from .generate import generate

    out = Path(a.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    with open(out, "w") as fh:
        print(f"{a.alg}: generating {a.n} keys per source", file=sys.stderr)
        for r in generate(a.alg, a.n, log=lambda m: print(m, file=sys.stderr)):
            fh.write(json.dumps(r) + "\n")
    print(out)


# -------------------------------------------------------------- evaluate
def _label_fn(groups):
    m = {s: " | ".join(g) for g in groups for s in g}
    return lambda r: m[r["source"]]


def _signature(rows, groups, feats):
    """Feature values that are constant inside a group and not shared by all groups."""
    src = an.by_source(rows)
    per = []
    for g in groups:
        rs = [r for s in g for r in src[s]]
        per.append({f: next(iter(vals)) for f in feats
                    if len(vals := {r.get(f, an.MISSING) for r in rs}) == 1})
    out = []
    for sig in per:
        out.append({f: v for f, v in sig.items() if any(o.get(f) != v for o in per)})
    return out


def evaluate(records, ml=True):
    alg = records[0]["alg"]
    rows = _features(records)
    sources = sorted({r["source"] for r in rows})
    res = {"alg": alg, "sources": sources, "n": len(rows), "views": {}}
    train, test = an.split(rows)
    for view in an.VIEWS:
        feats = an.feature_names(rows, view)
        if not feats:
            continue
        groups, pairs = an.group_sources(rows, feats)
        src_model = an.NaiveBayes(feats).fit(train, lambda r: r["source"])
        glabel = _label_fn(groups)
        grp_model = an.NaiveBayes(feats).fit(train, glabel)
        res["views"][view] = {
            "features": feats,
            "groups": groups,
            "signatures": _signature(rows, groups, feats),
            "source_accuracy": {b: an.accuracy(src_model, test, lambda r: r["source"], b) for b in (1, 10, 50)},
            "group_accuracy": {b: an.accuracy(grp_model, test, glabel, b) for b in (1, 10, 50)},
            "chance_source": 1 / len(sources),
            "min_pair_p": min((p for p, _ in pairs.values()), default=1.0),
            "model": an.NaiveBayes(feats).fit(rows, glabel).to_json(),
        }
    res["rho_uniformity_p"] = an.uniformity(records)
    if ml:
        # only sources that pass as FIPS-conformant in the public view are interesting here
        res["ml_baseline"] = dict(zip(("mean", "std"), an.ml_baseline(records)))
    res["audit"] = an.audit(records)
    return res


def render(res):
    L = [f"## {res['alg']}", "", f"{res['n']} keys from {len(res['sources'])} sources: " + ", ".join(res["sources"]) + ".", ""]
    for view, v in res["views"].items():
        L += [f"### {view} view", ""]
        L += [f"Sources fall into **{len(v['groups'])} group(s)** that can be told apart "
              f"(chi-square, Bonferroni-corrected, alpha = {an.ALPHA}):", ""]
        for g, sig in zip(v["groups"], v["signatures"]):
            desc = ", ".join(f"`{k}={val}`" for k, val in sorted(sig.items())) or "no distinguishing feature"
            L.append(f"- {' = '.join(g)}  \n  {desc}")
        sa, ga = v["source_accuracy"], v["group_accuracy"]
        L += ["", "| batch size | source top-1 | group top-1 |", "|---|---|---|"]
        one = len(v["groups"]) == 1  # a single group makes group accuracy trivially 1
        L += [f"| {b} | {sa[b]:.3f} | {'n/a (one group)' if one else format(ga[b], '.3f')} |" for b in sa]
        L += ["", f"Chance for source top-1 is {v['chance_source']:.3f}. "
                  f"Smallest corrected pairwise p-value: {v['min_pair_p']:.3g}.", ""]
    L += ["### sanity checks", "", "Chi-square p-value of public-seed (rho) bytes against uniform, per source:", ""]
    L += [f"- {s}: p = {p:.3f}" for s, p in res["rho_uniformity_p"].items()]
    if "ml_baseline" in res:
        m = res["ml_baseline"]
        L += ["", f"Random forest on raw public-key bytes, 5-fold CV source accuracy: "
                  f"{m['mean']:.3f} +- {m['std']:.3f} (chance {1 / len(res['sources']):.3f})."]
    L += ["", f"Population audit (duplicate keys, shared rho): {len(res['audit'])} finding(s)."]
    L += [f"- {kind}: record {i} vs {j} ({s})" for kind, i, j, s in res["audit"][:20]]
    return "\n".join(L) + "\n"


def cmd_evaluate(a):
    model, parts = {}, []
    for path in a.data:
        res = evaluate(_load(path), ml=not a.no_ml)
        model[res["alg"]] = {
            view: {"groups": v["groups"], "signatures": v["signatures"], "model": v.pop("model")}
            for view, v in res["views"].items()
        }
        parts.append(render(res))
    report = "\n".join(parts)
    if a.report:
        Path(a.report).write_text(report)
    if a.model:
        Path(a.model).parent.mkdir(parents=True, exist_ok=True)
        Path(a.model).write_text(json.dumps(model, indent=1, sort_keys=True))
    print(report)


# -------------------------------------------------------------- classify
def _record_from_files(a):
    from . import reference as ref

    rec = {"source": "?"}
    alg = a.alg
    if a.private:
        data = Path(a.private).read_bytes()
        k = parse_private(data, alg)
        if k.params is None:
            sys.exit("cannot determine parameter set; pass --alg")
        alg = k.params.name
        from .keyformat import unpem

        rec["priv"] = unpem(data).hex()
    if a.public:
        p, pk, _ = parse_public(Path(a.public).read_bytes(), alg)
        if p is None:
            sys.exit("cannot determine parameter set; pass --alg")
        alg = p.name
        rec["pk"] = pk.hex()
    elif a.private:
        p = PARAMS[alg]
        if k.seed is not None:
            rec["pk"] = ref.derive_fips(alg, k.seed)[0].hex()
        elif k.expanded is not None and p.kind == "kem":
            rec["pk"] = k.expanded[384 * p.k : 384 * p.k + p.pk_len].hex()
        elif k.expanded is not None and len(k.expanded) == p.sk_len:
            rec["pk"] = ref.FIPS[alg].pk_from_sk(k.expanded).hex()
        else:
            sys.exit("cannot recover the public key from this private key; pass --public")
    else:
        sys.exit("need --public and/or --private")
    rec["alg"] = alg
    if a.sig:
        rec["sig"] = Path(a.sig).read_bytes().hex()
        rec["msg"] = Path(a.msg).read_bytes().hex() if a.msg else ""
    return rec


def cmd_classify(a):
    model = json.loads(Path(a.model).read_text())
    rec = _record_from_files(a)
    f = extract(rec)
    if rec["alg"] not in model:
        sys.exit(f"model has no data for {rec['alg']}")
    print(f"parameter set: {rec['alg']}")
    for view, m in model[rec["alg"]].items():
        nb = an.NaiveBayes.from_json(m["model"])
        have = [x for x in nb.feats if x in f]
        if view == "private" and "priv" not in rec:
            continue
        print(f"\n[{view} view]  features: " + ", ".join(f"{x}={f[x]}" for x in have if view_of(x) == view))
        if len(m["groups"]) == 1:
            print(f"  all {len(m['groups'][0])} known sources are indistinguishable in this view")
            continue
        # score only on features that separate groups; the rest is sampling noise
        useful = {k for sig in m["signatures"] for k in sig}
        nb.feats = [x for x in have if x in useful]
        if not nb.feats:
            print("  nothing in this input separates the known groups (a signature would)")
            continue
        for label, p in nb.posterior([f]).items():
            print(f"  {p:6.1%}  {label}")


# ----------------------------------------------------------------- probe
def render_probe(alg, results):
    from .probe import CASES, group_by_vector, nonconforming

    ids = [i for i in CASES if any(i in v for v in results.values())]
    short = {"accept": "A", "reject": "R", "unsupported": "-"}
    L = [f"## {alg}", "", f"{len(results)} libraries, {len(ids)} cases. A = accept, R = reject, - = no such operation.", ""]
    L += ["| case | required | " + " | ".join(f"g{n + 1}" for n in range(len(group_by_vector(results)))) + " |",
          "|---|---|" + "---|" * len(group_by_vector(results))]
    groups = group_by_vector(results)
    for i in ids:
        need = {"accept": "A", "reject": "R", None: ""}[CASES[i][1]]
        L.append(f"| `{i}` {CASES[i][0]} | {need} | " + " | ".join(short[v.get(i, "unsupported")] for _, v in groups) + " |")
    L += ["", f"**{len(groups)} group(s)** with identical answers:", ""]
    for n, (srcs, vec) in enumerate(groups):
        bad = nonconforming(vec)
        L.append(f"- g{n + 1}: {', '.join(srcs)}" + (f". Departs from the standard on {', '.join(bad)}." if bad else ""))
    return "\n".join(L) + "\n"


def cmd_probe(a):
    from .generate import probe

    parts, raw = [], {}
    for alg in a.alg:
        print(f"{alg}: probing", file=sys.stderr)
        raw[alg] = probe(alg, log=lambda m: print(m, file=sys.stderr))
        parts.append(render_probe(alg, raw[alg]))
    report = "# pqbias probe report\n\n" + "\n".join(parts)
    if a.report:
        Path(a.report).write_text(report)
    if a.json:
        Path(a.json).write_text(json.dumps(raw, indent=1, sort_keys=True))
    print(report)


# ----------------------------------------------------------------- audit
def cmd_audit(a):
    records = [r for p in a.data for r in _load(p)]
    findings = an.audit(records)
    rows = _features(records)
    bad = [(i, r) for i, r in enumerate(rows)
           if r.get("pub.valid") != "ok" or r.get("deriv.seed") in ("round3", "mismatch")
           or r.get("sig.verify") in ("round3", "fail") or r.get("priv.dk_check") == "bad"
           or r.get("priv.both_consistent") == "False" or r.get("priv.format") in ("r3-expanded", "unknown")]
    print(f"{len(records)} records, {len(findings)} population finding(s), {len(bad)} non-conforming record(s)")
    for kind, i, j, s in findings:
        print(f"  {kind}: record {i} and record {j} ({s})")
    for i, r in bad:
        why = {k: v for k, v in r.items() if k in ("pub.valid", "deriv.seed", "sig.verify", "sig.len",
                                                    "priv.dk_check", "priv.both_consistent", "priv.format")}
        print(f"  non-conforming: record {i} ({r['source']}): {why}")
    return 1 if findings or bad else 0


def main(argv=None):
    ap = argparse.ArgumentParser(prog="pqbias", description=__doc__)
    sub = ap.add_subparsers(dest="cmd", required=True)
    g = sub.add_parser("gen", help="generate a labelled dataset from every library on this machine")
    g.add_argument("--alg", default="ML-KEM-768", choices=sorted(PARAMS))
    g.add_argument("-n", type=int, default=500)
    g.add_argument("--out", required=True)
    g.set_defaults(fn=cmd_gen)
    e = sub.add_parser("evaluate", help="group sources, measure accuracy, write model and report")
    e.add_argument("data", nargs="+")
    e.add_argument("--report")
    e.add_argument("--model")
    e.add_argument("--no-ml", action="store_true")
    e.set_defaults(fn=cmd_evaluate)
    c = sub.add_parser("classify", help="attribute a key (and optionally a signature) to a source group")
    c.add_argument("--public", help="public key: SPKI PEM/DER or raw bytes")
    c.add_argument("--private", help="private key: PKCS#8 PEM/DER or raw bytes")
    c.add_argument("--sig", help="raw ML-DSA signature")
    c.add_argument("--msg", help="message the signature covers")
    c.add_argument("--alg", choices=sorted(PARAMS))
    c.add_argument("--model", default=str(DEFAULT_MODEL))
    c.set_defaults(fn=cmd_classify)
    pr = sub.add_parser("probe", help="send malformed and unusual inputs to every library and group the answers")
    pr.add_argument("--alg", nargs="+", default=sorted(PARAMS), choices=sorted(PARAMS))
    pr.add_argument("--report")
    pr.add_argument("--json")
    pr.set_defaults(fn=cmd_probe)
    u = sub.add_parser("audit", help="flag duplicate keys, shared seeds and non-conforming records")
    u.add_argument("data", nargs="+")
    u.set_defaults(fn=cmd_audit)
    a = ap.parse_args(argv)
    sys.exit(a.fn(a) or 0)


if __name__ == "__main__":
    main()
