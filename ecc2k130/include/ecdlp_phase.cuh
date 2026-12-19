// ecdlp_phase.cuh - the auxiliary-prime phase sum of the verified
// elliptic-curve discrete-logarithm algorithm.
//
// Background.  Zhang, "A machine-checked subexponential algorithm for
// elliptic curve discrete logarithms" (16 December 2026), Section 6, reduces
// the scalar box sum
//
//     S = sum_{z in B} prod_rho a_rho^{Q_rho(z)}                      (6.3)
//
// over the curve field K to an odd auxiliary prime l != p.  Writing each
// a_rho in K as its h coordinate digits gives a polynomial A_rho(Y) in
// Z[Y], and the sum is recovered from the coefficients of
//
//     Z(Y) = sum_{z in B} prod_rho A_rho(Y)^{Q_rho(z)+1}
//
// by Fourier inversion in F_l (Section 6.4).  That inversion needs, for each
// x in F_l^*, the value of the box sum at x.  The paper does it by taking
// a generator gamma of F_l^*, writing a_rho(x) = gamma^{v_rho}, and forming
//
//     Phi(z) = sum_rho v_rho (Q_rho(z) + 1)     (mod m = l-1)          (6.4)
//
// so that the box sum becomes the single quadratic phase
//
//     sum_{z in B} gamma^{Phi(z)}   in F_l.
//
// Phi is an integer linear combination of the quadratic forms Q_rho, so it
// is itself one quadratic form in the box digits.  That reduction is the
// reason the inner loop is a single exponentiation per box point rather
// than one per (rho, point), and it is what this file implements.
//
// The box B is the digit box [0,L)^a of Section 5.1: its side lengths are
// at most L = 2*K0 + B + 2 and its dimension a is at most 8d-1.
//
// The kernel is exact: it evaluates the sum over F_l with no floating
// point and no approximation, so it can be checked against a direct
// reference.  The paper's Section 7 approximation is a different (and
// larger) regime, where the box is far too big to sum directly; that
// routine is not part of this file.
//
// This header is valid C++ and valid CUDA C++, exactly like
// include/packed131.h, so the host reference and the device kernel share
// every helper.

#pragma once

#include <stdint.h>

#include "bitslice.h"

// One quadratic form in a box variables, reduced mod m = l-1:
//
//   Phi(z) = e + sum_j d[j] z_j^2 + sum_{j<k} c[j*a + k] z_j z_k   (mod m)
//
// z_j ranges over [0, L).  The c array is row-major and symmetric; only the
// entries with j < k are read.  All coefficients are already reduced mod m.
struct EcdlpPhaseForm {
    int      a;      // number of box coordinates
    uint32_t l;      // odd prime modulus
    uint32_t m;      // l-1, the modulus of the exponents
    uint32_t gamma;  // generator of F_l^*
    uint32_t e;      // constant term
    const uint32_t *d; // a diagonal coefficients
    const uint32_t *c; // a*a off-diagonal coefficients
};

// ---- small modular helpers ------------------------------------------------

ECC_HD uint32_t ecdlp_mod_mul(uint32_t x, uint32_t y, uint32_t l)
{
    return (uint32_t)(((uint64_t)x * (uint64_t)y) % (uint64_t)l);
}

ECC_HD uint32_t ecdlp_mod_pow(uint32_t b, uint32_t e, uint32_t l)
{
    uint64_t r = 1, x = b;
    while (e) {
        if (e & 1u) r = r * x % l;
        x = x * x % l;
        e >>= 1;
    }
    return (uint32_t)r;
}

// Exponent reduction is mod m = l-1; the caller passes an exponent already
// reduced mod m.
ECC_HD uint32_t ecdlp_mod_pow_m(uint32_t b, uint32_t e, const struct EcdlpPhaseForm *f)
{
    return ecdlp_mod_pow(b, e % f->m, f->l);
}

// ---- the exact phase sum ---------------------------------------------------

// The value of Phi(z) for one point, mod m.
ECC_HD uint32_t ecdlp_phase_eval(const struct EcdlpPhaseForm *f, const uint32_t *z)
{
    uint64_t acc = f->e;
    for (int j = 0; j < f->a; j++) {
        uint64_t zj = z[j];
        acc += (uint64_t)f->d[j] * zj * zj;
    }
    for (int j = 0; j < f->a; j++) {
        uint64_t zj = z[j];
        for (int k = j + 1; k < f->a; k++) {
            acc += (uint64_t)f->c[(size_t)j * f->a + k] * zj * z[k];
        }
    }
    return (uint32_t)(acc % f->m);
}

// The host reference: enumerate every point of the box and accumulate
// gamma^{Phi(z)}.  Deliberately the dumbest possible implementation, so
// that it is an independent check on the device kernel rather than a copy
// of it.
ECC_HD uint32_t ecdlp_phase_sum_ref(const struct EcdlpPhaseForm *f, uint32_t L)
{
    if (f->a <= 0 || L == 0) return 0;
    uint32_t z[64];
    for (int j = 0; j < f->a; j++) z[j] = 0;
    uint64_t total = 1;
    for (int j = 0; j < f->a; j++) total *= L;
    uint32_t acc = 0;
    for (uint64_t n = 0; n < total; n++) {
        uint32_t term = ecdlp_mod_pow_m(f->gamma, ecdlp_phase_eval(f, z), f);
        acc += term;
        if (acc >= f->l) acc -= f->l;
        // odometer over the box digits, last one fastest
        for (int j = f->a - 1; j >= 0; j--) {
            if (++z[j] < L) break;
            z[j] = 0;
        }
    }
    return acc;
}

// The value of the box sum at zero: every term is gamma^{Phi(0)} with
// Phi(0) = e, so the sum is L^a * gamma^e.  Used as a structural check.
ECC_HD uint32_t ecdlp_phase_sum_at_zero(const struct EcdlpPhaseForm *f, uint32_t L)
{
    uint64_t n = 1;
    for (int j = 0; j < f->a; j++) n *= L;
    uint32_t g = ecdlp_mod_pow_m(f->gamma, f->e, f);
    uint32_t acc = 0;
    for (uint64_t i = 0; i < n % f->l; i++) {
        acc += g;
        if (acc >= f->l) acc -= f->l;
    }
    return acc;
}

// ---- the collapse -----------------------------------------------------------
//
// Section 6.4 writes a_rho(x) = gamma^{v_rho} and forms
//
//     Phi(z) = sum_rho v_rho (Q_rho(z) + 1)   (mod m).
//
// Since each Q_rho is an integer quadratic form in the box digits, Phi is
// one quadratic form too.  This routine performs that collapse: it takes
// the s1 forms Q_rho and their discrete-log weights v_rho and returns the
// combined form.
//
// The "+1" of the paper contributes sum_rho v_rho to the constant term.
struct EcdlpPhaseWeights {
    int      s;      // number of forms
    int      a;      // box dimension
    uint32_t m;      // exponent modulus l-1
    const uint32_t *v;    // s weights
    const uint32_t *e;    // s constant terms
    const uint32_t *diag; // s*a diagonal coefficients, form-major
    const uint32_t *off;  // s*a*a off-diagonal coefficients, form-major
};

// Combines the s forms with the weights v into one form.  `d` must hold a
// entries and `c` a*a entries.  Returns 0 on success, -1 on a bad shape.
static inline int ecdlp_phase_collapse(const struct EcdlpPhaseWeights *w, uint32_t *eout,
                                        uint32_t *d, uint32_t *c)
{
    if (!w || w->s <= 0 || w->a <= 0) return -1;
    if (!w->v || !w->e || !w->diag || !w->off || !eout || !d || !c) return -1;
    const int s = w->s, a = w->a;
    const uint32_t m = w->m ? w->m : 1u;

    uint64_t eacc = 0;
    for (int i = 0; i < a; i++) d[i] = 0;
    for (size_t i = 0; i < (size_t)a * (size_t)a; i++) c[i] = 0;

    for (int r = 0; r < s; r++) {
        const uint32_t v = w->v[r] % m;
        const uint32_t *dr = w->diag + (size_t)r * a;
        const uint32_t *cr = w->off + (size_t)r * a * a;
        // The paper's "+1" adds one to the constant of every form.
        eacc += (uint64_t)v * (uint64_t)(w->e[r] % m + 1u);
        for (int i = 0; i < a; i++) {
            d[i] = (uint32_t)(((uint64_t)d[i] + (uint64_t)v * dr[i]) % m);
            for (int j = i + 1; j < a; j++) {
                size_t k = (size_t)i * a + j;
                c[k] = (uint32_t)(((uint64_t)c[k] + (uint64_t)v * cr[k]) % m);
            }
        }
    }
    // c is read as c[i*a+j] for i<j only; the transpose is left zero.
    *eout = (uint32_t)(eacc % m);
    return 0;
}



// ---- the persistent device context -----------------------------------------
//
// A one-shot call allocates and frees the device buffers, which costs about
// 4.7 ms per call on this host: the driver synchronises on cudaFree, so the
// allocation dominates every small sum.  A context keeps the buffers alive
// and leaves only the kernel launch in the per-call path.
//
// The context is sized for a maximum box dimension and side length; a call
// that needs more must fail rather than grow.
struct EcdlpPhaseCtx;

#ifdef __cplusplus
extern "C" {
#endif

// Create a context for a device, boxes of dimension up to `a` and side up to
// `L`.  Returns NULL on failure.
struct EcdlpPhaseCtx *ecdlp_phase_ctx_create(int device, int a, uint32_t L);
void ecdlp_phase_ctx_destroy(struct EcdlpPhaseCtx *ctx);

// Evaluate the sum with a context.  Returns 0 on success, negative on error.
int ecdlp_phase_sum_ctx(struct EcdlpPhaseCtx *ctx, const struct EcdlpPhaseForm *f, uint32_t L,
                        uint32_t *out_sum);

#ifdef __cplusplus
}
#endif

// ---- the batched evaluation -------------------------------------------------
//
// Section 6.4 needs the box sum at every node x of the auxiliary prime, so
// one launch per x would be hopeless: the launch alone costs more than the
// sum.  The batched entry point evaluates a whole batch of forms in one
// launch, one block row per form.
//
// All forms in a batch share the modulus l, the exponent modulus m and the
// generator gamma; they differ in their coefficients, because they come from
// different discrete-log weights v_rho.

struct EcdlpPhaseBatch {
    int      n;        // number of forms
    int      a;        // box dimension
    uint32_t L;        // side length
    uint32_t l;        // odd prime modulus
    uint32_t m;        // l-1
    uint32_t gamma;    // generator of F_l^*
    const uint32_t *d; // n*a diagonal coefficients, form-major
    const uint32_t *c; // n*a*a off-diagonal coefficients, form-major
    const uint32_t *e; // n constant terms
};

#ifdef __cplusplus
extern "C" {
#endif

// Evaluate n forms in one launch.  `out` receives n sums.  Returns 0 on
// success, negative on error.
int ecdlp_phase_sum_batch(const struct EcdlpPhaseBatch *b, uint32_t *out);

#ifdef __cplusplus
}
#endif
