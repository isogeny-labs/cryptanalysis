#pragma once

// Fixed GF(16) fixture format. Indices are signed bytes, values are nibbles.
namespace net16
{
struct Sample {
    unsigned char a, b, c;
    signed char m, n;
    unsigned char value;
};

#ifdef NET16_HOST
#    define NET16_FN inline
#else
#    define NET16_FN __device__ inline
#endif

// Reduce after each shift, independently of Rust's polynomial long division.
NET16_FN unsigned mul(unsigned x, unsigned y)
{
    unsigned p = 0;
    for (int i = 0; i < 4; ++i) {
        if (y & 1) p ^= x;
        x = (x << 1) ^ ((x & 8) ? 0x13 : 0);
        y >>= 1;
    }
    return p;
}

NET16_FN unsigned power(unsigned base, int exponent)
{
    unsigned p = 1;
    int e = exponent % 15;
    if (e < 0) e += 15;
    while (e-- > 0) p = mul(p, base);
    return p;
}

// Apply a^(mn-m²) b^(mn-n²) c^(-mn). Reserve 16 for invalid input.
NET16_FN unsigned char normalize(Sample s)
{
    if (!s.a || !s.b || !s.c || (s.a | s.b | s.c | s.value) > 15) return 16;
    const int m = s.m, n = s.n;
    unsigned p = mul(s.value, power(s.a, m * (n - m)));
    p = mul(p, power(s.b, n * (m - n)));
    return static_cast<unsigned char>(mul(p, power(s.c, -m * n)));
}
#undef NET16_FN

#ifndef NET16_HOST
extern "C" __global__ void normalize_gf16(const Sample *in, unsigned char *out, unsigned count)
{
    const unsigned i = blockIdx.x * blockDim.x + threadIdx.x;
    if (i < count) out[i] = normalize(in[i]);
}
#endif
} // namespace net16
