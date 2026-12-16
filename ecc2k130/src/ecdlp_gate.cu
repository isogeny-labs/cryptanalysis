/*
 * ecdlp_gate.cu - the two-half gate on the Certicom ECC2K-130 challenge.
 *
 * The device code is the shared header include/ca_gate.cuh, which is valid
 * C11 and valid CUDA C++; this file adds the launch shim and the driver
 * that runs the gate against the challenge instance.
 *
 * What is computed here:
 *
 *   1. The CM Frobenius split of the curve: pi = u + v*phi with
 *      2u + v = t and u^2 + u v + 2 v^2 = q, whose norm of pi - 1 is
 *      #E(F_q).
 *
 *   2. The CM split of the prime subgroup order n: n = a^2 + a b + 2 b^2
 *      with |a|, |b| about sqrt(n).  These are the two conjugate halves
 *      of the challenge's subgroup order.
 *
 *   3. The cost model, so the constant that the two-half gate would buy
 *      is computed rather than asserted.
 *
 * What is NOT computed here: the gate identity W_{M v} = zeta^{1-D_v}
 * J(v) W_v.  That needs the elliptic net at the challenge's index sizes,
 * which is the net module's job; this file supplies its arithmetic input.
 * The device result is compared with the host reference on every run, so
 * the two cannot drift.
 */

#include <cuda_runtime.h>

#include <cstdio>
#include <cstdlib>
#include <cstring>

#include "ca_gate.cuh"

/* ---------------- the challenge instance ------------------------------- */

/* ECC2K-130: y^2 + x y = x^3 + 1 over F_2(131), the Certicom challenge
 * curve.  q = 2^131, trace t = -22283658519494248867, group order
 * 4n with n = 680564733841876926932320129493409985129 prime. */
static const char *ECC2K_Q_DEC = "2722258935367507707706996859454145691648";      /* 2^131 */
static const char *ECC2K_T_DEC = "-22283658519494248867";                        /* trace */
static const char *ECC2K_N_DEC = "680564733841876926932320129493409985129";       /* subgroup */
static const char *ECC2K_ORDER_DEC = "2722258935367507707729280517973639940516"; /* 4n */
/* The catalogue's Frobenius discriminant t^2 - 4q, an anchor from outside
 * this code: ecdb curve ECC2K-130, frobenius.frobenius_discriminant. */
static const char *ECC2K_DISC_DEC = "10392474304456602211515481859928051982903"; /* |disc| */

/* ---------------- helpers ---------------------------------------------- */

/* Parse a decimal string into a 320-bit magnitude.  Host only. */
static ca_u320 u320_from_dec(const char *s)
{
    ca_u320 r = ca_u320_zero();
    while (*s == '-') s++;
    for (; *s; s++) {
        r = ca_u320_mul_low(r, ca_u320_from_u64(10));
        r = ca_u320_add(r, ca_u320_from_u64((uint64_t)(*s - '0')));
    }
    return r;
}

/* Parse a decimal string into a signed 320-bit value.  Host only. */
static ca_s320 s320_from_dec(const char *s)
{
    int neg = 0;
    if (*s == '-') {
        neg = 1;
        s++;
    }
    return ca_s320_from(u320_from_dec(s), neg);
}

/* Print a signed 320-bit value as hex limbs. */
static void print_s320(const char *label, ca_s320 v)
{
    printf("%s%s0x%016llx%016llx%016llx%016llx%016llx", label, v.neg ? "-" : "",
           (unsigned long long)v.mag.l[4], (unsigned long long)v.mag.l[3],
           (unsigned long long)v.mag.l[2], (unsigned long long)v.mag.l[1],
           (unsigned long long)v.mag.l[0]);
}

/* Print a 320-bit value as hex limbs. */
static void print_u320(const char *label, ca_u320 v)
{
    printf("%s0x%016llx%016llx%016llx%016llx%016llx", label, (unsigned long long)v.l[4],
           (unsigned long long)v.l[3], (unsigned long long)v.l[2], (unsigned long long)v.l[1],
           (unsigned long long)v.l[0]);
}

/* ---------------- the kernel ------------------------------------------ */

struct CaGateArgs {
    ca_u320 q;
    ca_s320 t;
    ca_u320 n;
};

/* One thread does the whole thing: the split is a once-per-instance
 * computation, so the parallelism here is over the two independent
 * splits rather than over a search. */
__global__ void ca_cm_split_kernel(CaGateArgs args, ca_cm_frobenius *frobenius,
                                    ca_cm_subgroup *subgroup)
{
    *frobenius = ca_cm_split_frobenius(args.q, args.t);
    *subgroup = ca_cm_split_subgroup(args.n);
}

/* ---------------- the driver ------------------------------------------ */

extern "C" {
int ca_gate_split_cuda(const ca_u320 *q, const ca_s320 *t, const ca_u320 *n, int device,
                       ca_cm_frobenius *frobenius, ca_cm_subgroup *subgroup);
}

int ca_gate_split_cuda(const ca_u320 *q, const ca_s320 *t, const ca_u320 *n, int device,
                       ca_cm_frobenius *frobenius, ca_cm_subgroup *subgroup)
{
    cudaError_t err = cudaSetDevice(device);
    if (err != cudaSuccess) return -1;
    CaGateArgs args;
    args.q = *q;
    args.t = *t;
    args.n = *n;
    ca_cm_frobenius *d_f = nullptr;
    ca_cm_subgroup *d_s = nullptr;
    if (cudaMalloc(&d_f, sizeof(*d_f)) != cudaSuccess) return -2;
    if (cudaMalloc(&d_s, sizeof(*d_s)) != cudaSuccess) {
        cudaFree(d_f);
        return -2;
    }
    ca_cm_split_kernel<<<1, 1>>>(args, d_f, d_s);
    err = cudaGetLastError();
    if (err == cudaSuccess) err = cudaDeviceSynchronize();
    if (err == cudaSuccess) {
        err = cudaMemcpy(frobenius, d_f, sizeof(*d_f), cudaMemcpyDeviceToHost);
        if (err == cudaSuccess)
            err = cudaMemcpy(subgroup, d_s, sizeof(*d_s), cudaMemcpyDeviceToHost);
    }
    cudaFree(d_f);
    cudaFree(d_s);
    return err == cudaSuccess ? 0 : -3;
}

int main(int argc, char **argv)
{
    int device = (argc > 1) ? atoi(argv[1]) : 0;
    int dev_count = 0;
    if (cudaGetDeviceCount(&dev_count) != cudaSuccess || dev_count == 0) {
        printf("no CUDA device\n");
        return 2;
    }

    const ca_u320 q = u320_from_dec(ECC2K_Q_DEC);
    const ca_s320 t = s320_from_dec(ECC2K_T_DEC);
    const ca_u320 n = u320_from_dec(ECC2K_N_DEC);
    const ca_u320 order = u320_from_dec(ECC2K_ORDER_DEC);

    int failures = 0;
    printf("Certicom ECC2K-130 challenge: y^2 + xy = x^3 + 1 over F_2(131)\n");
    printf("  device            : %d of %d\n", device, dev_count);
    print_u320("  q = 2^131         : ", q);
    printf("\n  t                 : ");
    print_s320("", t);
    printf("\n");
    print_u320("  #E = 4n           : ", order);
    printf("\n");
    print_u320("  n (prime)         : ", n);
    printf("\n\n");

    /* Host reference. */
    const ca_cm_frobenius hf = ca_cm_split_frobenius(q, t);
    const ca_cm_subgroup hs = ca_cm_split_subgroup(n);

    /* Device. */
    ca_cm_frobenius df;
    ca_cm_subgroup ds;
    memset(&df, 0, sizeof(df));
    memset(&ds, 0, sizeof(ds));
    const int rc = ca_gate_split_cuda(&q, &t, &n, device, &df, &ds);
    if (rc != 0) {
        printf("device split failed: rc=%d\n", rc);
        return 2;
    }

    printf("\n0. External anchor: the catalogue's Frobenius discriminant\n");
    {
        ca_u320 t2 = ca_u320_mul_low(t.mag, t.mag);
        ca_u320 four_q = ca_u320_add(q, ca_u320_add(q, ca_u320_add(q, q)));
        /* t^2 - 4q is negative here, so the magnitudes are compared: the
         * catalogue's frobenius_discriminant is negative and the decimal
         * parser keeps magnitudes. */
        ca_u320 abs_disc = ca_u320_sub(four_q, t2);
        ca_u320 want = u320_from_dec(ECC2K_DISC_DEC);
        printf("   |t^2 - 4q| == |ecdb's frobenius_discriminant| ? %s\n",
               ca_u320_cmp(abs_disc, want) == 0 ? "yes" : "NO");
        if (ca_u320_cmp(abs_disc, want) != 0) failures++;
    }

    printf("\n1. CM Frobenius split: pi = u + v*phi, phi^2 - phi + 2 = 0\n");
    printf("   host ok=%d  device ok=%d\n", hf.ok, df.ok);
    if (!hf.ok || !df.ok) {
        printf("   FAIL: the Frobenius split did not resolve\n");
        failures++;
    } else {
        print_s320("   u = ", df.u);
        printf("  (%d bits)\n", ca_u320_bitlen(df.u.mag));
        print_s320("   v = ", df.v);
        printf("  (%d bits)\n", ca_u320_bitlen(df.v.mag));
        /* 2u + v must be the trace. */
        ca_s320 sum = ca_s320_add(ca_s320_add(df.u, df.u), df.v);
        printf("   2u + v == t ? %s\n",
               ca_s320_cmp_abs(ca_s320_sub(sum, t), ca_s320_zero()) == 0 ? "yes" : "NO");
        if (ca_s320_cmp_abs(ca_s320_sub(sum, t), ca_s320_zero()) != 0) failures++;
        /* Norm(pi - 1) must be the group order. */
        ca_s320 beta_u = ca_s320_sub(df.u, ca_s320_from(ca_u320_from_u64(1), 0));
        ca_u320 norm = ca_cm_norm(beta_u, df.v);
        printf("   Norm(pi-1) = #E ? %s\n",
               ca_u320_cmp(norm, order) == 0 ? "yes" : "NO");
        if (ca_u320_cmp(norm, order) != 0) failures++;
        if (ca_u320_cmp(df.u.mag, hf.u.mag) != 0 || df.u.neg != hf.u.neg ||
            ca_u320_cmp(df.v.mag, hf.v.mag) != 0 || df.v.neg != hf.v.neg) {
            printf("   FAIL: device and host disagree\n");
            failures++;
        }
    }

    printf("\n2. CM split of the prime subgroup order: n = a^2 + a b + 2 b^2\n");
    printf("   host ok=%d  device ok=%d\n", hs.ok, ds.ok);
    if (!hs.ok || !ds.ok) {
        printf("   FAIL: n does not split in Q(sqrt(-7))\n");
        failures++;
    } else {
        print_s320("   a = ", ds.a);
        printf("  (%d bits)\n", ca_u320_bitlen(ds.a.mag));
        print_s320("   b = ", ds.b);
        printf("  (%d bits)\n", ca_u320_bitlen(ds.b.mag));
        ca_u320 check = ca_cm_norm(ds.a, ds.b);
        printf("   a^2 + a b + 2 b^2 = n ? %s\n",
               ca_u320_cmp(check, n) == 0 ? "yes" : "NO");
        if (ca_u320_cmp(check, n) != 0) failures++;
        if (ca_u320_cmp(ds.a.mag, hs.a.mag) != 0 || ds.a.neg != hs.a.neg ||
            ca_u320_cmp(ds.b.mag, hs.b.mag) != 0 || ds.b.neg != hs.b.neg) {
            printf("   FAIL: device and host disagree\n");
            failures++;
        }
        ca_u320 sq = ca_u320_isqrt(n);
        printf("   isqrt(n) is %d bits, so both halves are about sqrt(n)\n",
               ca_u320_bitlen(sq));
    }

    printf("\n3. Cost model: min_t max{A/t + v t, R/t}\n");
    double t_opt = 0.0;
    const double c12 = ca_cost_constant(6.0, 0.5, 12.0, &t_opt);
    printf("   (A,v,R) = (6, 1/2, 12) -> c = %.12f  at t = %.12f   (sqrt12 = %.12f)\n", c12,
           t_opt, sqrt(12.0));
    const double c6 = ca_cost_constant(3.0, 0.5, 6.0, &t_opt);
    printf("   (A,v,R) = (3, 1/2,  6) -> c = %.12f  at t = %.12f   (sqrt6  = %.12f)\n", c6,
           t_opt, sqrt(6.0));
    if (fabs(c12 - sqrt(12.0)) > 1e-12 || fabs(c6 - sqrt(6.0)) > 1e-12) {
        printf("   FAIL: the cost model does not reproduce the constants\n");
        failures++;
    }

    printf("\n4. Gate bookkeeping: D_v = sum_j v_j^2 - sum_{i<j} v_i v_j\n");
    {
        long long v1[1] = {1};
        long long v2[2] = {3, -2};
        long long v3[2] = {5, 7};
        printf("   D_(1)   = %lld\n", ca_gate_d_v(v1, 1));
        printf("   D_(3,-2)= %lld\n", ca_gate_d_v(v2, 2));
        printf("   D_(5,7) = %lld\n", ca_gate_d_v(v3, 2));
    }

    if (failures) {
        printf("\nFAILURES: %d\n", failures);
        return 1;
    }
    printf("\nPASS\n");
    return 0;
}
