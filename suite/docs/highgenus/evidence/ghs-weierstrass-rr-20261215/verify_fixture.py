#!/usr/bin/env python3
"""Recompute the gates in model-fixtures.json from scratch.

Standalone: standard library only, no imports from this repository, its own
finite-field arithmetic. It reads nothing but the fixture JSON, so it shares no
code with the Rust that produced it.

    python3 -I verify_fixture.py [path/to/model-fixtures.json]

What it recomputes, per instance:

  orbit  alpha_i = alpha^(p^(2i)), the three distinct
  W0     A - alpha_i*B == c_i*q_i^2 for i = 0,1,2, with c_i = sigma^i(c_0),
         q_i = sigma^i(q_0)
  W1     f == A*B, deg f, f squarefree via gcd(f, f')
  W2     every coefficient of A and B fixed by sigma
  W3     #H(F_{p^2}) by direct count
  W4     N_1, N_2, N_3, the genus-3 L-polynomial and L(1), against the
         recorded #E(F_{p^6}), which is itself recounted here
         -- only for p <= 7; see the note below

W4 and the #E recount enumerate F_{p^6} (and build F_{p^4}), which is 1.77e6
elements at p = 11. In pure Python that is hours, so for p > 7 this verifier
recomputes W0-W3 only and says so rather than reporting a gate it did not check.

This does NOT confer pcc "verified" standing. Under the repository's
proof-carrying-claims contract only a signed verdict written by CI on main
verifies a claim; a recomputation by the producing session is still producer
output. It is an independent re-derivation path, not an independent verifier.
"""

import json
import os
import sys


# ---------------------------------------------------------------- field F_p[x]/(pi)

def make_field(p, pi):
    """Arithmetic in F_p[x]/(pi); elements are ascending coefficient lists."""
    d = len(pi) - 1
    assert pi[-1] == 1, "modulus must be monic"

    def norm(a):
        a = [c % p for c in a]
        while len(a) > 1 and a[-1] == 0:
            a.pop()
        return a

    def add(a, b):
        n = max(len(a), len(b))
        return norm([(a[i] if i < len(a) else 0) + (b[i] if i < len(b) else 0)
                     for i in range(n)])

    def sub(a, b):
        n = max(len(a), len(b))
        return norm([(a[i] if i < len(a) else 0) - (b[i] if i < len(b) else 0)
                     for i in range(n)])

    def mul(a, b):
        a = norm(a)
        b = norm(b)
        if a == [0] or b == [0]:
            return [0]
        o = [0] * (len(a) + len(b) - 1)
        for i, x in enumerate(a):
            if x:
                for j, y in enumerate(b):
                    o[i + j] += x * y
        o = norm(o)
        while len(o) > d:
            k = len(o) - 1
            c = o[k] % p
            if c:
                sh = k - d
                for j in range(d + 1):
                    o[sh + j] = (o[sh + j] - c * pi[j]) % p
            o.pop()
            o = norm(o)
        return norm(o)

    def power(a, e):
        r = [1]
        b = norm(a)
        while e:
            if e & 1:
                r = mul(r, b)
            b = mul(b, b)
            e >>= 1
        return r

    def inv(a):
        return power(a, p ** d - 2)

    return {"p": p, "d": d, "norm": norm, "add": add, "sub": sub, "mul": mul,
            "pow": power, "inv": inv, "zero": [0], "one": [1],
            "size": p ** d}


def elements(F):
    p, d = F["p"], F["d"]
    for m in range(p ** d):
        c = []
        mm = m
        for _ in range(d):
            c.append(mm % p)
            mm //= p
        yield F["norm"](c)


# ----------------------------------------------------------- polynomials in t over F

def ptrim(P, F):
    P = [F["norm"](c) for c in P]
    while len(P) > 1 and P[-1] == [0]:
        P.pop()
    return P


def pdeg(P, F):
    P = ptrim(P, F)
    return -1 if (len(P) == 1 and P[0] == [0]) else len(P) - 1


def padd(P, Q, F):
    n = max(len(P), len(Q))
    return ptrim([F["add"](P[i] if i < len(P) else F["zero"],
                           Q[i] if i < len(Q) else F["zero"]) for i in range(n)], F)


def psub(P, Q, F):
    n = max(len(P), len(Q))
    return ptrim([F["sub"](P[i] if i < len(P) else F["zero"],
                           Q[i] if i < len(Q) else F["zero"]) for i in range(n)], F)


def pmul(P, Q, F):
    o = [F["zero"] for _ in range(len(P) + len(Q) - 1)]
    for i, x in enumerate(P):
        if x == [0]:
            continue
        for j, y in enumerate(Q):
            o[i + j] = F["add"](o[i + j], F["mul"](x, y))
    return ptrim(o, F)


def pscale(P, z, F):
    return ptrim([F["mul"](z, c) for c in P], F)


def pmod(P, Q, F):
    P, Q = ptrim(P, F), ptrim(Q, F)
    dq = pdeg(Q, F)
    ic = F["inv"](Q[dq])
    while pdeg(P, F) >= dq >= 0:
        k = pdeg(P, F)
        c = F["mul"](P[k], ic)
        sh = [F["zero"]] * (k - dq) + [F["mul"](c, y) for y in Q]
        P = psub(P, sh, F)
    return P


def pgcd(P, Q, F):
    P, Q = ptrim(P, F), ptrim(Q, F)
    while pdeg(Q, F) >= 0:
        P, Q = Q, pmod(P, Q, F)
    return P


def peval(P, t, F):
    r = F["zero"]
    for c in reversed(P):
        r = F["add"](F["mul"](r, t), c)
    return r


def pderiv(P, F):
    p = F["p"]
    d = [F["mul"]([i % p], P[i]) for i in range(1, len(P))]
    # A constant has an empty coefficient list here; return an explicit zero
    # polynomial rather than [] so callers never rely on empty-slice handling.
    return ptrim(d if d else [F["zero"]], F)


# ----------------------------------------------------------------------- the checks

def inf_points(fpoly, F, squares):
    """Points at infinity of Y^2 = f(t).

    Odd degree: exactly one. Even degree: two when the leading coefficient is a
    square in the field, none otherwise. Hardcoding zero for even degree would
    silently undercount any degree-8 fixture, and W1 admits deg f in {7, 8}.
    """
    d = pdeg(fpoly, F)
    if d < 0:
        return 0
    if d % 2 == 1:
        return 1
    lead = ptrim(fpoly, F)[-1]
    if lead == F["zero"]:
        return 0
    return 2 if tuple(lead) in squares else 0


def check_instance(inst, deep):
    p = inst["p"]
    F = make_field(p, inst["pi6_coeffs"])
    assert F["d"] == 6, "pi6 must have degree 6"
    sigma = lambda z: F["pow"](z, p * p)
    out = {}

    # orbit
    a0 = F["norm"](inst["alpha_coeffs"])
    orb = [F["norm"](o) for o in inst["orbit_coeffs"]]
    out["orbit"] = (orb[0] == a0 and orb[1] == sigma(orb[0])
                    and orb[2] == sigma(orb[1]) and sigma(orb[2]) == orb[0]
                    and len({tuple(o) for o in orb}) == 3)

    A = ptrim([F["norm"](c) for c in inst["model"]["A_coeffs"]], F)
    B = ptrim([F["norm"](c) for c in inst["model"]["B_coeffs"]], F)
    f = ptrim([F["norm"](c) for c in inst["model"]["f_coeffs"]], F)
    q0 = ptrim([F["norm"](c) for c in inst["three_squares"]["q0_coeffs"]], F)
    c0 = F["norm"](inst["three_squares"]["c0"])

    # W0: A - alpha_i B == c_i q_i^2
    w0 = True
    qi, ci = q0, c0
    for i in range(3):
        lhs = psub(A, pscale(B, orb[i], F), F)
        rhs = pscale(pmul(qi, qi, F), ci, F)
        if psub(lhs, rhs, F) != [F["zero"]]:
            w0 = False
        qi = ptrim([sigma(z) for z in qi], F)
        ci = sigma(ci)
    out["W0"] = w0

    # W1
    out["f_is_A_times_B"] = psub(f, pmul(A, B, F), F) == [F["zero"]]
    out["deg_f"] = pdeg(f, F)
    out["W1_degree"] = out["deg_f"] in (7, 8)
    fp_ = pderiv(f, F)
    out["W1_squarefree"] = pdeg(fp_, F) >= 0 and pdeg(pgcd(f, fp_, F), F) <= 0
    out["gcd_AB_trivial"] = pdeg(pgcd(A, B, F), F) <= 0
    out["genus"] = (out["deg_f"] - 1) // 2 if out["deg_f"] % 2 == 1 \
        else (out["deg_f"] - 2) // 2

    # W2
    out["W2"] = all(sigma(z) == z for z in A) and all(sigma(z) == z for z in B)

    # W3: #H(F_{p^2}); F_{p^2} is the sigma-fixed subfield
    fp2 = [z for z in elements(F) if sigma(z) == z]
    out["fp2_size_ok"] = len(fp2) == p * p
    sq2 = {tuple(F["mul"](z, z)) for z in fp2}
    n1 = 0
    for t in fp2:
        y2 = peval(f, t, F)
        if y2 == [0]:
            n1 += 1
        elif tuple(y2) in sq2:
            n1 += 2
    n1 += inf_points(f, F, sq2)
    out["N1"] = n1
    out["W3"] = (n1 == p * p + 1)
    out["W3_recorded"] = inst["w3"]["points_fp2"]
    out["W3_agrees_with_fixture"] = (n1 == inst["w3"]["points_fp2"])

    if not deep:
        out["W4"] = None
        out["E_recount"] = None
        return out

    # #E(F_{p^6}) recounted independently of the fixture
    sq6 = {tuple(F["mul"](z, z)) for z in elements(F)}
    ne = 1
    for x in elements(F):
        v = F["mul"](x, F["mul"](F["sub"](x, orb[0]), F["sub"](x, orb[1])))
        if v == [0]:
            ne += 1
        elif tuple(v) in sq6:
            ne += 2
    out["E_recount"] = ne
    out["E_agrees_with_fixture"] = (str(ne) == str(inst["w4"]["order_e_fp6"]))

    # N3 over F_{p^6}
    n3 = 0
    for t in elements(F):
        y2 = peval(f, t, F)
        if y2 == [0]:
            n3 += 1
        elif tuple(y2) in sq6:
            n3 += 2
    n3 += inf_points(f, F, sq6)
    out["N3"] = n3

    # N2 over F_{p^4}: build the field, transport A,B along a root of theta's
    # minimal polynomial.
    pi4 = None
    for m in range(p ** 4):
        c, mm = [], m
        for _ in range(4):
            c.append(mm % p)
            mm //= p
        c.append(1)
        G = make_field(p, c)
        X = [0, 1]
        if (G["pow"](X, p ** 4) == G["norm"](X)
                and G["pow"](X, p ** 2) != G["norm"](X)
                and G["pow"](X, p) != G["norm"](X)):
            pi4 = c
            break
    assert pi4 is not None, "no irreducible quartic found"
    G = make_field(p, pi4)

    theta = next(z for z in fp2 if len(F["norm"](z)) > 1)
    thp = F["pow"](theta, p)
    tr = F["add"](theta, thp)
    nm = F["mul"](theta, thp)
    assert len(tr) == 1 and len(nm) == 1, "trace and norm must lie in F_p"
    tr0, nm0 = tr[0], nm[0]
    th4 = None
    for z in elements(G):
        val = G["add"](G["sub"](G["mul"](z, z), G["mul"]([tr0], z)), [nm0])
        if val == [0] and G["pow"](z, p) != G["norm"](z):
            th4 = z
            break
    assert th4 is not None, "theta has no root in F_{p^4}"
    basis = {}
    for u in range(p):
        for v in range(p):
            basis[tuple(F["add"]([u], F["mul"]([v], theta)))] = (u, v)
    def to4(z):
        u, v = basis[tuple(F["norm"](z))]
        return G["add"]([u], G["mul"]([v], th4))
    f4 = ptrim([to4(z) for z in f], G)
    assert pdeg(f4, G) == out["deg_f"], "transport must preserve degree"
    sq4 = {tuple(G["mul"](z, z)) for z in elements(G)}
    n2 = 0
    for t in elements(G):
        y2 = peval(f4, t, G)
        if y2 == [0]:
            n2 += 1
        elif tuple(y2) in sq4:
            n2 += 2
    n2 += inf_points(f4, G, sq4)
    out["N2"] = n2

    # L-polynomial and L(1)
    q = p * p
    s1 = q + 1 - n1
    s2 = q ** 2 + 1 - n2
    s3 = q ** 3 + 1 - n3
    e1 = s1
    assert (e1 * s1 - s2) % 2 == 0, "Newton e_2 not integral"
    e2 = (e1 * s1 - s2) // 2
    assert (e2 * s1 - e1 * s2 + s3) % 3 == 0, "Newton e_3 not integral"
    e3 = (e2 * s1 - e1 * s2 + s3) // 3
    c1, c2, c3 = -e1, e2, -e3
    L = [1, c1, c2, c3, q * c2, q * q * c1, q ** 3]
    out["L"] = L
    out["L_agrees_with_fixture"] = (L == list(inst["w4"]["l_coeffs"]))
    out["jac_order"] = sum(L)
    out["W4"] = (sum(L) == ne)
    out["L_shape_is_cyclic"] = (c1 == 0 and c2 == 0)
    return out



def check_readme_tables(data, readme_path):
    """Cross-check every number in README.md's tables against the fixture.

    The README's tables were twice left stale after a change shifted the RNG
    stream, both times caught by a reviewer rather than here. This makes that a
    checked property instead of a habit.
    """
    import os
    if not os.path.exists(readme_path):
        return ["README.md not found at " + readme_path]
    raw = open(readme_path).read()
    # Normalise table-cell padding so the comparison is on values, not layout.
    text = "\n".join(
        "|".join(c.strip() for c in l.split("|")) if l.startswith("|") else l
        for l in raw.splitlines()
    )
    ins = data["instances"]
    problems = []

    # Every L(1) must appear in the results table, and no stale one may.
    want = {str(i["w4"]["jac_order_fp2"]) for i in ins}
    rows = [l for l in text.splitlines()
            if l.startswith("|") and "|7|3|" in l.replace(" ", "")]
    got = set()
    for line in rows:
        for cell in line.split("|")[-2].split(","):
            cell = cell.strip()
            if cell.isdigit():
                got.add(cell)
    if got != want:
        problems.append("results table L(1) %s != fixture %s"
                        % (sorted(got), sorted(want)))

    # Transfer table: image orders and recovered scalars.
    for i in ins:
        w = i["w5_transfer"]
        needle = "|%d|%s|" % (w["image_order"], w["recovered"])
        if needle not in text:
            problems.append("transfer row missing: " + needle.strip())

    # Jacobian-internal table: ord(D) with its group order.
    for i in ins:
        t = i["dlp_round_trip"]
        if "|%d|" % t["divisor_order"] not in text:
            problems.append("dlp ord(D) %d not in README" % t["divisor_order"])

    # p = 11 L-polynomial sentence must match the fixture coefficients.
    last = ins[-1]
    c3 = last["w4"]["l_coeffs"][3]
    if ("%d T^3" % abs(c3)) not in text:
        problems.append("p=11 L-polynomial coefficient %d not in README" % c3)
    return problems

def main():
    here = os.path.dirname(os.path.abspath(__file__))
    path = sys.argv[1] if len(sys.argv) > 1 else os.path.join(
        here, "model-fixtures.json")
    data = json.load(open(path))
    print(f"fixture: {path}")
    print(f"schema:  {data['schema']}   instances: {len(data['instances'])}")
    print()
    failures = []
    deep_done = 0
    for k, inst in enumerate(data["instances"]):
        p = inst["p"]
        deep = p <= 7
        r = check_instance(inst, deep)
        if deep:
            deep_done += 1
        flags = ["orbit", "W0", "f_is_A_times_B", "W1_degree", "W1_squarefree",
                 "gcd_AB_trivial", "W2", "fp2_size_ok", "W3",
                 "W3_agrees_with_fixture"]
        if deep:
            flags += ["E_agrees_with_fixture", "L_agrees_with_fixture", "W4",
                      "L_shape_is_cyclic"]
        bad = [n for n in flags if not r.get(n)]
        status = "PASS" if not bad else "FAIL " + ",".join(bad)
        extra = ""
        if deep:
            extra = (f" N=({r['N1']},{r['N2']},{r['N3']})"
                     f" L(1)={r['jac_order']} #E={r['E_recount']}")
        else:
            extra = f" N1={r['N1']} (W4 not recomputed: cost)"
        print(f"[{k}] p={p:>3} genus={r['genus']} deg f={r['deg_f']}"
              f" {status}{extra}")
        if bad:
            failures.append((k, bad))
    print()
    print(f"deep (W4 recomputed): {deep_done} of {len(data['instances'])}"
          f"; shallow (W0-W3 only): {len(data['instances']) - deep_done}")
    readme = os.path.join(here, "README.md")
    doc_problems = check_readme_tables(data, readme)
    if doc_problems:
        print("README TABLE MISMATCHES (the fixture is authoritative):")
        for d in doc_problems:
            print("  - " + d)
    else:
        print("README tables agree with the fixture")
    if failures or doc_problems:
        if failures:
            print(f"FAILURES: {failures}")
        return 1
    print("all recomputed gates agree with the fixture")
    print("NOTE: this is a re-derivation path, not pcc 'verified' standing.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
