"""Section 5 Tate degeneration over a prime field, in the uniformizer t."""

from itertools import product
from math import isqrt


class Series:
    """Fixed-precision F_p[[t]] arithmetic with packed convolution."""

    def __init__(self, p, size, values=0):
        self.p, self.size = p, size
        raw = (values,) if isinstance(values, int) else tuple(values)[:size]
        self.coeffs = tuple(x % p for x in raw) + (0,) * (size - len(raw))

    def at_precision(self, size):
        return Series(self.p, size, self.coeffs)

    def _coerce(self, value):
        if isinstance(value, int):
            return Series(self.p, self.size, value)
        if (self.p, self.size) != (value.p, value.size):
            raise ValueError("series precision or field mismatch")
        return value

    def __add__(self, other):
        return Series(self.p, self.size,
                      (x + y for x, y in zip(self.coeffs, self._coerce(other).coeffs)))

    __radd__ = __add__

    def __neg__(self):
        return Series(self.p, self.size, (-x for x in self.coeffs))

    def __sub__(self, other):
        return self + -self._coerce(other)

    def __rsub__(self, other):
        return self._coerce(other) + -self

    def __mul__(self, other):
        p, size = self.p, self.size
        if isinstance(other, int):
            return Series(p, size, (other * x for x in self.coeffs))
        other = self._coerce(other)
        # Each unreduced convolution coefficient is below size * p**2.
        width = (2 * p.bit_length() + size.bit_length() + 7) // 8
        left = int.from_bytes(b"".join(x.to_bytes(width, "little") for x in self.coeffs), "little")
        right = int.from_bytes(b"".join(x.to_bytes(width, "little") for x in other.coeffs), "little")
        low = (left * right) & ((1 << (8 * width * size)) - 1)
        packed = low.to_bytes(width * size, "little")
        return Series(p, size, (int.from_bytes(packed[i:i+width], "little")
                                for i in range(0, len(packed), width)))

    __rmul__ = __mul__

    def inverse(self):
        answer = Series(self.p, 1, pow(self.coeffs[0], -1, self.p))
        for size in precision_steps(self.size):
            answer = answer.at_precision(size)
            answer = answer * (2 - self.at_precision(size) * answer)
        return answer

    def __truediv__(self, other):
        return self * self._coerce(other).inverse()

    def __pow__(self, exponent):
        base = self if exponent >= 0 else self.inverse()
        exponent = abs(exponent)
        result = Series(self.p, self.size, 1)
        while exponent:
            if exponent & 1:
                result = result * base
            exponent >>= 1
            if exponent:
                base = base * base
        return result

    def shift(self, amount):
        return Series(self.p, self.size, (0,) * min(amount, self.size) + self.coeffs)

    def derivative(self):
        return Series(self.p, self.size, (i * self.coeffs[i] for i in range(1, self.size)))

    def compose(self, inner):
        """Baby-step giant-step composition with a zero-constant inner series."""
        self._coerce(inner)
        if inner.coeffs[0] != 0:
            raise ValueError("formal composition requires a zero constant")
        width = isqrt(self.size - 1) + 1
        powers = [Series(self.p, self.size, 1)]
        for _ in range(width):
            powers.append(powers[-1] * inner)
        result = Series(self.p, self.size)
        last = (self.size - 1) // width * width
        for start in range(last, -1, -width):
            block = self.coeffs[start:start + width]
            coeffs = [sum(value * powers[j].coeffs[i] for j, value in enumerate(block) if value)
                      for i in range(self.size)]
            result = result * powers[-1] + Series(self.p, self.size, coeffs)
        return result

    def __eq__(self, other):
        other = self._coerce(other)
        return self.coeffs == other.coeffs


def precision_steps(size):
    current = 1
    while current < size:
        current = min(2 * current, size)
        yield current


def solve_composition(outer, target):
    """Solve outer(inner)=target at the zero branch by Newton doubling."""
    if outer.coeffs[0] or target.coeffs[0]:
        raise ValueError("expected series vanishing at zero")
    derivative = outer.derivative()
    pow(derivative.coeffs[0], -1, outer.p)
    answer = Series(outer.p, 1)
    for size in precision_steps(outer.size):
        answer = answer.at_precision(size)
        residual = outer.at_precision(size).compose(answer) - target.at_precision(size)
        answer = answer - residual / derivative.at_precision(size).compose(answer)
    return answer


def invariants(a1, a2, a3, a4, a6):
    b2 = a1*a1 + 4*a2
    b4 = a1*a3 + 2*a4
    b6 = a3*a3 + 4*a6
    b8 = a1*a1*a6 + 4*a2*a6 - a1*a3*a4 + a2*a3*a3 - a4*a4
    return b2*b2 - 24*b4, -b2*b2*b8 - 8*b4**3 - 27*b6*b6 + 9*b2*b4*b6


def tate_coefficients(p, size):
    a4, a6 = [0] * size, [0] * size
    for k in range(1, size):
        b4, b6 = -5*k**3, -(k**3 * (5 + 7*k*k) // 12)
        for index in range(k, size, k):
            a4[index] += b4
            a6[index] += b6
    return Series(p, size, a4), Series(p, size, a6)


def coordinates(u, ordinate=True):
    """Evaluate X, Y and dX/dU directly in Tate t, without formal composition."""
    p, size = u.p, u.size
    inv_u = u.inverse()
    inv_diff = (1 - u).inverse()
    x = u * inv_diff**2
    y = u*u * inv_diff**3 if ordinate else None
    derivative = (1 + u) * inv_diff**3 if not ordinate else None
    up = down = Series(p, size, 1)
    x_tail, extra_tail = [0] * size, [0] * size
    for k in range(1, size):
        width = size - k
        up = up.at_precision(width) * u.at_precision(width)
        down = down.at_precision(width) * inv_u.at_precision(width)
        x_coeffs = (k * (up + down - 2)).coeffs
        if ordinate:
            extra = (k*(k-1)//2 * up - k*(k+1)//2 * down + k).coeffs
        else:
            extra = (k*k * (up - down) * inv_u.at_precision(width)).coeffs
        for start in range(k, size, k):
            for i in range(size - start):
                x_tail[start+i] += x_coeffs[i]
                extra_tail[start+i] += extra[i]
    x = x + Series(p, size, x_tail)
    tail = Series(p, size, extra_tail)
    return (x, y + tail) if ordinate else (x, derivative + tail)


def geometric(z, count):
    """Return (z**count, 1+...+z**(count-1)) without division by 1-z."""
    if count == 0:
        return Series(z.p, z.size, 1), Series(z.p, z.size)
    half_power, half_sum = geometric(z, count // 2)
    combined_power = half_power**2
    combined_sum = half_sum * (1 + half_power)
    if count % 2:
        return combined_power * z, combined_sum + combined_power
    return combined_power, combined_sum


def theta_unit(z):
    """Theta(Z,t)/(1-Z) as a regular series, even when Z(0)=1."""
    result = Series(z.p, z.size)
    inverse = z.inverse()
    negative_power = Series(z.p, z.size, 1)
    geometric_sum = Series(z.p, z.size, 1)
    positive_power = z
    j, degree = 0, 0
    while degree < z.size:
        result = result + ((-1 if j % 2 else 1) * negative_power * geometric_sum).shift(degree)
        negative_power = negative_power * inverse
        geometric_sum = geometric_sum + positive_power * (1 + z)
        positive_power = positive_power * z**2
        j += 1
        degree += j
    return result


def theta(z):
    return (1 - z) * theta_unit(z)


class TateBranch:
    def __init__(self, columns, gamma_lambda):
        self.columns = tuple(columns)
        self.scale = gamma_lambda
        self.column_theta = [theta(u) for u in columns]
        self.pair_theta = {(i, j): theta(u*v) for i, u in enumerate(columns)
                           for j, v in enumerate(columns) if i < j}

    def _factors(self, index, quotient_scale):
        if len(index) != len(self.columns):
            raise ValueError("index rank differs from branch rank")
        total = sum(index)
        degree = sum(v*v for v in index) - sum(index[i]*index[j] for i, j in self.pair_theta)
        z = Series(self.scale.p, self.scale.size, 1)
        scale_power = degree-1 if quotient_scale == 1 else (quotient_scale**2-1)*degree
        value = self.scale**scale_power
        for u, column_theta, v in zip(self.columns, self.column_theta, index):
            z = z * u**v
            exponent = v*(v-1)//2
            if quotient_scale != 1:
                bv = quotient_scale*v
                exponent = bv*(bv-1)//2 - exponent
            value = value * u**exponent * column_theta**(
                (2*v*v - v*total) * (-1 if quotient_scale == 1 else 1-quotient_scale**2))
        for (i, j), pair_theta in self.pair_theta.items():
            value = value * pair_theta**(
                index[i]*index[j] * (-1 if quotient_scale == 1 else 1-quotient_scale**2))
        return z, value

    def net(self, index):
        z, value = self._factors(index, 1)
        return value * theta(z)

    def quotient(self, multiplier, index):
        if multiplier <= 0 or multiplier % 2 != 1:
            raise ValueError("expected a positive odd multiplier")
        if multiplier == 1:
            return Series(self.scale.p, self.scale.size, 1)
        z, value = self._factors(index, multiplier)
        z_b, finite_sum = geometric(z, multiplier)
        return value * finite_sum * theta_unit(z_b) / theta_unit(z)


class TateFamily:
    """One common degeneration with two lifted ordinates for each input point."""

    def __init__(self, p, coefficients, points, size, nodes=None):
        if p <= 3 or size < 2:
            raise ValueError("need characteristic >3 and at least two coefficients")
        self.p, self.size = p, size
        self.points = tuple(points)
        a1, a2, a3, a4, a6 = coefficients
        self.a1, self.a3 = a1, a3
        if not invariants(a1, a2, a3, a4, a6)[1] % p:
            raise ValueError("singular input curve")
        if any((y*y + a1*x*y + a3*y - x**3 - a2*x*x - a4*x - a6) % p
               or not (2*y+a1*x+a3) % p for x, y in self.points):
            raise ValueError("input points must be on the curve and have nonzero ordinate difference")
        xs = {x % p for x, _ in self.points}
        if len(xs) != len(self.points):
            raise ValueError("input points must have distinct abscissas")
        self.t = t = Series(p, size, (0, 1))
        curve_c4, curve_delta = invariants(1+(a1-1)*t, a2*t, a3*t, a4*t, t+(a6-1)*t*t)
        ta4, ta6 = tate_coefficients(p, size)
        tate_c4, tate_delta = invariants(Series(p, size, 1), 0, 0, ta4, ta6)
        raw_inv_j = curve_delta / curve_c4**3
        tate_inv_j = tate_delta / tate_c4**3
        self.s = s = solve_composition(raw_inv_j, tate_inv_j)
        self.t_of_s = solve_composition(self.s, t)
        gamma4 = curve_c4.compose(s) / tate_c4
        gamma = Series(p, 1, 1)
        for length in precision_steps(size):
            gamma = gamma.at_precision(length)
            gamma = gamma - (gamma**4 - gamma4.at_precision(length)) / (4 * gamma**3)
        self.gamma = gamma
        a1s = 1 + (a1-1)*s
        w = (gamma - a1s) * pow(2, -1, p)
        r = (w*a1s + w*w - a2*s) * pow(3, -1, p)
        z = -(a3*s + r*a1s) * pow(2, -1, p)

        nodes = self._nodes(nodes)
        self.abscissas = []
        self.columns = []
        self.ordinates = []
        for (x, _), node in zip(self.points, nodes):
            xi = node * pow(1-node, -2, p) % p
            x_s = xi + (x-xi)*s
            self.abscissas.append(x_s)
            target = (x_s - r) / gamma**2
            u = Series(p, 1, node)
            for length in precision_steps(size):
                u = u.at_precision(length)
                tate_x, derivative = coordinates(u, ordinate=False)
                u = u - (tate_x - target.at_precision(length)) / derivative
            self.columns.append((u, u.inverse()))
            tate_x, tate_y = coordinates(u)
            y_plus = gamma**3*tate_y + w*gamma**2*tate_x + z
            self.ordinates.append((y_plus, -y_plus - a1s*x_s - a3*s))

        lam = [0] * size
        j, degree = 0, 0
        while degree < size:
            lam[degree] = (-1 if j % 2 else 1) * (2*j+1)
            j += 1
            degree += j
        self.gamma_lambda = gamma * Series(p, size, lam)

    def _nodes(self, nodes):
        p = self.p
        count = len(self.points)
        if nodes is not None and len(nodes) != count:
            raise ValueError("one nodal parameter is required per point")
        found, excluded = [], {0, 1, p-1}
        if count == 0:
            return found
        for node in range(2, p-1) if nodes is None else (u % p for u in nodes):
            if node in excluded:
                if nodes is not None:
                    raise ValueError("inadmissible nodal parameters")
                continue
            found.append(node)
            excluded.update((node, pow(node, -1, p)))
            if len(found) == count:
                return found
        raise ValueError("too few admissible nodal parameters")

    def branch(self, signs):
        if len(signs) != len(self.columns) or any(sign not in (0, 1) for sign in signs):
            raise ValueError("branch signs must be a zero/one per point")
        return TateBranch([pair[sign] for pair, sign in zip(self.columns, signs)], self.gamma_lambda)

    def interpolate_ordinates(self, evaluate):
        """Return the section 5 linear ordinate specialization in parameter t."""
        result = Series(self.p, self.size)
        for signs in product((0, 1), repeat=len(self.columns)):
            weight = Series(self.p, self.size, 1)
            for (_, y), roots, sign in zip(self.points, self.ordinates, signs):
                other = roots[1-sign]
                weight = weight * (y - other) / (roots[sign] - other)
            result = result + weight * evaluate(self.branch(signs))
        return result

    def specialize(self, evaluate, clearing_exponent, degree_bound):
        """Recover the cleared finite polynomial and specialize it at S=1.

        The caller supplies a proven degree bound for its branch expression.
        """
        if clearing_exponent < 0 or not 0 <= degree_bound < self.size:
            raise ValueError("insufficient precision for the cleared polynomial")
        p = self.p
        denominator = Series(p, self.size, 1)
        endpoint_denominator = 1
        for i, (x, _) in enumerate(self.points):
            plus, minus = self.ordinates[i]
            denominator = denominator * (plus-minus)**2
            for j in range(i+1, len(self.points)):
                denominator = denominator * (self.abscissas[j]-self.abscissas[i])
                endpoint_denominator = endpoint_denominator * (self.points[j][0]-x) % p
        # Use the same D as at the formal branches. At S=1 the squared
        # ordinate difference is independent of the choice of input branch.
        for x, y in self.points:
            endpoint_denominator = endpoint_denominator * (2*y+self.a1*x+self.a3)**2 % p
        polynomial = self.interpolate_ordinates(evaluate) * denominator**clearing_exponent
        coeffs = polynomial.compose(self.t_of_s).coeffs
        if any(coeffs[degree_bound+1:]):
            raise ArithmeticError("cleared polynomial exceeds the given degree bound")
        return sum(coeffs) * pow(endpoint_denominator, -clearing_exponent, p) % p
