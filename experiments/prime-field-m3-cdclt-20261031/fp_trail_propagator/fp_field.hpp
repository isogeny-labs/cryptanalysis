// F_p field layer for the prime-field m3 CDCL(T) trail propagator.
//
// Source identity: experiments/prime-field-m3-cdclt-20261031/fp_trail_propagator/
// (own compile receipt; CaDiCaL 3.0.1 pin as in the Q1421 precedent).
//
// Development scale: u64 modulus with __uint128_t intermediate products
// (p < 2^32). Every operation is counted, per the protocol requirement that
// "every theory call, field operation, explanation literal, proof step and
// replay failure is counted". Inversion is guarded: zero has no inverse and
// the caller owns the branch (the lambda chart's t=0 branch is explicit,
// never divided away).
#pragma once

#include <cstdint>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

namespace fp {

using u64 = std::uint64_t;

inline void require(bool condition, const std::string &message) {
    if (!condition) throw std::runtime_error(message);
}

struct Counts {
    u64 add = 0, sub = 0, mul = 0, sqr = 0, inv = 0, pow = 0;
    u64 legendre = 0, sqrt = 0;
    u64 group_add = 0, group_double = 0, curve_rhs = 0, s3_eval = 0;
    u64 predicate_eval = 0, replay = 0, replay_failures = 0;
};

struct Field {
    u64 p;
    u64 a;
    u64 b;
    Counts counts{};

    Field(u64 p, u64 a, u64 b) : p(p), a(a), b(b) {
        require(p > 3 && p < (u64(1) << 32), "development-scale field only (3 < p < 2^32)");
    }

    u64 add(u64 x, u64 y) {
        require(x < p && y < p, "noncanonical addend");
        ++counts.add;
        return x >= p - y ? x - (p - y) : x + y;
    }

    u64 sub(u64 x, u64 y) {
        require(x < p && y < p, "noncanonical subtrahend");
        ++counts.sub;
        return x >= y ? x - y : p - (y - x);
    }

    u64 mul(u64 x, u64 y) {
        require(x < p && y < p, "noncanonical factor");
        ++counts.mul;
        return (u64)((__uint128_t(x) * __uint128_t(y)) % p);
    }

    u64 sqr(u64 x) {
        ++counts.sqr;
        return mul(x, x);
    }

    u64 pow(u64 x, u64 exponent) {
        u64 result = 1 % p;
        u64 base = x;
        while (exponent != 0) {
            if (exponent & 1) result = mul(result, base);
            base = mul(base, base);
            exponent >>= 1;
        }
        ++counts.pow;
        return result;
    }

    /// Guarded inverse: nullopt on zero (the caller owns the t=0 branch).
    std::optional<u64> inv(u64 x) {
        if (x == 0) return std::nullopt;
        ++counts.inv;
        u64 result = pow(x, p - 2);
        require(mul(x, result) == 1 % p, "inverse check failed");
        return result;
    }

    /// Legendre test by exhaustive squaring (development scale).
    bool is_square(u64 x) {
        ++counts.legendre;
        if (x == 0) return true;
        for (u64 y = 0; y < p; ++y)
            if (sqr(y) == x) return true;
        return false;
    }

    /// The two rational square roots of x in canonical order (smaller first),
    /// or nullopt when x is not a nonzero square.
    std::optional<std::pair<u64, u64>> sqrt_pair(u64 x) {
        if (x == 0) return std::nullopt;
        ++counts.sqrt;
        std::vector<u64> roots;
        for (u64 y = 0; y < p; ++y) {
            if (sqr(y) == x) {
                roots.push_back(y);
                if (roots.size() == 2) break;
            }
        }
        if (roots.size() != 2) return std::nullopt;
        return std::pair<u64, u64>(roots[0], roots[1]);
    }

    u64 curve_rhs(u64 x) {
        ++counts.curve_rhs;
        u64 x2 = sqr(x);
        u64 x3 = mul(x2, x);
        return add(add(x3, mul(a, x)), b);
    }
};

// ---------------------------------------------------------------------------
// Points and group law over F_p (short Weierstrass y^2 = x^3 + ax + b)
// ---------------------------------------------------------------------------

struct Point {
    bool infinity = true;
    u64 x = 0;
    u64 y = 0;

    friend bool operator==(const Point &, const Point &) = default;
};

inline bool on_curve(Field &f, const Point &pt) {
    return pt.infinity || f.sqr(pt.y) == f.curve_rhs(pt.x);
}

inline Point point_neg(const Field &f, Point pt) {
    if (!pt.infinity) pt.y = pt.y == 0 ? 0 : f.p - pt.y;
    return pt;
}

inline Point point_add(Field &f, const Point &lhs, const Point &rhs) {
    require(on_curve(f, lhs) && on_curve(f, rhs), "addition input off curve");
    if (lhs.infinity) return rhs;
    if (rhs.infinity) return lhs;
    ++f.counts.group_add;
    if (lhs.x == rhs.x) {
        if (f.add(lhs.y, rhs.y) == 0) return {};  // inverse pair -> infinity
        ++f.counts.group_double;
        // doubling: lambda = (3x^2 + a) / (2y), guarded against 2y = 0
        auto inv_den = f.inv(f.mul(2 % f.p, lhs.y));
        require(inv_den.has_value(), "doubling by zero (2-torsion)");
        u64 num = f.add(f.mul(3 % f.p, f.sqr(lhs.x)), f.a);
        u64 lambda = f.mul(num, *inv_den);
        u64 x3 = f.sub(f.sub(f.sqr(lambda), lhs.x), rhs.x);
        u64 y3 = f.sub(f.mul(lambda, f.sub(lhs.x, x3)), lhs.y);
        Point out{false, x3, y3};
        require(on_curve(f, out), "doubling output off curve");
        return out;
    }
    auto inv_den = f.inv(f.sub(rhs.x, lhs.x));
    require(inv_den.has_value(), "vertical chord (equal abscissae)");
    u64 lambda = f.mul(f.sub(rhs.y, lhs.y), *inv_den);
    u64 x3 = f.sub(f.sub(f.sqr(lambda), lhs.x), rhs.x);
    u64 y3 = f.sub(f.mul(lambda, f.sub(lhs.x, x3)), lhs.y);
    Point out{false, x3, y3};
    require(on_curve(f, out), "addition output off curve");
    return out;
}

inline Point point_sub(Field &f, const Point &lhs, const Point &rhs) {
    return point_add(f, lhs, point_neg(f, rhs));
}

/// Semaev S3, term-for-term identical to the landed oracle.
inline u64 s3(Field &f, u64 x1, u64 x2, u64 x3) {
    ++f.counts.s3_eval;
    const u64 p = f.p;
    u64 dx = f.sub(x1, x2);
    u64 leading = f.mul(f.mul(dx, dx), f.mul(x3, x3));
    u64 x1x2_plus_a = f.add(f.mul(x1, x2), f.a);
    u64 middle_inner = f.add(f.mul(f.add(x1, x2), x1x2_plus_a), f.mul(2 % p, f.b));
    u64 middle = f.mul(f.mul(2 % p, middle_inner), x3);
    u64 x1x2_minus_a = f.sub(f.mul(x1, x2), f.a);
    u64 tail_square = f.mul(x1x2_minus_a, x1x2_minus_a);
    u64 tail_b = f.mul(f.mul(4 % p, f.b), f.add(x1, x2));
    return f.sub(f.add(leading, tail_square), f.add(middle, tail_b));
}

/// Sign convention identical to the oracle: 0 when y <= p - y.
inline u64 point_sign(const Field &f, u64 y) {
    u64 opposite = y == 0 ? 0 : f.p - y;
    return y <= opposite ? 0 : 1;
}

}  // namespace fp
