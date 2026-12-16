// ecdlp_phase.cu - the CUDA kernel for the auxiliary-prime phase sum.
//
// Evaluates
//
//     S = sum_{z in [0,L)^a} gamma^{Phi(z)}   in F_l,
//
// where Phi(z) is the collapsed Section 6.4 quadratic form mod m = l-1.
//
// Fast path (odd prime l < 2^31):
//   All inner-loop field multiplications use 32-bit Montgomery reduction
//   (R = 2^32, 3 IMADs instead of 64-bit software `% l`).  Along each row
//   Phi(t) = A + d t^2 + C t, so consecutive terms satisfy:
//       term(t+1)  = term(t)  * ratio(t)   (mod l)
//       ratio(t+1) = ratio(t) * g2d        (mod l)
//   Both updates run in Montgomery form with full ILP and zero shared-memory
//   traffic, and per-block warp+shared reduction writes 1 uint32_t per block
//   instead of 1 per thread.  Falls back to 64-bit `% l` if l >= 2^31.

#include <cuda_runtime.h>

#include <cstdio>
#include <cstdlib>

#include "ecdlp_phase.cuh"

// ---- 32-bit Montgomery helpers (exact for any odd l < 2^31) ---------------

ECC_HD uint32_t mont_nprime32(uint32_t l)
{
    uint32_t inv = l;
    inv *= 2u - l * inv;
    inv *= 2u - l * inv;
    inv *= 2u - l * inv;
    inv *= 2u - l * inv;
    return 0u - inv; // -l^{-1} mod 2^32
}

ECC_HD uint32_t mont_r2_32(uint32_t l)
{
    uint64_t r = (1ull << 32) % l;
    return (uint32_t)((r * r) % l);
}

ECC_HD uint32_t mont_mul32(uint32_t a, uint32_t b, uint32_t l, uint32_t nprime)
{
    uint64_t t = (uint64_t)a * (uint64_t)b;
    uint32_t m = (uint32_t)t * nprime;
    uint64_t u = (t + (uint64_t)m * (uint64_t)l) >> 32;
    return (u >= l) ? (uint32_t)(u - l) : (uint32_t)u;
}

ECC_HD uint32_t mont_pow32(uint32_t base_m, uint32_t e, uint32_t one_m, uint32_t l, uint32_t nprime)
{
    uint32_t r = one_m;
    uint32_t x = base_m;
    while (e) {
        if (e & 1u) r = mont_mul32(r, x, l, nprime);
        x = mont_mul32(x, x, l, nprime);
        e >>= 1;
    }
    return r;
}

// Per-block reduction modulo l (works for blockDim.x == 128 or 256).
__device__ __forceinline__ uint32_t block_reduce_mod(uint32_t val, uint32_t l)
{
    for (int offset = 16; offset > 0; offset >>= 1) {
        uint32_t other = __shfl_down_sync(0xffffffffu, val, offset);
        val += other;
        if (val >= l) val -= l;
    }
    __shared__ uint32_t warp_sums[8];
    const uint32_t lane = threadIdx.x & 31u;
    const uint32_t warp = threadIdx.x >> 5;
    if (lane == 0) warp_sums[warp] = val;
    __syncthreads();
    uint32_t out = 0;
    if (warp == 0) {
        const uint32_t nwarps = blockDim.x >> 5;
        uint32_t v = (lane < nwarps) ? warp_sums[lane] : 0u;
        for (int offset = 4; offset > 0; offset >>= 1) {
            uint32_t other = __shfl_down_sync(0xffffffffu, v, offset);
            v += other;
            if (v >= l) v -= l;
        }
        out = v;
    }
    return out;
}

struct EcdlpPhaseArgs {
    EcdlpPhaseForm f;
    uint32_t L;
    uint32_t dlast;
    uint32_t g2d;
    uint32_t nprime;
    uint32_t one_m;
    uint32_t gamma_m;
    uint32_t g2d_m;
    int      use_mont;
};

__global__ void ecdlp_phase_kernel(EcdlpPhaseArgs args, uint32_t *block_partial)
{
    const EcdlpPhaseForm &f = args.f;
    const uint32_t L = args.L;
    const uint32_t l = f.l, m = f.m;
    const int a = f.a;
    const uint32_t rows_dim = (uint32_t)(a - 1);

    uint64_t rows = 1;
    for (uint32_t j = 0; j < rows_dim; j++) rows *= L;
    if (rows == 0) {
        if (threadIdx.x == 0) block_partial[blockIdx.x] = 0;
        return;
    }

    const uint64_t nthreads = (uint64_t)gridDim.x * blockDim.x;
    const uint64_t tid = (uint64_t)blockIdx.x * blockDim.x + threadIdx.x;
    const uint64_t chunk = (rows + nthreads - 1) / nthreads;
    const uint64_t first = tid * chunk;
    uint64_t last = first + chunk;
    if (last > rows) last = rows;

    uint32_t sum = 0;
    if (first < rows) {
        uint32_t z[64];
        {
            uint64_t r = first;
            for (uint32_t j = 0; j < rows_dim; j++) {
                z[j] = (uint32_t)(r % L);
                r /= L;
            }
        }

        uint64_t A = f.e % m;
        uint64_t C = 0;
        for (uint32_t j = 0; j < rows_dim; j++) {
            const uint64_t zj = z[j];
            uint64_t v = (uint64_t)f.d[j] * zj * zj;
            for (uint32_t k = j + 1; k < rows_dim; k++) {
                v += (uint64_t)f.c[(size_t)j * a + k] * zj * z[k];
            }
            A += v;
            C += (uint64_t)f.c[(size_t)j * a + rows_dim] * zj;
        }
        A %= m;
        C %= m;

        const uint32_t nprime = args.nprime;
        const uint32_t one_m = args.one_m;
        const uint32_t gamma_m = args.gamma_m;
        const uint32_t g2d_m = args.g2d_m;
        const int use_mont = args.use_mont;

        uint64_t row = first;
        while (row < last) {
            if (use_mont) {
                uint32_t term = mont_pow32(gamma_m, (uint32_t)A, one_m, l, nprime);
                uint32_t ratio =
                    mont_pow32(gamma_m, (uint32_t)((args.dlast + C) % m), one_m, l, nprime);
                uint32_t row_sum = 0;
                uint32_t t = 0;
                for (; t + 3 < L; t += 4) {
                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    term = mont_mul32(term, ratio, l, nprime);
                    ratio = mont_mul32(ratio, g2d_m, l, nprime);

                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    term = mont_mul32(term, ratio, l, nprime);
                    ratio = mont_mul32(ratio, g2d_m, l, nprime);

                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    term = mont_mul32(term, ratio, l, nprime);
                    ratio = mont_mul32(ratio, g2d_m, l, nprime);

                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    term = mont_mul32(term, ratio, l, nprime);
                    ratio = mont_mul32(ratio, g2d_m, l, nprime);
                }
                for (; t < L; t++) {
                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    if (t + 1 < L) {
                        term = mont_mul32(term, ratio, l, nprime);
                        ratio = mont_mul32(ratio, g2d_m, l, nprime);
                    }
                }
                sum += row_sum;
                if (sum >= l) sum -= l;
            } else {
                uint32_t term = ecdlp_mod_pow_m(f.gamma, (uint32_t)A, &f);
                uint32_t ratio = ecdlp_mod_pow_m(f.gamma, (uint32_t)((args.dlast + C) % m), &f);
                for (uint32_t t = 0; t < L; t++) {
                    sum += term;
                    if (sum >= l) sum -= l;
                    if (t + 1 < L) {
                        term = (uint32_t)(((uint64_t)term * ratio) % l);
                        ratio = (uint32_t)(((uint64_t)ratio * args.g2d) % l);
                    }
                }
            }

            row++;
            if (row >= last) break;

            // Advance odometer over fixed digits matching `first`'s
            // little-endian decomposition (z[0] fastest), then recompute A
            // and C cleanly so cross terms c[k*a + j] for k < j stay exact.
            for (uint32_t j = 0; j < rows_dim; j++) {
                if (++z[j] < L) break;
                z[j] = 0;
            }
            A = f.e % m;
            C = 0;
            for (uint32_t j = 0; j < rows_dim; j++) {
                const uint64_t zj = z[j];
                uint64_t v = (uint64_t)f.d[j] * zj * zj;
                for (uint32_t k = j + 1; k < rows_dim; k++) {
                    v += (uint64_t)f.c[(size_t)j * a + k] * zj * z[k];
                }
                A += v;
                C += (uint64_t)f.c[(size_t)j * a + rows_dim] * zj;
            }
            A %= m;
            C %= m;
        }

        if (use_mont) {
            sum = mont_mul32(sum, 1u, l, nprime);
        }
    }

    uint32_t bsum = block_reduce_mod(sum, l);
    if (threadIdx.x == 0) block_partial[blockIdx.x] = bsum;
}

static void fill_phase_args(EcdlpPhaseArgs *args, const EcdlpPhaseForm *f, uint32_t L)
{
    args->f = *f;
    args->L = L;
    args->dlast = f->d[f->a - 1] % f->m;
    args->g2d = ecdlp_mod_pow_m(f->gamma, (uint32_t)(((uint64_t)2 * args->dlast) % f->m), f);
    if ((f->l & 1u) && f->l < (1u << 31)) {
        args->use_mont = 1;
        args->nprime = mont_nprime32(f->l);
        const uint32_t r2 = mont_r2_32(f->l);
        args->one_m = mont_mul32(1u, r2, f->l, args->nprime);
        args->gamma_m = mont_mul32(f->gamma % f->l, r2, f->l, args->nprime);
        args->g2d_m = mont_mul32(args->g2d % f->l, r2, f->l, args->nprime);
    } else {
        args->use_mont = 0;
        args->nprime = 0;
        args->one_m = 1;
        args->gamma_m = f->gamma;
        args->g2d_m = args->g2d;
    }
}

// ---- Persistent device context -------------------------------------------

struct EcdlpPhaseCtx {
    int      device;
    int      a;
    uint32_t L;
    uint64_t rows;
    unsigned blocks;
    uint32_t *d_diag;
    uint32_t *d_off;
    uint32_t *d_part;
    uint32_t *h_part;
};

extern "C" struct EcdlpPhaseCtx *ecdlp_phase_ctx_create(int device, int a, uint32_t L)
{
    if (a <= 0 || a > 64 || L == 0) return nullptr;
    if (cudaSetDevice(device) != cudaSuccess) return nullptr;

    struct EcdlpPhaseCtx *c = (struct EcdlpPhaseCtx *)calloc(1, sizeof(*c));
    if (!c) return nullptr;
    c->device = device;
    c->a = a;
    c->L = L;
    c->rows = 1;
    for (int j = 0; j < a - 1; j++) c->rows *= L;

    const unsigned threads = 256;
    uint64_t nb = (c->rows + threads - 1) / threads;
    if (nb > 65535u) nb = 65535u;
    if (nb == 0) nb = 1;
    c->blocks = (unsigned)nb;

    if (cudaMalloc(&c->d_diag, sizeof(uint32_t) * a) != cudaSuccess ||
        cudaMalloc(&c->d_off, sizeof(uint32_t) * (size_t)a * a) != cudaSuccess ||
        cudaMalloc(&c->d_part, sizeof(uint32_t) * c->blocks) != cudaSuccess) {
        ecdlp_phase_ctx_destroy(c);
        return nullptr;
    }
    c->h_part = (uint32_t *)malloc(sizeof(uint32_t) * c->blocks);
    if (!c->h_part) {
        ecdlp_phase_ctx_destroy(c);
        return nullptr;
    }
    return c;
}

extern "C" void ecdlp_phase_ctx_destroy(struct EcdlpPhaseCtx *c)
{
    if (!c) return;
    if (c->d_diag) cudaFree(c->d_diag);
    if (c->d_off) cudaFree(c->d_off);
    if (c->d_part) cudaFree(c->d_part);
    free(c->h_part);
    free(c);
}

extern "C" int ecdlp_phase_sum_ctx(struct EcdlpPhaseCtx *c, const EcdlpPhaseForm *f, uint32_t L,
                                   uint32_t *out_sum)
{
    if (!c || !f || !out_sum) return -1;
    if (f->a > c->a || L > c->L || L == 0) return -2;
    if (cudaSetDevice(c->device) != cudaSuccess) return -3;

    EcdlpPhaseArgs args;
    fill_phase_args(&args, f, L);

    if (cudaMemcpy(c->d_diag, f->d, sizeof(uint32_t) * f->a, cudaMemcpyHostToDevice) !=
            cudaSuccess ||
        cudaMemcpy(c->d_off, f->c, sizeof(uint32_t) * (size_t)f->a * f->a,
                   cudaMemcpyHostToDevice) != cudaSuccess) {
        return -4;
    }
    args.f.d = c->d_diag;
    args.f.c = c->d_off;

    const unsigned threads = 256;
    uint64_t rows = 1;
    for (int j = 0; j < f->a - 1; j++) rows *= L;
    uint64_t nb = (rows + threads - 1) / threads;
    if (nb > c->blocks) nb = c->blocks;
    if (nb == 0) nb = 1;
    const unsigned blocks = (unsigned)nb;

    ecdlp_phase_kernel<<<blocks, threads>>>(args, c->d_part);
    cudaError_t err = cudaGetLastError();
    if (err != cudaSuccess) return -5;
    err = cudaDeviceSynchronize();
    if (err != cudaSuccess) return -5;

    err = cudaMemcpy(c->h_part, c->d_part, sizeof(uint32_t) * blocks, cudaMemcpyDeviceToHost);
    if (err != cudaSuccess) return -4;

    uint32_t acc = 0;
    for (unsigned i = 0; i < blocks; i++) {
        acc += c->h_part[i];
        if (acc >= f->l) acc -= f->l;
    }
    *out_sum = acc;
    return 0;
}

// ---- One-shot launcher ---------------------------------------------------

extern "C" int ecdlp_phase_sum_cuda(const EcdlpPhaseForm *f, uint32_t L, int device,
                                    uint32_t *out_sum)
{
    if (!f || !out_sum || f->a <= 0 || L == 0) return -1;
    if (f->a > 64) return -2;

    EcdlpPhaseCtx *c = ecdlp_phase_ctx_create(device, f->a, L);
    if (!c) return -4;
    int rc = ecdlp_phase_sum_ctx(c, f, L, out_sum);
    ecdlp_phase_ctx_destroy(c);
    return rc;
}

// ---- Batched kernel (one form per block row, block-reduced) --------------

struct EcdlpPhaseBatchArgs {
    uint32_t l, m, gamma;
    uint32_t nprime, one_m, gamma_m;
    int      use_mont;
    int      a;
    uint32_t L;
    uint32_t rows_dim;
    uint64_t rows;
    unsigned blocks_per_form;
    uint32_t form_offset;
};

__global__ void ecdlp_phase_batch_kernel(EcdlpPhaseBatchArgs args, const uint32_t *d_all,
                                         const uint32_t *c_all, const uint32_t *e_all,
                                         const uint32_t *dlast_all, const uint32_t *g2d_all,
                                         uint32_t *block_partial)
{
    const uint32_t form = args.form_offset + blockIdx.y;
    const uint32_t l = args.l, m = args.m;
    const int a = args.a;
    const uint32_t L = args.L;
    const uint32_t rows_dim = args.rows_dim;
    const uint32_t dlast = dlast_all[form];
    const uint32_t g2d_val = g2d_all[form]; // Montgomery form if use_mont

    const uint32_t *d = d_all + (size_t)form * a;
    const uint32_t *c = c_all + (size_t)form * a * a;

    const uint64_t nthreads = (uint64_t)args.blocks_per_form * blockDim.x;
    const uint64_t tid = (uint64_t)blockIdx.x * blockDim.x + threadIdx.x;
    const uint64_t chunk = (args.rows + nthreads - 1) / nthreads;
    const uint64_t first = tid * chunk;
    uint64_t last = first + chunk;
    if (last > args.rows) last = args.rows;

    uint32_t sum = 0;
    if (first < args.rows) {
        uint32_t z[64];
        {
            uint64_t r = first;
            for (uint32_t j = 0; j < rows_dim; j++) {
                z[j] = (uint32_t)(r % L);
                r /= L;
            }
        }

        uint64_t A = e_all[form] % m;
        uint64_t C = 0;
        for (uint32_t j = 0; j < rows_dim; j++) {
            const uint64_t zj = z[j];
            uint64_t v = (uint64_t)d[j] * zj * zj;
            for (uint32_t k = j + 1; k < rows_dim; k++) {
                v += (uint64_t)c[(size_t)j * a + k] * zj * z[k];
            }
            A += v;
            C += (uint64_t)c[(size_t)j * a + rows_dim] * zj;
        }
        A %= m;
        C %= m;

        const uint32_t nprime = args.nprime;
        const uint32_t one_m = args.one_m;
        const uint32_t gamma_m = args.gamma_m;
        const int use_mont = args.use_mont;

        uint64_t row = first;
        while (row < last) {
            if (use_mont) {
                uint32_t term = mont_pow32(gamma_m, (uint32_t)A, one_m, l, nprime);
                uint32_t ratio =
                    mont_pow32(gamma_m, (uint32_t)((dlast + C) % m), one_m, l, nprime);
                uint32_t row_sum = 0;
                uint32_t t = 0;
                for (; t + 3 < L; t += 4) {
                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    term = mont_mul32(term, ratio, l, nprime);
                    ratio = mont_mul32(ratio, g2d_val, l, nprime);

                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    term = mont_mul32(term, ratio, l, nprime);
                    ratio = mont_mul32(ratio, g2d_val, l, nprime);

                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    term = mont_mul32(term, ratio, l, nprime);
                    ratio = mont_mul32(ratio, g2d_val, l, nprime);

                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    term = mont_mul32(term, ratio, l, nprime);
                    ratio = mont_mul32(ratio, g2d_val, l, nprime);
                }
                for (; t < L; t++) {
                    row_sum += term;
                    if (row_sum >= l) row_sum -= l;
                    if (t + 1 < L) {
                        term = mont_mul32(term, ratio, l, nprime);
                        ratio = mont_mul32(ratio, g2d_val, l, nprime);
                    }
                }
                sum += row_sum;
                if (sum >= l) sum -= l;
            } else {
                uint32_t term = ecdlp_mod_pow(args.gamma, (uint32_t)A, l);
                uint32_t ratio = ecdlp_mod_pow(args.gamma, (uint32_t)((dlast + C) % m), l);
                for (uint32_t t = 0; t < L; t++) {
                    sum += term;
                    if (sum >= l) sum -= l;
                    if (t + 1 < L) {
                        term = (uint32_t)(((uint64_t)term * ratio) % l);
                        ratio = (uint32_t)(((uint64_t)ratio * g2d_val) % l);
                    }
                }
            }

            row++;
            if (row >= last) break;

            // Advance odometer matching `first`'s little-endian decomposition
            // (z[0] fastest) and recompute A, C cleanly.
            for (uint32_t j = 0; j < rows_dim; j++) {
                if (++z[j] < L) break;
                z[j] = 0;
            }
            A = e_all[form] % m;
            C = 0;
            for (uint32_t j = 0; j < rows_dim; j++) {
                const uint64_t zj = z[j];
                uint64_t v = (uint64_t)d[j] * zj * zj;
                for (uint32_t k = j + 1; k < rows_dim; k++) {
                    v += (uint64_t)c[(size_t)j * a + k] * zj * z[k];
                }
                A += v;
                C += (uint64_t)c[(size_t)j * a + rows_dim] * zj;
            }
            A %= m;
            C %= m;
        }

        if (use_mont) {
            sum = mont_mul32(sum, 1u, l, nprime);
        }
    }

    uint32_t bsum = block_reduce_mod(sum, l);
    if (threadIdx.x == 0) {
        block_partial[(size_t)form * args.blocks_per_form + blockIdx.x] = bsum;
    }
}

extern "C" int ecdlp_phase_sum_batch(const struct EcdlpPhaseBatch *b, uint32_t *out)
{
    if (!b || !out || b->n <= 0 || b->a <= 0 || b->L == 0) return -1;
    if (b->a > 64) return -2;

    const int a = b->a;
    const uint32_t L = b->L;
    const uint32_t rows_dim = (uint32_t)(a - 1);
    uint64_t rows = 1;
    for (uint32_t j = 0; j < rows_dim; j++) rows *= L;

    const unsigned threads = 256;
    uint64_t nb = (rows + threads - 1) / threads;
    if (nb > 2048u) nb = 2048u;
    if (nb == 0) nb = 1;
    const unsigned blocks = (unsigned)nb;

    const int use_mont = ((b->l & 1u) && b->l < (1u << 31)) ? 1 : 0;
    const uint32_t nprime = use_mont ? mont_nprime32(b->l) : 0u;
    const uint32_t r2 = use_mont ? mont_r2_32(b->l) : 0u;
    const uint32_t one_m = use_mont ? mont_mul32(1u, r2, b->l, nprime) : 1u;
    const uint32_t gamma_m = use_mont ? mont_mul32(b->gamma % b->l, r2, b->l, nprime) : b->gamma;

    const size_t dn = (size_t)b->n * a;
    const size_t cn = (size_t)b->n * a * a;
    uint32_t *dd = nullptr, *dc = nullptr, *de = nullptr, *ddl = nullptr, *dg2 = nullptr;
    uint32_t *dpart = nullptr;
    uint32_t *hpart = nullptr, *hdlast = nullptr, *hg2d = nullptr;
    int rc = 0;

    if (cudaMalloc(&dd, sizeof(uint32_t) * dn) != cudaSuccess) return -4;
    if (cudaMalloc(&dc, sizeof(uint32_t) * cn) != cudaSuccess) { rc = -4; goto done; }
    if (cudaMalloc(&de, sizeof(uint32_t) * b->n) != cudaSuccess) { rc = -4; goto done; }
    if (cudaMalloc(&ddl, sizeof(uint32_t) * b->n) != cudaSuccess) { rc = -4; goto done; }
    if (cudaMalloc(&dg2, sizeof(uint32_t) * b->n) != cudaSuccess) { rc = -4; goto done; }
    if (cudaMalloc(&dpart, sizeof(uint32_t) * (size_t)blocks * b->n) != cudaSuccess) { rc = -4; goto done; }

    hpart = (uint32_t *)malloc(sizeof(uint32_t) * (size_t)blocks * b->n);
    hdlast = (uint32_t *)malloc(sizeof(uint32_t) * b->n);
    hg2d = (uint32_t *)malloc(sizeof(uint32_t) * b->n);
    if (!hpart || !hdlast || !hg2d) { rc = -6; goto done; }

    if (cudaMemcpy(dd, b->d, sizeof(uint32_t) * dn, cudaMemcpyHostToDevice) != cudaSuccess ||
        cudaMemcpy(dc, b->c, sizeof(uint32_t) * cn, cudaMemcpyHostToDevice) != cudaSuccess ||
        cudaMemcpy(de, b->e, sizeof(uint32_t) * b->n, cudaMemcpyHostToDevice) != cudaSuccess) {
        rc = -4;
        goto done;
    }
    for (int i = 0; i < b->n; i++) {
        hdlast[i] = b->d[(size_t)i * a + a - 1] % b->m;
        uint32_t g2d = ecdlp_mod_pow(b->gamma, (uint32_t)(((uint64_t)2 * hdlast[i]) % b->m), b->l);
        hg2d[i] = use_mont ? mont_mul32(g2d, r2, b->l, nprime) : g2d;
    }
    if (cudaMemcpy(ddl, hdlast, sizeof(uint32_t) * b->n, cudaMemcpyHostToDevice) != cudaSuccess ||
        cudaMemcpy(dg2, hg2d, sizeof(uint32_t) * b->n, cudaMemcpyHostToDevice) != cudaSuccess) {
        rc = -4;
        goto done;
    }

    {
        const unsigned ymax = 65535u;
        int done_forms = 0;
        while (done_forms < b->n) {
            const unsigned y = (unsigned)(b->n - done_forms > (int)ymax ? ymax : b->n - done_forms);
            EcdlpPhaseBatchArgs args;
            args.l = b->l;
            args.m = b->m;
            args.gamma = b->gamma;
            args.nprime = nprime;
            args.one_m = one_m;
            args.gamma_m = gamma_m;
            args.use_mont = use_mont;
            args.a = a;
            args.L = L;
            args.rows_dim = rows_dim;
            args.rows = rows;
            args.blocks_per_form = blocks;
            args.form_offset = (uint32_t)done_forms;
            dim3 grid(blocks, y, 1);
            ecdlp_phase_batch_kernel<<<grid, threads>>>(args, dd, dc, de, ddl, dg2, dpart);
            done_forms += (int)y;
        }
    }

    {
        cudaError_t err = cudaGetLastError();
        if (err != cudaSuccess) { rc = -5; goto done; }
        err = cudaDeviceSynchronize();
        if (err != cudaSuccess) { rc = -5; goto done; }
        err = cudaMemcpy(hpart, dpart, sizeof(uint32_t) * (size_t)blocks * b->n,
                         cudaMemcpyDeviceToHost);
        if (err != cudaSuccess) { rc = -4; goto done; }
    }
    for (int i = 0; i < b->n; i++) {
        uint32_t acc = 0;
        for (unsigned blk = 0; blk < blocks; blk++) {
            acc += hpart[(size_t)i * blocks + blk];
            if (acc >= b->l) acc -= b->l;
        }
        out[i] = acc;
    }

done:
    free(hpart);
    free(hdlast);
    free(hg2d);
    if (dd) cudaFree(dd);
    if (dc) cudaFree(dc);
    if (de) cudaFree(de);
    if (ddl) cudaFree(ddl);
    if (dg2) cudaFree(dg2);
    if (dpart) cudaFree(dpart);
    return rc;
}
