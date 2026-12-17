"""Appendix A Gaussian sums with exact geometry and dyadic accumulation."""

from decimal import Decimal, localcontext
from fractions import Fraction as F
from functools import cache, lru_cache
from itertools import product
from math import ceil, factorial, floor, isqrt, lcm


def dot(x, y):
    return sum(a*b for a, b in zip(x, y))


def matvec(matrix, vector):
    return tuple(dot(row, vector) for row in matrix)


def add(x, y, scale=1):
    return tuple(a + scale*b for a, b in zip(x, y))


def norm(matrix, x):
    return dot(x, matvec(matrix, x))


def inverse(matrix):
    n = len(matrix)
    rows = [list(map(F, row)) + [F(i == j) for j in range(n)] for i, row in enumerate(matrix)]
    determinant = F(1)
    for i in range(n):
        pivot = next((j for j in range(i, n) if rows[j][i]), None)
        if pivot is None:
            raise ValueError("singular matrix")
        if pivot != i:
            rows[i], rows[pivot] = rows[pivot], rows[i]
            determinant = -determinant
        value = rows[i][i]
        determinant *= value
        rows[i] = [x/value for x in rows[i]]
        for j in range(n):
            if i != j and rows[j][i]:
                rows[j] = list(add(rows[j], rows[i], -rows[j][i]))
    return tuple(tuple(row[n:]) for row in rows), determinant


def gram_schmidt(matrix, basis):
    orthogonal, lengths, coefficients = [], [], []
    for vector in basis:
        transformed = matvec(matrix, vector)
        row = [dot(transformed, previous)/length
               for previous, length in zip(orthogonal, lengths)]
        residual = tuple(F(x) for x in vector)
        for mu, previous in zip(row, orthogonal):
            residual = add(residual, previous, -mu)
        length = norm(matrix, residual)
        if length <= 0:
            raise ValueError("expected positive definite Gaussian metric")
        orthogonal.append(residual)
        lengths.append(length)
        coefficients.append(row)
    return lengths, coefficients


class Lattice:
    """Rational-metric LLL and shortest representatives of all parity classes."""

    def __init__(self, matrix):
        self.dimension = n = len(matrix)
        self.matrix = matrix = _matrix(matrix, n)
        self.denominator = lcm(*(value.denominator for row in matrix for value in row))
        self.parities = tuple(product((0, 1), repeat=n))
        self.basis = [tuple(int(i == j) for j in range(n)) for i in range(n)]
        while True:
            for i in range(1, n):
                _, mu = gram_schmidt(matrix, self.basis)
                for j in range(i - 1, -1, -1):
                    step = round(mu[i][j])
                    if step:
                        self.basis[i] = add(self.basis[i], self.basis[j], -step)
                        for k in range(j):
                            mu[i][k] -= step * mu[j][k]
            lengths, mu = gram_schmidt(matrix, self.basis)
            swap = next((i for i in range(1, n)
                         if lengths[i] < (F(3, 4)-mu[i][i-1]**2)*lengths[i-1]), None)
            if swap is None:
                break
            self.basis[swap-1], self.basis[swap] = self.basis[swap], self.basis[swap-1]
        inv_metric, _ = inverse(matrix)
        self.inverse_norm = max((sum(map(abs, row)) for row in inv_metric), default=F(1))
        self.voronoi = self._build_cells()
        self.shortest_with_ties = lru_cache(maxsize=4096)(self._shortest_with_ties)

    def _closest(self, offset, cell):
        """Find the shortest vector of offset + lattice via scaled Voronoi descent."""
        if not cell:
            return offset
        # Nonzero integral coefficient vectors have squared norm >= 1/denominator.
        ceiling = 4*self.denominator*norm(self.matrix, offset)
        scale = 1
        while scale*scale < ceiling:
            scale *= 2
        while scale:
            while True:
                index, ratio = max(
                    enumerate(2*dot(offset, dual)/(length*scale) for _, dual, length in cell),
                    key=lambda pair: pair[1],
                )
                if ratio <= 1:
                    break
                offset = add(offset, cell[index][0], -scale)
            scale //= 2
        return offset

    def _build_cells(self):
        cell = []
        zero = (0,) * self.dimension
        for i, vector in enumerate(self.basis):
            bound = isqrt((1 << (i+1))-1)
            previous, cell = cell, []
            for parity in product((0, 1), repeat=i+1):
                if not any(parity):
                    continue
                first = zero
                for bit, column in zip(parity[:-1], self.basis):
                    first = add(first, column, bit)
                candidates = (
                    tuple(2*x for x in self._closest(
                        tuple(F(v, 2) for v in add(first, vector, k)), previous))
                    for k in range(-bound, bound+1) if k % 2 == parity[-1]
                )
                best = min(candidates, key=lambda x: norm(self.matrix, x))
                dual = matvec(self.matrix, best)
                length = dot(best, dual)
                cell.append((best, dual, length))
                cell.append((tuple(-x for x in best), tuple(-x for x in dual), length))
        return cell

    def _shortest_with_ties(self, offset):
        best = None
        ties = []
        for parity in self.parities:
            half = tuple((x+b)/2 for x, b in zip(offset, parity))
            point = tuple(2*x for x in self._closest(half, self.voronoi))
            distance = norm(self.matrix, point)
            if best is None or distance < best:
                best, ties = distance, [point]
            elif distance == best:
                ties.append(point)
        return best, ties


@cache
def pi_at_decimal_precision(digits):
    """Machin's formula with a fixed-point alternating arctangent series."""
    unit = 10**(digits + 12)
    terms = []
    for denominator in (5, 239):
        result, power, j = 0, denominator, 0
        while (term := unit // ((2*j+1)*power)):
            result += term if j % 2 == 0 else -term
            power *= denominator**2
            j += 1
        terms.append(result)
    with localcontext() as ctx:
        ctx.prec = digits + 10
        return Decimal(16*terms[0]-4*terms[1]) / Decimal(unit)


class Dyadics:
    """Complex numbers as pairs of integers in units of 2**(-bits)."""

    def __init__(self, bits):
        self.bits = bits
        self.scale = 1 << bits
        self.digits = (bits * 30103 + 99999) // 100000 + 30
        self.pi = pi_at_decimal_precision(self.digits)

    def gaussian(self, x):
        if x < 0:
            raise ArithmeticError("negative Gaussian distance")
        if not x:
            return self.scale
        if x >= self.bits:
            return 0
        with localcontext() as ctx:
            ctx.prec = self.digits
            x = Decimal(x.numerator) / Decimal(x.denominator)
            return round((-self.pi*x).exp() * self.scale)

    def phase(self, x):
        x = F(x) % 1
        if x > F(1, 2):
            x -= 1
        with localcontext() as ctx:
            ctx.prec = self.digits
            angle = 2*self.pi*Decimal(x.numerator) / Decimal(x.denominator)
            z = -angle**2
            cosine = even = Decimal(1)
            sine = odd = angle
            cutoff = Decimal(1).scaleb(12-self.digits)
            j = 0
            while max(abs(even), abs(odd)) >= cutoff:
                j += 1
                even *= z / ((2*j-1)*(2*j))
                odd *= z / ((2*j+1)*(2*j))
                cosine += even
                sine += odd
            return round(cosine*self.scale), round(sine*self.scale)

    def sqrt(self, x):
        return isqrt((x.numerator * self.scale**2) // x.denominator)


def linear_gaussian(lattice, shift, frequency, bits):
    """Appendix A doubling for sum over x in Z^r+shift in coefficient coordinates."""
    shift = tuple(F(x) for x in shift)
    frequency = tuple(F(x) for x in frequency)
    matrix, r = lattice.matrix, lattice.dimension
    if len(shift) != r or len(frequency) != r:
        raise ValueError("linear Gaussian dimensions differ")
    distance = norm(matrix, shift)
    scaled_shift = matvec(matrix, shift)
    # A common denominator of all half-translate squared norms.
    denom = lcm(lattice.denominator*4, distance.denominator,
                *(x.denominator for x in scaled_shift))
    # For excess in [k,k+1), midpoint packing injects the shell into
    # coefficient classes modulo the even integer 2*(B*(k+1)+1): two
    # points in a class have squared separation <= 4*(k+1) and >=
    # modulus**2 / ||metric^-1||_infinity. Sum the resulting shell bound
    # (4*B*(k+1))**r against exp(-pi*k) to bound the normalized mass.
    b = max(1, ceil(lattice.inverse_norm))
    mass_bits = ((4*b)**r * factorial(r) * (1 << (r+1))).bit_length()
    error_step = r + 3*mass_bits + 12
    levels = 1
    while (1 << levels)-1 < denom*(bits+(levels+5)*error_step+mass_bits+16):
        levels += 1
    num = Dyadics(bits+(levels+5)*error_step)
    unit = num.scale
    distances, table = {}, {}
    for h in (0, 1):
        for a, parity in enumerate(lattice.parities):
            offset = tuple(h*x+F(b, 2) for x, b in zip(shift, parity))
            nearest, points = lattice.shortest_with_ties(offset)
            phases = [num.phase(dot(frequency, x)) for x in points]
            distances[h, a] = nearest
            table[h, a] = (len(points)*unit, sum(z[0] for z in phases), sum(z[1] for z in phases))

    # Generate each Gaussian weight at the first scale and square to obtain
    # higher scales. Guard bits absorb the error doubling at each square.
    guard = levels + 8
    weight_num = Dyadics(num.bits+guard)
    weight_unit = weight_num.scale
    weight_schedules = {}

    def weights(gap):
        if gap not in weight_schedules:
            value = weight_num.gaussian(2*gap)
            sequence = []
            for _ in range(levels):
                sequence.append((value + (1 << (guard-1))) >> guard)
                value = (value*value + weight_unit//2) // weight_unit
            weight_schedules[gap] = sequence
        return weight_schedules[gap]

    for exponent in range(levels-1, -1, -1):
        next_table = {}
        for (h, a), nearest in distances.items():
            mass = real = imag = 0
            for b in range(len(lattice.parities)):
                left, right = (h, a ^ b), (0, b)
                w = weights(distances[left]+distances[right]-nearest)[exponent]
                m1, x1, y1 = table[left]
                m2, x2, y2 = table[right]
                mass += w*m1*m2
                real += w*(x1*x2-y1*y2)
                imag += w*(x1*y2+y1*x2)
            m = max(unit, isqrt(mass // unit))
            next_table[h, a] = m, round(F(real, unit*m)), round(F(imag, unit*m))
        table = next_table
    _, x, y = table[1, 0]
    scale = num.gaussian(distances[1, 0])
    return F(scale*x, unit**2), F(scale*y, unit**2)


def _matrix(values, n):
    matrix = tuple(tuple(map(F, row)) for row in values)
    if (len(matrix) != n or any(len(row) != n for row in matrix)
            or any(matrix[i][j] != matrix[j][i] for i in range(n) for j in range(i))):
        raise ValueError("expected a symmetric square matrix")
    return matrix


def quadratic_gaussian(matrix, center, quadratic, linear, constant=0, bits=32):
    """Approximate a Gaussian with a rational quadratic phase.

    Returns (real, imag) as dyadics. The phase is z^T quadratic z + linear^T z + constant.
    """
    center, linear, constant = tuple(map(F, center)), tuple(map(F, linear)), F(constant)
    n = len(center)
    if bits < 1 or len(linear) != n:
        raise ValueError("invalid precision or dimensions")
    matrix, quadratic = _matrix(matrix, n), _matrix(quadratic, n)
    identity = [tuple(int(i == j) for j in range(n)) for i in range(n)]
    gram_schmidt(matrix, identity)
    inv_a, _ = inverse(matrix)
    lower_bound = 1/max((sum(map(abs, row)) for row in inv_a), default=F(1))
    parities = tuple(product((0, 1), repeat=n))

    def phase_value(c, l, k, z):
        return norm(c, z) + dot(l, z) + k

    def gram_evaluator(a, inv_a, c, centers, child_linear, child_constant, precision):
        bmat = tuple(tuple(2*x for x in row) for row in a)
        inv_b = tuple(tuple(x/2 for x in row) for row in inv_a)
        dmat = tuple(tuple(4*x for x in row) for row in c)
        inv_b_d = tuple(matvec(inv_b, row) for row in dmat)
        top = [tuple(bmat[i][j] + dot(dmat[i], inv_b_d[j]) for j in range(n))
               + tuple(-x for x in inv_b_d[i]) for i in range(n)]
        bottom = [tuple(-inv_b_d[j][i] for j in range(n)) + inv_b[i] for i in range(n)]
        lattice = Lattice(top+bottom)
        _, determinant = inverse(bmat)
        amplitude_bits = max(0, determinant.denominator.bit_length() - determinant.numerator.bit_length())+2
        # A translated rank-2n Gaussian has mass at most
        # (1 + sqrt(||metric^-1||_infinity))**(2*n).
        bound = 1 + lattice.inverse_norm
        mass_bits = n * (bound.numerator.bit_length() - bound.denominator.bit_length() + 4)
        working_bits = precision + amplitude_bits + mass_bits + 16
        num = Dyadics(working_bits)
        amplitude = F(num.sqrt(1/determinant), num.scale)

        def entry(e, h):
            a_sum = add(centers[e], centers[h])
            a_diff = add(centers[e], centers[h], -1)
            b_sum = add(child_linear[e], child_linear[h])
            b_diff = add(child_linear[e], child_linear[h], -1)
            total_real = total_imag = F(0)
            for rho in parities:
                f = tuple(x/2 for x in add(b_diff, rho))
                g = tuple(x/2 for x in add(b_sum, rho, -1))
                shift = tuple(-x for x in a_sum) + tuple(-x for x in add(g, matvec(dmat, a_sum)))
                freq = add(f, matvec(dmat, a_diff)) + tuple(-x for x in a_diff)
                x, y = linear_gaussian(lattice, shift, freq, working_bits)
                phase = child_constant[e]-child_constant[h]+dot(f, a_sum)
                c_re, c_im = num.phase(phase)
                total_real += (x*c_re-y*c_im)/num.scale
                total_imag += (x*c_im+y*c_re)/num.scale
            unit = 1 << (precision+4)
            return tuple(F(round(value*amplitude*unit/len(parities)), unit)
                         for value in (total_real, total_imag))
        return entry

    def solve(a, inv_a, shift, c, l, k, precision, minimum):
        if not n or minimum >= 2*(precision+n+6):
            # Keep floor/ceiling in each coordinate. Every omitted point
            # has a coordinate at distance >= 1, so half the exponent
            # bounds the tail by exp(-pi*minimum/2)*(1+sqrt(2/minimum))**n.
            num = Dyadics(precision+n+8)
            real = imag = 0
            for z in product(*(range(floor(x), ceil(x)+1) for x in shift)):
                w = num.gaussian(norm(a, add(z, shift, -1)))
                if w:
                    x, y = num.phase(phase_value(c, l, k, z))
                    real += w*x
                    imag += w*y
            return F(real, num.scale**2), F(imag, num.scale**2)
        next_c = tuple(tuple(4*x for x in row) for row in c)
        centers = [tuple(x/2 for x in add(shift, e, -1)) for e in parities]
        child_linear = [add(tuple(2*x for x in l), matvec(c, e), 4) for e in parities]
        child_constants = [phase_value(c, l, k, e) for e in parities]
        entry = gram_evaluator(a, inv_a, c, centers, child_linear, child_constants, 2*precision+2*n+10)
        diagonal = [entry(i, i)[0] for i in range(len(parities))]
        best = max(range(len(parities)), key=diagonal.__getitem__)
        tau = F(1, 1 << (precision+n+4))
        if diagonal[best] <= 4*tau*tau:
            return F(0), F(0)
        next_a = tuple(tuple(4*x for x in row) for row in a)
        next_inv = tuple(tuple(x/4 for x in row) for row in inv_a)
        x, y = solve(next_a, next_inv, centers[best], next_c, child_linear[best],
                     child_constants[best], precision+n+6, 4*minimum)
        denom = x*x+y*y
        if not denom:
            raise ArithmeticError("zero pivot in Gaussian Gram reconstruction")
        column = [entry(i, best) if i != best else (diagonal[best], F(0))
                  for i in range(len(parities))]
        re, im = map(sum, zip(*column))
        unit = 1 << (precision+2)
        return tuple(F(round(value*unit/denom), unit) for value in (re*x-im*y, re*y+im*x))

    return solve(matrix, inv_a, center, quadratic, linear, constant, bits, lower_bound)
