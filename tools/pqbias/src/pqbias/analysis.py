"""RSABias-style analysis: per-source feature distributions, grouping of
sources that cannot be told apart, and a naive Bayes classifier over groups."""
from __future__ import annotations

import math
import random
from collections import Counter, defaultdict

import numpy as np
from scipy.stats import chi2_contingency, chisquare

from .features import view_of

ALPHA = 0.01
MISSING = "n/a"
VIEWS = ("public", "private")


def feature_names(rows, view=None):
    names = sorted({k for r in rows for k in r if k not in ("source", "alg")})
    return [n for n in names if view is None or view_of(n) == view]


def by_source(rows):
    d = defaultdict(list)
    for r in rows:
        d[r["source"]].append(r)
    return dict(d)


def _counts(rows, feat):
    return Counter(r.get(feat, MISSING) for r in rows)


def pair_pvalue(a, b, feats):
    """Bonferroni-corrected min p-value over features of a chi-square
    homogeneity test between two samples; also returns the best feature."""
    best, best_feat, tested = 1.0, None, 0
    for f in feats:
        ca, cb = _counts(a, f), _counts(b, f)
        cats = sorted(set(ca) | set(cb))
        if len(cats) < 2:
            continue
        tested += 1
        table = np.array([[ca[c] for c in cats], [cb[c] for c in cats]])
        p = chi2_contingency(table)[1]
        if p < best:
            best, best_feat = p, f
    return min(1.0, best * max(tested, 1)), best_feat


def group_sources(rows, feats, alpha=ALPHA):
    """Connected components of the 'statistically indistinguishable' relation."""
    src = by_source(rows)
    names = sorted(src)
    npairs = max(1, len(names) * (len(names) - 1) // 2)
    parent = {n: n for n in names}

    def find(x):
        while parent[x] != x:
            x = parent[x]
        return x

    pairs = {}
    for i, a in enumerate(names):
        for b in names[i + 1 :]:
            p, feat = pair_pvalue(src[a], src[b], feats)
            p = min(1.0, p * npairs)
            pairs[(a, b)] = (p, feat)
            if p >= alpha:
                parent[find(a)] = find(b)
    groups = defaultdict(list)
    for n in names:
        groups[find(n)].append(n)
    return sorted(groups.values()), pairs


class NaiveBayes:
    """Categorical naive Bayes with Laplace smoothing and a uniform prior."""

    def __init__(self, feats):
        self.feats = feats
        self.tables = {}  # label -> feat -> {cat: logp}, plus "__other__"

    def fit(self, rows, label_of):
        buckets = defaultdict(list)
        for r in rows:
            buckets[label_of(r)].append(r)
        cats = {f: set(r.get(f, MISSING) for r in rows) for f in self.feats}
        for label, rs in buckets.items():
            t = {}
            for f in self.feats:
                c = _counts(rs, f)
                denom = len(rs) + len(cats[f]) + 1
                t[f] = {k: math.log((c[k] + 1) / denom) for k in cats[f]}
                t[f]["__other__"] = math.log(1 / denom)
            self.tables[label] = t
        return self

    def loglik(self, batch):
        out = {}
        for label, t in self.tables.items():
            out[label] = sum(
                t[f].get(r.get(f, MISSING), t[f]["__other__"]) for r in batch for f in self.feats
            )
        return out

    def posterior(self, batch):
        ll = self.loglik(batch)
        m = max(ll.values())
        z = sum(math.exp(v - m) for v in ll.values())
        return {k: math.exp(v - m) / z for k, v in sorted(ll.items(), key=lambda kv: -kv[1])}

    def predict(self, batch):
        ll = self.loglik(batch)
        m = max(ll.values())
        # break ties at random so a featureless model scores chance, not luck
        return random.choice([k for k, v in ll.items() if v >= m - 1e-9])

    def to_json(self):
        return {"feats": self.feats, "tables": self.tables}

    @classmethod
    def from_json(cls, d):
        nb = cls(d["feats"])
        nb.tables = d["tables"]
        return nb


def split(rows, seed=1):
    rng = random.Random(seed)
    train, test = [], []
    for rs in by_source(rows).values():
        rs = rs[:]
        rng.shuffle(rs)
        train += rs[: len(rs) // 2]
        test += rs[len(rs) // 2 :]
    return train, test


def accuracy(model, test, label_of, batch=1, seed=1):
    """Top-1 accuracy when classifying batches of keys from one source."""
    rng = random.Random(seed)
    random.seed(seed)
    ok = total = 0
    for rs in by_source(test).values():
        rs = rs[:]
        rng.shuffle(rs)
        for i in range(0, len(rs) - batch + 1, batch):
            total += 1
            ok += model.predict(rs[i : i + batch]) == label_of(rs[i])
    return ok / total if total else float("nan")


def uniformity(records):
    """Aggregate sanity tests on the raw public keys, per source:
    chi-square of the public seed rho's bytes against uniform."""
    out = {}
    src = defaultdict(list)
    for r in records:
        src[r["source"]].append(bytes.fromhex(r["pk"]))
    for s, pks in sorted(src.items()):
        kem = "KEM" in records[0]["alg"]
        rho = b"".join(pk[-32:] if kem else pk[:32] for pk in pks)
        counts = np.bincount(np.frombuffer(rho, dtype=np.uint8), minlength=256)
        out[s] = float(chisquare(counts)[1])
    return out


def ml_baseline(records, seed=1):
    """A deliberately strong learner on raw public-key bytes: if a random
    forest cannot beat chance, hand-made masks are not the bottleneck."""
    from sklearn.ensemble import RandomForestClassifier
    from sklearn.model_selection import cross_val_score

    width = min(len(r["pk"]) for r in records) // 2
    X = np.array([np.frombuffer(bytes.fromhex(r["pk"])[:width], dtype=np.uint8) for r in records])
    y = np.array([r["source"] for r in records])
    clf = RandomForestClassifier(n_estimators=200, random_state=seed, n_jobs=-1)
    scores = cross_val_score(clf, X, y, cv=5)
    return float(scores.mean()), float(scores.std())


def audit(records):
    """Population checks in the spirit of batch-GCD: things that should never
    happen with a healthy RNG and a conforming implementation."""
    findings = []
    seen_pk, seen_rho = {}, {}
    for i, r in enumerate(records):
        pk = bytes.fromhex(r["pk"])
        kem = "KEM" in r["alg"]
        rho = pk[-32:] if kem else pk[:32]
        if pk in seen_pk:
            findings.append(("duplicate-public-key", i, seen_pk[pk], r["source"]))
        elif rho in seen_rho:
            findings.append(("shared-rho-different-key", i, seen_rho[rho], r["source"]))
        seen_pk.setdefault(pk, i)
        seen_rho.setdefault(rho, i)
    return findings
