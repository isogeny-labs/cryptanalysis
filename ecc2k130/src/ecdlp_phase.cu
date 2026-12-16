// ecdlp_phase.cu - the CUDA kernel for the auxiliary-prime phase sum.
//
// This is the device half of the box evaluator of Zhang, "A machine-checked
// subexponential algorithm for elliptic curve discrete logarithms" (16
// December 2026), Section 6.  The shared arithmetic lives in
// include/ecdlp_phase.cuh, which is valid C++ and valid CUDA C++, so the
// host reference in that header and this kernel agree by construction on
// every helper they share.
//
// The sum evaluated is
//
//     S = sum_{z in [0,L)^a} gamma^{Phi(z)}   in F_l,
//
// with Phi the quadratic form of include/ecdlp_phase.cuh reduced mod
// l-1.  It is the value the Section 6.4 Fourier inversion needs at one
// node x of the auxiliary prime.
//
// Parallelisation.  A row of the box fixes the first a-1 digits and lets
// the last digit run over [0,L); there are L^(a-1) rows.  Rows are cut into
// contiguous chunks, one per thread, so that a thread can walk its rows with
// an odometer and keep the row constants up to date incrementally.
//
// Within a row the phase is quadratic in the last digit t:
//
//     Phi(t) = A + d t^2 + C t,        A, C constant along the row,
//
// so consecutive terms differ by a ratio that depends on t only through a
// shared table:
//
//     term(t+1) / term(t) = gamma^{d(2t+1)+C} = g1 * T2[t],
//
// with g1 = gamma^{d+C} computed once per row and T2[t] = gamma^{2 d t}
// shared by every row.  The inner loop is therefore one dependent multiply
// and one independent multiply per box point, with no per-point
// exponentiation.
//
// A and C are maintained incrementally as the odometer advances: changing
// digit j touches only acc[j] and the two sums, so the per-row cost is
// O(a) amortised rather than O(a^2) per point.
//
// The per-thread partial sums are written to an array and reduced on the
// host in index order, so the result does not depend on the launch
// geometry and a rerun reproduces it bit for bit.

#include <cuda_runtime.h>

#include <cstdio>
#include <cstdlib>

#include "ecdlp_phase.cuh"

// Rows of the box that fit the shared table of gamma^{2 d t}.
#define ECDLP_PHASE_SHARED_MAX 4096u

struct EcdlpPhaseArgs {
    EcdlpPhaseForm f;
    uint32_t L;
    uint32_t dlast; // d[a-1], the diagonal coefficient of the last digit
    uint32_t g2d;   // gamma^{2 d}, the step of the shared table
};

__global__ void ecdlp_phase_kernel(EcdlpPhaseArgs args, uint32_t *partial)
{
    const EcdlpPhaseForm &f = args.f;
    const uint32_t L = args.L;
    const uint32_t l = f.l, m = f.m;
    const int a = f.a;
    const uint32_t rows_dim = (uint32_t)(a - 1); // digits fixed along a row

    // Shared table T2[t] = gamma^{2 d t}.  When the box side is too large
    // for shared memory the kernel falls back to stepping the ratio by
    // g2d, which costs one extra dependent multiply per point.
    extern __shared__ uint32_t T2[];
    const bool use_shared = (L <= ECDLP_PHASE_SHARED_MAX);
    if (use_shared) {
        // T2[t] = gamma^{2 d t} = g2d^t.  Each thread owns a strided slice
        // and starts from g2d^{threadIdx.x}, stepping by g2d^{blockDim.x};
        // starting every thread at 1 would write the wrong table.
        const uint32_t bdim = blockDim.x;
        const uint32_t step = ecdlp_mod_pow(args.g2d, bdim, l);
        uint32_t p = ecdlp_mod_pow(args.g2d, threadIdx.x, l);
        for (uint32_t t = threadIdx.x; t < L; t += bdim) {
            T2[t] = p;
            p = (uint32_t)(((uint64_t)p * step) % l);
        }
        __syncthreads();
    }

    uint64_t rows = 1;
    for (uint32_t j = 0; j < rows_dim; j++) rows *= L;
    if (rows == 0) return;

    const uint64_t nthreads = (uint64_t)gridDim.x * blockDim.x;
    const uint64_t tid = (uint64_t)blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= nthreads) return;

    // Contiguous chunk of rows for this thread.
    const uint64_t chunk = (rows + nthreads - 1) / nthreads;
    uint64_t first = tid * chunk;
    uint64_t last = first + chunk;
    if (first >= rows) {
        partial[tid] = 0;
        return;
    }
    if (last > rows) last = rows;

    uint32_t z[64];
    uint32_t acc[64];
    for (uint32_t j = 0; j < rows_dim; j++) z[j] = 0;

    // Decompose the first row of the chunk into digits.
    {
        uint64_t r = first;
        for (uint32_t j = 0; j < rows_dim; j++) {
            z[j] = (uint32_t)(r % L);
            r /= L;
        }
    }

    // acc[j] is digit j's contribution to A; A = e + sum_j acc[j].
    uint64_t A = f.e % m;
    uint64_t C = 0;
    for (uint32_t j = 0; j < rows_dim; j++) {
        const uint64_t zj = z[j];
        uint64_t v = (uint64_t)f.d[j] * zj * zj;
        for (uint32_t k = j + 1; k < rows_dim; k++) {
            v += (uint64_t)f.c[(size_t)j * a + k] * zj * z[k];
        }
        acc[j] = v;
        A += v;
        C += (uint64_t)f.c[(size_t)j * a + rows_dim] * zj;
    }
    A %= m;
    C %= m;

    uint32_t sum = 0;
    uint64_t row = first;

    while (row < last) {
        const uint32_t gA = ecdlp_mod_pow_m(f.gamma, (uint32_t)A, &f);
        const uint32_t g1 = ecdlp_mod_pow_m(f.gamma, (uint32_t)((args.dlast + C) % m), &f);

        uint32_t term = gA; // term(0) = gamma^{Phi(0)} = gamma^A
        uint32_t ratio = g1; // only used in the no-shared-memory fallback
        for (uint32_t t = 0; t < L; t++) {
            sum += term;
            if (sum >= l) sum -= l;
            if (t + 1 < L) {
                const uint32_t r =
                    use_shared ? (uint32_t)(((uint64_t)g1 * T2[t]) % l) : ratio;
                term = (uint32_t)(((uint64_t)term * r) % l);
                if (!use_shared) ratio = (uint32_t)(((uint64_t)ratio * args.g2d) % l);
            }
        }

        row++;
        if (row >= last) break;

        // Advance the odometer over the fixed digits, last one fastest,
        // keeping A and C up to date.
        for (int j = (int)rows_dim - 1; j >= 0; j--) {
            const uint32_t old = z[j];
            const uint32_t nw = old + 1 < L ? old + 1 : 0;
            z[j] = nw;
            const uint64_t zn = nw;
            uint64_t v = (uint64_t)f.d[j] * zn * zn;
            for (uint32_t k = (uint32_t)j + 1; k < rows_dim; k++) {
                v += (uint64_t)f.c[(size_t)j * a + k] * zn * z[k];
            }
            A = (A + v - acc[j]) % m;
            acc[j] = v;
            const int64_t dm = (int64_t)m;
            const int64_t cz = (int64_t)f.c[(size_t)j * a + rows_dim];
            const int64_t dz = (int64_t)nw - (int64_t)old;
            int64_t cn = ((int64_t)(C % m) + cz * dz) % dm;
            if (cn < 0) cn += dm;
            C = (uint64_t)cn;
            if (nw != 0) break; // no carry
        }
    }

    partial[tid] = sum;
}

// A persistent set of device buffers.  Keeping them alive removes the
// cudaMalloc/cudaFree pair from the per-call path, which is what dominated
// the small boxes: the driver synchronises on cudaFree, so a one-shot call
// paid about 4.7 ms before the kernel even started.
struct EcdlpPhaseCtx {
    int device;
    int a;
    uint32_t L;
    uint64_t rows;      // L^(a-1), the number of rows
    uint64_t threads;   // blocks * threads, the number of partial slots
    uint32_t *d_diag;   // device copy of the diagonal coefficients
    uint32_t *d_off;    // device copy of the off-diagonal coefficients
    uint32_t *d_part;   // device partial sums
    uint32_t *h_part;   // host mirror of the partial sums
};

extern "C" struct EcdlpPhaseCtx *ecdlp_phase_ctx_create(int device, int a, uint32_t L)
{
    if (a <= 0 || a > 64 || L == 0) return nullptr;
    cudaError_t err = cudaSetDevice(device);
    if (err != cudaSuccess) return nullptr;

    struct EcdlpPhaseCtx *c = (struct EcdlpPhaseCtx *)calloc(1, sizeof(*c));
    if (!c) return nullptr;
    c->device = device;
    c->a = a;
    c->L = L;
    c->rows = 1;
    for (int j = 0; j < a - 1; j++) c->rows *= L;

    const unsigned threads = 128;
    const unsigned blocks = (unsigned)((c->rows + threads - 1) / threads);
    c->threads = (uint64_t)blocks * threads;

    if (cudaMalloc(&c->d_diag, sizeof(uint32_t) * a) != cudaSuccess ||
        cudaMalloc(&c->d_off, sizeof(uint32_t) * (size_t)a * a) != cudaSuccess ||
        cudaMalloc(&c->d_part, sizeof(uint32_t) * c->threads) != cudaSuccess) {
        ecdlp_phase_ctx_destroy(c);
        return nullptr;
    }
    c->h_part = (uint32_t *)malloc(sizeof(uint32_t) * c->threads);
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
    if (f->a > c->a || L > c->L) return -2;
    if (L == 0) return -1;

    cudaError_t err = cudaSetDevice(c->device);
    if (err != cudaSuccess) return -3;

    EcdlpPhaseArgs args;
    args.f = *f;
    args.L = L;
    args.dlast = f->d[f->a - 1] % f->m;
    args.g2d = ecdlp_mod_pow_m(f->gamma, (uint32_t)(((uint64_t)2 * args.dlast) % f->m), f);

    if (cudaMemcpy(c->d_diag, f->d, sizeof(uint32_t) * f->a, cudaMemcpyHostToDevice) !=
            cudaSuccess ||
        cudaMemcpy(c->d_off, f->c, sizeof(uint32_t) * (size_t)f->a * f->a,
                   cudaMemcpyHostToDevice) != cudaSuccess) {
        return -4;
    }
    args.f.d = c->d_diag;
    args.f.c = c->d_off;

    const unsigned threads = 128;
    const unsigned blocks = (unsigned)((c->rows + threads - 1) / threads);
    const size_t shmem = (L <= ECDLP_PHASE_SHARED_MAX) ? sizeof(uint32_t) * L : 0;

    ecdlp_phase_kernel<<<blocks, threads, shmem>>>(args, c->d_part);
    err = cudaGetLastError();
    if (err != cudaSuccess) return -5;
    err = cudaDeviceSynchronize();
    if (err != cudaSuccess) return -5;

    err = cudaMemcpy(c->h_part, c->d_part, sizeof(uint32_t) * c->threads,
                     cudaMemcpyDeviceToHost);
    if (err != cudaSuccess) return -4;

    uint32_t acc = 0;
    for (uint64_t i = 0; i < c->threads; i++) {
        acc += c->h_part[i];
        if (acc >= f->l) acc -= f->l;
    }
    *out_sum = acc;
    return 0;
}

// Host launcher.  Copies the form to the device, runs one thread per row
// chunk and reduces the partial sums in index order.  Returns 0 on success
// and a negative value on failure.
extern "C" int ecdlp_phase_sum_cuda(const EcdlpPhaseForm *f, uint32_t L, int device,
                                     uint32_t *out_sum)
{
    if (!f || !out_sum || f->a <= 0 || L == 0) return -1;
    if (f->a > 64) return -2;

    const int a = f->a;
    uint64_t rows = 1;
    for (int j = 0; j < a - 1; j++) rows *= L;

    cudaError_t err = cudaSetDevice(device);
    if (err != cudaSuccess) return -3;

    EcdlpPhaseArgs args;
    args.f = *f;
    args.L = L;
    args.dlast = f->d[a - 1] % f->m;
    args.g2d = ecdlp_mod_pow_m(f->gamma, (uint32_t)(((uint64_t)2 * args.dlast) % f->m), f);

    uint32_t *dd = nullptr, *dc = nullptr, *dpart = nullptr;
    if (cudaMalloc(&dd, sizeof(uint32_t) * a) != cudaSuccess) return -4;
    if (cudaMalloc(&dc, sizeof(uint32_t) * (size_t)a * a) != cudaSuccess) {
        cudaFree(dd);
        return -4;
    }
    if (cudaMemcpy(dd, f->d, sizeof(uint32_t) * a, cudaMemcpyHostToDevice) != cudaSuccess ||
        cudaMemcpy(dc, f->c, sizeof(uint32_t) * (size_t)a * a, cudaMemcpyHostToDevice) !=
            cudaSuccess) {
        cudaFree(dd);
        cudaFree(dc);
        return -4;
    }
    args.f.d = dd;
    args.f.c = dc;

    const unsigned threads = 128;
    const unsigned blocks = (unsigned)((rows + threads - 1) / threads);
    const size_t shmem = (L <= ECDLP_PHASE_SHARED_MAX) ? sizeof(uint32_t) * L : 0;

    if (cudaMalloc(&dpart, sizeof(uint32_t) * blocks * threads) != cudaSuccess) {
        cudaFree(dd);
        cudaFree(dc);
        return -4;
    }
    if (cudaMemset(dpart, 0, sizeof(uint32_t) * blocks * threads) != cudaSuccess) {
        cudaFree(dd);
        cudaFree(dc);
        cudaFree(dpart);
        return -4;
    }

    ecdlp_phase_kernel<<<blocks, threads, shmem>>>(args, dpart);
    err = cudaGetLastError();
    if (err != cudaSuccess) {
        cudaFree(dd);
        cudaFree(dc);
        cudaFree(dpart);
        return -5;
    }
    err = cudaDeviceSynchronize();
    if (err != cudaSuccess) {
        cudaFree(dd);
        cudaFree(dc);
        cudaFree(dpart);
        return -5;
    }

    uint32_t *hpart = (uint32_t *)malloc(sizeof(uint32_t) * blocks * threads);
    if (!hpart) {
        cudaFree(dd);
        cudaFree(dc);
        cudaFree(dpart);
        return -6;
    }
    err = cudaMemcpy(hpart, dpart, sizeof(uint32_t) * blocks * threads, cudaMemcpyDeviceToHost);
    if (err != cudaSuccess) {
        free(hpart);
        cudaFree(dd);
        cudaFree(dc);
        cudaFree(dpart);
        return -4;
    }
    uint32_t acc = 0;
    for (size_t i = 0; i < (size_t)blocks * threads; i++) {
        acc += hpart[i];
        if (acc >= f->l) acc -= f->l;
    }
    *out_sum = acc;

    free(hpart);
    cudaFree(dd);
    cudaFree(dc);
    cudaFree(dpart);
    return 0;
}

// A batched kernel: the grid's y dimension indexes the forms, so the whole
// batch is evaluated in one launch.  Section 6.4 needs the sum at every
// node of the auxiliary prime; launching once per node would cost more in
// launch overhead than in arithmetic.
//
// The shared ratio table is per block, and a block belongs to one form, so
// the table can use that form's g2d.
struct EcdlpPhaseBatchArgs {
    uint32_t l, m, gamma;
    int      a;
    uint32_t L;
    uint32_t rows_dim;
    uint64_t rows;
    uint64_t threads_per_form;
    uint32_t form_offset; // index of the first form in this launch
};

__global__ void ecdlp_phase_batch_kernel(EcdlpPhaseBatchArgs args, const uint32_t *d_all,
                                         const uint32_t *c_all, const uint32_t *e_all,
                                         const uint32_t *dlast_all, const uint32_t *g2d_all,
                                         uint32_t *partial)
{
    const uint32_t form = args.form_offset + blockIdx.y;
    const uint32_t l = args.l, m = args.m;
    const int a = args.a;
    const uint32_t L = args.L;
    const uint32_t rows_dim = args.rows_dim;
    const uint32_t dlast = dlast_all[form];
    const uint32_t g2d = g2d_all[form];

    const uint32_t *d = d_all + (size_t)form * a;
    const uint32_t *c = c_all + (size_t)form * a * a;

    extern __shared__ uint32_t T2[];
    const bool use_shared = (L <= ECDLP_PHASE_SHARED_MAX);
    if (use_shared) {
        const uint32_t bdim = blockDim.x;
        const uint32_t step = ecdlp_mod_pow(g2d, bdim, l);
        uint32_t p = ecdlp_mod_pow(g2d, threadIdx.x, l);
        for (uint32_t t = threadIdx.x; t < L; t += bdim) {
            T2[t] = p;
            p = (uint32_t)(((uint64_t)p * step) % l);
        }
        __syncthreads();
    }

    const uint64_t tid = (uint64_t)blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= args.threads_per_form) return;

    const uint64_t chunk = (args.rows + args.threads_per_form - 1) / args.threads_per_form;
    uint64_t first = tid * chunk;
    uint64_t last = first + chunk;
    if (first >= args.rows) {
        partial[(size_t)form * args.threads_per_form + tid] = 0;
        return;
    }
    if (last > args.rows) last = args.rows;

    uint32_t z[64], acc[64];
    for (uint32_t j = 0; j < rows_dim; j++) z[j] = 0;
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
        acc[j] = v;
        A += v;
        C += (uint64_t)c[(size_t)j * a + rows_dim] * zj;
    }
    A %= m;
    C %= m;

    uint32_t sum = 0;
    uint64_t row = first;
    while (row < last) {
        const uint32_t gA = ecdlp_mod_pow(args.gamma, (uint32_t)A, l);
        const uint32_t g1 = ecdlp_mod_pow(args.gamma, (uint32_t)((dlast + C) % m), l);
        uint32_t term = gA;
        uint32_t ratio = g1;
        for (uint32_t t = 0; t < L; t++) {
            sum += term;
            if (sum >= l) sum -= l;
            if (t + 1 < L) {
                const uint32_t r = use_shared ? (uint32_t)(((uint64_t)g1 * T2[t]) % l) : ratio;
                term = (uint32_t)(((uint64_t)term * r) % l);
                if (!use_shared) ratio = (uint32_t)(((uint64_t)ratio * g2d) % l);
            }
        }
        row++;
        if (row >= last) break;
        for (int j = (int)rows_dim - 1; j >= 0; j--) {
            const uint32_t old = z[j];
            const uint32_t nw = old + 1 < L ? old + 1 : 0;
            z[j] = nw;
            const uint64_t zn = nw;
            uint64_t v = (uint64_t)d[j] * zn * zn;
            for (uint32_t k = (uint32_t)j + 1; k < rows_dim; k++) {
                v += (uint64_t)c[(size_t)j * a + k] * zn * z[k];
            }
            A = (A + v - acc[j]) % m;
            acc[j] = v;
            const int64_t dm = (int64_t)m;
            const int64_t cz = (int64_t)c[(size_t)j * a + rows_dim];
            const int64_t dz = (int64_t)nw - (int64_t)old;
            int64_t cn = ((int64_t)(C % m) + cz * dz) % dm;
            if (cn < 0) cn += dm;
            C = (uint64_t)cn;
            if (nw != 0) break;
        }
    }
    partial[(size_t)form * args.threads_per_form + tid] = sum;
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

    const unsigned threads = 128;
    const unsigned blocks = (unsigned)((rows + threads - 1) / threads);
    const uint64_t tpf = (uint64_t)blocks * threads;
    const size_t shmem = (L <= ECDLP_PHASE_SHARED_MAX) ? sizeof(uint32_t) * L : 0;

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
    if (cudaMalloc(&dpart, sizeof(uint32_t) * tpf * b->n) != cudaSuccess) { rc = -4; goto done; }
    hpart = (uint32_t *)malloc(sizeof(uint32_t) * tpf * b->n);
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
        hg2d[i] = ecdlp_mod_pow(b->gamma, (uint32_t)(((uint64_t)2 * hdlast[i]) % b->m), b->l);
    }
    if (cudaMemcpy(ddl, hdlast, sizeof(uint32_t) * b->n, cudaMemcpyHostToDevice) != cudaSuccess ||
        cudaMemcpy(dg2, hg2d, sizeof(uint32_t) * b->n, cudaMemcpyHostToDevice) != cudaSuccess) {
        rc = -4;
        goto done;
    }

    // The y dimension of the grid indexes the forms.  Its limit is 65535, so
    // a larger batch is covered by successive launches over slices.
    {
        const unsigned ymax = 65535u;
        int done_forms = 0;
        while (done_forms < b->n) {
            const unsigned y = (unsigned)(b->n - done_forms > (int)ymax ? ymax : b->n - done_forms);
            EcdlpPhaseBatchArgs args;
            args.l = b->l;
            args.m = b->m;
            args.gamma = b->gamma;
            args.a = a;
            args.L = L;
            args.rows_dim = rows_dim;
            args.rows = rows;
            args.threads_per_form = tpf;
            args.form_offset = (uint32_t)done_forms;
            dim3 grid(blocks, y, 1);
            ecdlp_phase_batch_kernel<<<grid, threads, shmem>>>(args, dd, dc, de, ddl, dg2, dpart);
            done_forms += (int)y;
        }
    }

    {
        cudaError_t err = cudaGetLastError();
        if (err != cudaSuccess) { rc = -5; goto done; }
        err = cudaDeviceSynchronize();
        if (err != cudaSuccess) { rc = -5; goto done; }
        err = cudaMemcpy(hpart, dpart, sizeof(uint32_t) * tpf * b->n, cudaMemcpyDeviceToHost);
        if (err != cudaSuccess) { rc = -4; goto done; }
    }
    for (int i = 0; i < b->n; i++) {
        uint32_t acc = 0;
        for (uint64_t t = 0; t < tpf; t++) {
            acc += hpart[(size_t)i * tpf + t];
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
