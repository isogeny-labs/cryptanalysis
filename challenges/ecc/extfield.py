"""Stdlib-only arithmetic in GF(p^n) and on curves over it.

Elements are tuples of n ints in [0, p), least significant first, i.e. the
coefficient list of a polynomial reduced modulo the field's defining modulus --
the same convention the corpus records use for `field.modulus`, `generator`
and `target`.

Every curve model in the corpus is a case of y^2 = x^3 + a2*x^2 + a4*x + a6
with a1 = a3 = 0:

    short-weierstrass        a2 = 0,  a4 = a,  a6 = b
    char3-ordinary           a2 = a,  a4 = 0,  a6 = b
    char3-supersingular      a2 = 0,  a4 = 1,  a6 = b

so one group law serves all three. The doubling slope
(3x^2 + 2*a2*x + a4) / (2y) is correct in characteristic 3 as written, because
3x^2 reduces to 0 there rather than needing a separate branch.
"""

from __future__ import annotations


class Field:
    def __init__(self, p: int, modulus: list[int]):
        # modulus is monic of degree n, least significant first.
        self.p = p
        self.n = len(modulus) - 1
        if modulus[-1] % p != 1:
            raise ValueError("defining modulus must be monic")
        # x^n == -(modulus[0..n-1]) mod p
        self.red = tuple((-c) % p for c in modulus[: self.n])
        self.zero = tuple([0] * self.n)
        self.one = tuple([1] + [0] * (self.n - 1))

    def elt(self, coeffs) -> tuple:
        c = [int(x) % self.p for x in coeffs]
        c += [0] * (self.n - len(c))
        if len(c) > self.n:
            raise ValueError("element has more coefficients than the field degree")
        return tuple(c)

    def from_int(self, k: int) -> tuple:
        return self.elt([k % self.p])

    def add(self, u, v): return tuple((a + b) % self.p for a, b in zip(u, v))
    def sub(self, u, v): return tuple((a - b) % self.p for a, b in zip(u, v))
    def neg(self, u):    return tuple((-a) % self.p for a in u)
    def is_zero(self, u): return not any(u)

    def mul(self, u, v):
        p, n = self.p, self.n
        if not any(u) or not any(v):
            return self.zero
        acc = [0] * (2 * n - 1)
        for i, a in enumerate(u):
            if a:
                for j, b in enumerate(v):
                    if b:
                        acc[i + j] = (acc[i + j] + a * b) % p
        # Fold x^n .. x^(2n-2) down using x^n == red.
        for d in range(2 * n - 2, n - 1, -1):
            c = acc[d]
            if c:
                acc[d] = 0
                for j, r in enumerate(self.red):
                    if r:
                        acc[d - n + j] = (acc[d - n + j] + c * r) % p
        return tuple(acc[:n])

    def inv(self, u):
        """Extended Euclid on polynomials over GF(p)."""
        if not any(u):
            raise ZeroDivisionError("inverse of zero in GF(p^n)")
        p, n = self.p, self.n
        # r0 = modulus (degree n), r1 = u
        r0 = [(-r) % p for r in self.red] + [1]     # back to the monic modulus
        r1 = list(u) + [0]
        s0, s1 = [0], [1]

        def deg(f):
            d = len(f) - 1
            while d > 0 and f[d] == 0:
                d -= 1
            return d if any(f) else -1

        def scale(f, k):  return [(c * k) % p for c in f]
        def shift(f, k):  return [0] * k + list(f)
        def psub(f, h):
            m = max(len(f), len(h))
            f = list(f) + [0] * (m - len(f)); h = list(h) + [0] * (m - len(h))
            return [(a - b) % p for a, b in zip(f, h)]

        while deg(r1) > 0:
            d0, d1 = deg(r0), deg(r1)
            if d0 < d1:
                r0, r1, s0, s1 = r1, r0, s1, s0
                continue
            k = (r0[d0] * pow(r1[d1], p - 2, p)) % p
            r0 = psub(r0, shift(scale(r1, k), d0 - d1))
            s0 = psub(s0, shift(scale(s1, k), d0 - d1))
            if deg(r0) < deg(r1):
                r0, r1, s0, s1 = r1, r0, s1, s0
        if deg(r1) < 0:
            raise ZeroDivisionError("element is not invertible")
        c = pow(r1[0], p - 2, p)
        out = scale(s1, c)
        out = list(out) + [0] * (n - len(out))
        return tuple(out[:n])

    def div(self, u, v): return self.mul(u, self.inv(v))


class Curve:
    """y^2 = x^3 + a2 x^2 + a4 x + a6 over F. Points are (x, y) or None."""

    def __init__(self, F: Field, a2, a4, a6):
        self.F, self.a2, self.a4, self.a6 = F, a2, a4, a6

    def rhs(self, x):
        F = self.F
        return F.add(F.add(F.mul(F.mul(x, x), x), F.mul(self.a2, F.mul(x, x))),
                     F.add(F.mul(self.a4, x), self.a6))

    def on_curve(self, P) -> bool:
        if P is None:
            return True
        x, y = P
        return self.F.mul(y, y) == self.rhs(x)

    def neg(self, P):
        return None if P is None else (P[0], self.F.neg(P[1]))

    def add(self, P, Q):
        F = self.F
        if P is None: return Q
        if Q is None: return P
        x1, y1 = P; x2, y2 = Q
        if x1 == x2:
            if F.is_zero(F.add(y1, y2)):
                return None                      # Q == -P (covers y == 0)
            # doubling: (3x^2 + 2 a2 x + a4) / (2y)
            three = F.from_int(3); two = F.from_int(2)
            num = F.add(F.add(F.mul(three, F.mul(x1, x1)),
                              F.mul(two, F.mul(self.a2, x1))), self.a4)
            den = F.mul(two, y1)
            if F.is_zero(den):
                return None
            lam = F.div(num, den)
        else:
            lam = F.div(F.sub(y2, y1), F.sub(x2, x1))
        x3 = F.sub(F.sub(F.sub(F.mul(lam, lam), self.a2), x1), x2)
        y3 = F.sub(F.mul(lam, F.sub(x1, x3)), y1)
        return (x3, y3)

    def mul(self, k: int, P):
        if k < 0:
            return self.mul(-k, self.neg(P))
        R, N = None, P
        while k:
            if k & 1:
                R = self.add(R, N)
            N = self.add(N, N)
            k >>= 1
        return R

    def point_order(self, P, group_order: int, factors: dict[int, int]) -> int:
        """Exact ord(P), given #E and its factorization."""
        if self.mul(group_order, P) is not None:
            raise ValueError("[#E]P != O: the recorded group order or the point is wrong")
        n = group_order
        for q in factors:
            while n % q == 0 and self.mul(n // q, P) is None:
                n //= q
        return n
