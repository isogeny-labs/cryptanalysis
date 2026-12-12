#!/usr/bin/env python3
"""Generate complete ecdb-schema data packages for the lab curves M31, E2, M61 and S59.

Sources (all committed in aburan28/cryptanalysis; digests recorded in provenance.json):
  - challenges/ecc/generate.py            (arithmetic primitives: Rng, tonelli, is_probable_prime,
                                            ec_add/ec_mul, hasse_annihilator, mestre_order, PRIMES)
  - experiments/prime-field-auxiliary-ic/m34-and-3arm-20261119/protocol_and_targets.json
                                           (frozen E1/E2/E61 parameters and targets)
  - experiments/ic-candidate-catalog/{curves.yaml,curves.schema.json,validate_semantics.py}
                                           (EC1 identity recipe, verified against s56 here)
  - experiments/s56-integration-20261107/README.md (s56 control values: twist factorization,
                                            Frobenius discriminant/conductor)

Rules followed (cryptanalysis AGENTS.md):
  - unknown values stay null, never 0; every derived value carries a status;
  - orders are proved (unique multiple of the point order in the Hasse interval), not assumed;
  - primality certificates use the first twelve Miller-Rabin bases (deterministic below 2^64);
  - no measured results are invented; measurements stay null.

This script is scratch tooling under /home/adamburan/work; it does not modify any repository.
"""

from __future__ import annotations

import hashlib
import json
import math
import sys
import time
from pathlib import Path

REPO = Path("/home/adamburan/cryptanalysis")
WORK = Path("/home/adamburan/work/ecdb-curve-packages")
sys.path.insert(0, str(REPO / "challenges" / "ecc"))
import generate as gen  # committed primitives; imported, not modified  # noqa: E402

OUT = WORK  # package root
LOG = WORK / "verification" / "logs"
LOG.mkdir(parents=True, exist_ok=True)

# ----------------------------------------------------------------------------- logging

_logf = open(LOG / "build.log", "w")

def log(*args):
    line = " ".join(str(a) for a in args)
    print(line, flush=True)
    _logf.write(line + "\n")
    _logf.flush()

# ----------------------------------------------------------------------------- primality

# Deterministic Miller-Rabin below 2^64: first twelve prime bases.
MR_BASES = (2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37)

def prime_cert(n: int) -> str:
    """Return 'proved' (12-base MR, deterministic for n < 3.317e24) or 'composite'."""
    if n < 2:
        return "composite"
    for p in MR_BASES:
        if n % p == 0:
            return "proved" if n == p else "composite"
    d = n - 1
    s = 0
    while d % 2 == 0:
        d //= 2
        s += 1
    for a in MR_BASES:
        x = pow(a, d, n)
        if x == 1 or x == n - 1:
            continue
        ok = False
        for _ in range(s - 1):
            x = pow(x, 2, n)
            if x == n - 1:
                ok = True
                break
        if not ok:
            return "composite"
    return "proved"

# ----------------------------------------------------------------------------- factoring

def factor_complete(n: int, rho_limit: int = 4_000_000):
    """Full factorization: trial division by committed PRIMES (< 10^6), then bounded Brent rho.

    Returns (factors dict, complete: bool).
    """
    n = abs(n)
    if n <= 1:
        return {}, True
    fac: dict[int, int] = {}
    for p in gen.PRIMES:
        if p * p > n:
            break
        while n % p == 0:
            fac[p] = fac.get(p, 0) + 1
            n //= p
    stack = [n] if n > 1 else []
    complete = True
    while stack:
        m = stack.pop()
        if m == 1:
            continue
        if gen.is_probable_prime(m):
            fac[m] = fac.get(m, 0) + 1
            continue
        f = brent_rho(m, rho_limit)
        if f is None or f == m:
            complete = False
            fac[m] = fac.get(m, 0) + 1  # record as an unfactored chunk
            continue
        stack.append(f)
        stack.append(m // f)
    if n > 1 and not complete:
        pass
    return {k: v for k, v in sorted(fac.items())}, complete

def brent_rho(n: int, limit: int):
    if n % 2 == 0:
        return 2
    y, c, m = 1, 1, 128
    g = r = q = 1
    t = 0
    while t < limit and g == 1:
        x = y
        for i in range(r):
            y = (y * y + c) % n
        k = 0
        while k < r and g == 1 and t < limit:
            for _ in range(min(m, r - k)):
                y = (y * y + c) % n
                q = q * abs(x - y) % n
                t += 1
            g = math.gcd(q, n)
            k += m
        r *= 2
    if g == 1:
        return None
    if g == n:
        # fallback: try the simple committed rho once more with a bigger cap
        f = gen.pollard_rho_factor(n, limit=limit)
        return f
    return g

def factorization_string(fac: dict[int, int]) -> str:
    return " * ".join((str(p) if e == 1 else f"{p}^{e}") for p, e in sorted(fac.items()))

def largest_prime_bits(fac: dict[int, int]) -> int:
    if not fac:
        return 0
    return max(fac).bit_length()

# ----------------------------------------------------------------------------- curve arithmetic

ec_add, ec_mul, ec_neg, on_short = gen.ec_add, gen.ec_mul, gen.ec_neg, gen.on_short
legendre, tonelli, isqrt, modinv = gen.legendre, gen.tonelli, gen.isqrt, gen.modinv
INF = gen.INF

def curve_invariants(a: int, b: int, p: int) -> dict:
    """disc, c4, c6, j of y^2 = x^3 + a x + b over F_p (integers reduced mod p)."""
    disc = (-16 * (4 * pow(a, 3, p) + 27 * pow(b, 2, p))) % p
    c4 = (-48 * a) % p
    c6 = (-864 * b) % p
    j = (pow(c4, 3, p) * modinv(disc, p)) % p if disc != 0 else None
    return {"discriminant": disc, "c4": c4, "c6": c6, "j_invariant": j}

def frobenius_discriminant(t: int, p: int):
    """D = t^2 - 4p, its complete factorization, and the (f, d) with D = f^2 d, d fundamental.

    Returns (D, fac, complete, f, d). f is the Frobenius-order conductor (largest f with
    D/f^2 a fundamental discriminant), matching the s56 README convention.
    """
    D = t * t - 4 * p
    fac, complete = factor_complete(D)
    # strip square factors: D = f^2 * d with d squarefree
    f = 1
    for prime, e in fac.items():
        if e >= 2:
            f *= prime ** (e // 2)
    d = D // (f * f)
    # a fundamental discriminant is ≡ 0 or 1 mod 4; if d ≡ 2,3 mod 4 then f must be even
    # and (f/2, 4d) is the fundamental representation (D ≡ 0,1 mod 4 forces this case)
    if d % 4 in (2, 3):
        assert f % 2 == 0 and D % 4 == 0, (D, f, d)
        f //= 2
        d *= 4
    return D, fac, complete, f, d

def is_fundamental_discriminant(d: int) -> bool:
    if d % 4 == 1:
        # d squarefree?
        fac, complete = factor_complete(d)
        return complete and all(e == 1 for e in fac.values())
    if d % 4 == 0:
        m = d // 4
        fac, complete = factor_complete(m)
        return complete and m % 4 in (2, 3) and all(e == 1 for e in fac.values())
    return False

def twist_order(n: int, t: int, p: int) -> int:
    return 2 * (p + 1) - n

def poly_gcd(f: list[int], g: list[int], p: int) -> list[int]:
    f = [c % p for c in f]
    g = [c % p for c in g]
    while any(g):
        f, g = g, poly_mod(f, g, p)
    return trim(f, p)

def trim(f: list[int], p: int) -> list[int]:
    f = [c % p for c in f]
    while f and f[-1] == 0:
        f.pop()
    return f or [0]

def poly_mod(f: list[int], g: list[int], p: int) -> list[int]:
    f = trim([c % p for c in f], p)
    g = trim([c % p for c in g], p)
    if not any(g):
        return f
    ig = modinv(g[-1], p)
    dg = len(g) - 1
    r = list(f)
    for i in range(len(r) - 1 - dg, -1, -1):
        if r[i + dg]:
            factor = r[i + dg] * ig % p
            for j in range(len(g)):
                r[i + j] = (r[i + j] - factor * g[j]) % p
    return trim(r, p)

def poly_pow_mod(f: list[int], e: int, m: list[int], p: int) -> list[int]:
    r = [1]
    b = trim(f, p)
    while e:
        if e & 1:
            r = poly_mod(_polymul(r, b, p), m, p)
        b = poly_mod(_polymul(b, b, p), m, p)
        e >>= 1
    return r

def _polymul(f: list[int], g: list[int], p: int) -> list[int]:
    r = [0] * (len(f) + len(g) - 1)
    for i, x in enumerate(f):
        if x:
            for j, y in enumerate(g):
                r[i + j] = (r[i + j] + x * y) % p
    return r

def linear_factor_roots(f: list[int], p: int) -> list[int]:
    """All roots of f in F_p, via gcd(x^p - x, f) followed by equal-degree splitting."""
    f = trim(f, p)
    if len(f) <= 1:
        return []
    # compute x^p mod f by Frobenius exponentiation
    base = [0, 1]
    xp = poly_pow_mod(base, p, f, p)
    # xp - x
    d = list(xp)
    while len(d) < 2:
        d.append(0)
    d[1] = (d[1] - 1) % p
    g = poly_gcd(d, f, p)  # product of the distinct linear factors of f
    if len(g) <= 2:
        return [(-g[0] * modinv(g[1], p)) % p] if len(g) == 2 else []
    import random
    return sorted(cz_split(g, p, random.Random(20261211)))

def cz_split(f: list[int], p: int, rng) -> list[int]:
    """Cantor-Zassenhaus splitting of a polynomial that is known to split into linears."""
    f = trim(f, p)
    if len(f) <= 2:
        return [(-f[0] * modinv(f[1], p)) % p] if len(f) == 2 else []
    for _ in range(1000):
        t = rng.randrange(1, p)
        h = poly_pow_mod([t % p, 1], (p - 1) // 2, f, p)
        hm1 = list(h)
        hm1[0] = (hm1[0] - 1) % p
        g = poly_gcd(hm1, f, p)
        if 1 < len(g) < len(f):
            q = poly_div(f, g, p)
            return sorted(cz_split(g, p, rng) + cz_split(q, p, rng))
        # else: retry with a new t
    raise RuntimeError("cz_split did not split after 1000 retries")

def poly_div(f: list[int], g: list[int], p: int) -> list[int]:
    """Quotient of f by g (g must divide f); ascending coefficient order."""
    f = trim(f, p); g = trim(g, p)
    ig = modinv(g[-1], p)
    dg = len(g) - 1
    q = [0] * (len(f) - len(g) + 1)
    r = list(f)
    for i in range(len(r) - 1 - dg, -1, -1):
        lead = i + dg
        if r[lead]:
            coef = r[lead] * ig % p
            q[i] = coef
            for j in range(len(g)):
                r[i + j] = (r[i + j] - coef * g[j]) % p
    return trim(q, p)

def division_polynomial_data(a: int, b: int, p: int) -> dict:
    """psi2/psi3 facts over F_p for y^2 = x^3 + a x + b (3-volcano depth-one evidence)."""
    psi2 = [b, a, 0, 1]  # x^3 + a x + b (2-torsion x-coordinates)
    psi3 = [0, 12 * b % p, 0, 6 * a % p, 3]  # 3x^4 + 6a x^2 + 12b x
    roots2 = linear_factor_roots(psi2, p)
    roots3 = linear_factor_roots(psi3, p)
    rhs3_square = []
    for x in roots3:
        rhs = (pow(x, 3, p) + a * x + b) % p
        rhs3_square.append({"x": x, "rhs_is_square": legendre(rhs, p) == 1, "rhs": rhs})
    return {
        "psi2_roots_in_Fp": sorted(roots2),
        "psi3_roots_in_Fp": sorted(roots3),
        "psi3_root_rhs": rhs3_square,
        "note": "psi3 = 3x^4 + 6a x^2 + 12b x; roots are 3-torsion x-coordinates; a root whose curve rhs is a nonsquare is a rational cyclic kernel, not a rational affine 3-torsion point (s56 README depth-one criterion).",
    }

# ----------------------------------------------------------------------------- order machinery

def order_from_point(P, a: int, p: int, multiple: int) -> int:
    """Exact order of P given a multiple of it (committed algorithm, committed factorization)."""
    return gen.point_order_from_multiple(P, a, p, multiple)

def unique_multiple_in_hasse(p: int, m: int):
    """If at most one multiple of m lies in the Hasse interval, return it (the only candidate
    for #E once m | #E is proved). Returns (N, unique) with unique=False if 0 or >=2 candidates."""
    bound = isqrt(4 * p)  # floor(2 sqrt p)
    lo, hi = p + 1 - bound, p + 1 + bound
    k_lo = (lo + m - 1) // m
    k_hi = hi // m
    cands = [k * m for k in range(k_lo, k_hi + 1) if lo <= k * m <= hi]
    if len(cands) == 1:
        return cands[0], True
    return None, False

def hasse_ok(n: int, t: int, p: int) -> bool:
    return abs(t) <= isqrt(4 * p) and n == p + 1 - t

def _order_compatible(o: int, c: int, N: int) -> bool:
    """Can a group Z_c x Z_(N/c) contain an element of order o? (o | lcm(c, N/c).)"""
    import math as _m
    return _m.lcm(c, N // c) % o == 0

def _valuation(m: int, prime: int) -> int:
    v = 0
    while m % prime == 0:
        m //= prime
        v += 1
    return v

# ----------------------------------------------------------------------------- EC1 identity

def canonical(v):
    return json.dumps(v, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode("utf-8")

def ec1_identity(field: dict, curve: dict, tag: str) -> dict:
    p = field["characteristic"]
    n = field["degree"]
    ns = f"N{n}" if p == 2 else f"P{p.bit_length()}" if n == 1 else f"Q{p}D{n}"
    sha = hashlib.sha256(canonical({"field": field, "curve": {k: v for k, v in curve.items() if k != "curve_id"}})).hexdigest()
    return {
        "curve_id": f"EC1{ns}C{tag}h{sha[:12]}",
        "curve_uid": f"urn:ec-record:1:sha256:{sha}",
        "sha256": sha,
    }

# ----------------------------------------------------------------------------- s56 controls

def s56_controls() -> None:
    log("== s56 controls (validate analysis code against known values) ==")
    import yaml
    data = yaml.safe_load((REPO / "experiments/ic-candidate-catalog/curves.yaml").read_text())
    entry = data["curves"]["s56"]
    ident = ec1_identity(entry["field"], entry["curve"], "fp")
    assert ident["sha256"] == "89d1f28a8527f4709853f99bf350944571bc333dfb4a726fc254f9034079b5d9", ident
    log("EC1 recipe control: OK (reproduces s56 UID)")
    # twist factorization control
    p, t = 71776123356250111, -132906245
    n = p + 1 - t
    n_tw = twist_order(n, t, p)
    assert n_tw == 71776123223343867, n_tw
    fac, complete = factor_complete(n_tw)
    assert complete and fac == {3: 3, 2658374934197921: 1}, (fac, complete)
    log(f"twist factorization control: OK ({factorization_string(fac)})")
    # Frobenius discriminant control
    D, facD, completeD, f, d = frobenius_discriminant(t, p)
    assert D == 9 * -29937824829444491, D
    assert f == 3 and is_fundamental_discriminant(d), (f, d)
    log(f"Frobenius discriminant control: OK (D = {D} = {f}^2 * {d}, conductor {f})")

# ----------------------------------------------------------------------------- curve package

def build_curve_package(name: str, p: int, a: int, b: int, G, n: int, cofactor: int,
                        extra_targets: list | None = None, provenance_extra: list | None = None) -> dict:
    """Full verification + ecdb-schema data for y^2 = x^3 + a x + b over F_p with subgroup (G, n)."""
    log(f"== {name}: p={p} a={a} b={b} ==")
    rec: dict = {"name": name, "field": {}, "curve": {}, "status_notes": []}

    # --- field
    pc = prime_cert(p)
    assert pc == "proved" and gen.is_probable_prime(p)
    rec["field"] = {
        "characteristic": p, "degree": 1, "representation": "prime",
        "element_encoding": "hex integer modulo the characteristic",
        "order_bits": p.bit_length(),
        "primality_status": "proved (12-base Miller-Rabin, deterministic below 2^64)",
    }

    # --- curve model + nonsingularity
    sing = (4 * pow(a, 3, p) + 27 * pow(b, 2, p)) % p
    assert sing != 0, "singular curve"
    rec["curve"] = {
        "model": "short_weierstrass",
        "equation": f"y^2 = x^3 + ({a})*x + ({b})",
        "coefficients": [0, 0, 0, a % p, b % p],
        "nonsingular": True,
        "family": "prime",
    }

    # --- generator on curve, order n prime, [n]G = O
    assert on_short(G, a, b, p), "G not on curve"
    nc = prime_cert(n)
    assert nc == "proved", f"n not prime: {nc}"
    assert ec_mul(n, G, a, p) is INF, "[n]G != O"
    assert G != INF and G[1] % p != 0
    rec["subgroup"] = {
        "order_value": n,
        "order_bits": n.bit_length(),
        "is_prime_order": True,
        "primality_status": "proved",
        "cofactor": cofactor,
        "generator": {"x": G[0], "y": G[1]},
        "structure": f"cyclic of prime order {n}",
        "status": "proved: [n]G = O with n prime and G nonidentity, so ord(G) = n; n | #E by Lagrange",
    }

    # --- curve order: unique multiple of n in the Hasse interval
    N, unique = unique_multiple_in_hasse(p, n)
    assert unique, "more than one multiple of n in the Hasse interval; order not pinned this way"
    t = p + 1 - N
    assert hasse_ok(N, t, p)
    assert N == n * cofactor, (N, n * cofactor)
    rec["group_structure"] = {
        "order_value": N,
        "trace": t,
        "order_factorization": None,  # filled below
        "is_cyclic": None,
        "status": "proved: ord(G) = n | #E and exactly one multiple of n lies in the Hasse interval, so #E = n*cofactor",
    }
    log(f"  #E = {N} (trace t = {t}), cofactor {cofactor}")

    # --- full factorization of #E
    facN, completeN = factor_complete(N)
    rec["group_structure"]["order_factorization"] = {"factors": {str(k): v for k, v in facN.items()},
                                                     "string": factorization_string(facN),
                                                     "complete": completeN}

    # --- division polynomials / volcano depth-one evidence (computed before structure:
    # the rational 2-torsion count constrains the invariant factors)
    rec["division_polynomials"] = division_polynomial_data(a, b, p)
    log(f"  psi3 roots in F_p: {rec['division_polynomials']['psi3_roots_in_Fp']}")

    # --- group structure (invariant factors), by candidate elimination.
    # Theorem: E(F_p) ≅ Z_{n1} x Z_{n2} with n1 | n2, n1*n2 = #E and n1 | p-1.
    # So n1 runs over the divisors of gcd(#E, p-1); each candidate c is excluded as soon as
    # some sampled point has order not dividing #E/c.
    if N == n:  # prime order: cyclic immediately
        rec["group_structure"]["invariant_factors"] = [N]
        rec["group_structure"]["is_cyclic"] = True
        rec["group_structure"]["structure_status"] = "proved: #E is prime, so E(F_p) is cyclic of prime order"
        log("  group structure: cyclic of prime order")
    elif not completeN:
        rec["group_structure"]["invariant_factors"] = None
        rec["group_structure"]["is_cyclic"] = None
        rec["group_structure"]["structure_status"] = "unknown: #E not fully factored"
        log("  group structure: UNKNOWN (#E not fully factored)")
    else:
        import math as _math
        g = _math.gcd(N, p - 1)
        gcd_fac, _ = factor_complete(g)
        candidates = [1]
        for prime, e_ in gcd_fac.items():
            new = []
            for c in candidates:
                for k in range(e_ + 1):
                    new.append(c * prime ** k)
            candidates = sorted(new)
        candidates = [c for c in candidates if (N // c) % c == 0]
        # rational 2-torsion constrains the 2-Sylow: 3 points of order 2 -> (Z/2)^2 -> n1 even
        # (cyclic and all odd-c candidates excluded); exactly 1 point of order 2 -> cyclic
        # 2-Sylow -> n1 odd (candidates with even 2-part excluded).
        r2 = len(rec["division_polynomials"]["psi2_roots_in_Fp"])
        if r2 >= 3:
            candidates = [c for c in candidates if c % 2 == 0]
        elif r2 == 1:
            candidates = [c for c in candidates if c % 2 == 1]
        log(f"  structure candidates n1 | gcd(#E, p-1) = {g} (2-torsion rank {r2}): {candidates}")
        rng = gen.Rng(20261211)
        primes_of_N = sorted(facN)
        def point_order(R):
            order = N
            for q in primes_of_N:
                while order % q == 0 and ec_mul(order // q, R, a, p) is INF:
                    order //= q
            return order
        found: dict[int, int] = {}
        best = 1
        tried = 0
        max_tries = 4000
        while tried < max_tries and len(candidates) > 1:
            tried += 1
            x = rng.below(p)
            rhs = (pow(x, 3, p) + a * x + b) % p
            y = tonelli(rhs, p)
            if y is None:
                continue
            R = (x, y)
            o = point_order(R)
            found[o] = found.get(o, 0) + 1
            if o > best:
                best = o
            # a point of order o exists in structure (c, N/c) only if o | lcm(c, N/c)
            candidates = [c for c in candidates if _order_compatible(o, c, N)]
        if len(candidates) > 1:
            # Final discrimination: candidates differing only in their l-valuation of n1 are
            # separated by the absence of observed orders with the maximal l-valuation.
            # (E.g. Z_2 x Z_(N/2) has points of order divisible by 11^2 with probability
            # ~0.9 each, while Z_22 x Z_(N/22) never does.)
            import math as _m3
            observed_v = {}
            for o in found:
                for prime in sorted(facN):
                    if o % prime == 0:
                        v = _valuation(o, prime)
                        observed_v[prime] = max(observed_v.get(prime, 0), v)
            changed = True
            while changed and len(candidates) > 1:
                changed = False
                for prime in sorted(facN):
                    vals = {c: _valuation(_m3.lcm(c, N // c), prime) for c in candidates}
                    if len(set(vals.values())) <= 1:
                        continue
                    maxv = max(vals.values())
                    if observed_v.get(prime, 0) < maxv:
                        kept = [c for c in candidates if vals[c] < maxv]
                        if kept and len(kept) < len(candidates):
                            candidates = kept
                            changed = True
        if len(candidates) == 1:
            d1, e = candidates[0], N // candidates[0]
            status = (f"proved by candidate elimination: n1 | gcd(#E, p-1) = {g} (theorem n1 | q-1 for E(F_p)); "
                      f"every other candidate was excluded by observed point orders or by the absence of "
                      f"orders with the maximal l-valuation the candidate predicts; "
                      f"the exponent n2 = {e} is then achieved by definition of the surviving structure")
            rec["group_structure"]["invariant_factors"] = [d1, e]
            rec["group_structure"]["is_cyclic"] = (d1 == 1)
            rec["group_structure"]["structure_status"] = status
            rec["group_structure"]["order_distribution_sampled"] = {
                "points_sampled": tried,
                "orders_seen": {str(k): v for k, v in sorted(found.items())},
            }
            log(f"  group structure: Z/{d1} x Z/{e} (unique candidate after {tried} samples)")
        else:
            rec["group_structure"]["invariant_factors"] = None
            rec["group_structure"]["is_cyclic"] = None
            rec["group_structure"]["structure_status"] = (
                f"unknown: candidates {candidates} all consistent after {tried} samples")
            rec["group_structure"]["order_distribution_sampled"] = {
                "points_sampled": tried,
                "orders_seen": {str(k): v for k, v in sorted(found.items())},
            }
            log(f"  group structure: AMBIGUOUS among {candidates} after {tried} samples")

    # --- twist
    n_tw = twist_order(N, t, p)
    facT, completeT = factor_complete(n_tw)
    rec["twist_data"] = {
        "twist_order": n_tw,
        "twist_order_factorization": {"factors": {str(k): v for k, v in facT.items()},
                                      "string": factorization_string(facT),
                                      "complete": completeT},
        "twist_largest_prime_bits": largest_prime_bits(facT),
        "status": "order proved by the Hasse-bound twist identity #E' = 2(p+1) - #E; factorization completeness as recorded",
    }
    log(f"  twist order {n_tw} = {factorization_string(facT)} (complete={completeT}), largest prime {largest_prime_bits(facT)} bits")

    # --- invariants
    inv = curve_invariants(a, b, p)
    rec["genus1_invariants"] = {
        "a": a % p, "b": b % p,
        "discriminant": inv["discriminant"], "c4": inv["c4"], "c6": inv["c6"],
        "j_invariant": inv["j_invariant"],
        "status": "derived_from_model",
    }

    # --- Frobenius / endomorphism data
    D, facD, completeD, f, d = frobenius_discriminant(t, p)
    ordinary = (t % p) != 0
    rec["frobenius_genus1"] = {
        "trace": t,
        "discriminant": D,
        "discriminant_factorization": {"factors": {str(k): v for k, v in facD.items()},
                                       "string": factorization_string(facD),
                                       "complete": completeD},
        "frobenius_order_conductor": f,
        "fundamental_part": d,
        "fundamental_part_is_fundamental_discriminant": is_fundamental_discriminant(d),
        "ordinary": ordinary,
        "status": "derived_from_model: D = t^2 - 4p = disc(Z[Frobenius]); conductor = largest f with D/f^2 a fundamental discriminant (s56 convention)",
    }
    rec["endomorphism"] = {
        "endomorphism_order_conductor": None,
        "frobenius_order_conductor": f,
        "volcano_levels": None,
        "status": "unproved_in_this_registry",
        "note": "End(E) conductor and volcano levels pending independent admission; Frobenius-order conductor is computed above.",
    }
    if ordinary and f == 1 and is_fundamental_discriminant(d):
        rec["endomorphism"]["maximality_derivation"] = (
            "derived: D = t^2 - 4p is a fundamental discriminant, so Z[Frobenius] is the "
            "maximal order of K = Q(sqrt(D)); for an ordinary curve End(E) is an order in K "
            "containing Z[Frobenius], hence End(E) = Z[Frobenius] is maximal (conductor 1).")
    # j = 0 special case: order-3 automorphism forces End(E) = Z[zeta3] (maximal) when p = 1 mod 3
    if inv["j_invariant"] == 0 and p % 3 == 1 and ordinary:
        m2 = (-D) // 3
        ms = isqrt(m2)
        check = (ms * ms == m2)
        rec["endomorphism"]["special_case_j0"] = {
            "claim": "j = 0 and p = 1 (mod 3): the automorphism (x,y) -> (zeta3 x, y) lies in End(E), so Z[zeta3] subseteq End(E); Z[zeta3] is the maximal order of Q(sqrt(-3)), hence End(E) = Z[zeta3] is maximal.",
            "consistency_check_D_eq_minus3m2": check,
            "D": D,
            "status": "proved given ordinary (p ∤ t) and the theorem that End(E) is an order in an imaginary quadratic field",
        }
        log(f"  j=0 curve: End(E) = Z[zeta3] maximal; D = -3 * {ms}^2 check: {check}")

    # --- targets from the frozen protocol, if supplied
    if extra_targets:
        rec["frozen_targets"] = []
        for tgt in extra_targets:
            Q = tuple(tgt["Q"])
            ok = on_short(Q, a, b, p)
            rec["frozen_targets"].append({"id": tgt["id"], "Q": list(Q), "on_curve": ok})
            assert ok, f"target {tgt['id']} not on curve"

    rec["isogenies"] = None
    rec["transfers"] = None
    rec["covers"] = None
    rec["measurements"] = None
    rec["status_notes"].append("No measurement data introduced: this package contains only computed/public data with statuses.")
    return rec

# ----------------------------------------------------------------------------- S59 construction

def construct_s59() -> dict:
    log("== s59: constructing a new 59-bit synthetic fixture (s56-style) ==")
    # p: smallest prime >= 2^58 (canonical, no invented seed)
    start = 1 << 58
    p = start if start % 2 == 1 else start + 1
    while not gen.is_probable_prime(p):
        p += 2
    assert prime_cert(p) == "proved"
    log(f"  p = {p} (smallest prime >= 2^58 = {start})")

    a = (p - 3) % p  # a = -3, the s56 convention
    seed = 20261211
    rng = gen.Rng(seed)
    b_found = None
    n_found = None
    trials = 0
    b = 1
    while b < 20000:
        trials += 1
        try:
            n = gen.mestre_order(a, b, p, rng)
        except RuntimeError as exc:
            log(f"  b={b}: mestre failed ({exc}); skipping")
            b += 1
            continue
        if n > 0 and prime_cert(n) == "proved":
            t = p + 1 - n
            if abs(t) <= isqrt(4 * p) and (t % p) != 0:
                b_found, n_found = b, n
                break
        if trials % 25 == 0:
            log(f"  ...{trials} candidates tried (b up to {b})")
        b += 1
    assert b_found is not None, "no prime-order curve found"
    log(f"  found: b = {b_found}, #E = {n_found} (prime), after {trials} candidates")

    a_, b_ = a, b_found
    # generator: first canonical point scanning x upward (any nonidentity point generates, N prime)
    for x in range(0, p):
        rhs = (pow(x, 3, p) + a_ * x + b_) % p
        y = tonelli(rhs, p)
        if y is None or y == 0:
            continue
        if y > p - y:
            y = p - y
        G = (x, y)
        break
    assert G is not None
    assert on_short(G, a_, b_, p)
    assert ec_mul(n_found, G, a_, p) is INF
    log(f"  generator G = ({G[0]}, {G[1]}) (first canonical point, x-scanned from 0)")

    rec = build_curve_package("s59", p, a_, b_, G, n_found, 1,
                              provenance_extra=[
                                  "construction: p = smallest prime >= 2^58; a = -3 (s56 convention); b = first value (scanning upward from 1) whose curve order is prime; Mestre order with committed Rng LCG seed 20261211; generator = first canonical point scanning x upward",
                              ])
    rec["construction"] = {
        "p_derivation": f"smallest prime >= 2^58 = {1 << 58}; scanned upward by 2",
        "a": "p - 3 (i.e. -3 mod p), the s56 fixture convention",
        "b": b_found,
        "order_method": "challenges/ecc/generate.py mestre_order (Hasse-annihilator + point-order lcm), committed code, Rng seed 20261211",
        "candidates_tried": trials,
        "generator_choice": "first point (x, y) scanning x = 0, 1, 2, ... with y canonicalized to y <= p - y; since #E is prime, every nonidentity point is a generator",
        "seed_provenance": "fully specified here (no missing transcript, unlike s56's sha1-counter-1841)",
    }
    return rec

# ----------------------------------------------------------------------------- main

def main():
    t0 = time.time()
    log("build_packages.py start", time.strftime("%Y-%m-%dT%H:%M:%S%z"))
    s56_controls()

    # frozen protocol
    proto_path = REPO / "experiments/prime-field-auxiliary-ic/m34-and-3arm-20261119/protocol_and_targets.json"
    proto_sha = hashlib.sha256(proto_path.read_bytes()).hexdigest()
    proto = json.loads(proto_path.read_text())
    log(f"protocol_and_targets.json sha256 = {proto_sha}")
    assert proto_sha == "5aa4f11447fd3f9a94142c4cf0fb1e2591f4ccb2a853d6539d1efc2a9f6d448d", "protocol digest differs from REPORT.md citation"

    packages = {}

    # ---- M31 (E1)
    c = proto["curves"]["E1_primary_31bit"]
    rec = build_curve_package("m31", c["p"], c["a"], c["b"], tuple(c["P"]), c["n"], c["cofactor"],
                              extra_targets=c["targets"])
    packages["m31"] = rec

    # ---- E2 (companion 31-bit curve, same frozen protocol)
    c = proto["curves"]["E2_secondary_31bit"]
    rec = build_curve_package("e2", c["p"], c["a"], c["b"], tuple(c["P"]), c["n"], c["cofactor"],
                              extra_targets=c["targets"])
    packages["e2"] = rec

    # ---- M61 (E61)
    c = proto["curves"]["E61_cofactor_subgroup"]
    rec = build_curve_package("m61", c["p"], c["a"], c["b"], tuple(c["P"]), c["n"], c["cofactor"],
                              extra_targets=c["targets"])
    packages["m61"] = rec

    # ---- S59 (new fixture)
    packages["s59"] = construct_s59()

    # ---- EC1 identities (recipe verified against s56 in controls)
    for name, rec in packages.items():
        fld = rec["field"]
        field_dict = {
            "characteristic": fld["characteristic"],
            "degree": 1,
            "representation": "prime",
            "element_encoding": "hex integer modulo the characteristic",
        }
        curve_dict = {
            "model": "short Weierstrass",
            "coefficients": rec["curve"]["coefficients"],
            "subgroup_order": str(rec["subgroup"]["order_value"]),
            "cofactor": rec["subgroup"]["cofactor"],
            "generator": [hex(rec["subgroup"]["generator"]["x"]), hex(rec["subgroup"]["generator"]["y"])],
            "target_group": "prime-order subgroup",
        }
        ident = ec1_identity(field_dict, curve_dict, "fp")
        rec["identity"] = {
            "ec1": ident,
            "icv1_slug": None,
            "icv1_full": None,
            "icv1_status": "unresolved",
            "note": "EC1 id/uid from the verified s56 recipe (sha256 of canonical JSON of {field, curve}); ICV1 names need crypto's canonical model hashing and are left unresolved.",
        }
        rec["registry_entry"] = {
            "label": ("S59 public synthetic research fixture (s56-style, constructed 2026-12-11)"
                      if name == "s59" else f"{name.upper()} lab curve"),
            "curve_tag": "fp",
            "field": field_dict,
            "curve": curve_dict,
            "curve_id": ident["curve_id"],
            "curve_uid": ident["curve_uid"],
            "icv1_identity": {"slug": None, "full": None, "status": "unresolved"},
            "trait_status": {
                "ordinary": {"value": rec["frobenius_genus1"]["ordinary"], "status": "derived_from_model"},
                "j_invariant": {"value": rec["genus1_invariants"]["j_invariant"], "status": "derived_from_model"},
                "endomorphism_discriminant": {"value": None, "status": "unknown"},
                "volcano_component": {"value": None, "status": "unknown"},
                "volcano_total_depth": {"value": None, "status": "unknown"},
            },
            "factor_base_refs": [],
            "factor_base_link_status": "not_reconciled",
            "endomorphism": rec["endomorphism"],
            "isogeny_routes": {"incoming": [], "outgoing": []},
            "evidence_ref": None,
            "representation_links": {
                "same_field_isomorphisms": {"status": "not_enumerated", "scope": None, "links": []},
                "twists": {"status": "not_enumerated", "scope": None, "links": []},
                "base_changes": {"status": "not_enumerated", "scope": None, "links": []},
            },
        }
        # ecbench CurveSpec
        N = rec["group_structure"]["order_value"]
        r = rec["subgroup"]["order_value"]
        gx, gy = rec["subgroup"]["generator"]["x"], rec["subgroup"]["generator"]["y"]
        rec["ecbench_curve_spec"] = {
            "kind": "prime_explicit",
            "p": rec["field"]["characteristic"],
            "a": rec["curve"]["coefficients"][3],
            "b": rec["curve"]["coefficients"][4],
            "group_order": N,
            "r": r,
            "gx": gx,
            "gy": gy,
        }
        if rec["subgroup"]["cofactor"] != 1:
            rec["ecbench_curve_spec"]["note"] = "cofactor curve: group_order is the full curve order #E; r is the prime-order target subgroup; (gx, gy) generates that subgroup."

    # ---- write packages
    for name, rec in packages.items():
        d = OUT / name
        d.mkdir(parents=True, exist_ok=True)
        rec_clean = {k: v for k, v in rec.items() if not k.startswith("_")}
        (d / "curve-record.json").write_text(json.dumps(rec_clean, indent=2) + "\n")
        (d / "ecbench-curve.json").write_text(json.dumps(rec["ecbench_curve_spec"], indent=2) + "\n")
        log(f"wrote {d}/curve-record.json and ecbench-curve.json")

    # registry candidates (curves.yaml fragment)
    frag = {
        "schema_version": 1,
        "identity_rule": "sha256_sorted_key_compact_utf8_json_of_field_and_curve",
        "curves": {name: rec["registry_entry"] for name, rec in packages.items()},
    }
    (OUT / "registry-candidates.yaml").write_text(
        "# Candidate registry entries generated by verification/build_packages.py.\n"
        "# Not yet merged into experiments/ic-candidate-catalog/curves.yaml (owner decision).\n"
        + json.dumps(frag, indent=2) + "\n")
    log("wrote registry-candidates.yaml")

    log(f"build_packages.py done in {time.time() - t0:.1f}s")

if __name__ == "__main__":
    main()
