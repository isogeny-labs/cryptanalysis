// ecdlp_rr131.cuh - Dual host/device GF(2^131) Uncolored Riemann-Roch Evaluation-Matrix
// & Frobenius-Twisted Cauchy-Binet Moment Engine for ECC2K-130 (y^2 + xy = x^3 + 1).
//
// Implements Zhang's Stage-2 (L_q[1/3], zero (d+1)^(d+1) prefactor) uncolored
// single-table reduction and evaluation-matrix minor / moment geometry:
//   - uncolored.md (sections 1-5): mixed-radix uncolored point table A of size
//     N = sum_{i=0}^{d-1} (B_i - 1), shift isolation S_l (Lemma 1), binary-deletion
//     subset readout, and d x N Riemann-Roch evaluation matrix A_T of
//     L((d-1)[O] + [T]) satisfying det(A_{T,I}) = 0 <=> sum_{R in I} R = T
//     (with rank(A_{T,I}) = d - 1 on every hitting d-subset).
//   - elliptic-moments.md (sections 1-3): 3 row classes 1..x^{a0-1}, y..x^{a1-1}*y,
//     and h_T(R) = (y(R) + x(T) + y(T)) / (x(R) + x(T)) (with exact line-bundle
//     section evaluation at R = T and implicit tangent slope at R = -T).
//   - Characteristic-2 Frobenius-twisted Cauchy-Binet identity over F_{2^131}:
//       det(A_T * diag(w) * (A_T^{(2^k)})^T) = sum_{|I|=d} det(A_{T,I})^{1 + 2^k} prod_{i in I} w_i
//     for ALL k in {0, 1, ..., 130} (giving m = 2 at k = 0, m = 3 at k = 1,
//     m = 5 at k = 2, ..., m = 1 + 2^130 at k = 130) in O(d^2 N + d^3) field ops!
#pragma once

#include <stdint.h>
#include <stdio.h>
#include <string.h>

// Optimal packed131.h configuration for Blackwell sm_120 polynomial-basis
// carry-less arithmetic (all overridable via -D compiler flags).
#ifndef ECC_PACKED_CLMAD
#    if defined(__CUDACC__) &&                                                                     \
        (__CUDACC_VER_MAJOR__ > 13 || (__CUDACC_VER_MAJOR__ == 13 && __CUDACC_VER_MINOR__ >= 3))
#        define ECC_PACKED_CLMAD 1
#    else
#        define ECC_PACKED_CLMAD 0
#    endif
#endif
#ifndef ECC_PACKED_DIRECT_REDUCE
#    define ECC_PACKED_DIRECT_REDUCE 1
#endif
#ifndef ECC_PACKED_FROM_REDUCED
#    define ECC_PACKED_FROM_REDUCED 1
#endif
#ifndef ECC_PACKED_SINGLE_PRODUCT
#    define ECC_PACKED_SINGLE_PRODUCT 1
#endif
#ifndef ECC_PACKED_BY_VALUE
#    define ECC_PACKED_BY_VALUE 1
#endif
#ifndef ECC_PACKED_PERM_SIGMA
#    define ECC_PACKED_PERM_SIGMA 2
#endif
#ifndef ECC_PACKED_UNROLL_INV
#    define ECC_PACKED_UNROLL_INV 1
#endif
#ifndef ECC_PACKED_INLINE_POLY
#    define ECC_PACKED_INLINE_POLY 3
#endif
#ifndef ECC_PACKED_PAIR_ILP
#    define ECC_PACKED_PAIR_ILP 1
#endif
#ifndef ECC_PACKED_PAIR_CLMUL
#    define ECC_PACKED_PAIR_CLMUL 1
#endif
#ifndef ECC_PACKED_CLMUL_FLAT
#    define ECC_PACKED_CLMUL_FLAT 1
#endif
#ifndef ECC_PACKED_TOP_HOIST
#    define ECC_PACKED_TOP_HOIST 1
#endif
#ifndef ECC_PACKED_ALU_SQUARE
#    define ECC_PACKED_ALU_SQUARE 1
#endif

#include "packed131.h"

namespace ecdlp_rr131
{

using eccPacked131::P131;
using eccPacked131::PolynomialPair;

static constexpr int RR_MIN_D = 3;
static constexpr int RR_MAX_D = 12;

// ---- P131 helpers in packed131.h's polynomial basis ------------------------

ECC_HD P131 p131_zero() { return P131{{0u, 0u, 0u, 0u, 0u}}; }
ECC_HD P131 p131_one() { return P131{{1u, 0u, 0u, 0u, 0u}}; }

ECC_HD P131 p131_unit_bit(int b)
{
    P131 r = p131_zero();
    if (b >= 0 && b < 131) r.v[b >> 5] = (1u << (b & 31));
    return r;
}

ECC_HD bool p131_is_zero(const P131 &a)
{
    return (a.v[0] | a.v[1] | a.v[2] | a.v[3] | (a.v[4] & 7u)) == 0u;
}

ECC_HD bool p131_eq(const P131 &a, const P131 &b)
{
    return ((a.v[0] ^ b.v[0]) | (a.v[1] ^ b.v[1]) | (a.v[2] ^ b.v[2]) | (a.v[3] ^ b.v[3]) |
            ((a.v[4] ^ b.v[4]) & 7u)) == 0u;
}

// Branchless select: returns b if sel != 0, else a.
ECC_HD P131 p131_select(uint32_t sel, const P131 &a, const P131 &b)
{
    const uint32_t m = 0u - (sel & 1u);
    P131 r;
#pragma unroll
    for (int i = 0; i < 5; ++i) r.v[i] = a.v[i] ^ ((a.v[i] ^ b.v[i]) & m);
    return r;
}

ECC_HD P131 p131_mask(uint32_t bit, const P131 &a)
{
    const uint32_t m = 0u - (bit & 1u);
    P131 r;
#pragma unroll
    for (int i = 0; i < 5; ++i) r.v[i] = a.v[i] & m;
    return r;
}

ECC_HD P131 p131_add(const P131 &a, const P131 &b) { return eccPacked131::add131(a, b); }

ECC_HD P131 p131_mul(P131 a, P131 b) { return eccPacked131::mulPolynomial131(a, b); }

ECC_HD PolynomialPair p131_mul_pair(P131 a, P131 b, P131 c)
{
    return eccPacked131::mulPolynomialPair131(a, b, c);
}

ECC_HD P131 p131_sqr(P131 a) { return eccPacked131::squarePolynomial131(a); }

ECC_HD P131 p131_sqr_n(P131 a, int k)
{
#pragma unroll 1
    for (int i = 0; i < k; ++i) a = p131_sqr(a);
    return a;
}

// Lazy unreduced degree-260 carry-less product accumulation:
// Because reducePolynomial131 is F_2-linear over 261-bit polynomials,
// sum_t reducePolynomial131(product131(a_t, b_t)) == reducePolynomial131(XOR_t product131(a_t, b_t)).
ECC_HD void p131_product_xor_acc(const P131 &a, const P131 &b, uint32_t acc[9])
{
    uint32_t h[9];
    eccPacked131::product131(a, b, h);
#pragma unroll
    for (int i = 0; i < 9; ++i) acc[i] ^= h[i];
}

ECC_HD P131 p131_reduce_acc(const uint32_t acc[9])
{
    return eccPacked131::reducePolynomial131(acc);
}

// Polynomial-basis inversion:
//   - On device: packed131.h's fast ONB Itoh-Tsujii inv131 (8 ONB muls + __constant__ sigma).
//   - On host: pure polynomial-basis Itoh-Tsujii chain for 2^131 - 2.
static ECC_BIG P131 p131_inv(P131 a)
{
    if (p131_is_zero(a)) return p131_zero();
#ifdef __CUDA_ARCH__
    return eccPacked131::toPolynomial131(eccPacked131::inv131(eccPacked131::fromPolynomial131(a)));
#else
    P131 b2 = p131_mul(p131_sqr(a), a);
    P131 b4 = p131_mul(p131_sqr_n(b2, 2), b2);
    P131 b8 = p131_mul(p131_sqr_n(b4, 4), b4);
    P131 b16 = p131_mul(p131_sqr_n(b8, 8), b8);
    P131 b32 = p131_mul(p131_sqr_n(b16, 16), b16);
    P131 b64 = p131_mul(p131_sqr_n(b32, 32), b32);
    P131 b65 = p131_mul(p131_sqr(b64), a);
    P131 b130 = p131_mul(p131_sqr_n(b65, 65), b65);
    return p131_sqr(b130);
#endif
}

ECC_HD P131 p131_from_u64x3(uint64_t w0, uint64_t w1, uint64_t w2)
{
    return P131{{uint32_t(w0), uint32_t(w0 >> 32), uint32_t(w1), uint32_t(w1 >> 32),
                 uint32_t(w2) & 7u}};
}

ECC_HD void p131_to_u64x3(const P131 &a, uint64_t out[3])
{
    out[0] = uint64_t(a.v[0]) | (uint64_t(a.v[1]) << 32);
    out[1] = uint64_t(a.v[2]) | (uint64_t(a.v[3]) << 32);
    out[2] = uint64_t(a.v[4] & 7u);
}

// ---- Fast F_2-linear 4-bit Nibble Frobenius Lookup Table for x -> x^(2^k) --
//
// In F_{2^131}, Frobenius sigma^k(x) = x^(2^k) is an F_2-linear map on the
// 131 bits of P131.  Grouping 131 bits into 33 4-bit nibbles (10,560 bytes total,
// fitting easily in __shared__ memory) evaluates x^(2^k) for ANY k in [0, 130]
// in 33 P131 XORs and ZERO clmad multiplies!

struct FrobeniusLut131 {
    int k;
    P131 table[33][16];
};

inline void frob_lut_init_host(FrobeniusLut131 *lut, int k)
{
    int eff_k = k % 131;
    if (eff_k < 0) eff_k += 131;
    lut->k = eff_k;

    P131 basis_img[132];
    for (int b = 0; b < 131; ++b) {
        basis_img[b] = p131_sqr_n(p131_unit_bit(b), eff_k);
    }
    basis_img[131] = p131_zero();

    for (int nib = 0; nib < 33; ++nib) {
        const int base_bit = nib * 4;
        for (int mask = 0; mask < 16; ++mask) {
            P131 acc = p131_zero();
            for (int j = 0; j < 4; ++j) {
                if ((mask >> j) & 1) {
                    const int bit = base_bit + j;
                    if (bit < 131) acc = p131_add(acc, basis_img[bit]);
                }
            }
            lut->table[nib][mask] = acc;
        }
    }
}

ECC_HD P131 frob_lut_apply(const P131 table[33][16], const P131 &a)
{
    P131 acc = table[32][a.v[4] & 7u];
#pragma unroll
    for (int w = 0; w < 4; ++w) {
        const uint32_t word = a.v[w];
#pragma unroll
        for (int n = 0; n < 8; ++n) {
            acc = p131_add(acc, table[w * 8 + n][(word >> (n * 4)) & 0xFu]);
        }
    }
    return acc;
}

ECC_HD P131 p131_frob(const P131 &a, int k, const P131 lut[33][16] = nullptr)
{
    if (k <= 0) return a;
    if (k == 1) return p131_sqr(a);
    if (k == 2) return p131_sqr(p131_sqr(a));
    if (lut != nullptr) return frob_lut_apply(lut, a);
    return p131_sqr_n(a, k);
}

// Compute a^(1 + 2^k) = a * a^(2^k) in F_{2^131} (exact Cauchy-Binet twisted power).
ECC_HD P131 p131_pow_1_plus_2k(const P131 &a, int k, const P131 lut[33][16] = nullptr)
{
    if (k == 0) return p131_sqr(a);
    return p131_mul(a, p131_frob(a, k, lut));
}

// ---- Multi-precision 192-bit unsigned integer U131 -------------------------

struct U131 {
    uint64_t w[3]; // little-endian limbs (192-bit capacity)
};

ECC_HD U131 u131_zero() { return U131{{0ull, 0ull, 0ull}}; }
ECC_HD U131 u131_from_u64(uint64_t x) { return U131{{x, 0ull, 0ull}}; }

ECC_HD bool u131_is_zero(const U131 &a) { return (a.w[0] | a.w[1] | a.w[2]) == 0ull; }

ECC_HD int u131_cmp(const U131 &a, const U131 &b)
{
    for (int i = 2; i >= 0; --i) {
        if (a.w[i] < b.w[i]) return -1;
        if (a.w[i] > b.w[i]) return 1;
    }
    return 0;
}

ECC_HD int clz64_hd(uint64_t x)
{
#ifdef __CUDA_ARCH__
    return __clzll((long long)x);
#else
    return x ? __builtin_clzll(x) : 64;
#endif
}

ECC_HD int u131_bitlen(const U131 &a)
{
    if (a.w[2]) return 128 + (64 - clz64_hd(a.w[2]));
    if (a.w[1]) return 64 + (64 - clz64_hd(a.w[1]));
    if (a.w[0]) return 64 - clz64_hd(a.w[0]);
    return 0;
}

ECC_HD uint32_t u131_get_bit(const U131 &a, int bit)
{
    if (bit < 0 || bit >= 192) return 0u;
    return uint32_t((a.w[bit >> 6] >> (bit & 63)) & 1ull);
}

ECC_HD U131 u131_add(const U131 &a, const U131 &b)
{
    U131 r;
    uint64_t carry = 0;
#pragma unroll
    for (int i = 0; i < 3; ++i) {
        uint64_t s = a.w[i] + b.w[i];
        uint64_t c1 = (s < a.w[i]) ? 1ull : 0ull;
        uint64_t s2 = s + carry;
        uint64_t c2 = (s2 < s) ? 1ull : 0ull;
        r.w[i] = s2;
        carry = c1 + c2;
    }
    return r;
}

ECC_HD U131 u131_add_u64(const U131 &a, uint64_t b) { return u131_add(a, u131_from_u64(b)); }

ECC_HD U131 u131_sub(const U131 &a, const U131 &b)
{
    U131 r;
    uint64_t borrow = 0;
#pragma unroll
    for (int i = 0; i < 3; ++i) {
        uint64_t d = a.w[i] - b.w[i];
        uint64_t b1 = (a.w[i] < b.w[i]) ? 1ull : 0ull;
        uint64_t d2 = d - borrow;
        uint64_t b2 = (d < borrow) ? 1ull : 0ull;
        r.w[i] = d2;
        borrow = b1 + b2;
    }
    return r;
}

ECC_HD uint64_t umul64_hi_hd(uint64_t a, uint64_t b)
{
#ifdef __CUDA_ARCH__
    return __umul64hi(a, b);
#else
    return uint64_t(((__uint128_t)a * (__uint128_t)b) >> 64);
#endif
}

ECC_HD U131 u131_mul_u64(const U131 &a, uint64_t m)
{
    U131 r = u131_zero();
    uint64_t carry = 0;
#pragma unroll
    for (int i = 0; i < 3; ++i) {
        uint64_t lo = a.w[i] * m;
        uint64_t hi = umul64_hi_hd(a.w[i], m);
        uint64_t s = lo + carry;
        uint64_t c = (s < lo) ? 1ull : 0ull;
        r.w[i] = s;
        carry = hi + c;
    }
    return r;
}

// Field exponentiation base^exp in packed_poly (avoids multiplying by compile-time constant 1).
static ECC_BIG P131 p131_pow_u131(P131 base, const U131 &exp)
{
    const int bits = u131_bitlen(exp);
    if (bits == 0) return p131_one();
    if (p131_is_zero(base)) return p131_zero();
    P131 acc = base; // top bit bits-1 is guaranteed to be 1
    for (int b = bits - 2; b >= 0; --b) {
        acc = p131_sqr(acc);
        if (u131_get_bit(exp, b)) acc = p131_mul(acc, base);
    }
    return acc;
}

// ---- Exact ECC2K-130 Curve Arithmetic: y^2 + x*y = x^3 + 1 over GF(2^131) --

struct RRPoint {
    P131 x, y;
    int inf;
};

ECC_HD RRPoint rr_pt_inf() { return RRPoint{p131_zero(), p131_zero(), 1}; }

ECC_HD bool rr_pt_eq(const RRPoint &a, const RRPoint &b)
{
    if (a.inf || b.inf) return a.inf && b.inf;
    return p131_eq(a.x, b.x) && p131_eq(a.y, b.y);
}

ECC_HD bool rr_pt_on_curve(const RRPoint &p)
{
    if (p.inf) return true;
    // y^2 + x*y == x^3 + 1
    const P131 lhs = p131_add(p131_sqr(p.y), p131_mul(p.x, p.y));
    const P131 x2 = p131_sqr(p.x);
    const P131 rhs = p131_add(p131_mul(x2, p.x), p131_one());
    return p131_eq(lhs, rhs);
}

// Characteristic-2 negation on y^2 + x*y = x^3 + 1: -(x, y) = (x, x + y).
ECC_HD RRPoint rr_pt_neg(const RRPoint &p)
{
    if (p.inf) return p;
    return RRPoint{p.x, p131_add(p.x, p.y), 0};
}

// Point doubling on y^2 + x*y = x^3 + 1 (a2 = 0, a6 = 1):
//   If x == 0 (the 2-torsion point (0, 1)), [2]P = O.
//   Else lam = x + y/x, x3 = lam^2 + lam, y3 = x^2 + lam*x3 + x3.
ECC_HD RRPoint rr_pt_dbl(const RRPoint &p)
{
    if (p.inf || p131_is_zero(p.x)) return rr_pt_inf();
    const P131 xinv = p131_inv(p.x);
    const P131 lam = p131_add(p.x, p131_mul(p.y, xinv));
    const P131 x3 = p131_add(p131_sqr(lam), lam);
    const P131 y3 = p131_add(p131_sqr(p.x), p131_add(p131_mul(lam, x3), x3));
    return RRPoint{x3, y3, 0};
}

// Affine point addition on y^2 + x*y = x^3 + 1.
ECC_HD RRPoint rr_pt_add(const RRPoint &p, const RRPoint &q)
{
    if (p.inf) return q;
    if (q.inf) return p;
    const P131 dx = p131_add(p.x, q.x);
    if (p131_is_zero(dx)) {
        if (p131_eq(p.y, q.y)) return rr_pt_dbl(p);
        return rr_pt_inf();
    }
    const P131 dy = p131_add(p.y, q.y);
    const P131 lam = p131_mul(dy, p131_inv(dx));
    const P131 x3 = p131_add(p131_add(p131_sqr(lam), lam), dx);
    const P131 y3 = p131_add(p131_mul(lam, p131_add(p.x, x3)), p131_add(x3, p.y));
    return RRPoint{x3, y3, 0};
}

// Scalar multiplication [k]P for 192-bit unsigned k.
ECC_HD RRPoint rr_pt_mul(const RRPoint &p, const U131 &k)
{
    if (p.inf) return rr_pt_inf();
    const int bits = u131_bitlen(k);
    if (bits == 0) return rr_pt_inf();
    RRPoint acc = p; // bit (bits - 1) is 1
    for (int b = bits - 2; b >= 0; --b) {
        acc = rr_pt_dbl(acc);
        if (u131_get_bit(k, b)) acc = rr_pt_add(acc, p);
    }
    return acc;
}

ECC_HD RRPoint rr_pt_mul_u64(const RRPoint &p, uint64_t k)
{
    return rr_pt_mul(p, u131_from_u64(k));
}

// Shifted target T_{l, tau} = Q + [S_l - tau * A]P (uncolored.md eq. (4)),
// valid for arbitrary U131 S_l and A with zero signed overflow.
ECC_HD RRPoint rr_shifted_target(const RRPoint &Q, const RRPoint &P, const U131 &S_l, uint64_t tau,
                                 const U131 &A)
{
    const U131 tauA = u131_mul_u64(A, tau);
    RRPoint shift_pt;
    if (u131_cmp(S_l, tauA) >= 0) {
        shift_pt = rr_pt_mul(P, u131_sub(S_l, tauA));
    } else {
        shift_pt = rr_pt_neg(rr_pt_mul(P, u131_sub(tauA, S_l)));
    }
    return rr_pt_add(Q, shift_pt);
}

// ---- Exact ECC2K-130 Certicom Constants ------------------------------------

// Prime subgroup order ell = 680564733841876926932320129493409985129
// = 2^129 + 0x4d4fdd5703a3f269 (#E(F_{2^131}) = 4 * ell).
ECC_HD U131 ecc2k130_ell() { return U131{{0x4d4fdd5703a3f269ull, 0x0ull, 0x2ull}}; }

ECC_HD RRPoint ecc2k130_challenge_G_poly()
{
    const P131 gx_onb = p131_from_u64x3(0x83e0790d2530939full, 0xcdd9d226e6977edbull, 0x5ull);
    const P131 gy_onb = p131_from_u64x3(0x415d9bb8bbf0d331ull, 0x4fd41d580ce1af22ull, 0x7ull);
    return RRPoint{eccPacked131::toPolynomial131(gx_onb), eccPacked131::toPolynomial131(gy_onb), 0};
}

ECC_HD RRPoint ecc2k130_challenge_Q_poly()
{
    const P131 qx_onb = p131_from_u64x3(0x1df1f53c9de44e94ull, 0x441132bb7aa42480ull, 0x1ull);
    const P131 qy_onb = p131_from_u64x3(0x18ca143c048e8bf0ull, 0x4055f79a09e58061ull, 0x0ull);
    return RRPoint{eccPacked131::toPolynomial131(qx_onb), eccPacked131::toPolynomial131(qy_onb), 0};
}

// ---- Riemann-Roch Basis Specification of L((d-1)[O] + [T]) -----------------
//
// Matches uncolored.md section 5 & elliptic-moments.md section 2:
//   - If T == O: h = d, a0 = floor(d/2) + 1, a1 = d - a0, a2 = 0.
//     Rows: [1, x, ..., x^{a0-1}], [y, x*y, ..., x^{a1-1}*y].
//   - If T == (x_T, y_T) != O: h = d - 1, a0 = floor((d-1)/2) + 1, a1 = (d-1) - a0, a2 = 1.
//     Rows: [1, x, ..., x^{a0-1}], [y, x*y, ..., x^{a1-1}*y], [h_T(R)],
//     where for R = (x_R, y_R):
//       * Generic x_R != x_T:
//           h_T(R) = (y_R - y(-T)) / (x_R - x_T) = (y_R + x_T + y_T) / (x_R + x_T).
//       * R == -T != T (x_R == x_T != 0, y_R != y_T):
//           h_T(-T) = tangent slope at -T = (x_R^2 + y_R) / x_R.
//       * R == T (x_R == x_T, y_R == y_T):
//           Line-bundle fiber evaluation (multiplying by local uniformizer at T):
//           all class-0 and class-1 sections vanish (0), and h_T|_T = x_T (when x_T != 0)
//           or x_T^2 + y_T = 1 (when T = (0, 1) is the 2-torsion point).

struct RRRowSpec {
    int d;
    int a0;
    int a1;
    int a2;
    int t_inf;
    P131 xt;
    P131 yt;
    P131 y_negt; // x_T + y_T = y(-T)
    P131 z_t;    // fiber section value of h_T at R = T
};

ECC_HD RRRowSpec rr_make_row_spec(int d, const RRPoint &T)
{
    RRRowSpec s;
    s.d = d;
    s.t_inf = T.inf ? 1 : 0;
    if (T.inf) {
        const int h = d;
        s.a0 = (h / 2) + 1;
        s.a1 = h - s.a0;
        s.a2 = 0;
        s.xt = p131_zero();
        s.yt = p131_zero();
        s.y_negt = p131_zero();
        s.z_t = p131_zero();
    } else {
        const int h = d - 1;
        s.a0 = (h / 2) + 1;
        s.a1 = h - s.a0;
        s.a2 = 1;
        s.xt = T.x;
        s.yt = T.y;
        s.y_negt = p131_add(T.x, T.y);
        s.z_t = p131_is_zero(T.x) ? p131_add(p131_sqr(T.x), T.y) : T.x;
    }
    return s;
}

// Prepare safe numerator and nonzero denominator for batched Montgomery inversion.
ECC_HD void rr_prepare_col_num_den(const RRRowSpec &spec, const P131 &rx, const P131 &ry,
                                   P131 *out_num, P131 *out_den, uint32_t *out_is_T)
{
    if (spec.t_inf) {
        *out_num = p131_zero();
        *out_den = p131_one();
        *out_is_T = 0u;
        return;
    }
    const P131 dx = p131_add(rx, spec.xt);
    if (!p131_is_zero(dx)) {
        *out_num = p131_add(ry, spec.y_negt);
        *out_den = dx;
        *out_is_T = 0u;
    } else if (p131_eq(ry, spec.yt)) {
        // R == T: fiber section evaluation.
        *out_num = spec.z_t;
        *out_den = p131_one();
        *out_is_T = 1u;
    } else {
        // R == -T != T (so rx == xt != 0): implicit tangent slope (rx^2 + ry) / rx.
        *out_num = p131_add(p131_sqr(rx), ry);
        *out_den = rx;
        *out_is_T = 0u;
    }
}

// Fill all d rows of A_T(:, col) given inv_den = den^{-1}.
// Uses p131_sqr for even powers x^{2k} and p131_mul / p131_mul_pair for odd powers & x^j*y.
ECC_HD void rr_fill_column_from_inv(const RRRowSpec &spec, const P131 &rx, const P131 &ry,
                                    const P131 &num, const P131 &inv_den, uint32_t is_T,
                                    P131 col_out[RR_MAX_D])
{
    if (is_T) {
        for (int r = 0; r < spec.a0 + spec.a1; ++r) col_out[r] = p131_zero();
        if (spec.a2) col_out[spec.a0 + spec.a1] = num; // den == 1 so inv_den == 1
        return;
    }

    // Class 0: 1, x, x^2, ..., x^{a0-1} (a0 <= 7 for d <= 12).
    P131 xp[7];
    xp[0] = p131_one();
    if (spec.a0 > 1) xp[1] = rx;
    if (spec.a0 > 2) xp[2] = p131_sqr(rx);
    if (spec.a0 > 3) xp[3] = p131_mul(xp[2], rx);
    if (spec.a0 > 4) xp[4] = p131_sqr(xp[2]);
    if (spec.a0 > 5) xp[5] = p131_mul(xp[4], rx);
    if (spec.a0 > 6) xp[6] = p131_sqr(xp[3]);

    for (int j = 0; j < spec.a0; ++j) col_out[j] = xp[j];

    // Class 1: y, x*y, ..., x^{a1-1}*y (a1 <= 6 for d <= 12; a1 <= a0 always).
    const int base1 = spec.a0;
    if (spec.a1 > 0) col_out[base1] = ry;
    int j = 1;
    for (; j + 1 < spec.a1; j += 2) {
        const PolynomialPair yp = p131_mul_pair(ry, xp[j], xp[j + 1]);
        col_out[base1 + j] = yp.first;
        col_out[base1 + j + 1] = yp.second;
    }
    if (j < spec.a1) {
        col_out[base1 + j] = p131_mul(ry, xp[j]);
    }

    // Class 2: h_T(R) = num * inv_den.
    if (spec.a2) {
        col_out[spec.a0 + spec.a1] = p131_mul(num, inv_den);
    }
}

// Host/single-point convenience evaluation of one column of A_T.
ECC_HD void rr_eval_column_single(const RRRowSpec &spec, const RRPoint &R, P131 col_out[RR_MAX_D])
{
    P131 num, den;
    uint32_t is_T = 0u;
    rr_prepare_col_num_den(spec, R.x, R.y, &num, &den, &is_T);
    const P131 inv_den = (spec.t_inf || is_T) ? p131_one() : p131_inv(den);
    rr_fill_column_from_inv(spec, R.x, R.y, num, inv_den, is_T, col_out);
}

// ---- Mixed-Radix Uncolored Point Table Parameters (uncolored.md section 1) -

struct RRUncoloredTableDesc {
    int d;
    uint32_t B[RR_MAX_D];            // mixed-radix bases B_0, ..., B_{d-1} >= 2
    uint32_t block_offset[RR_MAX_D]; // start column in A for digit i
    uint32_t N;                      // total columns sum_{i=0}^{d-1} (B_i - 1)
    U131 D[RR_MAX_D];                // D_0 = 1, D_i = prod_{j < i} B_j
    U131 A;                          // D_d = prod_{i=0}^{d-1} B_i
    U131 sum_D;                      // sum_{i=0}^{d-1} D_i
    uint32_t H;                      // d*(2*d + 9) + 1
    RRPoint P_base[RR_MAX_D];        // P_i = [D_i]G
};

inline bool rr_init_uncolored_desc(RRUncoloredTableDesc *desc, int d, const uint32_t *bases,
                                   const RRPoint &G)
{
    if (d < RR_MIN_D || d > RR_MAX_D) return false;
    desc->d = d;
    U131 cur = u131_from_u64(1ull);
    U131 sum_d = u131_zero();
    uint32_t off = 0u;
    for (int i = 0; i < d; ++i) {
        if (bases[i] < 2u) return false;
        desc->B[i] = bases[i];
        desc->block_offset[i] = off;
        off += (bases[i] - 1u);
        desc->D[i] = cur;
        sum_d = u131_add(sum_d, cur);
        desc->P_base[i] = rr_pt_mul(G, cur);
        cur = u131_mul_u64(cur, uint64_t(bases[i]));
    }
    for (int i = d; i < RR_MAX_D; ++i) {
        desc->B[i] = 0u;
        desc->block_offset[i] = off;
        desc->D[i] = u131_zero();
        desc->P_base[i] = rr_pt_inf();
    }
    desc->N = off;
    desc->A = cur;
    desc->sum_D = sum_d;
    desc->H = uint32_t(d * (2 * d + 9) + 1);
    return true;
}

// Standard uncolored.md section 1 shift S_l = (d + 2) * l * sum_{i=0}^{d-1} D_i (0 <= l < H).
ECC_HD U131 rr_shift_S_l(const RRUncoloredTableDesc &desc, uint32_t l)
{
    const uint64_t c_l = uint64_t(desc.d + 2) * uint64_t(l);
    return u131_mul_u64(desc.sum_D, c_l);
}

// Compact shift S_c = c * sum_{i=0}^{d-1} D_i (0 <= c < B_min) for regimes where r > (d+4)*A
// (e.g. ECC2K-130 with small B_i = 20, where wrap-around k = 0 is unique and pigeonhole
// 4 + 5*(d-1) = 19 < 20 guarantees at least one shift c in [0, 20) isolates a unique solution!).
ECC_HD U131 rr_shift_compact(const RRUncoloredTableDesc &desc, uint32_t c)
{
    return u131_mul_u64(desc.sum_D, uint64_t(c));
}

// Recover exact scalar label b * D_i of column col in [0, N).
ECC_HD U131 rr_column_scalar(const RRUncoloredTableDesc &desc, uint32_t col)
{
    for (int i = 0; i < desc.d; ++i) {
        const uint32_t start = desc.block_offset[i];
        const uint32_t len = desc.B[i] - 1u;
        if (col >= start && col < start + len) {
            const uint32_t b = (col - start) + 1u;
            return u131_mul_u64(desc.D[i], uint64_t(b));
        }
    }
    return u131_zero();
}

// ---- Fast d x d Determinant & Rank over GF(2^131) (dual host/device) -------

// Exact branchless 3x3 Laplace determinant in char 2 (9 muls, 0 inversions).
ECC_HD P131 det_3x3_p131(const P131 *m)
{
    // m[r * 3 + c]
    const P131 c12_0 = p131_add(p131_mul(m[4], m[8]), p131_mul(m[5], m[7]));
    const P131 c12_1 = p131_add(p131_mul(m[3], m[8]), p131_mul(m[5], m[6]));
    const P131 c12_2 = p131_add(p131_mul(m[3], m[7]), p131_mul(m[4], m[6]));
    return p131_add(p131_add(p131_mul(m[0], c12_0), p131_mul(m[1], c12_1)), p131_mul(m[2], c12_2));
}

// Exact branchless 4x4 2x2-Laplace determinant in char 2 (30 muls via paired Karatsuba, 0 invs!).
ECC_HD P131 det_4x4_p131(const P131 *m)
{
    // Rows 0 & 1: m[0..3], m[4..7].
    const PolynomialPair r0_12 = p131_mul_pair(m[0], m[5], m[6]); // m00*m11, m00*m12
    const PolynomialPair r1_23 = p131_mul_pair(m[1], m[6], m[7]); // m01*m12, m01*m13
    const PolynomialPair m10_12 = p131_mul_pair(m[4], m[1], m[2]); // m10*m01, m10*m02
    const PolynomialPair m13_02 = p131_mul_pair(m[7], m[0], m[2]); // m13*m00, m13*m02
    const PolynomialPair m03_01 = p131_mul_pair(m[3], m[4], m[5]); // m03*m10, m03*m11
    const P131 m02_m11 = p131_mul(m[2], m[5]);
    const P131 m03_m12 = p131_mul(m[3], m[6]);

    const P131 p01 = p131_add(r0_12.first, m10_12.first);
    const P131 p02 = p131_add(r0_12.second, m10_12.second);
    const P131 p03 = p131_add(m13_02.first, m03_01.first);
    const P131 p12 = p131_add(r1_23.first, m02_m11);
    const P131 p13 = p131_add(r1_23.second, m03_01.second);
    const P131 p23 = p131_add(m13_02.second, m03_m12);

    // Rows 2 & 3: m[8..11], m[12..15].
    const PolynomialPair s0_12 = p131_mul_pair(m[8], m[13], m[14]);  // m20*m31, m20*m32
    const PolynomialPair s1_23 = p131_mul_pair(m[9], m[14], m[15]);  // m21*m32, m21*m33
    const PolynomialPair m30_12 = p131_mul_pair(m[12], m[9], m[10]); // m30*m21, m30*m22
    const PolynomialPair m33_02 = p131_mul_pair(m[15], m[8], m[10]); // m33*m20, m33*m22
    const PolynomialPair m23_01 = p131_mul_pair(m[11], m[12], m[13]); // m23*m30, m23*m31
    const P131 m22_m31 = p131_mul(m[10], m[13]);
    const P131 m23_m32 = p131_mul(m[11], m[14]);

    const P131 q01 = p131_add(s0_12.first, m30_12.first);
    const P131 q02 = p131_add(s0_12.second, m30_12.second);
    const P131 q03 = p131_add(m33_02.first, m23_01.first);
    const P131 q12 = p131_add(s1_23.first, m22_m31);
    const P131 q13 = p131_add(s1_23.second, m23_01.second);
    const P131 q23 = p131_add(m33_02.second, m23_m32);

    P131 det = p131_add(p131_mul(p01, q23), p131_mul(p02, q13));
    det = p131_add(det, p131_add(p131_mul(p03, q12), p131_mul(p12, q03)));
    det = p131_add(det, p131_add(p131_mul(p13, q02), p131_mul(p23, q01)));
    return det;
}

// Exact Gaussian elimination over GF(2^131) returning BOTH det(M) and rank(M) for d in [1, 12].
// Row swaps carry no sign in characteristic 2 (-1 == +1).
static ECC_BIG P131 gauss_det_and_rank_p131(const P131 *m_in, int d, int *out_rank)
{
    P131 M[RR_MAX_D][RR_MAX_D];
    for (int r = 0; r < d; ++r) {
        for (int c = 0; c < d; ++c) M[r][c] = m_in[r * d + c];
    }

    int rank = 0;
    P131 det = p131_one();
    bool det_started = false;

    for (int col = 0; col < d; ++col) {
        int piv = -1;
        for (int r = rank; r < d; ++r) {
            if (!p131_is_zero(M[r][col])) {
                piv = r;
                break;
            }
        }
        if (piv < 0) continue; // singular column; continue to find exact rank!

        if (piv != rank) {
            for (int c = col; c < d; ++c) {
                P131 tmp = M[rank][c];
                M[rank][c] = M[piv][c];
                M[piv][c] = tmp;
            }
        }

        const P131 pval = M[rank][col];
        if (!det_started) {
            det = pval;
            det_started = true;
        } else {
            det = p131_mul(det, pval);
        }

        if (rank + 1 < d && col + 1 < d) {
            const P131 pinv = p131_inv(pval);
            for (int r = rank + 1; r < d; ++r) {
                if (p131_is_zero(M[r][col])) continue;
                const P131 fac = p131_mul(M[r][col], pinv);
                for (int c = col + 1; c < d; ++c) {
                    M[r][c] = p131_add(M[r][c], p131_mul(fac, M[rank][c]));
                }
            }
        }
        ++rank;
    }

    if (out_rank) *out_rank = rank;
    return (rank == d) ? det : p131_zero();
}

// Fast d x d determinant over GF(2^131):
//   - d == 3: branchless 9-mul Laplace expansion (0 inversions)
//   - d == 4: branchless 30-mul 2x2-Laplace expansion (0 inversions)
//   - d in [5, 12]: early-exit Gaussian elimination (returns 0 immediately on singular pivot)
static ECC_BIG P131 det_dxd_p131(const P131 *m_in, int d)
{
    if (d == 3) return det_3x3_p131(m_in);
    if (d == 4) return det_4x4_p131(m_in);
    if (d == 1) return m_in[0];
    if (d == 2) return p131_add(p131_mul(m_in[0], m_in[3]), p131_mul(m_in[1], m_in[2]));

    P131 M[RR_MAX_D][RR_MAX_D];
    for (int r = 0; r < d; ++r) {
        for (int c = 0; c < d; ++c) M[r][c] = m_in[r * d + c];
    }

    P131 det = p131_zero();
    for (int i = 0; i < d; ++i) {
        int piv = i;
        while (piv < d && p131_is_zero(M[piv][i])) ++piv;
        if (piv == d) return p131_zero();
        if (piv != i) {
            for (int c = i; c < d; ++c) {
                P131 tmp = M[i][c];
                M[i][c] = M[piv][c];
                M[piv][c] = tmp;
            }
        }
        const P131 pval = M[i][i];
        det = (i == 0) ? pval : p131_mul(det, pval);
        if (i + 1 < d) {
            const P131 pinv = p131_inv(pval);
            for (int r = i + 1; r < d; ++r) {
                if (p131_is_zero(M[r][i])) continue;
                const P131 fac = p131_mul(M[r][i], pinv);
                for (int c = i + 1; c < d; ++c) {
                    M[r][c] = p131_add(M[r][c], p131_mul(fac, M[i][c]));
                }
            }
        }
    }
    return det;
}

// ---- Host-side Certicom Public Polynomial Basis Isomorphism Bridge ---------
//
// Maps between Certicom's public polynomial basis F_2[t]/(t^131+t^13+t^2+t+1)
// and packed131.h's polynomial basis via PUBLIC_POLYNOMIAL_ROOT_ONB.

struct CerticomBasisBridge {
    P131 cert_to_poly_cols[131];
    P131 poly_to_cert_cols[131];

    static P131 parse_hex_p131(const char *hex)
    {
        uint64_t w[3] = {0, 0, 0};
        for (const char *p = hex; *p; ++p) {
            if (*p == ' ' || *p == '_' || *p == '\n') continue;
            if (*p == '0' && (p[1] == 'x' || p[1] == 'X')) {
                ++p;
                continue;
            }
            uint32_t nib = 0;
            if (*p >= '0' && *p <= '9') nib = uint32_t(*p - '0');
            else if (*p >= 'a' && *p <= 'f') nib = uint32_t(*p - 'a' + 10);
            else if (*p >= 'A' && *p <= 'F') nib = uint32_t(*p - 'A' + 10);
            else continue;
            w[2] = ((w[2] << 4) | (w[1] >> 60)) & 7ull;
            w[1] = (w[1] << 4) | (w[0] >> 60);
            w[0] = (w[0] << 4) | nib;
        }
        return p131_from_u64x3(w[0], w[1], w[2]);
    }

    static void format_hex_p131(const P131 &a, char out[36])
    {
        uint64_t w[3];
        p131_to_u64x3(a, w);
        snprintf(out, 36, "%02llx%016llx%016llx", (unsigned long long)(w[2] & 7ull),
                 (unsigned long long)w[1], (unsigned long long)w[0]);
    }

    static inline uint32_t get_bit_p131(const P131 &a, int bit)
    {
        return (a.v[bit >> 5] >> (bit & 31)) & 1u;
    }

    static inline void xor_bit_p131(P131 &a, int bit) { a.v[bit >> 5] ^= (1u << (bit & 31)); }

    bool init()
    {
        P131 root_onb = parse_hex_p131("55bced9c666b0fe76e49ce3445ba9eee7");
        P131 t = eccPacked131::toPolynomial131(root_onb);

        cert_to_poly_cols[0] = p131_one();
        P131 pw = t;
        for (int k = 1; k < 131; ++k) {
            cert_to_poly_cols[k] = pw;
            pw = p131_mul(pw, t);
        }
        // Verify t^131 + t^13 + t^2 + t + 1 == 0.
        P131 check = p131_add(pw, cert_to_poly_cols[13]);
        check = p131_add(check, cert_to_poly_cols[2]);
        check = p131_add(check, cert_to_poly_cols[1]);
        check = p131_add(check, cert_to_poly_cols[0]);
        if (!p131_is_zero(check)) return false;

        P131 A[131], I[131];
        for (int r = 0; r < 131; ++r) {
            A[r] = p131_zero();
            I[r] = p131_zero();
            xor_bit_p131(I[r], r);
            for (int c = 0; c < 131; ++c) {
                if (get_bit_p131(cert_to_poly_cols[c], r)) xor_bit_p131(A[r], c);
            }
        }
        for (int col = 0; col < 131; ++col) {
            int piv = -1;
            for (int r = col; r < 131; ++r) {
                if (get_bit_p131(A[r], col)) {
                    piv = r;
                    break;
                }
            }
            if (piv < 0) return false;
            if (piv != col) {
                P131 ta = A[col];
                A[col] = A[piv];
                A[piv] = ta;
                P131 ti = I[col];
                I[col] = I[piv];
                I[piv] = ti;
            }
            for (int r = 0; r < 131; ++r) {
                if (r != col && get_bit_p131(A[r], col)) {
                    A[r] = p131_add(A[r], A[col]);
                    I[r] = p131_add(I[r], I[col]);
                }
            }
        }
        for (int c = 0; c < 131; ++c) {
            poly_to_cert_cols[c] = p131_zero();
            for (int r = 0; r < 131; ++r) {
                if (get_bit_p131(I[r], c)) xor_bit_p131(poly_to_cert_cols[c], r);
            }
        }
        return true;
    }

    P131 cert_to_poly(const P131 &cert) const
    {
        P131 acc = p131_zero();
        for (int k = 0; k < 131; ++k) {
            if (get_bit_p131(cert, k)) acc = p131_add(acc, cert_to_poly_cols[k]);
        }
        return acc;
    }

    P131 poly_to_cert(const P131 &poly) const
    {
        P131 acc = p131_zero();
        for (int k = 0; k < 131; ++k) {
            if (get_bit_p131(poly, k)) acc = p131_add(acc, poly_to_cert_cols[k]);
        }
        return acc;
    }
};

} // namespace ecdlp_rr131
