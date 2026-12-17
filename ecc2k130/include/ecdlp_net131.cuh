// ecdlp_net131.cuh - Dual host/device GF(2^131) rank-2 elliptic net & Omega
// indicator for ECC2K-130 (y^2 + x*y = x^3 + 1 over F_{2^131}).
//
// Reuses the Blackwell (sm_120, clmad) packed GF(2^131) polynomial-basis
// arithmetic from packed131.h.  Because E : y^2 + xy = x^3 + 1 is defined
// over F_2, every elliptic-net value W_{(a,b)} and Omega((i,-1)) commutes
// with the unique field isomorphism phi : F_{2^131}^{Certicom} -> F_{2^131}^{packed_poly}
// taking the public generator root t (t^131 + t^13 + t^2 + t + 1 = 0) to
// toPolynomial131(PUBLIC_POLYNOMIAL_ROOT_ONB).
//
// Algorithms (all iterative, zero recursion, zero HashMap, fixed register footprint):
//   1. net131_eval_ray: branchless 11-element Stange rank-2 DoubleAndAdd ladder
//      evaluating (W_{(i-1,-1)}, W_{(i,-1)}, W_{(i+1,-1)}) in O(log i) steps
//      with 34 field muls + 7 field sqrs + 0 inversions per bit.
//   2. net131_eval_2d: general 2x8 iterative 2D DoubleAndAdd for arbitrary
//      signed 320-bit index vectors (A, B) (used for W_{(M*i+2, -M)} inside
//      Omega((i,-1)) and for cross-checking).
//   3. net131_omega: exact Zhang indicator Omega((i,-1)) = C_{M,v} W_{Mv+2e1}.
//   4. Batched linear range stepping (in ecdlp_net131.cu): Montgomery-batched
//      recurrence advancing m -> m+1 at ~12 muls + 1 sqr + (1/B) inv per index.
#pragma once

#include <stdint.h>
#include <stdio.h>
#include <string.h>

// Optimal packed131.h configuration for Blackwell sm_120 polynomial-basis
// elliptic-net arithmetic (all overridable via -D compiler flags).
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
#    define ECC_PACKED_INLINE_POLY 0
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

namespace ecdlp_net131
{

using eccPacked131::P131;
using eccPacked131::PolynomialPair;

// ---- P131 helpers in packed131.h's polynomial basis ------------------------

ECC_HD P131 p131_zero() { return P131{{0u, 0u, 0u, 0u, 0u}}; }
ECC_HD P131 p131_one() { return P131{{1u, 0u, 0u, 0u, 0u}}; }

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

// Polynomial-basis inversion:
//   - On device (__CUDA_ARCH__): uses packed131.h's fast ONB Itoh-Tsujii inv131
//     (which uses sigmaInvNetwork131 in __constant__ memory + 8 muls).
//   - On host: pure polynomial-basis Itoh-Tsujii (avoids __constant__ reads
//     when compiled under nvcc as host code).
static ECC_BIG P131 p131_inv(P131 a)
{
    if (p131_is_zero(a)) return p131_zero();
#ifdef __CUDA_ARCH__
    return eccPacked131::toPolynomial131(eccPacked131::inv131(eccPacked131::fromPolynomial131(a)));
#else
    // Itoh-Tsujii for 2^131 - 2 = 2 * (2^130 - 1):
    // beta_1 = a, beta_2 = a^(2^2-1), ..., beta_64, beta_65, beta_130, sqr.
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

// ---- Call-free field operations for the range stepper's hot loop ------------
//
// With ECC_PACKED_INLINE_POLY = 0 (how the Makefile builds this file)
// mulPolynomial131, mulPolynomialPair131, mul131, sigmaInvNetwork131 and p131_inv
// all have `__noinline__` linkage.  A device ABI call preserves no caller
// registers, so every value that must survive a call inside a loop lives in
// local memory for the whole loop; that is what kept the stepper's per-sequence
// state there.  The stepper's hot loop uses the force-inlined copies below
// instead.  Each is the body of its ECC_BIG original built from the same ECC_HD
// primitives (product131, product131Pair, reducePolynomial131, toPolynomial131,
// fromPolynomialProduct131, sqr131 and the sigmaInvNetwork131Masks table), so
// every result is bit-identical; --verify compares them with the originals on
// the device (net131_hot_ops_check_kernel).

// mulPolynomial131, force-inlined.
ECC_HD P131 p131_mul_hot(P131 a, P131 b)
{
#if ECC_PACKED_GENERATED_PRODUCT && !ECC_PACKED_CLMAD
    return eccPacked131::generatedProduct131(a, b);
#else
    uint32_t h[9];
    eccPacked131::product131(a, b, h);
    return eccPacked131::reducePolynomial131(h);
#endif
}

// mulPolynomialPair131 (a*b, a*c), force-inlined.
ECC_HD PolynomialPair p131_mul_pair_hot(P131 a, P131 b, P131 c)
{
#if ECC_PACKED_GENERATED_PRODUCT && !ECC_PACKED_CLMAD
    P131 first = eccPacked131::generatedProduct131(a, b);
    return PolynomialPair{first, eccPacked131::generatedProduct131(a, c)};
#elif ECC_PACKED_PAIR_CLMUL
    uint32_t hb[9], hc[9];
    eccPacked131::product131Pair(a, b, c, hb, hc);
    return PolynomialPair{eccPacked131::reducePolynomial131(hb),
                         eccPacked131::reducePolynomial131(hc)};
#elif ECC_PACKED_PAIR_ILP
    uint32_t hb[9], hc[9];
    eccPacked131::product131(a, b, hb);
    eccPacked131::product131(a, c, hc);
    return PolynomialPair{eccPacked131::reducePolynomial131(hb),
                         eccPacked131::reducePolynomial131(hc)};
#else
    uint32_t h[9];
    eccPacked131::product131(a, b, h);
    P131 first = eccPacked131::reducePolynomial131(h);
    eccPacked131::product131(a, c, h);
    return PolynomialPair{first, eccPacked131::reducePolynomial131(h)};
#endif
}

// mul131 (product that stays in the normal basis), force-inlined.  With
// ECC_PACKED_SINGLE_PRODUCT = 1 (set above) this is mul131's own body.
ECC_HD P131 p131_mul_onb_hot(P131 a, P131 b)
{
#if ECC_PACKED_SINGLE_PRODUCT
    const P131 pa = eccPacked131::toPolynomial131(a);
    const P131 pb = eccPacked131::toPolynomial131(b);
    uint32_t h[9];
    eccPacked131::product131(pa, pb, h);
    return eccPacked131::fromPolynomialProduct131(h);
#else
    return eccPacked131::mul131(a, b);
#endif
}

// One stage of sigmaInvNetwork131 (packedsigma131.h) on v[0..7]:
//   kind 0: t = ((v[a] >> b) ^ v[a]) & mask; v[a] ^= t ^ (t << b);
//   kind 1: t = (v[a] ^ v[b]) & mask;         v[a] ^= t; v[b] ^= t;
// with mask = sigmaInvNetwork131Masks[row][index].  kSigmaInvStages131 lists
// the generated function's 64 stages in its own order.
struct SigmaInvStage131 {
    uint8_t kind, a, b, row;
};
static ECC_CONST SigmaInvStage131 kSigmaInvStages131[64] = {
    {0,0,1,0}, {0,1,1,1}, {0,2,1,2}, {0,3,1,3}, {0,4,1,4}, {0,0,2,5},
    {0,1,2,6}, {0,2,2,7}, {0,3,2,8}, {0,4,2,9}, {0,0,4,10}, {0,1,4,11},
    {0,2,4,12}, {0,3,4,13}, {0,4,4,14}, {0,0,8,15}, {0,1,8,16}, {0,2,8,17},
    {0,3,8,18}, {0,4,8,19}, {0,1,16,20}, {0,2,16,21}, {0,3,16,22}, {0,4,16,23},
    {1,2,3,24}, {1,4,5,25}, {1,4,6,26}, {1,5,7,27}, {1,0,4,28}, {1,1,5,29},
    {1,2,6,26}, {1,3,7,27}, {1,0,2,30}, {1,1,3,31}, {1,4,6,26}, {1,5,7,27},
    {1,0,1,32}, {1,2,3,33}, {1,4,5,25}, {0,0,16,34}, {0,1,16,35}, {0,2,16,36},
    {0,3,16,37}, {0,4,16,23}, {0,0,8,38}, {0,1,8,39}, {0,2,8,40}, {0,3,8,41},
    {0,4,8,19}, {0,0,4,42}, {0,1,4,43}, {0,2,4,44}, {0,3,4,45}, {0,4,4,14},
    {0,0,2,46}, {0,1,2,47}, {0,2,2,48}, {0,3,2,49}, {0,4,2,50}, {0,0,1,51},
    {0,1,1,52}, {0,2,1,53}, {0,3,1,54}, {0,4,1,55},
};

// sigma^(16 | 32 | 65) as sigmaInvNetwork131's conditional-swap network, one
// stage per template instantiation so every index is a compile-time constant.
// K indexes sigmaInvNetwork131Masks exactly as `index` does there (0, 1, 2).
template <int K, int I, int N>
struct SigmaInvStageRunner131 {
    ECC_HD static void apply(uint32_t v[8])
    {
        constexpr SigmaInvStage131 st = kSigmaInvStages131[I];
        const uint32_t mask = eccPacked131::sigmaInvNetwork131Masks[st.row][K];
        if (st.kind == 0) {
            const uint32_t t = ((v[st.a] >> st.b) ^ v[st.a]) & mask;
            v[st.a] ^= t ^ (t << st.b);
        } else {
            const uint32_t t = (v[st.a] ^ v[st.b]) & mask;
            v[st.a] ^= t;
            v[st.b] ^= t;
        }
        SigmaInvStageRunner131<K, I + 1, N>::apply(v);
    }
};
template <int K, int N>
struct SigmaInvStageRunner131<K, N, N> {
    ECC_HD static void apply(uint32_t v[8]) {}
};

template <int K>
ECC_HD P131 p131_sigma_inv_net_hot(P131 a)
{
    uint32_t v[8] = {a.v[0], a.v[1], a.v[2], a.v[3], a.v[4], 0u, 0u, 0u};
    SigmaInvStageRunner131<K, 0, 64>::apply(v);
    return P131{{v[0], v[1], v[2], v[3], v[4] & 7u}};
}

// sigma^k on the hot path, computed the way sigma131() computes it: the swap
// network where ECC_PACKED_PERM_SIGMA selects it, otherwise k squarings.
template <int K>
ECC_HD P131 p131_sigma_hot(P131 a)
{
#if ECC_PACKED_PERM_SIGMA & 2
    if constexpr (K == 16) return p131_sigma_inv_net_hot<0>(a);
    if constexpr (K == 32) return p131_sigma_inv_net_hot<1>(a);
    if constexpr (K == 65) return p131_sigma_inv_net_hot<2>(a);
#endif
#if ECC_PACKED_PERM_SIGMA & 1
    if constexpr (K >= 3 && K <= 10) return eccPacked131::sigmaWalkNetwork131(a, K - 3);
#endif
#pragma unroll
    for (int i = 0; i < K; ++i) a = eccPacked131::sqr131(a);
    return a;
}

// p131_inv, force-inlined: toPolynomial131(inv131(fromPolynomial131(a))) with
// the Itoh-Tsujii chain inv131 runs under ECC_PACKED_UNROLL_INV = 1
// (beta_1 -> 2 -> 4 -> 8 -> 16 -> 32 -> 64 -> 65 -> 130, final squaring) on the
// two hot copies above.
ECC_HD P131 p131_inv_hot(P131 a)
{
    if (p131_is_zero(a)) return p131_zero();
#if ECC_PACKED_UNROLL_INV && ECC_PACKED_SINGLE_PRODUCT && !ECC_PACKED_ONB_INV
    const P131 x = eccPacked131::fromPolynomial131(a);
    P131 acc = p131_mul_onb_hot(eccPacked131::sqr131(x), x);
    acc = p131_mul_onb_hot(eccPacked131::sqr131(eccPacked131::sqr131(acc)), acc);
    acc = p131_mul_onb_hot(p131_sigma_hot<4>(acc), acc);
    acc = p131_mul_onb_hot(p131_sigma_hot<8>(acc), acc);
    acc = p131_mul_onb_hot(p131_sigma_hot<16>(acc), acc);
    acc = p131_mul_onb_hot(p131_sigma_hot<32>(acc), acc);
    acc = p131_mul_onb_hot(eccPacked131::sqr131(acc), x);
    acc = p131_mul_onb_hot(p131_sigma_hot<65>(acc), acc);
    return eccPacked131::toPolynomial131(eccPacked131::sqr131(acc));
#else
    return eccPacked131::toPolynomial131(eccPacked131::inv131(eccPacked131::fromPolynomial131(a)));
#endif
}

// ---- Multi-precision integer types (U131 and signed two's-complement I320) --

struct U131 {
    uint64_t w[3]; // little-endian limbs (192 bits capacity)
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

ECC_HD U131 u131_add_u64(U131 a, uint64_t b)
{
    uint64_t s0 = a.w[0] + b;
    uint64_t c0 = (s0 < a.w[0]) ? 1ull : 0ull;
    uint64_t s1 = a.w[1] + c0;
    uint64_t c1 = (s1 < a.w[1]) ? 1ull : 0ull;
    uint64_t s2 = a.w[2] + c1;
    return U131{{s0, s1, s2}};
}

ECC_HD U131 u131_sub_u64(U131 a, uint64_t b)
{
    uint64_t d0 = a.w[0] - b;
    uint64_t br0 = (a.w[0] < b) ? 1ull : 0ull;
    uint64_t d1 = a.w[1] - br0;
    uint64_t br1 = (a.w[1] < br0) ? 1ull : 0ull;
    uint64_t d2 = a.w[2] - br1;
    return U131{{d0, d1, d2}};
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

// ---- Signed/unsigned U131 helpers for Section 4 sphere sums ----------------

ECC_HD uint64_t umul64_hi(uint64_t a, uint64_t b)
{
#ifdef __CUDA_ARCH__
    return __umul64hi(a, b);
#else
    return uint64_t(((__uint128_t)a * (__uint128_t)b) >> 64);
#endif
}

// Multiply non-negative U131 by uint64_t (assumes result fits in 192 bits).
ECC_HD U131 u131_mul_u64(const U131 &a, uint64_t b)
{
    uint64_t lo0 = a.w[0] * b;
    uint64_t hi0 = umul64_hi(a.w[0], b);
    uint64_t lo1 = a.w[1] * b;
    uint64_t hi1 = umul64_hi(a.w[1], b);
    uint64_t s1 = lo1 + hi0;
    uint64_t c1 = (s1 < lo1) ? 1ull : 0ull;
    uint64_t s2 = a.w[2] * b + hi1 + c1;
    return U131{{lo0, s1, s2}};
}

// Compute (center + signed_offset) mod ell for center in [0, ell) and signed
// 192-bit offset = sign_neg ? -mag : +mag (where mag < ell).
ECC_HD U131 u131_add_signed_mod_ell(const U131 &center, const U131 &mag, bool is_neg,
                                    const U131 &ell)
{
    U131 c = center;
    while (u131_cmp(c, ell) >= 0) c = u131_sub(c, ell);
    U131 m = mag;
    while (u131_cmp(m, ell) >= 0) m = u131_sub(m, ell);
    if (!is_neg) {
        U131 s = u131_add(c, m);
        if (u131_cmp(s, ell) >= 0) s = u131_sub(s, ell);
        return s;
    } else {
        if (u131_cmp(c, m) >= 0) return u131_sub(c, m);
        return u131_sub(u131_add(c, ell), m);
    }
}
// Arithmetic right shift by 1 is exact floor(x / 2), matching the 2D net ladder.
struct I320 {
    uint64_t w[5];
};

ECC_HD I320 i320_zero() { return I320{{0, 0, 0, 0, 0}}; }

ECC_HD I320 i320_from_i64(int64_t x)
{
    uint64_t fill = (x < 0) ? ~0ull : 0ull;
    return I320{{uint64_t(x), fill, fill, fill, fill}};
}

ECC_HD I320 i320_from_u131(const U131 &a) { return I320{{a.w[0], a.w[1], a.w[2], 0ull, 0ull}}; }

ECC_HD bool i320_is_neg(const I320 &a) { return (a.w[4] >> 63) != 0ull; }

ECC_HD I320 i320_neg(const I320 &a)
{
    I320 r;
    uint64_t carry = 1ull;
#pragma unroll
    for (int i = 0; i < 5; ++i) {
        uint64_t inv = ~a.w[i];
        r.w[i] = inv + carry;
        carry = (r.w[i] < inv) ? 1ull : 0ull;
    }
    return r;
}

ECC_HD I320 i320_add_u64(const I320 &a, uint64_t b)
{
    I320 r = a;
    uint64_t carry = b;
#pragma unroll
    for (int i = 0; i < 5; ++i) {
        uint64_t s = r.w[i] + carry;
        carry = (s < r.w[i]) ? 1ull : 0ull;
        r.w[i] = s;
    }
    return r;
}

// Exact product of two non-negative U131 integers (fits in <262 bits < 319 bits).
ECC_HD I320 i320_mul_u131(const U131 &a, const U131 &b)
{
    I320 r = i320_zero();
#pragma unroll
    for (int i = 0; i < 3; ++i) {
        uint64_t carry = 0;
#pragma unroll
        for (int j = 0; j < 3; ++j) {
            if (i + j >= 5) continue;
            uint64_t lo = a.w[i] * b.w[j];
            uint64_t hi = umul64_hi(a.w[i], b.w[j]);
            uint64_t s1 = r.w[i + j] + lo;
            uint64_t c1 = (s1 < r.w[i + j]) ? 1ull : 0ull;
            uint64_t s2 = s1 + carry;
            uint64_t c2 = (s2 < s1) ? 1ull : 0ull;
            r.w[i + j] = s2;
            carry = hi + c1 + c2;
        }
        if (i + 3 < 5) r.w[i + 3] += carry;
    }
    return r;
}

ECC_HD uint32_t i320_get_bit(const I320 &a, int bit)
{
    if (bit < 0) return 0u;
    if (bit >= 320) return i320_is_neg(a) ? 1u : 0u;
    return uint32_t((a.w[bit >> 6] >> (bit & 63)) & 1ull);
}

// Minimum number of low bits L such that floor(a / 2^L) is 0 (if a >= 0) or -1 (if a < 0).
ECC_HD int i320_prefix_bits(const I320 &a)
{
    const uint64_t sign_mask = i320_is_neg(a) ? ~0ull : 0ull;
    for (int i = 4; i >= 0; --i) {
        uint64_t diff = a.w[i] ^ sign_mask;
        if (diff) return i * 64 + (64 - clz64_hd(diff));
    }
    return 0;
}

// Field exponentiation base^exp in packed_poly for 131-bit exponent exp.
static ECC_BIG P131 p131_pow_u131(P131 base, const U131 &exp)
{
    int bits = u131_bitlen(exp);
    if (bits == 0) return p131_one();
    P131 acc = p131_one();
    for (int b = bits - 1; b >= 0; --b) {
        acc = p131_sqr(acc);
        if (u131_get_bit(exp, b)) acc = p131_mul(acc, base);
    }
    return acc;
}

// ---- ECC2K-130 curve arithmetic on y^2 + x*y = x^3 + 1 in packed_poly ------

struct PolyPoint {
    P131 x, y;
    int inf;
};

ECC_HD PolyPoint pt_inf() { return PolyPoint{p131_zero(), p131_zero(), 1}; }

ECC_HD bool pt_eq(const PolyPoint &a, const PolyPoint &b)
{
    if (a.inf || b.inf) return a.inf && b.inf;
    return p131_eq(a.x, b.x) && p131_eq(a.y, b.y);
}

ECC_HD bool pt_on_curve(const PolyPoint &p)
{
    if (p.inf) return true;
    P131 lhs = p131_add(p131_sqr(p.y), p131_mul(p.x, p.y));
    P131 x2 = p131_sqr(p.x);
    P131 rhs = p131_add(p131_mul(x2, p.x), p131_one());
    return p131_eq(lhs, rhs);
}

ECC_HD PolyPoint pt_neg(const PolyPoint &p)
{
    if (p.inf) return p;
    return PolyPoint{p.x, p131_add(p.x, p.y), 0};
}

ECC_HD PolyPoint pt_dbl(const PolyPoint &p)
{
    if (p.inf || p131_is_zero(p.x)) return pt_inf();
    P131 xinv = p131_inv(p.x);
    P131 lam = p131_add(p.x, p131_mul(p.y, xinv));
    P131 x3 = p131_add(p131_sqr(lam), lam);
    P131 y3 = p131_add(p131_sqr(p.x), p131_mul(p131_add(lam, p131_one()), x3));
    return PolyPoint{x3, y3, 0};
}

ECC_HD PolyPoint pt_add(const PolyPoint &p, const PolyPoint &q)
{
    if (p.inf) return q;
    if (q.inf) return p;
    P131 dx = p131_add(p.x, q.x);
    if (p131_is_zero(dx)) {
        if (p131_eq(p.y, q.y)) return pt_dbl(p);
        return pt_inf();
    }
    P131 dy = p131_add(p.y, q.y);
    P131 lam = p131_mul(dy, p131_inv(dx));
    P131 x3 = p131_add(p131_add(p131_sqr(lam), lam), dx);
    P131 y3 = p131_add(p131_mul(lam, p131_add(p.x, x3)), p131_add(x3, p.y));
    return PolyPoint{x3, y3, 0};
}

ECC_HD PolyPoint pt_mul(const PolyPoint &p, const U131 &k)
{
    PolyPoint acc = pt_inf();
    int bits = u131_bitlen(k);
    for (int b = bits - 1; b >= 0; --b) {
        acc = pt_dbl(acc);
        if (u131_get_bit(k, b)) acc = pt_add(acc, p);
    }
    return acc;
}

// ---- Exact ECC2K-130 Certicom constants ------------------------------------

// Prime subgroup order ell = 680564733841876926932320129493409985129
// = 2^129 + 0x4d4fdd5703a3f269.
ECC_HD U131 ecc2k130_ell() { return U131{{0x4d4fdd5703a3f269ull, 0x0ull, 0x2ull}}; }

// Compute l_mod = ((M^2 - 1) / 2) mod (2^131 - 1) for odd 130-bit M.
ECC_HD U131 compute_l_mod_131(const U131 &M)
{
    // M^2 fits in 260 bits; M is odd so M^2 - 1 is even.
    I320 m2 = i320_mul_u131(M, M);
    // Subtract 1 (m2.w[0] is odd so no borrow).
    m2.w[0] -= 1ull;
    // Right shift by 1 -> l = (M^2 - 1) / 2 (at most 259 bits, fits in w[0..4]).
    uint64_t l[5];
    for (int i = 0; i < 4; ++i) l[i] = (m2.w[i] >> 1) | (m2.w[i + 1] << 63);
    l[4] = m2.w[4] >> 1;
    // Reduce mod (2^131 - 1): since 2^131 == 1 mod (2^131 - 1),
    // split into 131-bit chunks lo = l[0..130], hi = l[131..261].
    U131 lo = {{l[0], l[1], l[2] & 7ull}};
    U131 hi = {{(l[2] >> 3) | (l[3] << 61), (l[3] >> 3) | (l[4] << 61), (l[4] >> 3) & 7ull}};
    U131 sum = u131_add(lo, hi);
    // Fold any carry above bit 130.
    while (sum.w[2] >= 8ull) {
        uint64_t carry = sum.w[2] >> 3;
        sum.w[2] &= 7ull;
        sum = u131_add_u64(sum, carry);
    }
    const U131 qm1 = {{~0ull, ~0ull, 7ull}};
    if (u131_cmp(sum, qm1) >= 0) sum = u131_sub(sum, qm1);
    return sum;
}

// Certicom challenge generator G and target Q in packed131.h's polynomial basis
// (converted from the exact ONB coordinates in hostcheck.h / eccF131.h).
ECC_HD PolyPoint ecc2k130_challenge_G_poly()
{
    P131 gx_onb = p131_from_u64x3(0x83e0790d2530939full, 0xcdd9d226e6977edbull, 0x5ull);
    P131 gy_onb = p131_from_u64x3(0x415d9bb8bbf0d331ull, 0x4fd41d580ce1af22ull, 0x7ull);
    return PolyPoint{eccPacked131::toPolynomial131(gx_onb), eccPacked131::toPolynomial131(gy_onb),
                     0};
}

ECC_HD PolyPoint ecc2k130_challenge_Q_poly()
{
    P131 qx_onb = p131_from_u64x3(0x1df1f53c9de44e94ull, 0x441132bb7aa42480ull, 0x1ull);
    P131 qy_onb = p131_from_u64x3(0x18ca143c048e8bf0ull, 0x4055f79a09e58061ull, 0x0ull);
    return PolyPoint{eccPacked131::toPolynomial131(qx_onb), eccPacked131::toPolynomial131(qy_onb),
                     0};
}

// ---- Rank-2 elliptic net context (POD, device-copyable) --------------------

struct Net131Context {
    // Base points P = (x1, y1), Q = (x2, y2) in packed_poly.
    P131 x1, y1;
    P131 x2, y2;

    // Fast 11-element ray constants.
    P131 w2, w2_inv, w2_sq; // W_{(2,0)} = x1, W_{(2,0)}^{-1}, W_{(2,0)}^2
    P131 w3, w4, w5;        // W_{(3,0)}, W_{(4,0)}, W_{(5,0)}
    P131 u1, u1_inv;        // W_{(1,-1)} = x1 + x2, W_{(1,-1)}^{-1}
    P131 u2, u2_inv;        // W_{(2,-1)}, W_{(2,-1)}^{-1}
    P131 w21, w21_inv;      // W_{(2,1)}, W_{(2,1)}^{-1}
    int has_fast_ray;       // 1 iff w2 != 0 && u1 != 0 && w21 != 0

    // General 2D DoubleAndAdd initial blocks (2 rows x 8 cols):
    //   init_neg[j][c] = W_{(c - 3, j - 1)}  for j in {0, 1}, c in {0..7}
    //   init_pos[j][c] = W_{(c - 3, j)}      for j in {0, 1}, c in {0..7}
    P131 init_neg[2][8];
    P131 init_pos[2][8];

    // Annihilator M = ell and precomputed l_mod = ((M^2 - 1)/2) mod (2^131 - 1).
    U131 ell;
    U131 l_mod;
};

// ---- Host-side confluent determinant base case (matching ecc2k130_l12.rs) --

inline bool net_binom_mod2(int n, int k) { return (k >= 0 && k <= n) && ((n & k) == k); }

inline void net_eta_coeffs(const P131 &x, const P131 &y, bool eps_negative, int m, P131 b[8])
{
    if (m <= 0) return;
    b[0] = eps_negative ? p131_add(x, y) : y;
    P131 n1 = p131_sqr(x); // coeff of w^1 in (x+w)^3 + 1
    P131 n2 = x;           // coeff of w^2 (a = 0)
    P131 n3 = p131_one();  // coeff of w^3
    P131 pref = p131_inv(x);
    for (int h = 1; h < m; ++h) {
        P131 inside = (h == 1) ? n1 : (h == 2) ? n2 : (h == 3) ? n3 : p131_zero();
        inside = p131_add(inside, b[h - 1]);
        for (int j = 1; j < h; ++j) inside = p131_add(inside, p131_mul(b[j], b[h - j]));
        b[h] = p131_mul(pref, inside);
    }
}

inline P131 net_det_small(P131 mat[8][8], int n)
{
    P131 det = p131_one();
    for (int i = 0; i < n; ++i) {
        int piv = i;
        while (piv < n && p131_is_zero(mat[piv][i])) ++piv;
        if (piv == n) return p131_zero();
        if (piv != i) {
            for (int k = i; k < n; ++k) {
                P131 tmp = mat[i][k];
                mat[i][k] = mat[piv][k];
                mat[piv][k] = tmp;
            }
        }
        P131 pval = mat[i][i];
        det = p131_mul(det, pval);
        P131 pinv = p131_inv(pval);
        for (int j = i + 1; j < n; ++j) {
            if (p131_is_zero(mat[j][i])) continue;
            P131 fac = p131_mul(mat[j][i], pinv);
            for (int k = i; k < n; ++k)
                mat[j][k] = p131_add(mat[j][k], p131_mul(fac, mat[i][k]));
        }
    }
    return det;
}

// Exact confluent determinant formula (3.2) for |a| <= 4, |b| <= 4.
// Matches Ecc2k130Net2::w_det in suite/src/cryptanalysis/ecc2k130_l12.rs.
inline P131 net131_w_det_host(const P131 &x1, const P131 &y1, const P131 &x2, const P131 &y2,
                              int a, int b)
{
    if (a == 0 && b == 0) return p131_zero();
    struct Entry {
        P131 x, y;
        bool neg;
        int m;
    };
    Entry entries[2];
    int nent = 0;
    if (a != 0) entries[nent++] = Entry{x1, y1, a < 0, a < 0 ? -a : a};
    if (b != 0) entries[nent++] = Entry{x2, y2, b < 0, b < 0 ? -b : b};

    int u = 0;
    for (int e = 0; e < nent; ++e) u += entries[e].m;
    int pow_x[8];
    bool has_y[8];
    pow_x[0] = 0;
    has_y[0] = false;
    int order = 2, idx = 1;
    while (idx < u) {
        if ((order & 1) == 0) {
            pow_x[idx] = order / 2;
            has_y[idx] = false;
        } else {
            pow_x[idx] = (order - 3) / 2;
            has_y[idx] = true;
        }
        ++idx;
        ++order;
    }

    P131 mat[8][8];
    int row = 0;
    P131 z_factor = p131_one();
    for (int e = 0; e < nent; ++e) {
        P131 eta[8];
        net_eta_coeffs(entries[e].x, entries[e].y, entries[e].neg, entries[e].m, eta);
        for (int h = 0; h < entries[e].m; ++h) {
            for (int col = 0; col < u; ++col) {
                P131 xpoly[8];
                for (int t = 0; t < entries[e].m; ++t) xpoly[t] = p131_zero();
                int lim = (entries[e].m - 1 < pow_x[col]) ? (entries[e].m - 1) : pow_x[col];
                for (int t = 0; t <= lim; ++t) {
                    if (!net_binom_mod2(pow_x[col], t)) continue;
                    P131 xp = p131_one();
                    for (int r = 0; r < pow_x[col] - t; ++r) xp = p131_mul(xp, entries[e].x);
                    xpoly[t] = xp;
                }
                if (!has_y[col]) {
                    mat[row][col] = xpoly[h];
                } else {
                    P131 acc = p131_zero();
                    for (int j = 0; j <= h; ++j)
                        acc = p131_add(acc, p131_mul(xpoly[h - j], eta[j]));
                    mat[row][col] = acc;
                }
            }
            ++row;
        }
        int hi = entries[e].m * (entries[e].m - 1) / 2;
        for (int r = 0; r < hi; ++r) z_factor = p131_mul(z_factor, entries[e].x);
    }

    P131 det = net_det_small(mat, u);
    P131 denom = p131_one();
    if (nent == 2 && entries[0].neg == entries[1].neg) {
        P131 diff = p131_add(entries[1].x, entries[0].x);
        int exp = entries[0].m * entries[1].m;
        for (int r = 0; r < exp; ++r) denom = p131_mul(denom, diff);
    }
    P131 num = p131_mul(det, z_factor);
    return p131_mul(num, p131_inv(denom));
}

// Initialize Net131Context on host for base points P, Q in packed_poly.
// Returns true on success (P, Q finite, on curve, x1 != 0, x2 != 0, x1 != x2).
inline bool net131_context_init(Net131Context *ctx, const PolyPoint &P, const PolyPoint &Q,
                                const U131 &ell = ecc2k130_ell())
{
    if (P.inf || Q.inf || !pt_on_curve(P) || !pt_on_curve(Q)) return false;
    if (p131_is_zero(P.x) || p131_is_zero(Q.x)) return false;
    if (p131_eq(P.x, Q.x)) return false; // W_{(1,1)} denominator x1+x2 = 0

    ctx->x1 = P.x;
    ctx->y1 = P.y;
    ctx->x2 = Q.x;
    ctx->y2 = Q.y;
    ctx->ell = ell;
    ctx->l_mod = compute_l_mod_131(ell);

    // Exact closed forms for row 0: W_2 = x1, W_3 = x1^4 + x1^3 + 1, W_4 = x1^6 + x1^2,
    // W_5 = W_4 * W_2^3 + W_3^3.
    P131 x1_2 = p131_sqr(P.x);
    P131 x1_3 = p131_mul(x1_2, P.x);
    P131 x1_4 = p131_sqr(x1_2);
    P131 x1_6 = p131_mul(x1_4, x1_2);

    ctx->w2 = P.x;
    ctx->w2_inv = p131_inv(P.x);
    ctx->w2_sq = x1_2;
    ctx->w3 = p131_add(p131_add(x1_4, x1_3), p131_one());
    ctx->w4 = p131_add(x1_6, x1_2);
    P131 w3_2 = p131_sqr(ctx->w3);
    ctx->w5 = p131_add(p131_mul(ctx->w4, x1_3), p131_mul(w3_2, ctx->w3));

    ctx->u1 = p131_add(P.x, Q.x);
    ctx->u1_inv = p131_inv(ctx->u1);

    // Exact base cases for general 2D initial blocks via confluent determinant.
    for (int c = 0; c < 8; ++c) {
        int k = c - 3;
        ctx->init_neg[0][c] = net131_w_det_host(P.x, P.y, Q.x, Q.y, k, -1);
        ctx->init_neg[1][c] = net131_w_det_host(P.x, P.y, Q.x, Q.y, k, 0);
        ctx->init_pos[0][c] = ctx->init_neg[1][c];
        ctx->init_pos[1][c] = net131_w_det_host(P.x, P.y, Q.x, Q.y, k, 1);
    }

    ctx->u2 = ctx->init_neg[0][5];  // W_{(2, -1)}
    ctx->u2_inv = p131_is_zero(ctx->u2) ? p131_zero() : p131_inv(ctx->u2);
    ctx->w21 = ctx->init_pos[1][5]; // W_{(2,  1)}
    if (!p131_is_zero(ctx->w21)) {
        ctx->w21_inv = p131_inv(ctx->w21);
        ctx->has_fast_ray = 1;
    } else {
        ctx->w21_inv = p131_zero();
        ctx->has_fast_ray = 0;
    }
    return true;
}

// ---- Core 1: General 2x8 Iterative 2D DoubleAndAdd (dual host/device) ------
//
// Evaluates W_{(A, B)} for arbitrary signed 320-bit integers (A, B) with ZERO
// recursion, ZERO HashMap, and ZERO divisions except precomputed W_{(2,0)}^{-1}.
// Matches Ecc2k130Net2::w bit-for-bit for all (A, B).

static ECC_BIG void net131_step_2d(P131 T[2][8], uint32_t da, uint32_t db, const P131 &w2_inv)
{
    P131 S[2][6], P[2][6];
#pragma unroll 1
    for (int j = 0; j < 2; ++j) {
#pragma unroll 1
        for (int u = 0; u < 6; ++u) {
            S[j][u] = p131_sqr(T[j][u + 1]);
            P[j][u] = p131_mul(T[j][u], T[j][u + 2]);
        }
    }

    P131 nT[2][8];
#pragma unroll 1
    for (int nj = 0; nj < 2; ++nj) {
        const int s = int(db) + nj; // in {0, 1, 2}
        const int s_odd = s & 1;
        const int t = s >> 1; // in {0, 1}
#pragma unroll 1
        for (int nc = 0; nc < 8; ++nc) {
            const int r = int(da) + nc - 3; // in [-3, 5]
            const int r_odd = r & 1;
            const int k = (r - r_odd) >> 1; // exact floor(r / 2) in [-2, 2]
            const int u = k + 2;            // in [0, 4]
            if (!s_odd) {
                if (!r_odd) {
                    // ba = 2, bb = 0: W_2^{-1} * (P[t][u+1]*S[t][u-1] + P[t][u-1]*S[t][u+1])
                    P131 num = p131_add(p131_mul(P[t][u + 1], S[t][u - 1]),
                                        p131_mul(P[t][u - 1], S[t][u + 1]));
                    nT[nj][nc] = p131_mul(w2_inv, num);
                } else {
                    // ba = 1, bb = 0: P[t][u+1]*S[t][u] + P[t][u]*S[t][u+1]
                    nT[nj][nc] =
                        p131_add(p131_mul(P[t][u + 1], S[t][u]), p131_mul(P[t][u], S[t][u + 1]));
                }
            } else {
                if (!r_odd) {
                    // ba = 0, bb = 1: P[1][u]*S[0][u] + P[0][u]*S[1][u]
                    nT[nj][nc] = p131_add(p131_mul(P[1][u], S[0][u]), p131_mul(P[0][u], S[1][u]));
                } else {
                    // ba = 1, bb = 1: P[1][u+1]*S[0][u] + P[0][u]*S[1][u+1]
                    nT[nj][nc] =
                        p131_add(p131_mul(P[1][u + 1], S[0][u]), p131_mul(P[0][u], S[1][u + 1]));
                }
            }
        }
    }

#pragma unroll
    for (int j = 0; j < 2; ++j)
#pragma unroll
        for (int c = 0; c < 8; ++c) T[j][c] = nT[j][c];
}

static ECC_BIG P131 net131_eval_2d(const Net131Context &ctx, I320 A, I320 B)
{
    // In characteristic 2, W_{-v} = W_v. Ensure A >= 0.
    if (i320_is_neg(A)) {
        A = i320_neg(A);
        B = i320_neg(B);
    }
    const bool b_neg = i320_is_neg(B);
    P131 T[2][8];
#pragma unroll
    for (int j = 0; j < 2; ++j)
#pragma unroll
        for (int c = 0; c < 8; ++c) T[j][c] = b_neg ? ctx.init_neg[j][c] : ctx.init_pos[j][c];

    const int la = i320_prefix_bits(A);
    const int lb = i320_prefix_bits(B);
    const int L = (la > lb) ? la : lb;

#pragma unroll 1
    for (int bit = L - 1; bit >= 0; --bit) {
        const uint32_t da = i320_get_bit(A, bit);
        const uint32_t db = i320_get_bit(B, bit);
        net131_step_2d(T, da, db, ctx.w2_inv);
    }
    return T[0][3];
}

// ---- Core 2: Fast Branchless 11-Element Stange Ray Ladder (dual host/device)
//
// Evaluates (W_{(i-1,-1)}, W_{(i,-1)}, W_{(i+1,-1)}) for arbitrary U131 i.
// State: V[0..7] = W_{(m-3..m+4, 0)}, U[0..2] = W_{(m-1..m+1, -1)}.
// Cost per bit: 34 field muls + 7 field sqrs + 11 field adds + 0 inversions
// (down from 35 muls/bit by selecting endpoint operands before multiplying).
// Uses paired Karatsuba products (p131_mul_pair) whenever two multiplies share
// an operand so both 131-bit products share operand unpacking, Karatsuba fold
// setup, and 12 interleaved CLMADs on Blackwell sm_120.
// 100% branchless inside the bit loop (zero warp divergence across threads).

ECC_HD void net131_ray_step(P131 V[8], P131 U[3], uint32_t bit, const P131 &w2_inv,
                            const P131 &u1_inv, const P131 &w21_inv, bool update_v)
{
    // Compute Row 1 (U) FIRST before expanding V[0..7] into P[0..5], S[0..5] (saves 60 live regs!).
    // For bit=0 we need (S[1], P[1]), for bit=1 we need (S[4], P[4]), plus (S[2], S[3], P[2], P[3]).
    const P131 S2 = p131_sqr(V[3]);
    const P131 S3 = p131_sqr(V[4]);
    const P131 P2 = p131_mul(V[2], V[4]);
    const P131 P3 = p131_mul(V[3], V[5]);

    const P131 A = p131_mul(U[0], U[2]);
    const P131 B = p131_sqr(U[1]);
    const PolynomialPair a23 = p131_mul_pair(A, S2, S3);
    const PolynomialPair b23 = p131_mul_pair(B, P2, P3);
    const P131 u_2m = p131_add(a23.first, b23.first);
    const P131 u_2mp1 = p131_add(a23.second, b23.second);

    if (!update_v) {
        // Final step: only compute the single selected endpoint (S[1],P[1]) or (S[4],P[4])!
        // Saves 3 sqrs + 3 muls on the final step (14 muls + 7 sqrs -> 11 muls + 4 sqrs)!
        const P131 vs = p131_select(bit, V[2], V[5]);
        const P131 vp_lo = p131_select(bit, V[1], V[4]);
        const P131 vp_hi = p131_select(bit, V[3], V[6]);
        const P131 s_sel = p131_sqr(vs);
        const P131 p_sel = p131_mul(vp_lo, vp_hi);
        const P131 c_sel = p131_select(bit, u1_inv, w21_inv);
        const P131 u_end = p131_mul(c_sel, p131_add(p131_mul(A, s_sel), p131_mul(B, p_sel)));
        U[0] = p131_select(bit, u_end, u_2m);
        U[1] = p131_select(bit, u_2m, u_2mp1);
        U[2] = p131_select(bit, u_2mp1, u_end);
        return;
    }

    const P131 S1 = p131_sqr(V[2]);
    const P131 S4 = p131_sqr(V[5]);
    const P131 P1 = p131_mul(V[1], V[3]);
    const P131 P4 = p131_mul(V[4], V[6]);

    {
        const P131 s_sel = p131_select(bit, S1, S4);
        const P131 p_sel = p131_select(bit, P1, P4);
        const P131 c_sel = p131_select(bit, u1_inv, w21_inv);
        const P131 u_end = p131_mul(c_sel, p131_add(p131_mul(A, s_sel), p131_mul(B, p_sel)));
        U[0] = p131_select(bit, u_end, u_2m);
        U[1] = p131_select(bit, u_2m, u_2mp1);
        U[2] = p131_select(bit, u_2mp1, u_end);
    }

    // Now U[0..2], A, B are completely finished! Compute outer V leaves S0, S5, P0, P5:
    const P131 S0 = p131_sqr(V[1]);
    const P131 S5 = p131_sqr(V[6]);
    const P131 P0 = p131_mul(V[0], V[2]);
    const P131 P5 = p131_mul(V[5], V[7]);
    // Now V[0..7] are ALL dead before any of the 20 Row-0 products begin!

    const PolynomialPair p2_01 = p131_mul_pair(P2, S0, S1);
    const PolynomialPair s2_01 = p131_mul_pair(S2, P0, P1);
    const P131 sum_e0 = p131_add(p2_01.first, s2_01.first);
    const P131 o1 = p131_add(p2_01.second, s2_01.second);

    const PolynomialPair p3_12 = p131_mul_pair(P3, S1, S2);
    const PolynomialPair s3_12 = p131_mul_pair(S3, P1, P2);
    const P131 sum_e1 = p131_add(p3_12.first, s3_12.first);
    const P131 o2 = p131_add(p3_12.second, s3_12.second);

    const PolynomialPair e01 = p131_mul_pair(w2_inv, sum_e0, sum_e1);

    const PolynomialPair p4_23 = p131_mul_pair(P4, S2, S3);
    const PolynomialPair s4_23 = p131_mul_pair(S4, P2, P3);
    const P131 sum_e2 = p131_add(p4_23.first, s4_23.first);
    const P131 o3 = p131_add(p4_23.second, s4_23.second);
    const P131 sum_e3 = p131_add(p131_mul(P5, S3), p131_mul(P3, S5));

    const PolynomialPair e23 = p131_mul_pair(w2_inv, sum_e2, sum_e3);

    // Endpoint: bit=0 -> P1*S0 + P0*S1; bit=1 -> P5*S4 + P4*S5.
    const P131 ep_p_hi = p131_select(bit, P1, P5);
    const P131 ep_s_lo = p131_select(bit, S0, S4);
    const P131 ep_p_lo = p131_select(bit, P0, P4);
    const P131 ep_s_hi = p131_select(bit, S1, S5);
    const P131 o_end = p131_add(p131_mul(ep_p_hi, ep_s_lo), p131_mul(ep_p_lo, ep_s_hi));

    V[0] = p131_select(bit, o_end, e01.first);
    V[1] = p131_select(bit, e01.first, o1);
    V[2] = p131_select(bit, o1, e01.second);
    V[3] = p131_select(bit, e01.second, o2);
    V[4] = p131_select(bit, o2, e23.first);
    V[5] = p131_select(bit, e23.first, o3);
    V[6] = p131_select(bit, o3, e23.second);
    V[7] = p131_select(bit, e23.second, o_end);
}

// Full ray evaluation returning both V[0..7] = W_{(i-3..i+4, 0)} and
// U[0..2] = W_{(i-1..i+1, -1)}.
static ECC_BIG void net131_eval_ray_full(const Net131Context &ctx, const U131 &i, P131 V[8], P131 U[3],
                                         bool need_final_v = true)
{
    if (u131_is_zero(i)) {
        // m = 0
        V[0] = ctx.w3;
        V[1] = ctx.w2;
        V[2] = p131_one();
        V[3] = p131_zero();
        V[4] = p131_one();
        V[5] = ctx.w2;
        V[6] = ctx.w3;
        V[7] = ctx.w4;
        U[0] = p131_one(); // W_{(-1,-1)} = W_{(1,1)} = 1
        U[1] = p131_one(); // W_{(0,-1)} = 1
        U[2] = ctx.u1;     // W_{(1,-1)}
        return;
    }

    // Initialize at m = 1.
    V[0] = ctx.w2;
    V[1] = p131_one();
    V[2] = p131_zero();
    V[3] = p131_one();
    V[4] = ctx.w2;
    V[5] = ctx.w3;
    V[6] = ctx.w4;
    V[7] = ctx.w5;

    U[0] = p131_one();
    U[1] = ctx.u1;
    U[2] = ctx.u2;

    const int top = u131_bitlen(i) - 1;
#pragma unroll 1
    for (int b = top - 1; b >= 0; --b) {
        const uint32_t bit = u131_get_bit(i, b);
        const bool do_v = (b > 0) || need_final_v;
        net131_ray_step(V, U, bit, ctx.w2_inv, ctx.u1_inv, ctx.w21_inv, do_v);
    }
}

// Fast register-resident ray evaluation (no pointer escape for V/U).
ECC_HD void net131_eval_ray_fast(const Net131Context &ctx, const U131 &i, P131 *out_um1,
                                 P131 *out_u0, P131 *out_up1)
{
    if (u131_is_zero(i)) {
        *out_um1 = p131_one();
        *out_u0 = p131_one();
        *out_up1 = ctx.u1;
        return;
    }

    P131 V[8] = {ctx.w2, p131_one(), p131_zero(), p131_one(),
                 ctx.w2, ctx.w3,     ctx.w4,      ctx.w5};
    P131 U[3] = {p131_one(), ctx.u1, ctx.u2};

    const int top = u131_bitlen(i) - 1;
#pragma unroll 1
    for (int b = top - 1; b >= 0; --b) {
        const uint32_t bit = u131_get_bit(i, b);
        net131_ray_step(V, U, bit, ctx.w2_inv, ctx.u1_inv, ctx.w21_inv, b > 0);
    }
    *out_um1 = U[0];
    *out_u0 = U[1];
    *out_up1 = U[2];
}

// Fast evaluation of (W_{(i-1,-1)}, W_{(i,-1)}, W_{(i+1,-1)}) with automatic
// fallback to net131_eval_2d if W_{(2,1)} == 0 (i.e. Q == [-2]P).
ECC_HD void net131_eval_ray(const Net131Context &ctx, const U131 &i, P131 *out_um1, P131 *out_u0,
                            P131 *out_up1)
{
    if (ctx.has_fast_ray) {
        net131_eval_ray_fast(ctx, i, out_um1, out_u0, out_up1);
    } else {
        const I320 neg1 = i320_from_i64(-1);
        const I320 a0 = i320_from_u131(i);
        const I320 am1 = u131_is_zero(i) ? i320_from_i64(-1) : i320_from_u131(u131_sub_u64(i, 1ull));
        const I320 ap1 = i320_from_u131(u131_add_u64(i, 1ull));
        *out_um1 = net131_eval_2d(ctx, am1, neg1);
        *out_u0 = net131_eval_2d(ctx, a0, neg1);
        *out_up1 = net131_eval_2d(ctx, ap1, neg1);
    }
}

// Fast 4-element consecutive window (W_{(m-2,-1)}, W_{(m-1,-1)}, W_{(m,-1)}, W_{(m+1,-1)})
// evaluated in ONE DoubleAndAdd pass (plus 1 scalar mul) to seed elliptic Somos-4 range stepping!
// For m >= 2: runs the bit ladder down to b=1 (index h = floor(m/2)), then extracts ALL FOUR
// consecutive row-(-1) values directly from (V_h, U_h):
//   even m = 2h:   (U_{2h-2}, U_{2h-1}, U_{2h}, U_{2h+1})
//   odd  m = 2h+1: (U_{2h-1}, U_{2h}, U_{2h+1}, U_{2h+2})
// where U_{2h-2} = (A*S[0] + B*P[0]) * u2_inv (when u2 != 0),
//       U_{2h-1} = (A*S[1] + B*P[1]) * u1_inv,
//       U_{2h}   =  A*S[2] + B*P[2],
//       U_{2h+1} =  A*S[3] + B*P[3],
//       U_{2h+2} = (A*S[4] + B*P[4]) * w21_inv.
static ECC_BIG void net131_eval_ray_quad(const Net131Context &ctx, const U131 &m, P131 *out_um2,
                                         P131 *out_um1, P131 *out_u0, P131 *out_up1)
{
    if (!ctx.has_fast_ray || p131_is_zero(ctx.u2) ||
        (m.w[2] == 0ull && m.w[1] == 0ull && m.w[0] < 2ull)) {
        // Fallback for tiny m < 2 or degenerate u2 == 0 / w21 == 0.
        P131 dummy1, dummy2;
        net131_eval_ray(ctx, m, out_um1, out_u0, out_up1);
        if (m.w[2] == 0ull && m.w[1] == 0ull && m.w[0] == 0ull) {
            *out_um2 = ctx.w21; // W_{(-2,-1)} = W_{(2,1)}
        } else if (m.w[2] == 0ull && m.w[1] == 0ull && m.w[0] == 1ull) {
            *out_um2 = p131_one(); // W_{(-1,-1)} = W_{(1,1)} = 1
        } else {
            net131_eval_ray(ctx, u131_sub_u64(m, 1ull), out_um2, &dummy1, &dummy2);
        }
        return;
    }

    P131 V[8] = {ctx.w2, p131_one(), p131_zero(), p131_one(),
                 ctx.w2, ctx.w3,     ctx.w4,      ctx.w5};
    P131 U[3] = {p131_one(), ctx.u1, ctx.u2};

    const int top = u131_bitlen(m) - 1; // >= 1 since m >= 2
#pragma unroll 1
    for (int b = top - 1; b >= 1; --b) {
        const uint32_t bit = u131_get_bit(m, b);
        net131_ray_step(V, U, bit, ctx.w2_inv, ctx.u1_inv, ctx.w21_inv, true);
    }

    // Final bit b = 0: emit 4 consecutive values around 2h + bit0!
    const uint32_t bit0 = uint32_t(m.w[0] & 1ull);
    P131 S[5], P[5];
#pragma unroll
    for (int k = 0; k < 5; ++k) {
        S[k] = p131_sqr(V[k + 1]);
        P[k] = p131_mul(V[k], V[k + 2]);
    }
    const P131 A = p131_mul(U[0], U[2]);
    const P131 B = p131_sqr(U[1]);

    const PolynomialPair a23 = p131_mul_pair(A, S[2], S[3]);
    const PolynomialPair b23 = p131_mul_pair(B, P[2], P[3]);
    const P131 u_2h = p131_add(a23.first, b23.first);
    const P131 u_2hp1 = p131_add(a23.second, b23.second);
    const P131 u_2hm1 = p131_mul(ctx.u1_inv, p131_add(p131_mul(A, S[1]), p131_mul(B, P[1])));

    // Fourth value: U_{2h-2} if bit0==0, else U_{2h+2}.
    const P131 s_ext = p131_select(bit0, S[0], S[4]);
    const P131 p_ext = p131_select(bit0, P[0], P[4]);
    const P131 c_ext = p131_select(bit0, ctx.u2_inv, ctx.w21_inv);
    const P131 u_ext = p131_mul(c_ext, p131_add(p131_mul(A, s_ext), p131_mul(B, p_ext)));

    *out_um2 = p131_select(bit0, u_ext, u_2hm1);
    *out_um1 = p131_select(bit0, u_2hm1, u_2h);
    *out_u0 = p131_select(bit0, u_2h, u_2hp1);
    *out_up1 = p131_select(bit0, u_2hp1, u_ext);
}

// ---- Core 3: Exact Zhang Omega((i, -1)) Indicator (dual host/device) -------
//
// Omega((i, -1)) = 0 if W_{(i,-1)} != 0, else
//   (W_{(i+1,-1)} * W_{(i-1,-1)})^{l_mod} * W_{(M*i + 2, -M)}
// Nonzero iff [i]P == Q (in the odd prime subgroup of order M = ell).

static ECC_BIG P131 net131_omega_from_triple(const Net131Context &ctx, const U131 &i, const P131 &um1,
                                             const P131 &u0, const P131 &up1)
{
    if (!p131_is_zero(u0)) return p131_zero();
    const P131 xv = p131_mul(up1, um1);
    const P131 c = p131_pow_u131(xv, ctx.l_mod);
    const I320 huge_a = i320_add_u64(i320_mul_u131(ctx.ell, i), 2ull);
    const I320 huge_b = i320_neg(i320_from_u131(ctx.ell));
    const P131 last = net131_eval_2d(ctx, huge_a, huge_b);
    return p131_mul(c, last);
}

ECC_HD P131 net131_omega(const Net131Context &ctx, const U131 &i, P131 *out_wi = nullptr)
{
    P131 um1, u0, up1;
    net131_eval_ray(ctx, i, &um1, &u0, &up1);
    if (out_wi) *out_wi = u0;
    return net131_omega_from_triple(ctx, i, um1, u0, up1);
}

// ---- Host-side Certicom public polynomial basis isomorphism bridge ---------
//
// Maps between Certicom's public polynomial basis F_2[t]/(t^131+t^13+t^2+t+1)
// (used in suite/src/cryptanalysis/ecc2k130_l12.rs) and packed131.h's
// polynomial basis, via the exact ONB root PUBLIC_POLYNOMIAL_ROOT_ONB.

struct CerticomBasisBridge {
    P131 cert_to_poly_cols[131]; // image of t^k in packed_poly
    P131 poly_to_cert_cols[131]; // image of packed_poly bit k in Certicom basis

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

    // Build both 131x131 linear maps and verify that t^131 + t^13 + t^2 + t + 1 == 0.
    bool init()
    {
        // Image of Certicom's public polynomial generator t in the permuted type-II ONB
        // (matching PUBLIC_POLYNOMIAL_ROOT_ONB in ecc2k130_index_calculus.rs).
        P131 root_onb = parse_hex_p131("55bced9c666b0fe76e49ce3445ba9eee7");
        P131 t = eccPacked131::toPolynomial131(root_onb);

        P131 pw = p131_one();
        for (int k = 0; k < 131; ++k) {
            cert_to_poly_cols[k] = pw;
            pw = p131_mul(pw, t);
        }
        // Verify minimal polynomial: t^131 + t^13 + t^2 + t + 1 == 0.
        P131 check = p131_add(pw, cert_to_poly_cols[13]);
        check = p131_add(check, cert_to_poly_cols[2]);
        check = p131_add(check, cert_to_poly_cols[1]);
        check = p131_add(check, cert_to_poly_cols[0]);
        if (!p131_is_zero(check)) return false;

        // Invert the 131x131 F_2 matrix by Gauss-Jordan elimination over P131 rows.
        // Rows are represented as 131-bit vectors: A[row] has col bit k = bit(row) of cert_to_poly_cols[k].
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
        // Columns of I are poly_to_cert_cols.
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

} // namespace ecdlp_net131
