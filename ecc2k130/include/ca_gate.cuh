/*
 * ca_gate.cuh - the two-half gate arithmetic for ECC2K-130, as device code.
 *
 * The gate rests on the complex multiplication of the curve.  For the
 * maximal order of discriminant -7, with phi^2 - phi + 2 = 0:
 *
 *   pi = u + v*phi   gives   pi + pibar = 2u + v = t,
 *                                pi*pibar = u^2 + u v + 2 v^2 = q,
 *   and beta = pi - 1 has   Norm(beta) = #E(F_q).
 *
 * The supplement writes beta = pi - 1 = u + v*alpha, so its u is shifted
 * by one; with beta's own u the norm is u^2 + u v + 2 v^2 = #E(F_q).
 *
 * A prime subgroup order n that splits in Q(sqrt(-7)) has integers a, b
 * with n = a^2 + a b + 2 b^2 and |a|, |b| about sqrt(n).  That is the
 * two halves: n = pi_sub * pibar_sub with pi_sub = a + b*phi.  It is
 * found by taking a root of x^2 - x + 2 = 0 mod n and Gauss-reducing the
 * rank-2 lattice {(a,b) : a + b x = 0 mod n}, whose reduced basis holds
 * a vector of norm exactly n.
 *
 * Coordinates are signed: for this curve one of the two coordinates of
 * each split is negative, so the norm form a^2 + a b + 2 b^2 is
 * evaluated on signed values.
 *
 * The file is valid C11 and valid CUDA C++, exactly like
 * include/packed131.h: under CUDA every function is __host__
 * __device__ __forceinline__, on the host it is static inline.  One
 * source, so the host reference and the device kernel cannot drift.
 *
 * The wide integers are 320-bit unsigned, little-endian limbs.  A product
 * is reduced modulo a 130-bit modulus by shift-and-subtract division: the
 * split is a once-per-instance computation, so clarity beats speed here,
 * and the search that follows is where the parallelism pays.
 */
#ifndef CA_GATE_CUH
#define CA_GATE_CUH

#include <stdint.h>
#include <math.h>

#if defined(__CUDACC__) || defined(__CUDA_ARCH__)
#    define CA_GATE_HD __host__ __device__ __forceinline__
#else
#    define CA_GATE_HD static inline
#endif

#define CA_GATE_LIMBS 5 /* 320 bits */

/* A 320-bit unsigned integer, little-endian limbs. */
typedef struct ca_u320 {
    uint64_t l[CA_GATE_LIMBS];
} ca_u320;

/* A signed 320-bit integer: a sign and a magnitude. */
typedef struct ca_s320 {
    int      neg;
    ca_u320  mag;
} ca_s320;

/* A lattice vector, as the pair of integer coordinates of a + b*phi. */
typedef struct ca_cm_vec {
    ca_s320 a;
    ca_s320 b;
} ca_cm_vec;

CA_GATE_HD ca_u320 ca_u320_zero(void)
{
    ca_u320 r;
    for (int i = 0; i < CA_GATE_LIMBS; i++) r.l[i] = 0;
    return r;
}

CA_GATE_HD ca_u320 ca_u320_from_u64(uint64_t v)
{
    ca_u320 r = ca_u320_zero();
    r.l[0] = v;
    return r;
}

CA_GATE_HD int ca_u320_is_zero(ca_u320 a)
{
    for (int i = 0; i < CA_GATE_LIMBS; i++)
        if (a.l[i]) return 0;
    return 1;
}

CA_GATE_HD int ca_u320_cmp(ca_u320 a, ca_u320 b)
{
    for (int i = CA_GATE_LIMBS - 1; i >= 0; i--) {
        if (a.l[i] != b.l[i]) return a.l[i] < b.l[i] ? -1 : 1;
    }
    return 0;
}

CA_GATE_HD int ca_u320_bitlen(ca_u320 a)
{
    for (int i = CA_GATE_LIMBS - 1; i >= 0; i--) {
        if (a.l[i]) {
            int n = 0;
            uint64_t w = a.l[i];
            while (w) {
                n++;
                w >>= 1;
            }
            return i * 64 + n;
        }
    }
    return 0;
}

CA_GATE_HD int ca_u320_bit(ca_u320 a, int i)
{
    if (i < 0 || i >= CA_GATE_LIMBS * 64) return 0;
    return (int)((a.l[i / 64] >> (i % 64)) & 1u);
}

CA_GATE_HD ca_u320 ca_u320_add(ca_u320 a, ca_u320 b)
{
    ca_u320 r;
    unsigned __int128 carry = 0;
    for (int i = 0; i < CA_GATE_LIMBS; i++) {
        unsigned __int128 s = (unsigned __int128)a.l[i] + b.l[i] + carry;
        r.l[i] = (uint64_t)s;
        carry = s >> 64;
    }
    return r;
}

CA_GATE_HD ca_u320 ca_u320_sub(ca_u320 a, ca_u320 b)
{
    ca_u320 r;
    unsigned __int128 borrow = 0;
    for (int i = 0; i < CA_GATE_LIMBS; i++) {
        unsigned __int128 s = (unsigned __int128)a.l[i] - b.l[i] - borrow;
        r.l[i] = (uint64_t)s;
        borrow = (s >> 64) ? 1 : 0;
    }
    return r;
}

CA_GATE_HD ca_u320 ca_u320_shl1(ca_u320 a)
{
    ca_u320 r = ca_u320_zero();
    uint64_t carry = 0;
    for (int i = 0; i < CA_GATE_LIMBS; i++) {
        r.l[i] = (a.l[i] << 1) | carry;
        carry = a.l[i] >> 63;
    }
    return r;
}

CA_GATE_HD ca_u320 ca_u320_shr1(ca_u320 a)
{
    ca_u320 r = ca_u320_zero();
    uint64_t carry = 0;
    for (int i = CA_GATE_LIMBS - 1; i >= 0; i--) {
        r.l[i] = (a.l[i] >> 1) | (carry << 63);
        carry = a.l[i] & 1u;
    }
    return r;
}

/* The full 640-bit product of two 320-bit values. */
typedef struct ca_u640 {
    uint64_t l[2 * CA_GATE_LIMBS];
} ca_u640;

CA_GATE_HD ca_u640 ca_u320_mul(ca_u320 a, ca_u320 b)
{
    ca_u640 r;
    for (int i = 0; i < 2 * CA_GATE_LIMBS; i++) r.l[i] = 0;
    for (int i = 0; i < CA_GATE_LIMBS; i++) {
        unsigned __int128 carry = 0;
        for (int j = 0; j < CA_GATE_LIMBS; j++) {
            unsigned __int128 t = (unsigned __int128)a.l[i] * b.l[j] + r.l[i + j] + carry;
            r.l[i + j] = (uint64_t)t;
            carry = t >> 64;
        }
        int k = i + CA_GATE_LIMBS;
        while (carry && k < 2 * CA_GATE_LIMBS) {
            unsigned __int128 t = (unsigned __int128)r.l[k] + carry;
            r.l[k] = (uint64_t)t;
            carry = t >> 64;
            k++;
        }
    }
    return r;
}

/* The low CA_GATE_LIMBS limbs of a product: exact when the operands are
 * small enough, which they are here (at most 130 bits each). */
CA_GATE_HD ca_u320 ca_u320_mul_low(ca_u320 a, ca_u320 b)
{
    ca_u640 p = ca_u320_mul(a, b);
    ca_u320 r = ca_u320_zero();
    for (int i = 0; i < CA_GATE_LIMBS; i++) r.l[i] = p.l[i];
    return r;
}

/* Reduce a 640-bit value modulo m by shift-and-subtract division. */
CA_GATE_HD ca_u320 ca_u320_mod640(ca_u640 x, ca_u320 m)
{
    ca_u320 rem = ca_u320_zero();
    for (int i = 2 * CA_GATE_LIMBS * 64 - 1; i >= 0; i--) {
        rem = ca_u320_shl1(rem);
        rem.l[0] |= (uint64_t)((x.l[i / 64] >> (i % 64)) & 1u);
        if (ca_u320_cmp(rem, m) >= 0) rem = ca_u320_sub(rem, m);
    }
    return rem;
}

CA_GATE_HD ca_u320 ca_u320_mod(ca_u320 a, ca_u320 m)
{
    ca_u640 p = ca_u320_mul(a, ca_u320_from_u64(1));
    return ca_u320_mod640(p, m);
}

CA_GATE_HD ca_u320 ca_u320_addmod(ca_u320 a, ca_u320 b, ca_u320 m)
{
    ca_u320 s = ca_u320_add(a, b);
    if (ca_u320_cmp(s, m) >= 0) s = ca_u320_sub(s, m);
    return s;
}

CA_GATE_HD ca_u320 ca_u320_mulmod(ca_u320 a, ca_u320 b, ca_u320 m)
{
    return ca_u320_mod640(ca_u320_mul(a, b), m);
}

CA_GATE_HD ca_u320 ca_u320_powmod(ca_u320 base, ca_u320 e, ca_u320 m)
{
    ca_u320 r = ca_u320_from_u64(1);
    ca_u320 b = ca_u320_mod(base, m);
    for (int i = ca_u320_bitlen(e) - 1; i >= 0; i--) {
        r = ca_u320_mulmod(r, r, m);
        if (ca_u320_bit(e, i)) r = ca_u320_mulmod(r, b, m);
    }
    return r;
}

/* Integer square root: the standard restoring algorithm.  `bit` walks down
 * the powers of four; the running remainder is n. */
CA_GATE_HD ca_u320 ca_u320_isqrt(ca_u320 n)
{
    ca_u320 res = ca_u320_zero();
    ca_u320 bit = ca_u320_from_u64(1);
    const ca_u320 four = ca_u320_from_u64(4);
    /* the largest power of four that is at most n */
    while (ca_u320_cmp(ca_u320_mul_low(bit, four), n) <= 0) bit = ca_u320_mul_low(bit, four);
    while (!ca_u320_is_zero(bit)) {
        const ca_u320 t = ca_u320_add(res, bit);
        if (ca_u320_cmp(n, t) >= 0) {
            n = ca_u320_sub(n, t);
            res = ca_u320_add(ca_u320_shr1(res), bit);
        } else {
            res = ca_u320_shr1(res);
        }
        bit = ca_u320_shr1(ca_u320_shr1(bit)); /* bit /= 4 */
    }
    return res;
}

/* ---------------- signed arithmetic ------------------------------------ */

CA_GATE_HD ca_s320 ca_s320_from(ca_u320 mag, int neg)
{
    ca_s320 r;
    r.mag = mag;
    r.neg = (neg && !ca_u320_is_zero(mag)) ? 1 : 0;
    return r;
}

CA_GATE_HD ca_s320 ca_s320_zero(void) { return ca_s320_from(ca_u320_zero(), 0); }

CA_GATE_HD ca_s320 ca_s320_neg(ca_s320 x)
{
    x.neg = x.neg ? 0 : 1;
    if (ca_u320_is_zero(x.mag)) x.neg = 0;
    return x;
}

CA_GATE_HD ca_s320 ca_s320_add(ca_s320 x, ca_s320 y)
{
    if (x.neg == y.neg) return ca_s320_from(ca_u320_add(x.mag, y.mag), x.neg);
    const int c = ca_u320_cmp(x.mag, y.mag);
    if (c == 0) return ca_s320_zero();
    if (c > 0) return ca_s320_from(ca_u320_sub(x.mag, y.mag), x.neg);
    return ca_s320_from(ca_u320_sub(y.mag, x.mag), y.neg);
}

CA_GATE_HD ca_s320 ca_s320_sub(ca_s320 x, ca_s320 y) { return ca_s320_add(x, ca_s320_neg(y)); }

CA_GATE_HD ca_s320 ca_s320_mul(ca_s320 x, ca_s320 y)
{
    return ca_s320_from(ca_u320_mul_low(x.mag, y.mag), x.neg ^ y.neg);
}

CA_GATE_HD int ca_s320_cmp_abs(ca_s320 x, ca_s320 y) { return ca_u320_cmp(x.mag, y.mag); }

/* Signed comparison. */
CA_GATE_HD int ca_s320_cmp(ca_s320 x, ca_s320 y)
{
    if (x.neg != y.neg) return x.neg ? -1 : 1;
    const int c = ca_u320_cmp(x.mag, y.mag);
    return x.neg ? -c : c;
}

/* ---------------- the CM norm form ------------------------------------ */

/*
 * Q(a,b) = a^2 + a b + 2 b^2, the norm of a + b*phi, on signed
 * coordinates.  Writing P = a^2 + 2 b^2 and C = |a b|, the result is
 * P + C when a and b have the same sign and P - C otherwise; P > C
 * always, so the value is positive.
 */
CA_GATE_HD ca_u320 ca_cm_norm(ca_s320 a, ca_s320 b)
{
    ca_u320 aa = ca_u320_mul_low(a.mag, a.mag);
    ca_u320 bb = ca_u320_mul_low(b.mag, b.mag);
    ca_u320 ab = ca_u320_mul_low(a.mag, b.mag);
    /* P = aa + 2 bb */
    ca_u320 p = ca_u320_zero();
    {
        unsigned __int128 carry = 0;
        for (int i = 0; i < CA_GATE_LIMBS; i++) {
            unsigned __int128 t = (unsigned __int128)aa.l[i] + 2u * (unsigned __int128)bb.l[i] + carry;
            p.l[i] = (uint64_t)t;
            carry = t >> 64;
        }
    }
    if (a.neg == b.neg) return ca_u320_add(p, ab);
    return ca_u320_sub(p, ab);
}

/* The polar form B((a,b),(c,d)) = 2ac + ad + bc + 4bd, on signed values. */
CA_GATE_HD ca_s320 ca_cm_polar(ca_s320 a, ca_s320 b, ca_s320 c, ca_s320 d)
{
    ca_s320 ac = ca_s320_mul(a, c);
    ca_s320 ad = ca_s320_mul(a, d);
    ca_s320 bc = ca_s320_mul(b, c);
    ca_s320 bd = ca_s320_mul(b, d);
    ca_s320 two_ac = ca_s320_from(ca_u320_add(ac.mag, ac.mag), ac.neg);
    ca_s320 four_bd = ca_s320_from(ca_u320_add(ca_u320_add(bd.mag, bd.mag),
                                                ca_u320_add(bd.mag, bd.mag)),
                                   bd.neg);
    return ca_s320_add(ca_s320_add(two_ac, ad), ca_s320_add(bc, four_bd));
}

/* Twice the norm: the reduction metric of the Gauss algorithm. */
CA_GATE_HD ca_u320 ca_cm_q2(ca_cm_vec v)
{
    ca_u320 n = ca_cm_norm(v.a, v.b);
    return ca_u320_add(n, n);
}

/* ---------------- modular square root --------------------------------- */

/* A square root of `a` modulo the odd prime `p`, or zero if there is
 * none.  Tonelli-Shanks, with the usual search for a non-residue. */
CA_GATE_HD ca_u320 ca_sqrt_mod_prime(ca_u320 a, ca_u320 p)
{
    ca_u320 zero = ca_u320_zero();
    const ca_u320 one = ca_u320_from_u64(1);
    if (ca_u320_cmp(a, zero) == 0) return zero;
    ca_u320 pm1 = ca_u320_sub(p, one);

    /* p - 1 = q * 2^s with q odd */
    ca_u320 q = pm1;
    int s = 0;
    while (!((q.l[0] & 1u))) {
        uint64_t carry = 0;
        for (int i = CA_GATE_LIMBS - 1; i >= 0; i--) {
            uint64_t nc = q.l[i] & 1u;
            q.l[i] = (q.l[i] >> 1) | (carry << 63);
            carry = nc;
        }
        s++;
    }
    if (s == 1) {
        /* p = 3 mod 4: the root is a^((p+1)/4) */
        ca_u320 e = ca_u320_add(pm1, ca_u320_from_u64(2)); /* p+1 */
        e = ca_u320_shr1(e);
        e = ca_u320_shr1(e); /* (p+1)/4 */
        return ca_u320_powmod(a, e, p);
    }
    /* a quadratic non-residue z */
    ca_u320 z = ca_u320_from_u64(2);
    ca_u320 half = ca_u320_shr1(pm1);
    while (ca_u320_cmp(ca_u320_powmod(z, half, p), pm1) != 0) z = ca_u320_add(z, one);

    ca_u320 c = ca_u320_powmod(z, q, p);
    ca_u320 t = ca_u320_powmod(a, q, p);
    ca_u320 e2 = ca_u320_shr1(ca_u320_add(q, one));
    ca_u320 r = ca_u320_powmod(a, e2, p);
    int m = s;
    while (ca_u320_cmp(t, one) != 0) {
        int i = 0;
        ca_u320 t2 = t;
        while (ca_u320_cmp(t2, one) != 0) {
            t2 = ca_u320_mulmod(t2, t2, p);
            i++;
            if (i > m) return zero; /* not a square */
        }
        ca_u320 b = c;
        for (int k = 0; k < m - i - 1; k++) b = ca_u320_mulmod(b, b, p);
        ca_u320 b2 = ca_u320_mulmod(b, b, p);
        t = ca_u320_mulmod(t, b2, p);
        c = b2;
        r = ca_u320_mulmod(r, b, p);
        m = i;
    }
    return r;
}

/* ---------------- the two splits -------------------------------------- */

/* The result of the subgroup split: n = a^2 + a b + 2 b^2. */
typedef struct ca_cm_subgroup {
    ca_s320 a;
    ca_s320 b;
    int     ok;
} ca_cm_subgroup;

/* The result of the Frobenius split: pi = u + v*phi. */
typedef struct ca_cm_frobenius {
    ca_s320 u;
    ca_s320 v;
    int     ok;
} ca_cm_frobenius;

/*
 * Split the prime subgroup order n into its two conjugate halves:
 * n = a^2 + a b + 2 b^2 with |a|, |b| about sqrt(n).  Returns ok = 0
 * when n does not split in Q(sqrt(-7)).
 */
CA_GATE_HD ca_cm_subgroup ca_cm_split_subgroup(ca_u320 n)
{
    ca_cm_subgroup out;
    out.a = ca_s320_zero();
    out.b = ca_s320_zero();
    out.ok = 0;

    const ca_u320 one = ca_u320_from_u64(1);
    const ca_u320 seven = ca_u320_from_u64(7);
    /* -7 mod n is (n-7), not the 320-bit wrap of -7: 2^320 is not 0 mod n. */
    ca_u320 r = ca_sqrt_mod_prime(ca_u320_sub(n, seven), n);
    if (ca_u320_is_zero(r)) return out;

    /* The roots of x^2 - x + 2 = 0 are (1 +- r)/2. */
    ca_u320 inv2 = ca_u320_shr1(ca_u320_add(n, one)); /* (n+1)/2 = 2^{-1} mod n */
    ca_u320 x = ca_u320_mulmod(ca_u320_add(one, r), inv2, n);
    {
        ca_u320 v = ca_u320_addmod(ca_u320_sub(ca_u320_mulmod(x, x, n), x), ca_u320_from_u64(2), n);
        if (!ca_u320_is_zero(v)) x = ca_u320_mulmod(ca_u320_sub(one, r), inv2, n);
    }

    /* Gauss-reduce the lattice {(a,b) : a + b x = 0 mod n}, basis (n,0)
     * and (-x,1), under the norm Q2 = 2(a^2 + a b + 2 b^2). */
    ca_cm_vec v1, v2;
    v1.a = ca_s320_from(n, 0);
    v1.b = ca_s320_zero();
    v2.a = ca_s320_neg(ca_s320_from(x, 0)); /* -x, by sign, not by bit wrap */
    v2.b = ca_s320_from(one, 0);
    for (int iter = 0; iter < 8192; iter++) {
        if (ca_u320_cmp(ca_cm_q2(v2), ca_cm_q2(v1)) < 0) {
            ca_cm_vec tmp = v1;
            v1 = v2;
            v2 = tmp;
        }
        ca_u320 q1 = ca_cm_q2(v1);
        ca_s320 num = ca_cm_polar(v1.a, v1.b, v2.a, v2.b);
        /* m = round(num / q1) */
        ca_s320 an = num.neg ? ca_s320_neg(num) : num;
        ca_u320 quo = ca_u320_zero(), rem = ca_u320_zero();
        for (int i = ca_u320_bitlen(an.mag) - 1; i >= 0; i--) {
            rem = ca_u320_shl1(rem);
            rem.l[0] |= (uint64_t)ca_u320_bit(an.mag, i);
            if (ca_u320_cmp(rem, q1) >= 0) {
                rem = ca_u320_sub(rem, q1);
                quo = ca_u320_add(ca_u320_shl1(quo), one);
            }
        }
        if (ca_u320_cmp(rem, ca_u320_sub(ca_u320_sub(q1, rem), rem)) > 0) quo = ca_u320_add(quo, one);
        ca_s320 m = ca_s320_from(quo, num.neg);
        if (ca_s320_cmp_abs(m, ca_s320_zero()) == 0) break;
        v2.a = ca_s320_sub(v2.a, ca_s320_mul(m, v1.a));
        v2.b = ca_s320_sub(v2.b, ca_s320_mul(m, v1.b));
    }

    if (ca_u320_cmp(ca_cm_norm(v1.a, v1.b), n) == 0) {
        out.a = v1.a;
        out.b = v1.b;
        out.ok = 1;
    } else if (ca_u320_cmp(ca_cm_norm(v2.a, v2.b), n) == 0) {
        out.a = v2.a;
        out.b = v2.b;
        out.ok = 1;
    }
    return out;
}

/*
 * The Frobenius split: pi = u + v*phi with 2u + v = t and
 * u^2 + u v + 2 v^2 = q.  The discriminant is t^2 - 4q = -7 v^2, so
 * v = sqrt(-(t^2 - 4q) / 7).
 */
CA_GATE_HD ca_cm_frobenius ca_cm_split_frobenius(ca_u320 q, ca_s320 t)
{
    ca_cm_frobenius out;
    out.u = ca_s320_zero();
    out.v = ca_s320_zero();
    out.ok = 0;
    const ca_u320 one = ca_u320_from_u64(1);
    const ca_u320 seven = ca_u320_from_u64(7);

    ca_u320 t2 = ca_u320_mul_low(t.mag, t.mag);
    ca_u320 four_q = ca_u320_add(q, ca_u320_add(q, ca_u320_add(q, q)));
    /* Disc = t^2 - 4q is negative here, so |Disc| = 4q - t^2.  Working
     * with the magnitude avoids the 320-bit wrap of a negative value. */
    ca_u320 abs_disc;
    if (ca_u320_cmp(four_q, t2) >= 0) {
        abs_disc = ca_u320_sub(four_q, t2);
    } else {
        abs_disc = ca_u320_sub(t2, four_q);
    }
    if (ca_u320_cmp(abs_disc, seven) < 0) return out;

    /* rad = |Disc| / 7, exactly */
    ca_u320 rad = ca_u320_zero();
    {
        uint64_t rem = 0;
        for (int i = CA_GATE_LIMBS - 1; i >= 0; i--) {
            unsigned __int128 cur = ((unsigned __int128)rem << 64) | abs_disc.l[i];
            rad.l[i] = (uint64_t)(cur / 7);
            rem = (uint64_t)(cur % 7);
        }
        if (rem) return out;
    }
    ca_u320 vmag = ca_u320_isqrt(rad);
    if (ca_u320_cmp(ca_u320_mul_low(vmag, vmag), rad) != 0) return out;

    /* u = (t - v)/2; if that is not an integer, take u = (t + v)/2 with v
     * negated.  Either way 2u + v = t and the norm is q. */
    ca_s320 v = ca_s320_from(vmag, 0);
    ca_s320 num = ca_s320_sub(t, v);
    if (num.mag.l[0] & 1u) {
        v = ca_s320_neg(v);
        num = ca_s320_sub(t, v);
        if (num.mag.l[0] & 1u) return out;
    }
    /* divide the magnitude by two, keeping the sign */
    /* the magnitude, shifted right by one: the carry must travel from the
     * higher limb down, which is what ca_u320_shr1 does */
    ca_u320 half = ca_u320_shr1(num.mag);
    ca_s320 u = ca_s320_from(half, num.neg);
    /* 2u + v must be t; if the sign of u is wrong, flip it. */
    if (ca_s320_cmp(ca_s320_add(ca_s320_add(u, u), v), t) != 0) {
        u = ca_s320_neg(u);
        if (ca_s320_cmp(ca_s320_add(ca_s320_add(u, u), v), t) != 0) return out;
    }
    if (ca_u320_cmp(ca_cm_norm(u, v), q) != 0) return out;
    out.u = u;
    out.v = v;
    out.ok = 1;
    return out;
}

/* ---------------- gate bookkeeping ------------------------------------- */

/*
 * The Frobenius exponent D_v = sum_j v_j^2 - sum_{i<j} v_i v_j of the
 * supplement's Frobenius blocks.
 */
CA_GATE_HD long long ca_gate_d_v(const long long *v, int n)
{
    long long sum_sq = 0, sum_pair = 0;
    for (int j = 0; j < n; j++) sum_sq += v[j] * v[j];
    for (int i = 0; i < n; i++)
        for (int j = i + 1; j < n; j++) sum_pair += v[i] * v[j];
    return sum_sq - sum_pair;
}

/*
 * The roadmap's cost model: min_t max{A/t + v t, R/t}.  For (6, 1/2, 12)
 * it gives sqrt(12) and for (3, 1/2, 6) it gives sqrt(6).  Returns the
 * constant; the minimiser is written to *t_out when it is not null.
 */
CA_GATE_HD double ca_cost_constant(double a, double v, double r, double *t_out)
{
    double c, t;
    if (r <= 2.0 * a) {
        t = sqrt(a / v);
        c = 2.0 * sqrt(a * v);
    } else {
        t = sqrt((r - a) / v);
        c = r * sqrt(v / (r - a));
    }
    if (t_out) *t_out = t;
    return c;
}

#endif /* CA_GATE_CUH */
