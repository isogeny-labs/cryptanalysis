// ecdlp_dyadic256.cuh - Shared __host__ __device__ signed 256-bit dyadic
// fixed-point (Q64.192) real and complex arithmetic for zero-spill CUDA
// lattice-Gaussian and Section 7 evaluation on sm_120.
//
// Representation: two's-complement 256-bit integer
//   N = (int64_t(w3) << 192) + (w2 << 128) + (w1 << 64) + w0
// encoding the exact dyadic value N * 2^{-192} (64 signed integer bits +
// 192 fractional bits, resolution ~1.59e-58).
//
// All four limbs are named scalar fields (`w0..w3`), never indexed arrays, so
// nvcc/ptxas keeps values in registers with 0 bytes stack frame.

#pragma once

#include <cmath>
#include <cstdint>
#include <cstring>

#ifdef __CUDACC__
#    define D256_HD __host__ __device__ __forceinline__
#else
#    define D256_HD inline
#endif

namespace ecdlp_dyadic {

struct Dyadic256 {
    uint64_t w0;
    uint64_t w1;
    uint64_t w2;
    uint64_t w3;
};

struct DyadicComplex256 {
    Dyadic256 re;
    Dyadic256 im;
};

D256_HD Dyadic256 d256_zero() { return Dyadic256{0ULL, 0ULL, 0ULL, 0ULL}; }
D256_HD Dyadic256 d256_one() { return Dyadic256{0ULL, 0ULL, 0ULL, 1ULL}; }

D256_HD Dyadic256 d256_from_i64(int64_t n)
{
    return Dyadic256{0ULL, 0ULL, 0ULL, static_cast<uint64_t>(n)};
}

D256_HD Dyadic256 d256_pi()
{
    return Dyadic256{0xa4093822299f31d0ULL, 0x13198a2e03707344ULL,
                     0x243f6a8885a308d3ULL, 0x0000000000000003ULL};
}

D256_HD Dyadic256 d256_half_pi()
{
    return Dyadic256{0x52049c1114cf98e8ULL, 0x898cc51701b839a2ULL,
                     0x921fb54442d18469ULL, 0x0000000000000001ULL};
}

D256_HD Dyadic256 d256_ln2()
{
    return Dyadic256{0x40f343267298b62eULL, 0xc9e3b39803f2f6afULL,
                     0xb17217f7d1cf79abULL, 0x0000000000000000ULL};
}

D256_HD Dyadic256 d256_inv_ln2()
{
    return Dyadic256{0xd6aef551bad2b4b1ULL, 0x7d0ffda0d23a7d11ULL,
                     0x71547652b82fe177ULL, 0x0000000000000001ULL};
}

D256_HD bool d256_is_neg(Dyadic256 a) { return static_cast<int64_t>(a.w3) < 0; }

D256_HD bool d256_is_zero(Dyadic256 a)
{
    return (a.w0 | a.w1 | a.w2 | a.w3) == 0ULL;
}

D256_HD Dyadic256 d256_add(Dyadic256 a, Dyadic256 b)
{
    Dyadic256 r;
    r.w0 = a.w0 + b.w0;
    uint64_t c0 = (r.w0 < a.w0) ? 1ULL : 0ULL;

    uint64_t s1 = a.w1 + b.w1;
    uint64_t c1 = (s1 < a.w1) ? 1ULL : 0ULL;
    r.w1 = s1 + c0;
    c1 += (r.w1 < s1) ? 1ULL : 0ULL;

    uint64_t s2 = a.w2 + b.w2;
    uint64_t c2 = (s2 < a.w2) ? 1ULL : 0ULL;
    r.w2 = s2 + c1;
    c2 += (r.w2 < s2) ? 1ULL : 0ULL;

    r.w3 = a.w3 + b.w3 + c2;
    return r;
}

D256_HD Dyadic256 d256_neg(Dyadic256 a)
{
    Dyadic256 inv{~a.w0, ~a.w1, ~a.w2, ~a.w3};
    return d256_add(inv, Dyadic256{1ULL, 0ULL, 0ULL, 0ULL});
}

D256_HD Dyadic256 d256_sub(Dyadic256 a, Dyadic256 b)
{
    return d256_add(a, d256_neg(b));
}

D256_HD Dyadic256 d256_abs(Dyadic256 a)
{
    return d256_is_neg(a) ? d256_neg(a) : a;
}

D256_HD void u64_mul_wide(uint64_t x, uint64_t y, uint64_t *lo, uint64_t *hi)
{
#ifdef __CUDA_ARCH__
    *lo = x * y;
    *hi = __umul64hi(x, y);
#else
    __uint128_t p = static_cast<__uint128_t>(x) * static_cast<__uint128_t>(y);
    *lo = static_cast<uint64_t>(p);
    *hi = static_cast<uint64_t>(p >> 64);
#endif
}

D256_HD void comba_mac(uint64_t x, uint64_t y, uint64_t *c0, uint64_t *c1, uint64_t *c2)
{
    uint64_t lo, hi;
    u64_mul_wide(x, y, &lo, &hi);
    uint64_t s0 = *c0 + lo;
    uint64_t k0 = (s0 < *c0) ? 1ULL : 0ULL;
    *c0 = s0;

    uint64_t s1 = *c1 + hi;
    uint64_t k1 = (s1 < *c1) ? 1ULL : 0ULL;
    uint64_t s1b = s1 + k0;
    k1 += (s1b < s1) ? 1ULL : 0ULL;
    *c1 = s1b;

    *c2 += k1;
}

// Signed Q64.192 * Q64.192 -> Q64.192 with round-to-nearest.
D256_HD Dyadic256 d256_mul(Dyadic256 a, Dyadic256 b)
{
    const bool neg = d256_is_neg(a) ^ d256_is_neg(b);
    const Dyadic256 u = d256_abs(a);
    const Dyadic256 v = d256_abs(b);

    uint64_t c0 = 0ULL, c1 = 0ULL, c2 = 0ULL;

    // col 0
    comba_mac(u.w0, v.w0, &c0, &c1, &c2);
    c0 = c1; c1 = c2; c2 = 0ULL;

    // col 1
    comba_mac(u.w0, v.w1, &c0, &c1, &c2);
    comba_mac(u.w1, v.w0, &c0, &c1, &c2);
    c0 = c1; c1 = c2; c2 = 0ULL;

    // col 2 (top bit drives round-to-nearest into limb 3)
    comba_mac(u.w0, v.w2, &c0, &c1, &c2);
    comba_mac(u.w1, v.w1, &c0, &c1, &c2);
    comba_mac(u.w2, v.w0, &c0, &c1, &c2);
    const uint64_t round_bit = c0 >> 63;
    c0 = c1; c1 = c2; c2 = 0ULL;

    // col 3 -> r.w0
    comba_mac(u.w0, v.w3, &c0, &c1, &c2);
    comba_mac(u.w1, v.w2, &c0, &c1, &c2);
    comba_mac(u.w2, v.w1, &c0, &c1, &c2);
    comba_mac(u.w3, v.w0, &c0, &c1, &c2);
    uint64_t r0 = c0;
    c0 = c1; c1 = c2; c2 = 0ULL;

    // col 4 -> r.w1
    comba_mac(u.w1, v.w3, &c0, &c1, &c2);
    comba_mac(u.w2, v.w2, &c0, &c1, &c2);
    comba_mac(u.w3, v.w1, &c0, &c1, &c2);
    uint64_t r1 = c0;
    c0 = c1; c1 = c2; c2 = 0ULL;

    // col 5 -> r.w2
    comba_mac(u.w2, v.w3, &c0, &c1, &c2);
    comba_mac(u.w3, v.w2, &c0, &c1, &c2);
    uint64_t r2 = c0;
    c0 = c1; c1 = c2; c2 = 0ULL;

    // col 6 -> r.w3
    comba_mac(u.w3, v.w3, &c0, &c1, &c2);
    uint64_t r3 = c0;

    Dyadic256 res = d256_add(Dyadic256{r0, r1, r2, r3}, Dyadic256{round_bit, 0ULL, 0ULL, 0ULL});
    return neg ? d256_neg(res) : res;
}

// Exact signed Q64.192 * int64_t -> Q64.192 (zero intermediate rounding).
D256_HD Dyadic256 d256_mul_i64(Dyadic256 a, int64_t k)
{
    if (k == 0) return d256_zero();
    const bool neg_k = k < 0;
    const uint64_t uk = neg_k ? (0ULL - static_cast<uint64_t>(k)) : static_cast<uint64_t>(k);
    const bool neg = d256_is_neg(a) ^ neg_k;
    const Dyadic256 u = d256_abs(a);

    uint64_t lo0, hi0, lo1, hi1, lo2, hi2, lo3, hi3;
    u64_mul_wide(u.w0, uk, &lo0, &hi0);
    u64_mul_wide(u.w1, uk, &lo1, &hi1);
    u64_mul_wide(u.w2, uk, &lo2, &hi2);
    u64_mul_wide(u.w3, uk, &lo3, &hi3);
    (void)hi3;

    uint64_t r0 = lo0;
    uint64_t r1 = lo1 + hi0;
    uint64_t c1 = (r1 < lo1) ? 1ULL : 0ULL;

    uint64_t s2 = lo2 + hi1;
    uint64_t c2 = (s2 < lo2) ? 1ULL : 0ULL;
    uint64_t r2 = s2 + c1;
    c2 += (r2 < s2) ? 1ULL : 0ULL;

    uint64_t r3 = lo3 + hi2 + c2;
    Dyadic256 res{r0, r1, r2, r3};
    return neg ? d256_neg(res) : res;
}

D256_HD uint32_t d256_div_step32(uint32_t chunk, uint64_t dv, uint64_t *rem)
{
    *rem = (*rem << 32) | static_cast<uint64_t>(chunk);
    const uint32_t q = static_cast<uint32_t>(*rem / dv);
    *rem %= dv;
    return q;
}

// Signed Q64.192 / uint32_t -> Q64.192 with round-to-nearest.
D256_HD Dyadic256 d256_div_u32(Dyadic256 a, uint32_t d)
{
    const bool neg = d256_is_neg(a);
    const Dyadic256 u = d256_abs(a);
    const uint64_t dv = static_cast<uint64_t>(d);

    uint64_t rem = 0ULL;
    const uint32_t q7 = d256_div_step32(static_cast<uint32_t>(u.w3 >> 32), dv, &rem);
    const uint32_t q6 = d256_div_step32(static_cast<uint32_t>(u.w3), dv, &rem);
    const uint32_t q5 = d256_div_step32(static_cast<uint32_t>(u.w2 >> 32), dv, &rem);
    const uint32_t q4 = d256_div_step32(static_cast<uint32_t>(u.w2), dv, &rem);
    const uint32_t q3 = d256_div_step32(static_cast<uint32_t>(u.w1 >> 32), dv, &rem);
    const uint32_t q2 = d256_div_step32(static_cast<uint32_t>(u.w1), dv, &rem);
    const uint32_t q1 = d256_div_step32(static_cast<uint32_t>(u.w0 >> 32), dv, &rem);
    const uint32_t q0 = d256_div_step32(static_cast<uint32_t>(u.w0), dv, &rem);

    Dyadic256 res{
        (static_cast<uint64_t>(q1) << 32) | q0,
        (static_cast<uint64_t>(q3) << 32) | q2,
        (static_cast<uint64_t>(q5) << 32) | q4,
        (static_cast<uint64_t>(q7) << 32) | q6,
    };
    if ((rem << 1) >= dv) {
        res = d256_add(res, Dyadic256{1ULL, 0ULL, 0ULL, 0ULL});
    }
    return neg ? d256_neg(res) : res;
}

D256_HD Dyadic256 d256_shr_unsigned(Dyadic256 u, int k)
{
    if (k <= 0) return u;
    if (k >= 256) return d256_zero();
    while (k >= 64) {
        u.w0 = u.w1;
        u.w1 = u.w2;
        u.w2 = u.w3;
        u.w3 = 0ULL;
        k -= 64;
    }
    if (k > 0) {
        const int rk = 64 - k;
        u.w0 = (u.w0 >> k) | (u.w1 << rk);
        u.w1 = (u.w1 >> k) | (u.w2 << rk);
        u.w2 = (u.w2 >> k) | (u.w3 << rk);
        u.w3 = (u.w3 >> k);
    }
    return u;
}

D256_HD Dyadic256 d256_shl_unsigned(Dyadic256 u, int k)
{
    if (k <= 0) return u;
    if (k >= 256) return d256_zero();
    while (k >= 64) {
        u.w3 = u.w2;
        u.w2 = u.w1;
        u.w1 = u.w0;
        u.w0 = 0ULL;
        k -= 64;
    }
    if (k > 0) {
        const int rk = 64 - k;
        u.w3 = (u.w3 << k) | (u.w2 >> rk);
        u.w2 = (u.w2 << k) | (u.w1 >> rk);
        u.w1 = (u.w1 << k) | (u.w0 >> rk);
        u.w0 = (u.w0 << k);
    }
    return u;
}

// Lossless conversion of any finite IEEE-754 double in (-2^62, 2^62) with exponent >= -192.
D256_HD Dyadic256 d256_from_double(double x)
{
    uint64_t bits = 0ULL;
#ifdef __CUDA_ARCH__
    bits = static_cast<uint64_t>(__double_as_longlong(x));
#else
    std::memcpy(&bits, &x, sizeof(double));
#endif
    const bool neg = (bits >> 63) != 0ULL;
    const int be = static_cast<int>((bits >> 52) & 0x7ffULL);
    const uint64_t frac = bits & ((1ULL << 52) - 1ULL);
    if (be == 0 && frac == 0ULL) return d256_zero();

    const uint64_t sig = (be != 0) ? ((1ULL << 52) | frac) : frac;
    const int e_lsb = ((be != 0) ? (be - 1023) : -1022) - 52;
    const int shift = e_lsb + 192;

    Dyadic256 u{sig, 0ULL, 0ULL, 0ULL};
    if (shift >= 0) {
        u = d256_shl_unsigned(u, shift);
    } else {
        u = d256_shr_unsigned(u, -shift);
    }
    return neg ? d256_neg(u) : u;
}

D256_HD double d256_to_double(Dyadic256 a)
{
    if (d256_is_zero(a)) return 0.0;
    const bool neg = d256_is_neg(a);
    const Dyadic256 u = d256_abs(a);
    double v = ldexp(static_cast<double>(u.w3), 0) +
               ldexp(static_cast<double>(u.w2), -64) +
               ldexp(static_cast<double>(u.w1), -128) +
               ldexp(static_cast<double>(u.w0), -192);
    return neg ? -v : v;
}

// Compute exp(-pi * dec) in Q64.192 (~188 bits accuracy).
D256_HD Dyadic256 d256_exp_neg_pi(Dyadic256 dec)
{
    const Dyadic256 x = d256_mul(dec, d256_pi());
    if (static_cast<int64_t>(x.w3) >= 46) {
        return d256_zero();
    }
    // Round x / ln(2) to nearest integer k: floor(q + 0.5) = int64_t((q + 0.5).w3).
    const Dyadic256 q = d256_mul(x, d256_inv_ln2());
    const Dyadic256 q_half = d256_add(q, Dyadic256{0ULL, 0ULL, 1ULL << 63, 0ULL});
    const int64_t k = static_cast<int64_t>(q_half.w3);

    // Residual r = x - k * ln(2), |r| <= ln(2)/2 = 0.3466.
    const Dyadic256 r = d256_sub(x, d256_mul_i64(d256_ln2(), k));
    const Dyadic256 neg_r = d256_neg(r);

    Dyadic256 term = d256_one();
    Dyadic256 sum = d256_one();
    for (uint32_t n = 1u; n <= 34u; ++n) {
        term = d256_div_u32(d256_mul(term, neg_r), n);
        sum = d256_add(sum, term);
    }

    if (k > 0) {
        return d256_shr_unsigned(sum, static_cast<int>(k));
    } else if (k < 0) {
        return d256_shl_unsigned(sum, static_cast<int>(-k));
    }
    return sum;
}

// Compute sin(2*pi*turns), cos(2*pi*turns) in Q64.192 (~188 bits accuracy).
// Exact 192-bit mod-1 reduction preserves phase precision even for |turns| ~ 2^62.
D256_HD void d256_sincos_2pi(Dyadic256 turns, Dyadic256 *sin_out, Dyadic256 *cos_out)
{
    // Exact fractional part f = turns - floor(turns) in [0, 1).
    Dyadic256 f{turns.w0, turns.w1, turns.w2, 0ULL};

    // Quadrant index q_int = floor(4 * (f + 0.125)) in {0, 1, 2, 3, 4}.
    const Dyadic256 f_sh = d256_add(f, Dyadic256{0ULL, 0ULL, 1ULL << 61, 0ULL});
    const int q_int = static_cast<int>((f_sh.w3 << 2) | (f_sh.w2 >> 62));

    // u = f - q_int * 0.25 in [-0.125, +0.125).
    const Dyadic256 q_quarter{
        0ULL, 0ULL,
        (static_cast<uint64_t>(q_int) & 3ULL) << 62,
        static_cast<uint64_t>(q_int >> 2),
    };
    const Dyadic256 u = d256_sub(f, q_quarter);

    // Halve angle twice: alpha = (2*pi*u) / 4 = (pi/2) * u, |alpha| <= pi/16 = 0.19635.
    const Dyadic256 alpha = d256_mul(u, d256_half_pi());
    const Dyadic256 neg_a2 = d256_neg(d256_mul(alpha, alpha));

    Dyadic256 c_term = d256_one();
    Dyadic256 c = d256_one();
    Dyadic256 s_term = alpha;
    Dyadic256 s = alpha;
    for (uint32_t k = 1u; k <= 15u; ++k) {
        c_term = d256_div_u32(d256_mul(c_term, neg_a2), (2u * k - 1u) * (2u * k));
        c = d256_add(c, c_term);
        s_term = d256_div_u32(d256_mul(s_term, neg_a2), (2u * k) * (2u * k + 1u));
        s = d256_add(s, s_term);
    }

    // Two double-angle steps: alpha -> 2*alpha -> 4*alpha = 2*pi*u.
    for (int step = 0; step < 2; ++step) {
        const Dyadic256 sc = d256_mul(s, c);
        const Dyadic256 s2 = d256_add(sc, sc);
        const Dyadic256 c2 = d256_sub(d256_mul(c, c), d256_mul(s, s));
        s = s2;
        c = c2;
    }

    switch (q_int & 3) {
        case 0:
            *sin_out = s;
            *cos_out = c;
            break;
        case 1:
            *sin_out = c;
            *cos_out = d256_neg(s);
            break;
        case 2:
            *sin_out = d256_neg(s);
            *cos_out = d256_neg(c);
            break;
        default:
            *sin_out = d256_neg(c);
            *cos_out = s;
            break;
    }
}

D256_HD DyadicComplex256 dc256_zero()
{
    return DyadicComplex256{d256_zero(), d256_zero()};
}

D256_HD DyadicComplex256 dc256_add(DyadicComplex256 a, DyadicComplex256 b)
{
    return DyadicComplex256{d256_add(a.re, b.re), d256_add(a.im, b.im)};
}

D256_HD Dyadic256 d256_div(Dyadic256 a, Dyadic256 b)
{
    if (d256_is_zero(a) || d256_is_zero(b)) return d256_zero();
    const bool neg = d256_is_neg(a) != d256_is_neg(b);
    const Dyadic256 ua = d256_abs(a);
    const Dyadic256 ub = d256_abs(b);
    const double bf = d256_to_double(ub);
    Dyadic256 inv = d256_from_double(1.0 / bf);
    const Dyadic256 two = d256_from_i64(2);
    // 4 Newton-Raphson iterations double precision: 53 -> 106 -> 212 bits (> 192 fractional bits).
    for (int it = 0; it < 4; ++it) {
        inv = d256_mul(inv, d256_sub(two, d256_mul(ub, inv)));
    }
    const Dyadic256 q = d256_mul(ua, inv);
    return neg ? d256_neg(q) : q;
}

D256_HD Dyadic256 d256_sqrt(Dyadic256 a)
{
    if (d256_is_zero(a) || d256_is_neg(a)) return d256_zero();
    const double af = d256_to_double(a);
    Dyadic256 r = d256_from_double(1.0 / std::sqrt(af));
    const Dyadic256 three = d256_from_i64(3);
    // 4 coupled Newton iterations for r = 1/sqrt(a): r <- 0.5 * r * (3 - a * r^2).
    for (int it = 0; it < 4; ++it) {
        const Dyadic256 ar2 = d256_mul(a, d256_mul(r, r));
        r = d256_shr_unsigned(d256_mul(r, d256_sub(three, ar2)), 1);
    }
    return d256_mul(a, r);
}

D256_HD DyadicComplex256 dc256_scale(DyadicComplex256 a, Dyadic256 s)
{
    return DyadicComplex256{d256_mul(a.re, s), d256_mul(a.im, s)};
}

D256_HD DyadicComplex256 dc256_mul(DyadicComplex256 a, DyadicComplex256 b)
{
    return DyadicComplex256{d256_sub(d256_mul(a.re, b.re), d256_mul(a.im, b.im)),
                            d256_add(d256_mul(a.re, b.im), d256_mul(a.im, b.re))};
}

D256_HD DyadicComplex256 dc256_polar_exp(Dyadic256 decay, Dyadic256 turns)
{
    const Dyadic256 mag = d256_exp_neg_pi(decay);
    if (d256_is_zero(mag)) return dc256_zero();
    Dyadic256 s, c;
    d256_sincos_2pi(turns, &s, &c);
    return DyadicComplex256{d256_mul(mag, c), d256_mul(mag, s)};
}

#ifdef __CUDACC__
__device__ __forceinline__ Dyadic256 d256_warp_sum(Dyadic256 v)
{
    for (int offset = 16; offset > 0; offset >>= 1) {
        Dyadic256 o;
        o.w0 = __shfl_down_sync(0xffffffffu, v.w0, offset);
        o.w1 = __shfl_down_sync(0xffffffffu, v.w1, offset);
        o.w2 = __shfl_down_sync(0xffffffffu, v.w2, offset);
        o.w3 = __shfl_down_sync(0xffffffffu, v.w3, offset);
        v = d256_add(v, o);
    }
    return v;
}
#endif

} // namespace ecdlp_dyadic
