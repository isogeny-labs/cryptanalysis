#pragma once
#include <cstdint>

// Polynomial coefficients / prime residues, least significant word first.
// Variable-time reference arithmetic for public test data.
#ifdef NET131_HOST
#    define NET_FN inline
#else
#    define NET_FN __host__ __device__ inline
#endif
namespace net131
{
using Word = std::uint64_t;
struct Element {
    Word lo, mid, hi;
};
struct Sample {
    Element a, b, c, value;
    signed char m, n;
};

NET_FN Element prime() { return {0x194c43186b3abc0bULL, 0x8e1d43f293469e33ULL, 4}; }
NET_FN Element invalid() { return {0, 0, 8}; }
NET_FN bool equal(Element a, Element b) { return a.lo == b.lo && a.mid == b.mid && a.hi == b.hi; }
NET_FN bool less(Element a, Element b)
{
    if (a.hi != b.hi) return a.hi < b.hi;
    if (a.mid != b.mid) return a.mid < b.mid;
    return a.lo < b.lo;
}
NET_FN bool canonical(Element a, bool fp) { return fp ? less(a, prime()) : a.hi < 8; }
NET_FN bool bit(Element a, int i)
{
    Word w = i < 64 ? a.lo : (i < 128 ? a.mid : a.hi);
    return (w >> (i % 64)) & 1;
}

// Inputs are reduced, so at most one subtraction is necessary.
NET_FN Element add_prime(Element a, Element b)
{
    Word lo = a.lo + b.lo;
    Word carry = lo < a.lo;
    Word mid = a.mid + b.mid;
    Word hi = a.hi + b.hi + (mid < a.mid);
    mid += carry;
    hi += mid < carry;
    Element sum = {lo, mid, hi};
    Element p = prime();
    if (less(sum, p)) return sum;
    Word borrow = lo < p.lo;
    // p.mid+1 fits in a word for this prime.
    return {lo - p.lo, mid - (p.mid + borrow), hi - p.hi - (mid < p.mid + borrow)};
}

// Fixed-width shift-and-add multiplication. In characteristic two a
// carry from bit 130 replaces z^131 by z^13 + z^2 + z + 1.
template <bool FP> NET_FN Element mul(Element a, Element b)
{
    Element r = {};
    for (int i = 0; i < 131; ++i) {
        if constexpr (FP) {
            if (bit(b, i)) r = add_prime(r, a);
            a = add_prime(a, a);
        } else {
            if (bit(b, i)) {
                r.lo ^= a.lo;
                r.mid ^= a.mid;
                r.hi ^= a.hi;
            }
            Word reduce = (a.hi & 4) ? 0x2007 : 0;
            a.hi = ((a.hi << 1) & 7) | (a.mid >> 63);
            a.mid = (a.mid << 1) | (a.lo >> 63);
            a.lo = (a.lo << 1) ^ reduce;
        }
    }
    return r;
}

template <bool FP> NET_FN Element inverse(Element a)
{
    // a^(q-2) for the selected field. Anchors are nonzero.
    Element e = prime();
    if constexpr (FP)
        e.lo -= 2;
    else
        e = {~Word(1), ~Word(0), 7};
    Element r = {1, 0, 0};
    for (int i = 130; i >= 0; --i) {
        r = mul<FP>(r, r);
        if (bit(e, i)) r = mul<FP>(r, a);
    }
    return r;
}

template <bool FP> NET_FN void factor(Element base, int exponent, Element &num, Element &den)
{
    Element &dst = exponent < 0 ? den : num;
    int e = exponent < 0 ? -exponent : exponent;
    while (e) {
        if (e & 1) dst = mul<FP>(dst, base);
        e >>= 1;
        if (e) base = mul<FP>(base, base);
    }
}

template <bool FP> NET_FN Element normalize(const Sample &s)
{
    if (equal(s.a, {}) || equal(s.b, {}) || equal(s.c, {}) || !canonical(s.a, FP) ||
        !canonical(s.b, FP) || !canonical(s.c, FP) || !canonical(s.value, FP))
        return invalid();
    const int m = s.m, n = s.n;
    Element num = s.value, den = {1, 0, 0};
    factor<FP>(s.a, m * (n - m), num, den);
    factor<FP>(s.b, n * (m - n), num, den);
    factor<FP>(s.c, -m * n, num, den);
    return equal(den, {1, 0, 0}) ? num : mul<FP>(num, inverse<FP>(den));
}

#ifndef NET131_HOST
template <bool FP> __global__ void normalize_net(const Sample *in, Element *out, unsigned count)
{
    unsigned i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < count) out[i] = normalize<FP>(in[i]);
}
#endif
} // namespace net131
#undef NET_FN
