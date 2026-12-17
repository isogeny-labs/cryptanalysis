// ecdlp_rr131.cu - Standalone CUDA GF(2^131) Uncolored Riemann-Roch Evaluation-Matrix
// & Frobenius-Twisted Cauchy-Binet Moment Engine for ECC2K-130 (y^2 + xy = x^3 + 1).
//
// CLI:
//   ecdlp-rr131 --verify [--device N]
//   ecdlp-rr131 --bench  [--device N] [--repeats R]
//   ecdlp-rr131 --verify --bench --device 1

#include <cuda_runtime.h>

#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <ctime>
#include <numeric>
#include <set>
#include <vector>

#include "ecdlp_rr131.cuh"

using namespace ecdlp_rr131;

#define CUDA_CHECK(call)                                                                           \
    do {                                                                                           \
        cudaError_t err__ = (call);                                                                \
        if (err__ != cudaSuccess) {                                                                \
            fprintf(stderr, "CUDA error %s:%d: %s\n", __FILE__, __LINE__,                          \
                    cudaGetErrorString(err__));                                                    \
            exit(2);                                                                               \
        }                                                                                          \
    } while (0)

static double now_seconds()
{
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return double(ts.tv_sec) + 1e-9 * double(ts.tv_nsec);
}

// Safety guard: refuse to touch RTX PRO 6000 (running vLLM) unless explicitly overridden.
static void select_safe_gpu_device(int device, bool allow_6000, cudaDeviceProp *out_prop)
{
    int count = 0;
    CUDA_CHECK(cudaGetDeviceCount(&count));
    if (device < 0 || device >= count) {
        fprintf(stderr, "Invalid CUDA device %d (device count = %d)\n", device, count);
        exit(2);
    }
    cudaDeviceProp prop;
    CUDA_CHECK(cudaGetDeviceProperties(&prop, device));
    if (!allow_6000 && strstr(prop.name, "6000") != nullptr) {
        fprintf(stderr,
                "SAFETY ABORT: CUDA device %d is '%s' (reserved for vLLM)!\n"
                "Pass --device 1 (idle RTX PRO 4500) instead.\n",
                device, prop.name);
        exit(2);
    }
    CUDA_CHECK(cudaSetDevice(device));
    if (out_prop) *out_prop = prop;
}

// ============================================================================
// GPU Kernel 1: Batched Montgomery Affine Point-Table Builder
// Builds one digit block {[b]P_base : 1 <= b <= count} of uncolored table A.
// ============================================================================

template <int BATCH>
__global__ __launch_bounds__(128, 2) void rr131_build_digit_block_kernel(
    RRPoint P_base, uint32_t count, uint32_t steps_per_lane, P131 *out_rx, P131 *out_ry)
{
    const uint32_t tid = blockIdx.x * blockDim.x + threadIdx.x;
    const uint32_t lane0 = tid * uint32_t(BATCH);

    P131 cur_x[BATCH], cur_y[BATCH];
    uint32_t cur_off[BATCH];
    uint8_t active[BATCH];

#pragma unroll 1
    for (int s = 0; s < BATCH; ++s) {
        const uint32_t off = (lane0 + uint32_t(s)) * steps_per_lane;
        cur_off[s] = off;
        if (off < count) {
            const uint64_t b0 = uint64_t(off) + 1ull;
            const RRPoint pt0 = rr_pt_mul_u64(P_base, b0);
            cur_x[s] = pt0.x;
            cur_y[s] = pt0.y;
            out_rx[off] = pt0.x;
            out_ry[off] = pt0.y;
            active[s] = 1u;
        } else {
            cur_x[s] = P_base.x;
            cur_y[s] = P_base.y;
            active[s] = 0u;
        }
    }

    for (uint32_t step = 1u; step < steps_per_lane; ++step) {
        P131 dx[BATCH], pref[BATCH];
        uint8_t is_same[BATCH];
#pragma unroll
        for (int s = 0; s < BATCH; ++s) {
            const uint32_t idx = cur_off[s] + step;
            const bool valid = (active[s] != 0u) && (idx < count);
            P131 d = p131_add(cur_x[s], P_base.x);
            const bool zero_dx = (!valid) || p131_is_zero(d);
            is_same[s] = (valid && p131_is_zero(d)) ? 1u : 0u;
            // If cur == P_base (doubling case), denominator needed is P_base.x.
            P131 den = is_same[s] ? P_base.x : (zero_dx ? p131_one() : d);
            dx[s] = den;
            pref[s] = (s == 0) ? den : p131_mul(pref[s - 1], den);
        }

        P131 inv_acc = p131_inv(pref[BATCH - 1]);

#pragma unroll
        for (int s = BATCH - 1; s >= 0; --s) {
            P131 inv_den;
            if (s > 0) {
                const PolynomialPair ip = p131_mul_pair(inv_acc, pref[s - 1], dx[s]);
                inv_den = ip.first;
                inv_acc = ip.second;
            } else {
                inv_den = inv_acc;
            }

            const uint32_t idx = cur_off[s] + step;
            if (active[s] && idx < count) {
                P131 nx, ny;
                if (__builtin_expect(is_same[s] != 0u, 0)) {
                    // Doubling P_base: lam = x + y/x
                    const P131 lam = p131_add(P_base.x, p131_mul(P_base.y, inv_den));
                    nx = p131_add(p131_sqr(lam), lam);
                    ny = p131_add(p131_sqr(P_base.x), p131_add(p131_mul(lam, nx), nx));
                } else {
                    const P131 dy = p131_add(cur_y[s], P_base.y);
                    const P131 lam = p131_mul(dy, inv_den);
                    nx = p131_add(p131_add(p131_sqr(lam), lam), dx[s]);
                    ny = p131_add(p131_mul(lam, p131_add(cur_x[s], nx)), p131_add(nx, cur_y[s]));
                }
                cur_x[s] = nx;
                cur_y[s] = ny;
                out_rx[idx] = nx;
                out_ry[idx] = ny;
            }
        }
    }
}

static void rr131_build_table_gpu(const RRUncoloredTableDesc &desc, P131 *d_rx, P131 *d_ry,
                                  int sm_count)
{
    constexpr int BATCH = 8;
    const uint32_t tpb = 128u;
    for (int i = 0; i < desc.d; ++i) {
        const uint32_t cnt = desc.B[i] - 1u;
        if (cnt == 0u) continue;
        const uint32_t off = desc.block_offset[i];
        const uint32_t target_lanes = uint32_t(sm_count) * 4u * tpb * uint32_t(BATCH);
        uint32_t steps_per_lane = (cnt + target_lanes - 1u) / target_lanes;
        if (steps_per_lane < 16u) steps_per_lane = std::min<uint32_t>(cnt, 16u);
        if (steps_per_lane == 0u) steps_per_lane = 1u;
        const uint32_t lanes = (cnt + steps_per_lane - 1u) / steps_per_lane;
        const uint32_t threads = (lanes + BATCH - 1u) / BATCH;
        const uint32_t blocks = (threads + tpb - 1u) / tpb;
        rr131_build_digit_block_kernel<BATCH>
            <<<blocks, tpb>>>(desc.P_base[i], cnt, steps_per_lane, d_rx + off, d_ry + off);
    }
    CUDA_CHECK(cudaGetLastError());
}

// ============================================================================
// GPU Kernel 2: d x N Riemann-Roch Evaluation Matrix A_T Builder
// Uses 8-way per-thread Montgomery batched inversion (0 bytes register spill!)
// with 100% warp-coalesced row-major layout d_A[r * N + col] for d in [3, 12].
// ============================================================================

template <int BATCH, int BLOCK_THREADS>
__global__ __launch_bounds__(BLOCK_THREADS, 2) void rr131_build_matrix_kernel(
    RRRowSpec spec, const P131 *__restrict__ d_rx, const P131 *__restrict__ d_ry,
    P131 *__restrict__ d_A, uint32_t N)
{
    const uint32_t tile_base = blockIdx.x * uint32_t(BLOCK_THREADS * BATCH);
    if (tile_base >= N) return;

    P131 rx[BATCH], ry[BATCH], pref[BATCH];
    uint32_t valid_mask = 0u;

#pragma unroll
    for (int s = 0; s < BATCH; ++s) {
        const uint32_t col = tile_base + uint32_t(s * BLOCK_THREADS) + threadIdx.x;
        P131 den_s;
        if (col < N) {
            valid_mask |= (1u << s);
            rx[s] = d_rx[col];
            ry[s] = d_ry[col];
            P131 num_unused;
            uint32_t is_t = 0u;
            rr_prepare_col_num_den(spec, rx[s], ry[s], &num_unused, &den_s, &is_t);
        } else {
            rx[s] = p131_zero();
            ry[s] = p131_zero();
            den_s = p131_one();
        }
        pref[s] = (s == 0) ? den_s : p131_mul(pref[s - 1], den_s);
    }

    P131 inv_acc = spec.t_inf ? p131_one() : p131_inv(pref[BATCH - 1]);

#pragma unroll
    for (int s = BATCH - 1; s >= 0; --s) {
        P131 num_s, den_s;
        uint32_t is_t = 0u;
        if ((valid_mask >> s) & 1u) {
            rr_prepare_col_num_den(spec, rx[s], ry[s], &num_s, &den_s, &is_t);
        } else {
            num_s = p131_zero();
            den_s = p131_one();
        }

        P131 inv_den;
        if (spec.t_inf) {
            inv_den = p131_one();
        } else if (s > 0) {
            const PolynomialPair ip = p131_mul_pair(inv_acc, pref[s - 1], den_s);
            inv_den = ip.first;
            inv_acc = ip.second;
        } else {
            inv_den = inv_acc;
        }

        if ((valid_mask >> s) & 1u) {
            const uint32_t col = tile_base + uint32_t(s * BLOCK_THREADS) + threadIdx.x;
            P131 col_vals[RR_MAX_D];
            rr_fill_column_from_inv(spec, rx[s], ry[s], num_s, inv_den, is_t, col_vals);
            for (int r = 0; r < spec.d; ++r) {
                d_A[size_t(r) * size_t(N) + size_t(col)] = col_vals[r];
            }
        }
    }
}

static void rr131_build_matrix_gpu(const RRRowSpec &spec, const P131 *d_rx, const P131 *d_ry,
                                   P131 *d_A, uint32_t N)
{
    if (N == 0u) return;
    constexpr int BATCH = 8;
    constexpr int TPB = 128;
    const uint32_t cols_per_block = uint32_t(BATCH * TPB);
    const uint32_t blocks = (N + cols_per_block - 1u) / cols_per_block;
    rr131_build_matrix_kernel<BATCH, TPB><<<blocks, TPB>>>(spec, d_rx, d_ry, d_A, N);
    CUDA_CHECK(cudaGetLastError());
}

// ============================================================================
// GPU Kernel 3: Batch d x d Subset Minor Determinant & Rank Verifier
// ============================================================================

__global__ void rr131_subset_minors_verify_kernel(const P131 *__restrict__ d_A, uint32_t N, int d,
                                                  const uint32_t *__restrict__ d_subsets,
                                                  uint32_t num_subsets, P131 *out_det_fast,
                                                  P131 *out_det_gauss, int *out_rank)
{
    const uint32_t idx = blockIdx.x * blockDim.x + threadIdx.x;
    if (idx >= num_subsets) return;

    const uint32_t *sub = d_subsets + size_t(idx) * size_t(d);
    P131 M[RR_MAX_D * RR_MAX_D];
    for (int r = 0; r < d; ++r) {
        const size_t row_off = size_t(r) * size_t(N);
        for (int c = 0; c < d; ++c) {
            M[r * d + c] = d_A[row_off + size_t(sub[c])];
        }
    }

    if (out_det_fast) out_det_fast[idx] = det_dxd_p131(M, d);
    if (out_det_gauss || out_rank) {
        int rnk = 0;
        P131 dg = gauss_det_and_rank_p131(M, d, &rnk);
        if (out_det_gauss) out_det_gauss[idx] = dg;
        if (out_rank) out_rank[idx] = rnk;
    }
}

// ============================================================================
// GPU Kernel 4: Fast Exhaustive d=4 Eq. (6) Minor Oracle over GF(2^131)
//
// Evaluates uncolored.md section 5 eq. (6) with unit weights w_R = 1:
//   [z^4] prod_{R in A'} (1 + z) - sum_{|I|=4} det(A_{T,I})^{q-1}
//   == (#{I subset [N'], |I|=4 : det(A_{T,I}) == 0} mod 2) in F_2 subset F_{2^131}.
// One thread per triple (i0 < i1 < i2): computes the four 3x3 cofactors of
// columns (i0, i1, i2) ONCE and scans i3 in (i2, N') in 4 muls per 4x4 minor!
// ============================================================================

struct TripleIdx {
    uint16_t i0, i1, i2, pad;
};

__global__ void rr131_d4_eq6_oracle_kernel(const P131 *__restrict__ d_A, uint32_t Np,
                                           const TripleIdx *__restrict__ triples,
                                           uint32_t num_triples, uint32_t *out_parity_bit,
                                           uint32_t *out_exact_hit_count)
{
    const uint32_t tid = blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= num_triples) return;

    const TripleIdx tr = triples[tid];
    const uint32_t i0 = tr.i0, i1 = tr.i1, i2 = tr.i2;

    // Load the 3 columns c0, c1, c2 of 4 x N' matrix d_A.
    P131 a0[4], a1[4], a2[4];
#pragma unroll
    for (int r = 0; r < 4; ++r) {
        const size_t roff = size_t(r) * size_t(Np);
        a0[r] = d_A[roff + i0];
        a1[r] = d_A[roff + i1];
        a2[r] = d_A[roff + i2];
    }

    // 2x2 minors of columns (i0, i1) for all 6 row pairs:
    const P131 m01 = p131_add(p131_mul(a0[0], a1[1]), p131_mul(a0[1], a1[0]));
    const P131 m02 = p131_add(p131_mul(a0[0], a1[2]), p131_mul(a0[2], a1[0]));
    const P131 m03 = p131_add(p131_mul(a0[0], a1[3]), p131_mul(a0[3], a1[0]));
    const P131 m12 = p131_add(p131_mul(a0[1], a1[2]), p131_mul(a0[2], a1[1]));
    const P131 m13 = p131_add(p131_mul(a0[1], a1[3]), p131_mul(a0[3], a1[1]));
    const P131 m23 = p131_add(p131_mul(a0[2], a1[3]), p131_mul(a0[3], a1[2]));

    // Four 3x3 cofactors for expanding det([a0, a1, a2, a3]) along column a3 in char 2:
    //   cof[0] = det(rows 1,2,3 of a0,a1,a2) = a2[1]*m23 + a2[2]*m13 + a2[3]*m12
    //   cof[1] = det(rows 0,2,3 of a0,a1,a2) = a2[0]*m23 + a2[2]*m03 + a2[3]*m02
    //   cof[2] = det(rows 0,1,3 of a0,a1,a2) = a2[0]*m13 + a2[1]*m03 + a2[3]*m01
    //   cof[3] = det(rows 0,1,2 of a0,a1,a2) = a2[0]*m12 + a2[1]*m02 + a2[2]*m01
    const P131 cof0 =
        p131_add(p131_add(p131_mul(a2[1], m23), p131_mul(a2[2], m13)), p131_mul(a2[3], m12));
    const P131 cof1 =
        p131_add(p131_add(p131_mul(a2[0], m23), p131_mul(a2[2], m03)), p131_mul(a2[3], m02));
    const P131 cof2 =
        p131_add(p131_add(p131_mul(a2[0], m13), p131_mul(a2[1], m03)), p131_mul(a2[3], m01));
    const P131 cof3 =
        p131_add(p131_add(p131_mul(a2[0], m12), p131_mul(a2[1], m02)), p131_mul(a2[2], m01));

    uint32_t local_hits = 0u;
    for (uint32_t i3 = i2 + 1u; i3 < Np; ++i3) {
        const P131 x0 = d_A[i3];
        const P131 x1 = d_A[size_t(Np) + i3];
        const P131 x2 = d_A[size_t(2u) * size_t(Np) + i3];
        const P131 x3 = d_A[size_t(3u) * size_t(Np) + i3];

        const P131 det = p131_add(p131_add(p131_mul(cof0, x0), p131_mul(cof1, x1)),
                                  p131_add(p131_mul(cof2, x2), p131_mul(cof3, x3)));
        if (p131_is_zero(det)) ++local_hits;
    }

    if (local_hits) {
        if (out_parity_bit && (local_hits & 1u)) atomicXor(out_parity_bit, 1u);
        if (out_exact_hit_count) atomicAdd(out_exact_hit_count, local_hits);
    }
}

// ============================================================================
// GPU Kernel 5: Exhaustive C(N, d) Minor Moment Summator (Verification Oracle)
// Computes Z_k = sum_{|I|=d} det(A_{T,I})^{1 + 2^k} * prod_{i in I} w_i
// across all C(N, d) subsets on the GPU for bit-for-bit Cauchy-Binet checks.
// ============================================================================

__global__ void rr131_exhaustive_moment_kernel(const P131 *__restrict__ d_A,
                                               const P131 *__restrict__ d_w, uint32_t N, int d,
                                               const uint32_t *__restrict__ d_subsets,
                                               uint32_t num_subsets, int frob_k,
                                               const FrobeniusLut131 *__restrict__ d_lut,
                                               P131 *out_moment)
{
    __shared__ P131 s_lut[33][16];
    if (frob_k >= 3 && d_lut != nullptr) {
        for (uint32_t idx = threadIdx.x; idx < 33u * 16u; idx += blockDim.x) {
            s_lut[idx >> 4][idx & 15u] = d_lut->table[idx >> 4][idx & 15u];
        }
        __syncthreads();
    }

    P131 local_sum = p131_zero();
    const uint32_t stride = gridDim.x * blockDim.x;
    for (uint32_t idx = blockIdx.x * blockDim.x + threadIdx.x; idx < num_subsets; idx += stride) {
        const uint32_t *sub = d_subsets + size_t(idx) * size_t(d);
        P131 M[RR_MAX_D * RR_MAX_D];
        P131 w_prod = d_w[sub[0]];
        for (int c = 1; c < d; ++c) w_prod = p131_mul(w_prod, d_w[sub[c]]);
        for (int r = 0; r < d; ++r) {
            const size_t roff = size_t(r) * size_t(N);
            for (int c = 0; c < d; ++c) M[r * d + c] = d_A[roff + sub[c]];
        }
        const P131 det = det_dxd_p131(M, d);
        if (!p131_is_zero(det)) {
            const P131 det_pow =
                p131_pow_1_plus_2k(det, frob_k, (frob_k >= 3 && d_lut) ? s_lut : nullptr);
            local_sum = p131_add(local_sum, p131_mul(det_pow, w_prod));
        }
    }

#pragma unroll
    for (int w = 0; w < 5; ++w) {
        if (local_sum.v[w]) atomicXor(&out_moment->v[w], local_sum.v[w]);
    }
}

// ============================================================================
// GPU Kernel 6: Specialized d=8 Cooperative Frobenius-Twisted Cauchy-Binet
// Gram Reduction G_k(w) = A_T * diag(w) * (A_T^{(2^k)})^T in GF(2^131)^{8x8}
//
// Microarchitecture (Blackwell sm_120):
//   - 64 threads/block (2 warps):
//     * Phase A: thread tid in [0, 64) loads coalesced column col = tile + tid,
//       computes wa[0..7] = w * a[0..7] (4 paired Karatsuba clmul128s) and
//       ak[0..7] = (a[0..7])^(2^k), storing into bank-conflict-free [8][65]
//       __shared__ arrays (stride 65*5 = 325 words, gcd(325, 32) = 1!).
//     * Phase B: thread tid owns ONE Gram cell (r = tid >> 3, s = tid & 7) and
//       accumulates unreduced 261-bit products into a 9-word register array
//       uint32_t acc[9] (ZERO reducePolynomial131 calls inside the N-column loop!).
//     * Phase C: ONE reducePolynomial131(acc) per thread per block + atomicXor!
// ============================================================================

template <int K_MODE>
__global__ __launch_bounds__(64, 4) void rr131_gram_d8_kernel(
    const P131 *__restrict__ d_A, const P131 *__restrict__ d_w, uint32_t N,
    const FrobeniusLut131 *__restrict__ d_lut, P131 *__restrict__ d_gram)
{
    __shared__ P131 s_wa[8][65];
    __shared__ P131 s_ak[8][65];
    __shared__ P131 s_lut[33][16];

    const uint32_t tid = threadIdx.x; // 0..63
    if (K_MODE >= 3) {
        for (uint32_t idx = tid; idx < 33u * 16u; idx += 64u) {
            s_lut[idx >> 4][idx & 15u] = d_lut->table[idx >> 4][idx & 15u];
        }
        __syncthreads();
    }

    uint32_t acc[9] = {0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u};
    const uint32_t r_cell = tid >> 3;
    const uint32_t s_cell = tid & 7u;

    const uint32_t num_tiles = (N + 63u) >> 6;
    for (uint32_t tile = blockIdx.x; tile < num_tiles; tile += gridDim.x) {
        const uint32_t col_base = tile << 6;
        const uint32_t col = col_base + tid;
        const uint32_t tile_len = ((N - col_base) < 64u) ? (N - col_base) : 64u;

        if (tid < tile_len) {
            const P131 w = d_w[col];
            P131 a[8];
#pragma unroll
            for (int r = 0; r < 8; ++r) a[r] = d_A[size_t(r) * size_t(N) + size_t(col)];

            const PolynomialPair p01 = p131_mul_pair(w, a[0], a[1]);
            const PolynomialPair p23 = p131_mul_pair(w, a[2], a[3]);
            const PolynomialPair p45 = p131_mul_pair(w, a[4], a[5]);
            const PolynomialPair p67 = p131_mul_pair(w, a[6], a[7]);

            s_wa[0][tid] = p01.first;
            s_wa[1][tid] = p01.second;
            s_wa[2][tid] = p23.first;
            s_wa[3][tid] = p23.second;
            s_wa[4][tid] = p45.first;
            s_wa[5][tid] = p45.second;
            s_wa[6][tid] = p67.first;
            s_wa[7][tid] = p67.second;

#pragma unroll
            for (int r = 0; r < 8; ++r) {
                if (K_MODE == 0) {
                    s_ak[r][tid] = a[r];
                } else if (K_MODE == 1) {
                    s_ak[r][tid] = p131_sqr(a[r]);
                } else if (K_MODE == 2) {
                    s_ak[r][tid] = p131_sqr(p131_sqr(a[r]));
                } else {
                    s_ak[r][tid] = frob_lut_apply(s_lut, a[r]);
                }
            }
        }
        __syncthreads();

        if (tile_len == 64u) {
#pragma unroll 8
            for (uint32_t t = 0u; t < 64u; ++t) {
                p131_product_xor_acc(s_wa[r_cell][t], s_ak[s_cell][t], acc);
            }
        } else {
            for (uint32_t t = 0u; t < tile_len; ++t) {
                p131_product_xor_acc(s_wa[r_cell][t], s_ak[s_cell][t], acc);
            }
        }
        __syncthreads();
    }

    const P131 reduced = p131_reduce_acc(acc);
#pragma unroll
    for (int w = 0; w < 5; ++w) {
        if (reduced.v[w]) atomicXor(&d_gram[tid].v[w], reduced.v[w]);
    }
}

// ============================================================================
// GPU Kernel 7: General d in [3, 12] Frobenius-Twisted Cauchy-Binet Gram Kernel
// Supports arbitrary d in [3, 12] and arbitrary Frobenius twist k in [0, 130].
// ============================================================================

__global__ __launch_bounds__(160, 2) void rr131_gram_general_kernel(
    const P131 *__restrict__ d_A, const P131 *__restrict__ d_w, uint32_t N, int d, int frob_k,
    const FrobeniusLut131 *__restrict__ d_lut, P131 *__restrict__ d_gram)
{
    __shared__ P131 s_wa[RR_MAX_D][65];
    __shared__ P131 s_ak[RR_MAX_D][65];
    __shared__ P131 s_lut[33][16];

    const uint32_t tid = threadIdx.x; // 0..159
    if (frob_k >= 3 && d_lut != nullptr) {
        for (uint32_t idx = tid; idx < 33u * 16u; idx += blockDim.x) {
            s_lut[idx >> 4][idx & 15u] = d_lut->table[idx >> 4][idx & 15u];
        }
        __syncthreads();
    }

    uint32_t acc[9] = {0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u};
    const uint32_t dd = uint32_t(d * d);
    const uint32_t r_cell = (tid < dd) ? (tid / uint32_t(d)) : 0u;
    const uint32_t s_cell = (tid < dd) ? (tid % uint32_t(d)) : 0u;

    const uint32_t num_tiles = (N + 63u) >> 6;
    for (uint32_t tile = blockIdx.x; tile < num_tiles; tile += gridDim.x) {
        const uint32_t col_base = tile << 6;
        const uint32_t tile_len = ((N - col_base) < 64u) ? (N - col_base) : 64u;

        if (tid < tile_len) {
            const uint32_t col = col_base + tid;
            const P131 w = d_w[col];
            for (int r = 0; r < d; ++r) {
                const P131 ar = d_A[size_t(r) * size_t(N) + size_t(col)];
                s_wa[r][tid] = p131_mul(w, ar);
                s_ak[r][tid] = p131_frob(ar, frob_k, (frob_k >= 3 && d_lut) ? s_lut : nullptr);
            }
        }
        __syncthreads();

        if (tid < dd) {
            for (uint32_t t = 0u; t < tile_len; ++t) {
                p131_product_xor_acc(s_wa[r_cell][t], s_ak[s_cell][t], acc);
            }
        }
        __syncthreads();
    }

    if (tid < dd) {
        const P131 reduced = p131_reduce_acc(acc);
#pragma unroll
        for (int w = 0; w < 5; ++w) {
            if (reduced.v[w]) atomicXor(&d_gram[tid].v[w], reduced.v[w]);
        }
    }
}

// ============================================================================
// GPU Kernel 8: Single-Pass FUSED d=8 Riemann-Roch Matrix Build + Batched
// Montgomery Inversion + Frobenius-Twisted Cauchy-Binet Gram Reduction!
//
// Reads ONLY (d_rx, d_ry, d_w) once from DRAM (60 MiB at N = 1,048,576, zero
// 160 MiB write/re-read of A_T):
//   - Each 64-thread block processes chunks of 8 * 64 = 512 columns.
//   - Each thread batch-inverts 8 denominators via 1 ONB inv131 (100% warp-uniform
//     SIMD utilization across all 64 lanes), builds the 8 Riemann-Roch entries
//     a[0..7] on the fly, and feeds 8 tiles of [8][65] shared memory into the
//     lazy unreduced 9-word polynomial accumulator!
// ============================================================================

// Helper: accumulate one 64-column shared-memory tile into thread's 9-word lazy register acc[9].
// Marked __noinline__ so unrolling MBATCH=8 tiles in the fused kernel keeps ptxas compile time <15s
// with 0 bytes local stack frame and <0.2% call overhead over 64 x clmul128!
__device__ __noinline__ void rr131_accum_shared_tile_d8(const P131 s_wa[8][65],
                                                        const P131 s_ak[8][65], uint32_t tile_len,
                                                        uint32_t r_cell, uint32_t s_cell,
                                                        uint32_t acc[9])
{
    if (tile_len == 64u) {
#pragma unroll 8
        for (uint32_t t = 0u; t < 64u; ++t) {
            p131_product_xor_acc(s_wa[r_cell][t], s_ak[s_cell][t], acc);
        }
    } else {
        for (uint32_t t = 0u; t < tile_len; ++t) {
            p131_product_xor_acc(s_wa[r_cell][t], s_ak[s_cell][t], acc);
        }
    }
}
ECC_DEV void rr_fill_column_d8_regs(const RRRowSpec &spec, const P131 &rx, const P131 &ry,
                                    const P131 &num, const P131 &inv_den, uint32_t is_T, P131 a[8])
{
    if (is_T) {
#pragma unroll
        for (int r = 0; r < 7; ++r) a[r] = p131_zero();
        a[7] = num;
        return;
    }
    const P131 x2 = p131_sqr(rx);
    const P131 x3 = p131_mul(x2, rx);
    const PolynomialPair yp = p131_mul_pair(ry, rx, x2);
    a[0] = p131_one();
    a[1] = rx;
    a[2] = x2;
    a[3] = x3;
    if (spec.t_inf) {
        // d=8, T == O: a0 = 5 (1, x, x^2, x^3, x^4), a1 = 3 (y, xy, x^2*y), a2 = 0
        a[4] = p131_sqr(x2);
        a[5] = ry;
        a[6] = yp.first;
        a[7] = yp.second;
    } else {
        // d=8, T != O: a0 = 4 (1, x, x^2, x^3), a1 = 3 (y, xy, x^2*y), a2 = 1 (h_T)
        a[4] = ry;
        a[5] = yp.first;
        a[6] = yp.second;
        a[7] = p131_mul(num, inv_den);
    }
}

template <int K_MODE, int MBATCH = 8>
__global__ __launch_bounds__(64, 3) void rr131_fused_matrix_gram_d8_kernel(
    RRRowSpec spec, const P131 *__restrict__ d_rx, const P131 *__restrict__ d_ry,
    const P131 *__restrict__ d_w, uint32_t N, const FrobeniusLut131 *__restrict__ d_lut,
    P131 *__restrict__ d_gram)
{
    __shared__ P131 s_wa[8][65];
    __shared__ P131 s_ak[8][65];
    __shared__ P131 s_lut[33][16];

    const uint32_t tid = threadIdx.x; // 0..63
    if (K_MODE >= 3) {
        for (uint32_t idx = tid; idx < 33u * 16u; idx += 64u) {
            s_lut[idx >> 4][idx & 15u] = d_lut->table[idx >> 4][idx & 15u];
        }
        __syncthreads();
    }

    uint32_t acc[9] = {0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u, 0u};
    const uint32_t r_cell = tid >> 3;
    const uint32_t s_cell = tid & 7u;

    const uint32_t chunk_cols = 64u * uint32_t(MBATCH);
    const uint32_t num_chunks = (N + chunk_cols - 1u) / chunk_cols;

    for (uint32_t chunk = blockIdx.x; chunk < num_chunks; chunk += gridDim.x) {
        const uint32_t chunk_base = chunk * chunk_cols;

        P131 rx[MBATCH], ry[MBATCH], pref[MBATCH];
        uint32_t is_T_mask = 0u;

#pragma unroll
        for (int b = 0; b < MBATCH; ++b) {
            const uint32_t col = chunk_base + uint32_t(b) * 64u + tid;
            P131 den_b;
            if (col < N) {
                rx[b] = d_rx[col];
                ry[b] = d_ry[col];
                P131 num_unused;
                uint32_t is_t = 0u;
                rr_prepare_col_num_den(spec, rx[b], ry[b], &num_unused, &den_b, &is_t);
                if (is_t) is_T_mask |= (1u << b);
            } else {
                rx[b] = p131_zero();
                ry[b] = p131_zero();
                den_b = p131_one();
            }
            pref[b] = (b == 0) ? den_b : p131_mul(pref[b - 1], den_b);
        }

        P131 inv_acc = spec.t_inf ? p131_one() : p131_inv(pref[MBATCH - 1]);

        // Unroll backwards b = MBATCH-1 .. 0 so pref[b-1] is consumed immediately and freed!
#pragma unroll
        for (int b = MBATCH - 1; b >= 0; --b) {
            const uint32_t tile_base = chunk_base + uint32_t(b) * 64u;
            const uint32_t tile_len =
                (tile_base < N) ? (((N - tile_base) < 64u) ? (N - tile_base) : 64u) : 0u;
            const uint32_t col = tile_base + tid;

            P131 num_b, den_b;
            if (col < N) {
                uint32_t dummy_t = 0u;
                rr_prepare_col_num_den(spec, rx[b], ry[b], &num_b, &den_b, &dummy_t);
            } else {
                num_b = p131_zero();
                den_b = p131_one();
            }

            P131 inv_den_b;
            if (spec.t_inf) {
                inv_den_b = p131_one();
            } else if (b > 0) {
                const PolynomialPair ip = p131_mul_pair(inv_acc, pref[b - 1], den_b);
                inv_den_b = ip.first;
                inv_acc = ip.second;
            } else {
                inv_den_b = inv_acc;
            }

            if (tile_len > 0u) {
                if (tid < tile_len) {
                    P131 a_reg[8];
                    rr_fill_column_d8_regs(spec, rx[b], ry[b], num_b, inv_den_b,
                                           (is_T_mask >> b) & 1u, a_reg);

                    const P131 w = d_w[col];
                    const PolynomialPair p01 = p131_mul_pair(w, a_reg[0], a_reg[1]);
                    const PolynomialPair p23 = p131_mul_pair(w, a_reg[2], a_reg[3]);
                    const PolynomialPair p45 = p131_mul_pair(w, a_reg[4], a_reg[5]);
                    const PolynomialPair p67 = p131_mul_pair(w, a_reg[6], a_reg[7]);

                    s_wa[0][tid] = p01.first;
                    s_wa[1][tid] = p01.second;
                    s_wa[2][tid] = p23.first;
                    s_wa[3][tid] = p23.second;
                    s_wa[4][tid] = p45.first;
                    s_wa[5][tid] = p45.second;
                    s_wa[6][tid] = p67.first;
                    s_wa[7][tid] = p67.second;

#pragma unroll
                    for (int r = 0; r < 8; ++r) {
                        if (K_MODE == 0) {
                            s_ak[r][tid] = a_reg[r];
                        } else if (K_MODE == 1) {
                            s_ak[r][tid] = p131_sqr(a_reg[r]);
                        } else if (K_MODE == 2) {
                            s_ak[r][tid] = p131_sqr(p131_sqr(a_reg[r]));
                        } else {
                            s_ak[r][tid] = frob_lut_apply(s_lut, a_reg[r]);
                        }
                    }
                }
                __syncthreads();

                rr131_accum_shared_tile_d8(s_wa, s_ak, tile_len, r_cell, s_cell, acc);
                __syncthreads();
            }
        }
    }

    const P131 reduced = p131_reduce_acc(acc);
#pragma unroll
    for (int w = 0; w < 5; ++w) {
        if (reduced.v[w]) atomicXor(&d_gram[tid].v[w], reduced.v[w]);
    }
}

// ---- Host Launchers for Cauchy-Binet Gram Reduction + Determinant ----------

static P131 rr131_cauchy_binet_moment_gpu(const P131 *d_A, const P131 *d_w, uint32_t N, int d,
                                          int frob_k, const FrobeniusLut131 *d_lut, P131 *d_gram,
                                          int sm_count, P131 *out_gram_host = nullptr)
{
    if (N < uint32_t(d)) return p131_zero();
    CUDA_CHECK(cudaMemset(d_gram, 0, sizeof(P131) * size_t(d * d)));

    const uint32_t num_tiles = (N + 63u) >> 6;
    if (d == 8) {
        const uint32_t blocks = std::min<uint32_t>(num_tiles, uint32_t(sm_count) * 4u);
        if (frob_k == 0) {
            rr131_gram_d8_kernel<0><<<blocks, 64>>>(d_A, d_w, N, nullptr, d_gram);
        } else if (frob_k == 1) {
            rr131_gram_d8_kernel<1><<<blocks, 64>>>(d_A, d_w, N, nullptr, d_gram);
        } else if (frob_k == 2) {
            rr131_gram_d8_kernel<2><<<blocks, 64>>>(d_A, d_w, N, nullptr, d_gram);
        } else {
            rr131_gram_d8_kernel<3><<<blocks, 64>>>(d_A, d_w, N, d_lut, d_gram);
        }
    } else {
        const uint32_t blocks = std::min<uint32_t>(num_tiles, uint32_t(sm_count) * 2u);
        rr131_gram_general_kernel<<<blocks, 160>>>(d_A, d_w, N, d, frob_k, d_lut, d_gram);
    }
    CUDA_CHECK(cudaGetLastError());

    P131 h_gram[RR_MAX_D * RR_MAX_D];
    CUDA_CHECK(cudaMemcpy(h_gram, d_gram, sizeof(P131) * size_t(d * d), cudaMemcpyDeviceToHost));
    if (out_gram_host) {
        for (int i = 0; i < d * d; ++i) out_gram_host[i] = h_gram[i];
    }
    return det_dxd_p131(h_gram, d);
}

static P131 rr131_fused_cauchy_binet_d8_gpu(const RRRowSpec &spec, const P131 *d_rx,
                                            const P131 *d_ry, const P131 *d_w, uint32_t N,
                                            int frob_k, const FrobeniusLut131 *d_lut, P131 *d_gram,
                                            int sm_count, P131 *out_gram_host = nullptr)
{
    if (N < 8u) return p131_zero();
    CUDA_CHECK(cudaMemset(d_gram, 0, sizeof(P131) * 64u));

    const uint32_t num_chunks = (N + 511u) >> 9;
    const uint32_t blocks = std::min<uint32_t>(num_chunks, uint32_t(sm_count) * 3u);
    if (frob_k == 0) {
        rr131_fused_matrix_gram_d8_kernel<0, 8>
            <<<blocks, 64>>>(spec, d_rx, d_ry, d_w, N, nullptr, d_gram);
    } else if (frob_k == 1) {
        rr131_fused_matrix_gram_d8_kernel<1, 8>
            <<<blocks, 64>>>(spec, d_rx, d_ry, d_w, N, nullptr, d_gram);
    } else if (frob_k == 2) {
        rr131_fused_matrix_gram_d8_kernel<2, 8>
            <<<blocks, 64>>>(spec, d_rx, d_ry, d_w, N, nullptr, d_gram);
    } else {
        rr131_fused_matrix_gram_d8_kernel<3, 8>
            <<<blocks, 64>>>(spec, d_rx, d_ry, d_w, N, d_lut, d_gram);
    }
    CUDA_CHECK(cudaGetLastError());

    P131 h_gram[64];
    CUDA_CHECK(cudaMemcpy(h_gram, d_gram, sizeof(P131) * 64u, cudaMemcpyDeviceToHost));
    if (out_gram_host) {
        for (int i = 0; i < 64; ++i) out_gram_host[i] = h_gram[i];
    }
    return det_dxd_p131(h_gram, 8);
}

// ============================================================================
// Independent Host Reference in Certicom's Public Polynomial Basis
// F_2[t] / (t^131 + t^13 + t^2 + t + 1) — shares ZERO arithmetic with packed131.h
// ============================================================================

namespace certicom_ref
{

struct F2 {
    uint64_t w[3];
};

static inline F2 f2_zero() { return F2{{0, 0, 0}}; }
static inline F2 f2_one() { return F2{{1, 0, 0}}; }
static inline bool f2_is_zero(const F2 &a) { return (a.w[0] | a.w[1] | (a.w[2] & 7ull)) == 0ull; }
static inline F2 f2_add(const F2 &a, const F2 &b)
{
    return F2{{a.w[0] ^ b.w[0], a.w[1] ^ b.w[1], (a.w[2] ^ b.w[2]) & 7ull}};
}

static inline F2 f2_from_p131(const P131 &p)
{
    uint64_t w[3];
    p131_to_u64x3(p, w);
    return F2{{w[0], w[1], w[2] & 7ull}};
}

static inline P131 f2_to_p131(const F2 &a)
{
    return p131_from_u64x3(a.w[0], a.w[1], a.w[2] & 7ull);
}

static inline void f2_xor_bit(uint64_t acc[5], int bit) { acc[bit >> 6] ^= (1ull << (bit & 63)); }
static inline int f2_get_bit(const uint64_t acc[5], int bit)
{
    return int((acc[bit >> 6] >> (bit & 63)) & 1ull);
}

static F2 f2_mul(const F2 &a, const F2 &b)
{
    uint64_t prod[5] = {0, 0, 0, 0, 0};
    for (int i = 0; i < 131; ++i) {
        if (!((a.w[i >> 6] >> (i & 63)) & 1ull)) continue;
        const int ws = i >> 6;
        const int bs = i & 63;
        if (bs == 0) {
            for (int j = 0; j < 3; ++j) prod[ws + j] ^= b.w[j];
        } else {
            uint64_t carry = 0;
            for (int j = 0; j < 3; ++j) {
                prod[ws + j] ^= (b.w[j] << bs) | carry;
                carry = b.w[j] >> (64 - bs);
            }
            if (ws + 3 < 5) prod[ws + 3] ^= carry;
        }
    }
    for (int bit = 260; bit >= 131; --bit) {
        if (f2_get_bit(prod, bit)) {
            const int d = bit - 131;
            f2_xor_bit(prod, bit);
            f2_xor_bit(prod, d + 13);
            f2_xor_bit(prod, d + 2);
            f2_xor_bit(prod, d + 1);
            f2_xor_bit(prod, d);
        }
    }
    return F2{{prod[0], prod[1], prod[2] & 7ull}};
}

static F2 f2_sqr(const F2 &a) { return f2_mul(a, a); }

static F2 f2_sqr_n(F2 a, int k)
{
    for (int i = 0; i < k; ++i) a = f2_sqr(a);
    return a;
}

static F2 f2_inv(const F2 &a)
{
    if (f2_is_zero(a)) return f2_zero();
    // Fermat inverse a^(2^131 - 2)
    F2 acc = f2_one();
    F2 cur = f2_sqr(a);
    for (int i = 1; i < 131; ++i) {
        acc = f2_mul(acc, cur);
        cur = f2_sqr(cur);
    }
    return acc;
}

static F2 f2_det(const std::vector<F2> &m_in, int d)
{
    std::vector<F2> M = m_in;
    F2 det = f2_one();
    for (int i = 0; i < d; ++i) {
        int piv = i;
        while (piv < d && f2_is_zero(M[piv * d + i])) ++piv;
        if (piv == d) return f2_zero();
        if (piv != i) {
            for (int c = i; c < d; ++c) std::swap(M[i * d + c], M[piv * d + c]);
        }
        F2 pv = M[i * d + i];
        det = f2_mul(det, pv);
        F2 inv = f2_inv(pv);
        for (int r = i + 1; r < d; ++r) {
            if (f2_is_zero(M[r * d + i])) continue;
            F2 fac = f2_mul(M[r * d + i], inv);
            for (int c = i + 1; c < d; ++c) {
                M[r * d + c] = f2_add(M[r * d + c], f2_mul(fac, M[i * d + c]));
            }
        }
    }
    return det;
}

} // namespace certicom_ref

// ============================================================================
// Combinatorial & Deterministic PRNG Helpers for Verification / Benchmarks
// ============================================================================

struct SplitMix64 {
    uint64_t state;
    explicit SplitMix64(uint64_t seed) : state(seed) {}
    uint64_t next_u64()
    {
        uint64_t z = (state += 0x9e3779b97f4a7c15ull);
        z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ull;
        z = (z ^ (z >> 27)) * 0x94d049bb133111ebull;
        return z ^ (z >> 31);
    }
    P131 next_nonzero_p131()
    {
        for (;;) {
            P131 r = p131_from_u64x3(next_u64(), next_u64(), next_u64() & 7ull);
            if (!p131_is_zero(r)) return r;
        }
    }
};

static void enumerate_combinations(uint32_t N, int d, std::vector<uint32_t> *out_flat)
{
    out_flat->clear();
    if (uint32_t(d) > N || d <= 0) return;
    std::vector<uint32_t> cur(d);
    for (int i = 0; i < d; ++i) cur[i] = uint32_t(i);
    for (;;) {
        for (int i = 0; i < d; ++i) out_flat->push_back(cur[i]);
        int pos = d - 1;
        while (pos >= 0 && cur[pos] == N - uint32_t(d - pos)) --pos;
        if (pos < 0) break;
        ++cur[pos];
        for (int j = pos + 1; j < d; ++j) cur[j] = cur[j - 1] + 1u;
    }
}

// ---- Coordinate-Only End-to-End Uncolored d=4 Solver (uncolored.md s.1-5) --
//
// Input: ONLY curve generator G, mixed-radix bases B[0..3], and target point Q
// via its affine curve coordinates (Q.x, Q.y, Q.inf).  ZERO access to scalar x!
// Every oracle query ask(removed) builds the 4 x N' Riemann-Roch matrix A_T on
// GPU and evaluates uncolored.md eq. (6) over GF(2^131) across all C(N', 4)
// 4x4 minors on GPU, returning ONLY the char-2 eq. (6) parity indicator!

struct UncoloredD4Workspace {
    uint32_t max_N;
    uint32_t max_triples;
    P131 *d_full_rx;
    P131 *d_full_ry;
    P131 *d_sub_rx;
    P131 *d_sub_ry;
    P131 *d_A;
    TripleIdx *d_triples;
    uint32_t *d_parity;
    uint32_t *d_hits;
    std::vector<std::vector<TripleIdx>> triples_by_n;

    void init(uint32_t N_max)
    {
        max_N = N_max;
        max_triples = (N_max * (N_max - 1u) * (N_max - 2u)) / 6u;
        CUDA_CHECK(cudaMalloc(&d_full_rx, sizeof(P131) * max_N));
        CUDA_CHECK(cudaMalloc(&d_full_ry, sizeof(P131) * max_N));
        CUDA_CHECK(cudaMalloc(&d_sub_rx, sizeof(P131) * max_N));
        CUDA_CHECK(cudaMalloc(&d_sub_ry, sizeof(P131) * max_N));
        CUDA_CHECK(cudaMalloc(&d_A, sizeof(P131) * 4u * max_N));
        CUDA_CHECK(cudaMalloc(&d_triples, sizeof(TripleIdx) * max_triples));
        CUDA_CHECK(cudaMalloc(&d_parity, sizeof(uint32_t)));
        CUDA_CHECK(cudaMalloc(&d_hits, sizeof(uint32_t)));

        triples_by_n.resize(max_N + 1u);
        for (uint32_t n = 4u; n <= max_N; ++n) {
            auto &vec = triples_by_n[n];
            vec.reserve((n * (n - 1u) * (n - 2u)) / 6u);
            for (uint16_t i0 = 0; i0 + 3u < n; ++i0) {
                for (uint16_t i1 = i0 + 1u; i1 + 2u < n; ++i1) {
                    for (uint16_t i2 = i1 + 1u; i2 + 1u < n; ++i2) {
                        vec.push_back(TripleIdx{i0, i1, i2, 0});
                    }
                }
            }
        }
    }

    void destroy()
    {
        cudaFree(d_full_rx);
        cudaFree(d_full_ry);
        cudaFree(d_sub_rx);
        cudaFree(d_sub_ry);
        cudaFree(d_A);
        cudaFree(d_triples);
        cudaFree(d_parity);
        cudaFree(d_hits);
    }
};

struct UncoloredSolveStats {
    uint64_t oracle_queries;
    uint64_t multi_hit_full_queries;
    uint64_t char2_canceled_multi_hits;
    uint64_t unique_hit_full_queries;
};

static bool rr131_solve_d4_coord_only(const RRPoint &G, const RRPoint &Q_target_coords_only,
                                      const uint32_t bases[4], int sm_count,
                                      UncoloredD4Workspace &ws, uint64_t *out_recovered_x,
                                      UncoloredSolveStats *stats)
{
    RRUncoloredTableDesc desc;
    if (!rr_init_uncolored_desc(&desc, 4, bases, G)) return false;
    const uint32_t N = desc.N;
    const uint64_t A_u64 = desc.A.w[0];
    const uint64_t L_u64 = 4ull * A_u64;

    // Build table A on GPU once, copy coordinates to host buffer for fast subtable gathering.
    rr131_build_table_gpu(desc, ws.d_full_rx, ws.d_full_ry, sm_count);
    CUDA_CHECK(cudaDeviceSynchronize());

    std::vector<P131> h_rx(N), h_ry(N);
    CUDA_CHECK(cudaMemcpy(h_rx.data(), ws.d_full_rx, sizeof(P131) * N, cudaMemcpyDeviceToHost));
    CUDA_CHECK(cudaMemcpy(h_ry.data(), ws.d_full_ry, sizeof(P131) * N, cudaMemcpyDeviceToHost));

    // Determine shift schedule:
    // If min(B_i) >= (d+2)*(H+1), use standard uncolored.md H = d*(2d+9)+1 schedule;
    // else (r = ell >> 8*A, so k = 0 is the unique wrap-around) use compact shifts c in [0, B_min).
    uint32_t b_min = bases[0];
    for (int i = 1; i < 4; ++i) b_min = std::min(b_min, bases[i]);
    const bool use_standard = (b_min >= uint32_t(desc.d + 2) * (desc.H + 1u));
    const uint32_t num_shifts = use_standard ? desc.H : b_min;

    std::vector<uint32_t> all_cols(N);
    std::iota(all_cols.begin(), all_cols.end(), 0u);

    std::set<uint64_t> verified_candidates;

    for (uint32_t l = 0u; l < num_shifts; ++l) {
        const U131 S_l = use_standard ? rr_shift_S_l(desc, l) : rr_shift_compact(desc, l);
        const int64_t s_i64 = int64_t(S_l.w[0]);

        for (uint64_t tau = 0ull; tau <= 4ull; ++tau) {
            const RRPoint T = rr_shifted_target(Q_target_coords_only, G, S_l, tau, desc.A);
            const RRRowSpec spec = rr_make_row_spec(4, T);

            auto ask_eq6_gpu = [&](const std::vector<uint8_t> &removed_mask,
                                   uint32_t *out_raw_hits) -> bool {
                std::vector<P131> sub_rx, sub_ry;
                sub_rx.reserve(N);
                sub_ry.reserve(N);
                for (uint32_t c = 0u; c < N; ++c) {
                    if (!removed_mask[c]) {
                        sub_rx.push_back(h_rx[c]);
                        sub_ry.push_back(h_ry[c]);
                    }
                }
                const uint32_t Np = uint32_t(sub_rx.size());
                if (Np < 4u) {
                    if (out_raw_hits) *out_raw_hits = 0u;
                    return false;
                }
                if (stats) ++stats->oracle_queries;

                CUDA_CHECK(cudaMemcpy(ws.d_sub_rx, sub_rx.data(), sizeof(P131) * Np,
                                      cudaMemcpyHostToDevice));
                CUDA_CHECK(cudaMemcpy(ws.d_sub_ry, sub_ry.data(), sizeof(P131) * Np,
                                      cudaMemcpyHostToDevice));
                rr131_build_matrix_gpu(spec, ws.d_sub_rx, ws.d_sub_ry, ws.d_A, Np);

                const auto &triples = ws.triples_by_n[Np];
                const uint32_t ntr = uint32_t(triples.size());
                CUDA_CHECK(cudaMemcpy(ws.d_triples, triples.data(), sizeof(TripleIdx) * ntr,
                                      cudaMemcpyHostToDevice));
                CUDA_CHECK(cudaMemset(ws.d_parity, 0, sizeof(uint32_t)));
                CUDA_CHECK(cudaMemset(ws.d_hits, 0, sizeof(uint32_t)));

                const uint32_t tpb = 256u;
                const uint32_t blocks = (ntr + tpb - 1u) / tpb;
                rr131_d4_eq6_oracle_kernel<<<blocks, tpb>>>(ws.d_A, Np, ws.d_triples, ntr,
                                                            ws.d_parity, ws.d_hits);
                CUDA_CHECK(cudaGetLastError());

                uint32_t parity_bit = 0u, exact_hits = 0u;
                CUDA_CHECK(
                    cudaMemcpy(&parity_bit, ws.d_parity, sizeof(uint32_t), cudaMemcpyDeviceToHost));
                CUDA_CHECK(
                    cudaMemcpy(&exact_hits, ws.d_hits, sizeof(uint32_t), cudaMemcpyDeviceToHost));
                if (out_raw_hits) *out_raw_hits = exact_hits;
                // Strictly return ONLY the characteristic-2 eq. (6) parity indicator!
                return (parity_bit & 1u) != 0u;
            };

            // Full-table query (removed = empty):
            std::vector<uint8_t> empty_mask(N, 0u);
            uint32_t raw_full_hits = 0u;
            const bool full_nonzero = ask_eq6_gpu(empty_mask, &raw_full_hits);
            if (stats) {
                if (raw_full_hits == 1u) ++stats->unique_hit_full_queries;
                if (raw_full_hits > 1u) {
                    ++stats->multi_hit_full_queries;
                    if (!full_nonzero) ++stats->char2_canceled_multi_hits;
                }
            }
            if (!full_nonzero) continue;

            // Binary-deletion subset readout (uncolored.md section 3 / test_uncolored.py decode):
            std::vector<std::vector<uint32_t>> active = {all_cols};
            bool aborted = false;
            for (;;) {
                bool need_split = false;
                for (const auto &part : active) {
                    if (part.size() > 1u) {
                        need_split = true;
                        break;
                    }
                }
                if (!need_split) break;

                std::vector<std::vector<uint32_t>> next_parts;
                for (const auto &part : active) {
                    if (part.size() <= 1u) {
                        next_parts.push_back(part);
                        continue;
                    }
                    const size_t mid = part.size() / 2u;
                    std::vector<uint32_t> left(part.begin(), part.begin() + mid);
                    std::vector<uint32_t> right(part.begin() + mid, part.end());

                    for (const auto *half : {&left, &right}) {
                        std::vector<uint8_t> rem(N, 0u);
                        for (uint32_t c : *half) rem[c] = 1u;
                        // Removing half kills the unique solution iff ask(half) == 0 (false).
                        if (!ask_eq6_gpu(rem, nullptr)) {
                            next_parts.push_back(*half);
                        }
                    }
                }
                if (next_parts.size() > 4u) {
                    aborted = true;
                    break;
                }
                active = std::move(next_parts);
            }

            if (aborted || active.size() != 4u) continue;

            // Reconstruct candidate subset & check curve group equality [x']G == Q!
            RRPoint pt_sum = rr_pt_inf();
            int64_t W_sum = 0;
            for (int j = 0; j < 4; ++j) {
                const uint32_t col = active[j][0];
                pt_sum = rr_pt_add(pt_sum, RRPoint{h_rx[col], h_ry[col], 0});
                W_sum += int64_t(rr_column_scalar(desc, col).w[0]);
            }
            if (!rr_pt_eq(pt_sum, T)) continue;

            const int64_t x_cand = W_sum - s_i64 + int64_t(tau * A_u64);
            if (x_cand >= 0 && uint64_t(x_cand) <= L_u64) {
                if (rr_pt_eq(rr_pt_mul_u64(G, uint64_t(x_cand)), Q_target_coords_only)) {
                    verified_candidates.insert(uint64_t(x_cand));
                }
            }
        }
    }

    if (verified_candidates.size() != 1u) return false;
    *out_recovered_x = *verified_candidates.begin();
    return true;
}

// ============================================================================
// Verification Suite (--verify)
// ============================================================================

static int run_verify(int device, bool allow_6000)
{
    int failures = 0;
    auto check = [&](bool cond, const char *msg) {
        if (!cond) {
            fprintf(stderr, "  FAIL: %s\n", msg);
            ++failures;
        } else {
            printf("  PASS: %s\n", msg);
        }
    };

    cudaDeviceProp prop;
    select_safe_gpu_device(device, allow_6000, &prop);
    printf("=== ecdlp-rr131 --verify on GPU %d: %s (sm_%d%d, %d SMs) ===\n", device, prop.name,
           prop.major, prop.minor, prop.multiProcessorCount);

    // ---- [1] ECC2K-130 Curve Arithmetic & Field Isomorphism ----------------
    printf("\n[1/5] ECC2K-130 GF(2^131) Curve Arithmetic & Frobenius Isomorphism\n");
    CerticomBasisBridge bridge;
    check(bridge.init(), "CerticomBasisBridge init & t^131 + t^13 + t^2 + t + 1 == 0");

    const P131 gx_cert = CerticomBasisBridge::parse_hex_p131("051C99BFA6F18DE467C80C23B98C7994AA");
    const P131 gy_cert = CerticomBasisBridge::parse_hex_p131("042EA2D112ECEC71FCF7E000D7EFC978BD");
    const P131 qx_cert = CerticomBasisBridge::parse_hex_p131("06C997F3E7F2C66A4A5D2FDA13756A37B1");
    const P131 qy_cert = CerticomBasisBridge::parse_hex_p131("04A38D11829D32D347BD0C0F584D546E9A");

    const RRPoint G = ecc2k130_challenge_G_poly();
    const RRPoint Q_chal = ecc2k130_challenge_Q_poly();
    const U131 ell = ecc2k130_ell();

    check(p131_eq(bridge.cert_to_poly(gx_cert), G.x) &&
              p131_eq(bridge.cert_to_poly(gy_cert), G.y) &&
              p131_eq(bridge.cert_to_poly(qx_cert), Q_chal.x) &&
              p131_eq(bridge.cert_to_poly(qy_cert), Q_chal.y),
          "Certicom challenge (G, Q) == packed131.h polynomial-basis (G, Q)");
    check(rr_pt_on_curve(G) && rr_pt_on_curve(Q_chal),
          "G and Q satisfy y^2 + xy = x^3 + 1 over GF(2^131)");
    check(rr_pt_mul(G, ell).inf == 1 && rr_pt_mul(Q_chal, ell).inf == 1,
          "[ell]G == O and [ell]Q == O (prime order ell = 2^129 + 0x4d4fdd5703a3f269)");

    {
        // Group axioms: negation -(x,y)=(x,x+y), doubling, associativity, 130-bit distributivity.
        const RRPoint T2 = RRPoint{p131_zero(), p131_one(), 0}; // 2-torsion point (0, 1)
        bool grp_ok = rr_pt_on_curve(T2) && rr_pt_dbl(T2).inf == 1 && rr_pt_eq(rr_pt_neg(T2), T2);
        grp_ok = grp_ok && (rr_pt_add(G, rr_pt_neg(G)).inf == 1) &&
                 rr_pt_eq(rr_pt_dbl(G), rr_pt_add(G, G));

        U131 ka = {{0x92a3b4c5d6e7f809ull, 0x1a2b3c4d5e6f7081ull, 0x1ull}};
        U131 kb = {{0x13579bdf2468ace1ull, 0x2468ace013579bdfull, 0x0ull}};
        RRPoint Pa = rr_pt_mul(G, ka);
        RRPoint Pb = rr_pt_mul(G, kb);
        RRPoint Pab1 = rr_pt_add(Pa, Pb);
        RRPoint Pab2 = rr_pt_mul(G, u131_add(ka, kb));
        RRPoint assoc1 = rr_pt_add(rr_pt_add(Pa, Pb), Q_chal);
        RRPoint assoc2 = rr_pt_add(Pa, rr_pt_add(Pb, Q_chal));
        grp_ok = grp_ok && rr_pt_on_curve(Pa) && rr_pt_on_curve(Pb) && rr_pt_eq(Pab1, Pab2) &&
                 rr_pt_eq(assoc1, assoc2);
        check(grp_ok,
              "Curve negation -(x,y)=(x,x+y), doubling, 2-torsion (0,1), associativity & [a+b]G==[a]G+[b]G");
    }

    {
        // Verify Frobenius nibble LUT matches p131_sqr_n and Certicom f2_sqr_n for ALL k = 0..130!
        SplitMix64 rng(0x202612160001ull);
        bool frob_ok = true;
        std::vector<P131> samples(16);
        for (int s = 0; s < 16; ++s) samples[s] = rng.next_nonzero_p131();
        for (int k = 0; k <= 130 && frob_ok; ++k) {
            FrobeniusLut131 lut;
            frob_lut_init_host(&lut, k);
            for (int s = 0; s < 16; ++s) {
                P131 v_lut = frob_lut_apply(lut.table, samples[s]);
                P131 v_sqr = p131_sqr_n(samples[s], k);
                if (!p131_eq(v_lut, v_sqr)) {
                    frob_ok = false;
                    break;
                }
                if (s == 0) {
                    certicom_ref::F2 c_in =
                        certicom_ref::f2_from_p131(bridge.poly_to_cert(samples[s]));
                    certicom_ref::F2 c_out = certicom_ref::f2_sqr_n(c_in, k);
                    P131 back = bridge.cert_to_poly(certicom_ref::f2_to_p131(c_out));
                    if (!p131_eq(back, v_lut)) {
                        frob_ok = false;
                        break;
                    }
                }
            }
        }
        // Check x^(2^131) == x.
        frob_ok = frob_ok && p131_eq(p131_sqr_n(G.x, 131), G.x);
        check(frob_ok,
              "F_2-linear 4-bit nibble FrobeniusLut131 == p131_sqr_n == Certicom ref for ALL k in [0, 130]");
    }

    // ---- [2] GPU Table A & GPU d x N Riemann-Roch Matrix A_T Builder -------
    printf("\n[2/5] GPU Uncolored Table A & Batched-Montgomery Riemann-Roch Matrix A_T (d in [3, 12])\n");
    {
        bool mat_all_ok = true;
        for (int d : {3, 4, 6, 8, 12}) {
            uint32_t bases[RR_MAX_D];
            for (int i = 0; i < d; ++i) bases[i] = uint32_t(25 + i * 3);
            RRUncoloredTableDesc desc;
            if (!rr_init_uncolored_desc(&desc, d, bases, G)) {
                mat_all_ok = false;
                break;
            }
            const uint32_t N = desc.N;

            P131 *d_rx = nullptr, *d_ry = nullptr, *d_A = nullptr;
            CUDA_CHECK(cudaMalloc(&d_rx, sizeof(P131) * N));
            CUDA_CHECK(cudaMalloc(&d_ry, sizeof(P131) * N));
            CUDA_CHECK(cudaMalloc(&d_A, sizeof(P131) * size_t(d) * N));

            rr131_build_table_gpu(desc, d_rx, d_ry, prop.multiProcessorCount);
            CUDA_CHECK(cudaDeviceSynchronize());

            std::vector<P131> h_rx(N), h_ry(N);
            CUDA_CHECK(cudaMemcpy(h_rx.data(), d_rx, sizeof(P131) * N, cudaMemcpyDeviceToHost));
            CUDA_CHECK(cudaMemcpy(h_ry.data(), d_ry, sizeof(P131) * N, cudaMemcpyDeviceToHost));

            // Verify every GPU table point equals [b * D_i]G!
            for (uint32_t col = 0; col < N; ++col) {
                RRPoint ref_pt = rr_pt_mul(G, rr_column_scalar(desc, col));
                if (!p131_eq(ref_pt.x, h_rx[col]) || !p131_eq(ref_pt.y, h_ry[col])) {
                    mat_all_ok = false;
                    break;
                }
            }

            // Test 5 targets T: shifted challenge Q, T = O, T = R_5 (in table!), T = -R_7, T = (0,1) 2-torsion!
            RRPoint targets[5] = {
                rr_shifted_target(Q_chal, G, rr_shift_S_l(desc, 1), 1ull, desc.A),
                rr_pt_inf(),
                RRPoint{h_rx[5], h_ry[5], 0},
                rr_pt_neg(RRPoint{h_rx[7], h_ry[7], 0}),
                RRPoint{p131_zero(), p131_one(), 0},
            };

            for (int ti = 0; ti < 5 && mat_all_ok; ++ti) {
                RRRowSpec spec = rr_make_row_spec(d, targets[ti]);
                rr131_build_matrix_gpu(spec, d_rx, d_ry, d_A, N);
                CUDA_CHECK(cudaDeviceSynchronize());

                std::vector<P131> h_A(size_t(d) * N);
                CUDA_CHECK(cudaMemcpy(h_A.data(), d_A, sizeof(P131) * size_t(d) * N,
                                      cudaMemcpyDeviceToHost));

                for (uint32_t col = 0; col < N; ++col) {
                    P131 ref_col[RR_MAX_D];
                    rr_eval_column_single(spec, RRPoint{h_rx[col], h_ry[col], 0}, ref_col);
                    for (int r = 0; r < d; ++r) {
                        if (!p131_eq(h_A[size_t(r) * N + col], ref_col[r])) {
                            mat_all_ok = false;
                            break;
                        }
                    }
                    // On generic target ti == 0, also check h_T against Certicom f2_inv!
                    if (ti == 0 && col < 8u) {
                        certicom_ref::F2 rx_c =
                            certicom_ref::f2_from_p131(bridge.poly_to_cert(h_rx[col]));
                        certicom_ref::F2 ry_c =
                            certicom_ref::f2_from_p131(bridge.poly_to_cert(h_ry[col]));
                        certicom_ref::F2 xt_c =
                            certicom_ref::f2_from_p131(bridge.poly_to_cert(targets[0].x));
                        certicom_ref::F2 yt_c =
                            certicom_ref::f2_from_p131(bridge.poly_to_cert(targets[0].y));
                        certicom_ref::F2 num_c =
                            certicom_ref::f2_add(ry_c, certicom_ref::f2_add(xt_c, yt_c));
                        certicom_ref::F2 den_c = certicom_ref::f2_add(rx_c, xt_c);
                        certicom_ref::F2 ht_c =
                            certicom_ref::f2_mul(num_c, certicom_ref::f2_inv(den_c));
                        P131 ht_poly = bridge.cert_to_poly(certicom_ref::f2_to_p131(ht_c));
                        if (!p131_eq(ht_poly, h_A[size_t(d - 1) * N + col])) {
                            mat_all_ok = false;
                            break;
                        }
                    }
                }
            }

            cudaFree(d_rx);
            cudaFree(d_ry);
            cudaFree(d_A);
        }
        check(mat_all_ok,
              "GPU table builder & batched-Montgomery A_T match host & Certicom ref across d={3,4,6,8,12} (incl. T=O, T in A, -T in A, 2-torsion)");
    }

    // ---- [3] uncolored.md section 5 Theorem: det(A_{T,I}) = 0 <=> sum_{R in I} R = T ----
    printf("\n[3/5] uncolored.md Section 5 Theorem: det(A_{T,I}) = 0 <=> sum_{R in I} R = T (rank = d-1)\n");
    for (int d : {4, 6, 8}) {
        // Build an uncolored ECC2K-130 table of N >= 512 points.
        uint32_t bases[RR_MAX_D];
        const uint32_t b_each = (512u + uint32_t(d) - 1u) / uint32_t(d) + 1u;
        for (int i = 0; i < d; ++i) bases[i] = b_each;
        RRUncoloredTableDesc desc;
        rr_init_uncolored_desc(&desc, d, bases, G);
        const uint32_t N = desc.N;

        P131 *d_rx = nullptr, *d_ry = nullptr, *d_A = nullptr;
        CUDA_CHECK(cudaMalloc(&d_rx, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_ry, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_A, sizeof(P131) * size_t(d) * N));
        rr131_build_table_gpu(desc, d_rx, d_ry, prop.multiProcessorCount);
        CUDA_CHECK(cudaDeviceSynchronize());

        std::vector<P131> h_rx(N), h_ry(N);
        CUDA_CHECK(cudaMemcpy(h_rx.data(), d_rx, sizeof(P131) * N, cudaMemcpyDeviceToHost));
        CUDA_CHECK(cudaMemcpy(h_ry.data(), d_ry, sizeof(P131) * N, cudaMemcpyDeviceToHost));

        SplitMix64 rng(0x5ec50000ull + uint64_t(d));
        auto sample_d_subset = [&](uint32_t out_sub[RR_MAX_D]) {
            int got = 0;
            while (got < d) {
                uint32_t cand = uint32_t(rng.next_u64() % uint64_t(N));
                bool dup = false;
                for (int j = 0; j < got; ++j) {
                    if (out_sub[j] == cand) {
                        dup = true;
                        break;
                    }
                }
                if (!dup) out_sub[got++] = cand;
            }
            std::sort(out_sub, out_sub + d);
        };

        // (a) 1,024 random non-hitting d-subsets against shifted challenge target T_chal:
        const uint32_t NUM_NONHIT = 1024u;
        const RRPoint T_chal = rr_shifted_target(Q_chal, G, rr_shift_S_l(desc, 2), 1ull, desc.A);
        const RRRowSpec spec_chal = rr_make_row_spec(d, T_chal);
        rr131_build_matrix_gpu(spec_chal, d_rx, d_ry, d_A, N);

        std::vector<uint32_t> h_subs(size_t(NUM_NONHIT) * d);
        for (uint32_t m = 0; m < NUM_NONHIT;) {
            uint32_t sub[RR_MAX_D];
            sample_d_subset(sub);
            RRPoint sum_pt = rr_pt_inf();
            for (int j = 0; j < d; ++j) {
                sum_pt = rr_pt_add(sum_pt, RRPoint{h_rx[sub[j]], h_ry[sub[j]], 0});
            }
            if (rr_pt_eq(sum_pt, T_chal)) continue; // guarantee non-hitting
            for (int j = 0; j < d; ++j) h_subs[size_t(m) * d + j] = sub[j];
            ++m;
        }

        uint32_t *d_subs = nullptr;
        P131 *d_det_fast = nullptr, *d_det_gauss = nullptr;
        int *d_rank = nullptr;
        CUDA_CHECK(cudaMalloc(&d_subs, sizeof(uint32_t) * h_subs.size()));
        CUDA_CHECK(cudaMalloc(&d_det_fast, sizeof(P131) * NUM_NONHIT));
        CUDA_CHECK(cudaMalloc(&d_det_gauss, sizeof(P131) * NUM_NONHIT));
        CUDA_CHECK(cudaMalloc(&d_rank, sizeof(int) * NUM_NONHIT));
        CUDA_CHECK(cudaMemcpy(d_subs, h_subs.data(), sizeof(uint32_t) * h_subs.size(),
                              cudaMemcpyHostToDevice));

        rr131_subset_minors_verify_kernel<<<(NUM_NONHIT + 127u) / 128u, 128u>>>(
            d_A, N, d, d_subs, NUM_NONHIT, d_det_fast, d_det_gauss, d_rank);
        CUDA_CHECK(cudaDeviceSynchronize());

        std::vector<P131> h_df(NUM_NONHIT), h_dg(NUM_NONHIT);
        std::vector<int> h_rnk(NUM_NONHIT);
        CUDA_CHECK(
            cudaMemcpy(h_df.data(), d_det_fast, sizeof(P131) * NUM_NONHIT, cudaMemcpyDeviceToHost));
        CUDA_CHECK(cudaMemcpy(h_dg.data(), d_det_gauss, sizeof(P131) * NUM_NONHIT,
                              cudaMemcpyDeviceToHost));
        CUDA_CHECK(
            cudaMemcpy(h_rnk.data(), d_rank, sizeof(int) * NUM_NONHIT, cudaMemcpyDeviceToHost));

        bool nonhit_ok = true;
        for (uint32_t m = 0; m < NUM_NONHIT; ++m) {
            if (p131_is_zero(h_df[m]) || !p131_eq(h_df[m], h_dg[m]) || h_rnk[m] != d) {
                nonhit_ok = false;
                break;
            }
        }
        // Cross-check first 8 non-hitting minors against Certicom polynomial-basis f2_det!
        if (nonhit_ok) {
            std::vector<P131> h_A(size_t(d) * N);
            CUDA_CHECK(
                cudaMemcpy(h_A.data(), d_A, sizeof(P131) * size_t(d) * N, cudaMemcpyDeviceToHost));
            for (uint32_t m = 0; m < 8u; ++m) {
                std::vector<certicom_ref::F2> mc(size_t(d * d));
                for (int r = 0; r < d; ++r) {
                    for (int c = 0; c < d; ++c) {
                        uint32_t col = h_subs[size_t(m) * d + c];
                        mc[r * d + c] = certicom_ref::f2_from_p131(
                            bridge.poly_to_cert(h_A[size_t(r) * N + col]));
                    }
                }
                certicom_ref::F2 cd = certicom_ref::f2_det(mc, d);
                if (!p131_eq(bridge.cert_to_poly(certicom_ref::f2_to_p131(cd)), h_df[m])) {
                    nonhit_ok = false;
                    break;
                }
            }
        }

        // (b) 1,024 planted hitting d-subsets T = sum_{j=1}^d R_{i_j}:
        //     Batch on GPU: build a compact 1024*d-column matrix where each 1024 planted
        //     hitting d-subset has its own target T_m = sum_{j=1}^d R_{i_{m,j}}!
        const uint32_t NUM_HIT = 1024u;
        std::vector<P131> hit_mats(size_t(NUM_HIT) * d * d);
        for (uint32_t m = 0; m < NUM_HIT; ++m) {
            uint32_t sub[RR_MAX_D];
            sample_d_subset(sub);
            RRPoint T_hit = rr_pt_inf();
            for (int j = 0; j < d; ++j) {
                T_hit = rr_pt_add(T_hit, RRPoint{h_rx[sub[j]], h_ry[sub[j]], 0});
            }
            // Note: on the last 16 trials, also test T_hit in I by picking R_{d-1} so R_0..R_{d-2} sum to O?
            // All table scalars are positive < A < ell/2, so T_hit is a real curve point != O.
            RRRowSpec sp = rr_make_row_spec(d, T_hit);
            for (int c = 0; c < d; ++c) {
                P131 col_v[RR_MAX_D];
                rr_eval_column_single(sp, RRPoint{h_rx[sub[c]], h_ry[sub[c]], 0}, col_v);
                for (int r = 0; r < d; ++r) {
                    hit_mats[size_t(r) * (NUM_HIT * d) + size_t(m * d + c)] = col_v[r];
                }
            }
        }
        P131 *d_hit_A = nullptr;
        CUDA_CHECK(cudaMalloc(&d_hit_A, sizeof(P131) * hit_mats.size()));
        CUDA_CHECK(cudaMemcpy(d_hit_A, hit_mats.data(), sizeof(P131) * hit_mats.size(),
                              cudaMemcpyHostToDevice));
        std::vector<uint32_t> hit_subs(size_t(NUM_HIT) * d);
        for (uint32_t m = 0; m < NUM_HIT; ++m) {
            for (int c = 0; c < d; ++c) hit_subs[size_t(m) * d + c] = m * uint32_t(d) + uint32_t(c);
        }
        CUDA_CHECK(cudaMemcpy(d_subs, hit_subs.data(), sizeof(uint32_t) * hit_subs.size(),
                              cudaMemcpyHostToDevice));

        rr131_subset_minors_verify_kernel<<<(NUM_HIT + 127u) / 128u, 128u>>>(
            d_hit_A, NUM_HIT * uint32_t(d), d, d_subs, NUM_HIT, d_det_fast, d_det_gauss, d_rank);
        CUDA_CHECK(cudaDeviceSynchronize());

        CUDA_CHECK(
            cudaMemcpy(h_df.data(), d_det_fast, sizeof(P131) * NUM_HIT, cudaMemcpyDeviceToHost));
        CUDA_CHECK(
            cudaMemcpy(h_dg.data(), d_det_gauss, sizeof(P131) * NUM_HIT, cudaMemcpyDeviceToHost));
        CUDA_CHECK(cudaMemcpy(h_rnk.data(), d_rank, sizeof(int) * NUM_HIT, cudaMemcpyDeviceToHost));

        bool hit_ok = true;
        for (uint32_t m = 0; m < NUM_HIT; ++m) {
            if (!p131_is_zero(h_df[m]) || !p131_is_zero(h_dg[m]) || h_rnk[m] != d - 1) {
                hit_ok = false;
                break;
            }
        }

        cudaFree(d_hit_A);
        cudaFree(d_subs);
        cudaFree(d_det_fast);
        cudaFree(d_det_gauss);
        cudaFree(d_rank);
        cudaFree(d_rx);
        cudaFree(d_ry);
        cudaFree(d_A);

        char msg[180];
        snprintf(msg, sizeof(msg),
                 "d=%d (N=%u): 1024 non-hitting (det!=0, rank=%d) & 1024 planted hitting (det==0, rank=%d) on GPU",
                 d, N, d, d - 1);
        check(nonhit_ok && hit_ok, msg);
    }

    // ---- [4] uncolored.md Lemma 1 Shift Isolation + Coordinate-Only DLP Readout ----
    printf("\n[4/5] uncolored.md Lemma 1 Shift Isolation & End-to-End Coordinate-Only Subset Readout\n");
    {
        // (4a) General wrap-around Lemma 1 digit-exclusion verification for d = 4, H = 69, B_i = 420:
        const int d = 4;
        const int64_t H = d * (2 * d + 9) + 1; // 69
        const int64_t B_std = (d + 2) * (H + 1); // 420
        int64_t D_std[4] = {1, B_std, B_std * B_std, B_std * B_std * B_std};
        const int64_t A_std = D_std[3] * B_std; // 420^4 = 31,116,960,000
        const int64_t sumD_std = D_std[0] + D_std[1] + D_std[2] + D_std[3];
        bool lemma1_ok = true;
        int64_t total_good = 0;
        for (int64_t r_mod : {2 * A_std + 1, 3 * A_std - 7, 7 * A_std + 31}) {
            for (int64_t x_val :
                 {int64_t(0), int64_t(1), A_std - 1, A_std, 2 * A_std + 12345, 4 * A_std}) {
                std::vector<uint8_t> bad(H, 0u);
                for (int k = -4; k <= 2 * d + 4; ++k) {
                    const __int128 z = (__int128)x_val + (__int128)k * (__int128)r_mod;
                    for (int i = 0; i < d; ++i) {
                        int excluded_for_ik = 0;
                        for (int64_t l = 0; l < H; ++l) {
                            const __int128 s_l = (__int128)((d + 2) * l) * (__int128)sumD_std;
                            __int128 num = z + s_l;
                            // Euclidean floor(num / D_std[i]) mod B_std:
                            __int128 q = num / D_std[i];
                            __int128 rem = num % D_std[i];
                            if (rem < 0) q -= 1;
                            int64_t dig = int64_t(q % B_std);
                            if (dig < 0) dig += B_std;
                            if (dig < d) {
                                bad[l] = 1u;
                                ++excluded_for_ik;
                            }
                        }
                        if (excluded_for_ik > 1) lemma1_ok = false;
                    }
                }
                int good_cnt = 0;
                for (int64_t l = 0; l < H; ++l) {
                    if (!bad[l]) {
                        ++good_cnt;
                        const int64_t s_l = (d + 2) * l * sumD_std;
                        const int64_t tau = (x_val + s_l) / A_std;
                        const int64_t W = (x_val + s_l) % A_std;
                        if (tau < 0 || tau > 4) lemma1_ok = false;
                        for (int i = 0; i < d; ++i) {
                            if (((W / D_std[i]) % B_std) < d) lemma1_ok = false;
                        }
                    }
                }
                if (good_cnt < 1) lemma1_ok = false;
                total_good += good_cnt;
            }
        }
        char lmsg[160];
        snprintf(lmsg, sizeof(lmsg),
                 "Lemma 1 wrap-around schedule (d=4, H=69, B_i=420, k in [-4,12]): 18 instances, %lld good shifts verified",
                 (long long)total_good);
        check(lemma1_ok, lmsg);

        // (4b) End-to-end coordinate-only DLP recovery on ECC2K-130 at d=4, B_i=20 (A=160,000, L=640,000, N=76):
        //      Uses GPU 4 x N' Riemann-Roch eq. (6) C(N', 4) minor-parity oracle with ZERO access to x!
        const uint32_t bases20[4] = {20u, 20u, 20u, 20u};
        UncoloredD4Workspace ws;
        ws.init(76u);

        const std::vector<uint64_t> test_xs = {
            0ull,      1ull,      19ull,     20ull,     4242ull,
            80000ull,  159999ull, 160000ull, 345678ull, 640000ull,
        };

        UncoloredSolveStats stats = {0, 0, 0, 0};
        bool e2e_ok = true;
        const double t0 = now_seconds();
        for (uint64_t secret_x : test_xs) {
            // Fixture construction outside solver: pass ONLY curve point coordinates Q_pt!
            const RRPoint Q_pt = rr_pt_mul_u64(G, secret_x);
            uint64_t recovered_x = ~0ull;
            const bool solved = rr131_solve_d4_coord_only(G, Q_pt, bases20, prop.multiProcessorCount,
                                                          ws, &recovered_x, &stats);
            if (!solved || recovered_x != secret_x) {
                fprintf(stderr, "  E2E recovery mismatch: secret_x=%llu solved=%d recovered=%llu\n",
                        (unsigned long long)secret_x, int(solved), (unsigned long long)recovered_x);
                e2e_ok = false;
                break;
            }
        }
        const double e2e_sec = now_seconds() - t0;
        ws.destroy();

        char emsg[220];
        snprintf(emsg, sizeof(emsg),
                 "End-to-end coordinate-only GPU Riemann-Roch eq.(6) recovery (d=4, B_i=20, A=160000, N=76): "
                 "%zu/%zu targets recovered in %.3f s (queries=%llu, multi_hit=%llu, char2_even_canceled=%llu)",
                 test_xs.size(), test_xs.size(), e2e_sec, (unsigned long long)stats.oracle_queries,
                 (unsigned long long)stats.multi_hit_full_queries,
                 (unsigned long long)stats.char2_canceled_multi_hits);
        check(e2e_ok && stats.multi_hit_full_queries > 0u, emsg);
    }

    // ---- [5] Char-2 Cauchy-Binet (m=2) & Frobenius-Twisted (m=1+2^k, k=0..130) ----
    printf("\n[5/5] Characteristic-2 Cauchy-Binet (m=2) & Frobenius-Twisted (m=1+2^k, k=0..130) Identities\n");

    // (5a) Exhaustive verification of m = 2 (k = 0): det(A_T W A_T^T) == sum_{|I|=d} det(A_{T,I})^2 w_I
    //      across d in {3, 4, 6, 8} on real ECC2K-130 tables, PLUS char-2 square linearity check!
    {
        struct M2Case {
            int d;
            uint32_t b_each; // N = d * (b_each - 1)
        };
        const M2Case cases[] = {{3, 9u}, {4, 7u}, {6, 4u}, {8, 3u}}; // N = 24, 24, 18, 16
        bool m2_all_ok = true;
        uint64_t total_minors_checked = 0;

        SplitMix64 rng(0xcb20261216ull);
        for (const auto &cs : cases) {
            uint32_t bases[RR_MAX_D];
            for (int i = 0; i < cs.d; ++i) bases[i] = cs.b_each;
            RRUncoloredTableDesc desc;
            rr_init_uncolored_desc(&desc, cs.d, bases, G);
            const uint32_t N = desc.N;

            std::vector<P131> h_w(N), h_sqrt_w(N);
            for (uint32_t i = 0; i < N; ++i) {
                h_w[i] = rng.next_nonzero_p131();
                h_sqrt_w[i] = p131_sqr_n(h_w[i], 130); // w_i^(2^130), so (sqrt_w)^2 == w_i
            }

            P131 *d_rx = nullptr, *d_ry = nullptr, *d_A = nullptr, *d_w = nullptr, *d_gram = nullptr;
            CUDA_CHECK(cudaMalloc(&d_rx, sizeof(P131) * N));
            CUDA_CHECK(cudaMalloc(&d_ry, sizeof(P131) * N));
            CUDA_CHECK(cudaMalloc(&d_A, sizeof(P131) * size_t(cs.d) * N));
            CUDA_CHECK(cudaMalloc(&d_w, sizeof(P131) * N));
            CUDA_CHECK(cudaMalloc(&d_gram, sizeof(P131) * size_t(cs.d * cs.d)));
            CUDA_CHECK(cudaMemcpy(d_w, h_w.data(), sizeof(P131) * N, cudaMemcpyHostToDevice));

            rr131_build_table_gpu(desc, d_rx, d_ry, prop.multiProcessorCount);
            const RRPoint T = rr_shifted_target(Q_chal, G, rr_shift_compact(desc, 1), 0ull, desc.A);
            const RRRowSpec spec = rr_make_row_spec(cs.d, T);
            rr131_build_matrix_gpu(spec, d_rx, d_ry, d_A, N);

            // Fast Cauchy-Binet det(A_T W A_T^T) on GPU:
            P131 cb_det = rr131_cauchy_binet_moment_gpu(d_A, d_w, N, cs.d, 0, nullptr, d_gram,
                                                        prop.multiProcessorCount);

            // Exhaustive C(N, d) minor summation on GPU:
            std::vector<uint32_t> subs;
            enumerate_combinations(N, cs.d, &subs);
            const uint32_t num_subs = uint32_t(subs.size() / size_t(cs.d));
            total_minors_checked += num_subs;

            uint32_t *d_subs = nullptr;
            P131 *d_exh = nullptr;
            CUDA_CHECK(cudaMalloc(&d_subs, sizeof(uint32_t) * subs.size()));
            CUDA_CHECK(cudaMalloc(&d_exh, sizeof(P131)));
            CUDA_CHECK(cudaMemcpy(d_subs, subs.data(), sizeof(uint32_t) * subs.size(),
                                  cudaMemcpyHostToDevice));
            CUDA_CHECK(cudaMemset(d_exh, 0, sizeof(P131)));

            rr131_exhaustive_moment_kernel<<<128, 128>>>(d_A, d_w, N, cs.d, d_subs, num_subs, 0,
                                                         nullptr, d_exh);
            CUDA_CHECK(cudaDeviceSynchronize());
            P131 exh_det;
            CUDA_CHECK(cudaMemcpy(&exh_det, d_exh, sizeof(P131), cudaMemcpyDeviceToHost));

            if (p131_is_zero(cb_det) || !p131_eq(cb_det, exh_det)) {
                m2_all_ok = false;
            }

            // For d == 4, also verify on host that (sum_{|I|=4} det(A_{T,I}) * prod sqrt(w_i))^2 == cb_det!
            if (cs.d == 4 && m2_all_ok) {
                std::vector<P131> h_A(size_t(cs.d) * N);
                CUDA_CHECK(cudaMemcpy(h_A.data(), d_A, sizeof(P131) * size_t(cs.d) * N,
                                      cudaMemcpyDeviceToHost));
                P131 m1_sqrt = p131_zero();
                for (uint32_t s = 0; s < num_subs; ++s) {
                    const uint32_t *sub = &subs[size_t(s) * 4u];
                    P131 M[16];
                    P131 wp = h_sqrt_w[sub[0]];
                    for (int c = 1; c < 4; ++c) wp = p131_mul(wp, h_sqrt_w[sub[c]]);
                    for (int r = 0; r < 4; ++r) {
                        for (int c = 0; c < 4; ++c) M[r * 4 + c] = h_A[size_t(r) * N + sub[c]];
                    }
                    m1_sqrt = p131_add(m1_sqrt, p131_mul(det_4x4_p131(M), wp));
                }
                if (!p131_eq(p131_sqr(m1_sqrt), cb_det)) m2_all_ok = false;
            }
            // For d == 8, also verify single-pass FUSED kernel matches bit-for-bit!
            if (cs.d == 8 && m2_all_ok) {
                P131 fused_det = rr131_fused_cauchy_binet_d8_gpu(spec, d_rx, d_ry, d_w, N, 0,
                                                                 nullptr, d_gram,
                                                                 prop.multiProcessorCount);
                if (!p131_eq(fused_det, cb_det)) m2_all_ok = false;
            }

            cudaFree(d_subs);
            cudaFree(d_exh);
            cudaFree(d_rx);
            cudaFree(d_ry);
            cudaFree(d_A);
            cudaFree(d_w);
            cudaFree(d_gram);
        }

        char m2msg[180];
        snprintf(m2msg, sizeof(m2msg),
                 "m=2 Cauchy-Binet det(A_T W A_T^T) == sum_{|I|=d} det(A_{T,I})^2 w_I bit-for-bit across d={3,4,6,8} (%llu minors)",
                 (unsigned long long)total_minors_checked);
        check(m2_all_ok, m2msg);
    }

    // (5b) Frobenius-Twisted Cauchy-Binet m = 1 + 2^k for ALL 131 twists k = 0, 1, 2, ..., 130!
    //      det(A_T W (A_T^{(2^k)})^T) == sum_{|I|=d} det(A_{T,I})^{1 + 2^k} w_I bit-for-bit!
    {
        // Sweep ALL k = 0..130 on d = 4, N = 18 (C(18, 4) = 3,060 minors x 131 twists = 400,860 minor powers!).
        const int d = 4;
        const uint32_t bases[4] = {6u, 5u, 6u, 5u}; // N = 5+4+5+4 = 18
        RRUncoloredTableDesc desc;
        rr_init_uncolored_desc(&desc, d, bases, G);
        const uint32_t N = desc.N; // 18

        SplitMix64 rng(0xf20b131ull);
        std::vector<P131> h_w(N);
        for (uint32_t i = 0; i < N; ++i) h_w[i] = rng.next_nonzero_p131();

        P131 *d_rx = nullptr, *d_ry = nullptr, *d_A = nullptr, *d_w = nullptr, *d_gram = nullptr;
        FrobeniusLut131 *d_lut = nullptr;
        CUDA_CHECK(cudaMalloc(&d_rx, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_ry, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_A, sizeof(P131) * size_t(d) * N));
        CUDA_CHECK(cudaMalloc(&d_w, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_gram, sizeof(P131) * size_t(d * d)));
        CUDA_CHECK(cudaMalloc(&d_lut, sizeof(FrobeniusLut131)));
        CUDA_CHECK(cudaMemcpy(d_w, h_w.data(), sizeof(P131) * N, cudaMemcpyHostToDevice));

        rr131_build_table_gpu(desc, d_rx, d_ry, prop.multiProcessorCount);
        const RRPoint T = rr_shifted_target(Q_chal, G, rr_shift_compact(desc, 2), 1ull, desc.A);
        const RRRowSpec spec = rr_make_row_spec(d, T);
        rr131_build_matrix_gpu(spec, d_rx, d_ry, d_A, N);
        CUDA_CHECK(cudaDeviceSynchronize());

        // Precompute all C(18, 4) = 3,060 minor determinants & subset weights ONCE on host for ultra-clean
        // independent cross-check AND also run GPU exhaustive kernel across all k = 0..130!
        std::vector<uint32_t> subs;
        enumerate_combinations(N, d, &subs);
        const uint32_t num_subs = uint32_t(subs.size() / size_t(d)); // 3060

        uint32_t *d_subs = nullptr;
        P131 *d_exh = nullptr;
        CUDA_CHECK(cudaMalloc(&d_subs, sizeof(uint32_t) * subs.size()));
        CUDA_CHECK(cudaMalloc(&d_exh, sizeof(P131)));
        CUDA_CHECK(cudaMemcpy(d_subs, subs.data(), sizeof(uint32_t) * subs.size(),
                              cudaMemcpyHostToDevice));

        std::vector<P131> h_A(size_t(d) * N);
        CUDA_CHECK(
            cudaMemcpy(h_A.data(), d_A, sizeof(P131) * size_t(d) * N, cudaMemcpyDeviceToHost));
        std::vector<P131> host_minor_det(num_subs), host_minor_w(num_subs);
        for (uint32_t s = 0; s < num_subs; ++s) {
            const uint32_t *sub = &subs[size_t(s) * d];
            P131 M[16];
            P131 wp = h_w[sub[0]];
            for (int c = 1; c < d; ++c) wp = p131_mul(wp, h_w[sub[c]]);
            for (int r = 0; r < d; ++r) {
                for (int c = 0; c < d; ++c) M[r * d + c] = h_A[size_t(r) * N + sub[c]];
            }
            host_minor_det[s] = det_4x4_p131(M);
            host_minor_w[s] = wp;
        }

        bool all_131_k_ok = true;
        int distinct_values_seen = 0;
        P131 prev_val = p131_zero();
        for (int k = 0; k <= 130; ++k) {
            FrobeniusLut131 h_lut;
            if (k >= 3) {
                frob_lut_init_host(&h_lut, k);
                CUDA_CHECK(
                    cudaMemcpy(d_lut, &h_lut, sizeof(FrobeniusLut131), cudaMemcpyHostToDevice));
            }
            P131 cb_k = rr131_cauchy_binet_moment_gpu(d_A, d_w, N, d, k, (k >= 3) ? d_lut : nullptr,
                                                      d_gram, prop.multiProcessorCount);

            CUDA_CHECK(cudaMemset(d_exh, 0, sizeof(P131)));
            rr131_exhaustive_moment_kernel<<<64, 128>>>(
                d_A, d_w, N, d, d_subs, num_subs, k, (k >= 3) ? d_lut : nullptr, d_exh);
            CUDA_CHECK(cudaDeviceSynchronize());
            P131 gpu_exh_k;
            CUDA_CHECK(cudaMemcpy(&gpu_exh_k, d_exh, sizeof(P131), cudaMemcpyDeviceToHost));

            // Independent host summation using p131_sqr_n (zero LUT):
            P131 host_exh_k = p131_zero();
            for (uint32_t s = 0; s < num_subs; ++s) {
                const P131 dt = host_minor_det[s];
                if (p131_is_zero(dt)) continue;
                const P131 dt_1p2k = p131_mul(dt, p131_sqr_n(dt, k));
                host_exh_k = p131_add(host_exh_k, p131_mul(dt_1p2k, host_minor_w[s]));
            }

            if (p131_is_zero(cb_k) || !p131_eq(cb_k, gpu_exh_k) || !p131_eq(cb_k, host_exh_k)) {
                fprintf(stderr, "  Frobenius Cauchy-Binet mismatch at k=%d!\n", k);
                all_131_k_ok = false;
                break;
            }
            if (k == 0 || !p131_eq(cb_k, prev_val)) ++distinct_values_seen;
            prev_val = cb_k;
        }

        // Also check Certicom basis directly at k = 1 (m = 3) and k = 65 (m = 1 + 2^65)!
        if (all_131_k_ok) {
            for (int k : {1, 65}) {
                FrobeniusLut131 h_lut;
                frob_lut_init_host(&h_lut, k);
                CUDA_CHECK(
                    cudaMemcpy(d_lut, &h_lut, sizeof(FrobeniusLut131), cudaMemcpyHostToDevice));
                P131 cb_k = rr131_cauchy_binet_moment_gpu(
                    d_A, d_w, N, d, k, (k >= 3) ? d_lut : nullptr, d_gram, prop.multiProcessorCount);

                std::vector<certicom_ref::F2> gram_c(size_t(d * d), certicom_ref::f2_zero());
                for (uint32_t i = 0; i < N; ++i) {
                    certicom_ref::F2 wi = certicom_ref::f2_from_p131(bridge.poly_to_cert(h_w[i]));
                    certicom_ref::F2 ai[4], aik[4];
                    for (int r = 0; r < d; ++r) {
                        ai[r] = certicom_ref::f2_from_p131(
                            bridge.poly_to_cert(h_A[size_t(r) * N + i]));
                        aik[r] = certicom_ref::f2_sqr_n(ai[r], k);
                    }
                    for (int r = 0; r < d; ++r) {
                        certicom_ref::F2 w_ar = certicom_ref::f2_mul(wi, ai[r]);
                        for (int s = 0; s < d; ++s) {
                            gram_c[r * d + s] =
                                certicom_ref::f2_add(gram_c[r * d + s],
                                                     certicom_ref::f2_mul(w_ar, aik[s]));
                        }
                    }
                }
                certicom_ref::F2 det_c = certicom_ref::f2_det(gram_c, d);
                P131 det_poly = bridge.cert_to_poly(certicom_ref::f2_to_p131(det_c));
                if (!p131_eq(det_poly, cb_k)) all_131_k_ok = false;
            }
        }

        cudaFree(d_subs);
        cudaFree(d_exh);
        cudaFree(d_lut);
        cudaFree(d_rx);
        cudaFree(d_ry);
        cudaFree(d_A);
        cudaFree(d_w);
        cudaFree(d_gram);

        char fk_msg[200];
        snprintf(fk_msg, sizeof(fk_msg),
                 "Frobenius-twisted Cauchy-Binet det(A_T W (A_T^(2^k))^T) == sum det^(1+2^k) w_I for ALL k=0..130 "
                 "(d=4, N=18, 3060 minors x 131 twists, %d distinct nonzero field moments)",
                 distinct_values_seen);
        check(all_131_k_ok && distinct_values_seen == 131, fk_msg);
    }

    // (5c) Also verify d = 8 (specialized d8 + fused d8 kernels!) against exhaustive C(15, 8) = 6,435
    //      minors across twists k in {0, 1, 2, 3, 7, 16, 65, 130}!
    {
        const int d = 8;
        const uint32_t bases[8] = {3u, 3u, 3u, 3u, 3u, 3u, 3u, 2u}; // N = 7*2 + 1 = 15
        RRUncoloredTableDesc desc;
        rr_init_uncolored_desc(&desc, d, bases, G);
        const uint32_t N = desc.N; // 15

        SplitMix64 rng(0xd8f20b131ull);
        std::vector<P131> h_w(N);
        for (uint32_t i = 0; i < N; ++i) h_w[i] = rng.next_nonzero_p131();

        P131 *d_rx = nullptr, *d_ry = nullptr, *d_A = nullptr, *d_w = nullptr, *d_gram = nullptr;
        FrobeniusLut131 *d_lut = nullptr;
        CUDA_CHECK(cudaMalloc(&d_rx, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_ry, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_A, sizeof(P131) * size_t(d) * N));
        CUDA_CHECK(cudaMalloc(&d_w, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_gram, sizeof(P131) * 64u));
        CUDA_CHECK(cudaMalloc(&d_lut, sizeof(FrobeniusLut131)));
        CUDA_CHECK(cudaMemcpy(d_w, h_w.data(), sizeof(P131) * N, cudaMemcpyHostToDevice));

        rr131_build_table_gpu(desc, d_rx, d_ry, prop.multiProcessorCount);
        const RRPoint T = rr_shifted_target(Q_chal, G, rr_shift_compact(desc, 1), 0ull, desc.A);
        const RRRowSpec spec = rr_make_row_spec(d, T);
        rr131_build_matrix_gpu(spec, d_rx, d_ry, d_A, N);

        std::vector<uint32_t> subs;
        enumerate_combinations(N, d, &subs);
        const uint32_t num_subs = uint32_t(subs.size() / size_t(d)); // 6435

        uint32_t *d_subs = nullptr;
        P131 *d_exh = nullptr;
        CUDA_CHECK(cudaMalloc(&d_subs, sizeof(uint32_t) * subs.size()));
        CUDA_CHECK(cudaMalloc(&d_exh, sizeof(P131)));
        CUDA_CHECK(cudaMemcpy(d_subs, subs.data(), sizeof(uint32_t) * subs.size(),
                              cudaMemcpyHostToDevice));

        bool d8_ok = true;
        for (int k : {0, 1, 2, 3, 7, 16, 65, 130}) {
            FrobeniusLut131 h_lut;
            if (k >= 3) {
                frob_lut_init_host(&h_lut, k);
                CUDA_CHECK(
                    cudaMemcpy(d_lut, &h_lut, sizeof(FrobeniusLut131), cudaMemcpyHostToDevice));
            }
            const FrobeniusLut131 *lut_ptr = (k >= 3) ? d_lut : nullptr;
            P131 g2s[64], gfu[64];
            P131 cb_2s = rr131_cauchy_binet_moment_gpu(d_A, d_w, N, 8, k, lut_ptr, d_gram,
                                                       prop.multiProcessorCount, g2s);
            P131 cb_fu = rr131_fused_cauchy_binet_d8_gpu(spec, d_rx, d_ry, d_w, N, k, lut_ptr,
                                                         d_gram, prop.multiProcessorCount, gfu);

            CUDA_CHECK(cudaMemset(d_exh, 0, sizeof(P131)));
            rr131_exhaustive_moment_kernel<<<64, 128>>>(d_A, d_w, N, 8, d_subs, num_subs, k,
                                                        lut_ptr, d_exh);
            CUDA_CHECK(cudaDeviceSynchronize());
            P131 exh_k;
            CUDA_CHECK(cudaMemcpy(&exh_k, d_exh, sizeof(P131), cudaMemcpyDeviceToHost));

            bool gram_eq = true;
            for (int i = 0; i < 64; ++i) {
                if (!p131_eq(g2s[i], gfu[i])) gram_eq = false;
            }
            if (p131_is_zero(cb_2s) || !gram_eq || !p131_eq(cb_2s, cb_fu) ||
                !p131_eq(cb_2s, exh_k)) {
                d8_ok = false;
                break;
            }
        }

        cudaFree(d_subs);
        cudaFree(d_exh);
        cudaFree(d_lut);
        cudaFree(d_rx);
        cudaFree(d_ry);
        cudaFree(d_A);
        cudaFree(d_w);
        cudaFree(d_gram);

        check(d8_ok,
              "d=8 specialized & single-pass FUSED kernels == exhaustive C(15,8)=6435 minors for k in {0,1,2,3,7,16,65,130}");
    }

    // (5d) Check r = 3 Frobenius twists (m = 7 = 1 + 2 + 4 on d = 3, N = 8, C(8,3) = 56 minors):
    //      Verify that in char 2, the 3-way d x d x d tensor hyperdeterminant H_3(T) equals
    //      sum_{|I|=3} det(A_{T,I})^7 w_I bit-for-bit (zero d! factor!), whereas ordinary 2D
    //      matrix products do not restrict all 3 factors to the same subset I!
    {
        const int d = 3;
        const uint32_t bases[3] = {4u, 4u, 3u}; // N = 3+3+2 = 8
        RRUncoloredTableDesc desc;
        rr_init_uncolored_desc(&desc, d, bases, G);
        const uint32_t N = desc.N; // 8

        SplitMix64 rng(0x333777ull);
        std::vector<P131> h_w(N);
        for (uint32_t i = 0; i < N; ++i) h_w[i] = rng.next_nonzero_p131();

        const RRPoint T_pt = rr_shifted_target(Q_chal, G, rr_shift_compact(desc, 1), 0ull, desc.A);
        const RRRowSpec spec = rr_make_row_spec(d, T_pt);
        std::vector<P131> A_mat(size_t(d) * N);
        for (uint32_t i = 0; i < N; ++i) {
            RRPoint R = rr_pt_mul(G, rr_column_scalar(desc, i));
            P131 col_v[RR_MAX_D];
            rr_eval_column_single(spec, R, col_v);
            for (int r = 0; r < d; ++r) A_mat[size_t(r) * N + i] = col_v[r];
        }

        // Exhaustive m = 7 = 1 + 2 + 4 minor sum:
        std::vector<uint32_t> subs;
        enumerate_combinations(N, d, &subs);
        const uint32_t num_subs = uint32_t(subs.size() / 3u); // 56
        P131 exh_m7 = p131_zero();
        for (uint32_t s = 0; s < num_subs; ++s) {
            const uint32_t *sub = &subs[size_t(s) * 3u];
            P131 M[9];
            P131 wp = p131_mul(p131_mul(h_w[sub[0]], h_w[sub[1]]), h_w[sub[2]]);
            for (int r = 0; r < 3; ++r) {
                for (int c = 0; c < 3; ++c) M[r * 3 + c] = A_mat[size_t(r) * N + sub[c]];
            }
            P131 dt = det_3x3_p131(M);
            P131 dt2 = p131_sqr(dt);
            P131 dt4 = p131_sqr(dt2);
            P131 dt7 = p131_mul(dt, p131_mul(dt2, dt4));
            exh_m7 = p131_add(exh_m7, p131_mul(dt7, wp));
        }

        // 3-way contracted order-3 tensor T_{a,b,c} = sum_{i=0}^{N-1} w_i A_{a,i} A_{b,i}^2 A_{c,i}^4:
        P131 T3[3][3][3];
        for (int a = 0; a < 3; ++a)
            for (int b = 0; b < 3; ++b)
                for (int c = 0; c < 3; ++c) T3[a][b][c] = p131_zero();
        for (uint32_t i = 0; i < N; ++i) {
            for (int a = 0; a < 3; ++a) {
                P131 wa = p131_mul(h_w[i], A_mat[size_t(a) * N + i]);
                for (int b = 0; b < 3; ++b) {
                    P131 wab = p131_mul(wa, p131_sqr(A_mat[size_t(b) * N + i]));
                    for (int c = 0; c < 3; ++c) {
                        P131 ac4 = p131_sqr(p131_sqr(A_mat[size_t(c) * N + i]));
                        T3[a][b][c] = p131_add(T3[a][b][c], p131_mul(wab, ac4));
                    }
                }
            }
        }
        const int perms[6][3] = {{0, 1, 2}, {0, 2, 1}, {1, 0, 2}, {1, 2, 0}, {2, 0, 1}, {2, 1, 0}};
        P131 h3_val = p131_zero();
        for (int p2 = 0; p2 < 6; ++p2) {
            for (int p3 = 0; p3 < 6; ++p3) {
                P131 prod = p131_mul(
                    p131_mul(T3[0][perms[p2][0]][perms[p3][0]], T3[1][perms[p2][1]][perms[p3][1]]),
                    T3[2][perms[p2][2]][perms[p3][2]]);
                h3_val = p131_add(h3_val, prod);
            }
        }
        check(!p131_is_zero(exh_m7) && p131_eq(h3_val, exh_m7),
              "r=3 Frobenius twists (m=7=1+2+4, d=3, N=8): order-3 tensor hyperdeterminant H_3(T) == sum det^7 w_I (requires d^r tensor, not d x d matrix)");
    }

    printf("\nVerification summary: %s (%d failures)\n", failures == 0 ? "ALL PASSED" : "FAILED",
           failures);
    return (failures == 0) ? 0 : 1;
}

// ============================================================================
// Benchmark Suite (--bench) on d = 8, N = 1,048,576 (2^20 ECC2K-130 points)
// ============================================================================

static int run_bench(int device, bool allow_6000, int repeats)
{
    if (repeats < 3) repeats = 3;
    cudaDeviceProp prop;
    select_safe_gpu_device(device, allow_6000, &prop);

    const int d = 8;
    const uint32_t b_each = 131073u; // B_i - 1 = 131,072 => N = 8 * 131,072 = 1,048,576 = 2^20
    uint32_t bases[8];
    for (int i = 0; i < 8; ++i) bases[i] = b_each;

    const RRPoint G = ecc2k130_challenge_G_poly();
    const RRPoint Q = ecc2k130_challenge_Q_poly();

    RRUncoloredTableDesc desc;
    rr_init_uncolored_desc(&desc, d, bases, G);
    const uint32_t N = desc.N; // 1,048,576

    printf("\n=== ecdlp-rr131 --bench on GPU %d: %s (sm_%d%d, %d SMs) ===\n", device, prop.name,
           prop.major, prop.minor, prop.multiProcessorCount);
    printf("Workload: ECC2K-130 Uncolored Riemann-Roch & Cauchy-Binet Engine\n");
    printf("  d = %d, B_i = %u (0 <= i < 8), N = %u (2^20 columns), A = 131073^8 (~2^136)\n", d,
           b_each, N);
    printf("  packed131 knobs: CLMAD=%d DIRECT_REDUCE=%d INLINE_POLY=%d PAIR_CLMUL=%d ALU_SQUARE=%d\n\n",
           ECC_PACKED_CLMAD, ECC_PACKED_DIRECT_REDUCE, ECC_PACKED_INLINE_POLY, ECC_PACKED_PAIR_CLMUL,
           ECC_PACKED_ALU_SQUARE);

    P131 *d_rx = nullptr, *d_ry = nullptr, *d_A = nullptr, *d_w = nullptr, *d_gram = nullptr;
    FrobeniusLut131 *d_lut = nullptr;
    CUDA_CHECK(cudaMalloc(&d_rx, sizeof(P131) * size_t(N)));
    CUDA_CHECK(cudaMalloc(&d_ry, sizeof(P131) * size_t(N)));
    CUDA_CHECK(cudaMalloc(&d_A, sizeof(P131) * size_t(d) * size_t(N)));
    CUDA_CHECK(cudaMalloc(&d_w, sizeof(P131) * size_t(N)));
    CUDA_CHECK(cudaMalloc(&d_gram, sizeof(P131) * 64u));
    CUDA_CHECK(cudaMalloc(&d_lut, sizeof(FrobeniusLut131)));

    // Generate deterministic nonzero weights w_i in GF(2^131).
    {
        SplitMix64 rng(0xbe4c41048576ull);
        std::vector<P131> h_w(N);
        for (uint32_t i = 0; i < N; ++i) h_w[i] = rng.next_nonzero_p131();
        CUDA_CHECK(cudaMemcpy(d_w, h_w.data(), sizeof(P131) * size_t(N), cudaMemcpyHostToDevice));
    }

    // --- Stage 0: Uncolored Point-Table A Build (N = 1,048,576 points) ---
    rr131_build_table_gpu(desc, d_rx, d_ry, prop.multiProcessorCount);
    CUDA_CHECK(cudaDeviceSynchronize());
    double best_table_s = 1e9, sum_table_s = 0.0;
    for (int r = 0; r < 5; ++r) {
        const double t0 = now_seconds();
        rr131_build_table_gpu(desc, d_rx, d_ry, prop.multiProcessorCount);
        CUDA_CHECK(cudaDeviceSynchronize());
        const double dt = now_seconds() - t0;
        best_table_s = std::min(best_table_s, dt);
        sum_table_s += dt;
    }
    const double avg_table_s = sum_table_s / 5.0;
    printf("[Stage 0: GPU Uncolored Table A Build (N = %u ECC2K-130 affine points)]\n", N);
    printf("  avg = %.3f ms (best = %.3f ms) -> %.2f Mpts/s\n\n", avg_table_s * 1e3,
           best_table_s * 1e3, (double(N) / avg_table_s) * 1e-6);

    const RRPoint T = rr_shifted_target(Q, G, rr_shift_S_l(desc, 1), 1ull, desc.A);
    const RRRowSpec spec = rr_make_row_spec(d, T);

    // --- Stage 1: d=8, N=1,048,576 Riemann-Roch Matrix A_T Build ---
    rr131_build_matrix_gpu(spec, d_rx, d_ry, d_A, N);
    CUDA_CHECK(cudaDeviceSynchronize());
    double best_mat_s = 1e9, sum_mat_s = 0.0;
    for (int r = 0; r < repeats; ++r) {
        const double t0 = now_seconds();
        rr131_build_matrix_gpu(spec, d_rx, d_ry, d_A, N);
        CUDA_CHECK(cudaDeviceSynchronize());
        const double dt = now_seconds() - t0;
        best_mat_s = std::min(best_mat_s, dt);
        sum_mat_s += dt;
    }
    const double avg_mat_s = sum_mat_s / double(repeats);
    const double mat_bytes = double(N) * double(2 + d) * double(sizeof(P131)); // read rx,ry + write 8*N
    printf("[Stage 1: GPU 8 x %u Riemann-Roch Matrix A_T Build (8-way Batched Montgomery Inv)]\n",
           N);
    printf("  avg = %.3f ms (best = %.3f ms, %d runs) -> %.2f Mcols/s | %.2f M entries/s | %.2f GB/s\n\n",
           avg_mat_s * 1e3, best_mat_s * 1e3, repeats, (double(N) / avg_mat_s) * 1e-6,
           (double(uint64_t(d) * N) / avg_mat_s) * 1e-6, (mat_bytes / avg_mat_s) * 1e-9);

    // --- Stage 2 & Fused Stage 1+2 across twists k in {0, 1, 2, 65} ---
    struct TwistBench {
        int k;
        const char *label;
    };
    const TwistBench twists[] = {
        {0, "k=0  (m = 2       : A_T W A_T^T)"},
        {1, "k=1  (m = 3       : A_T W (A_T^(2))^T)"},
        {2, "k=2  (m = 5       : A_T W (A_T^(4))^T)"},
        {65, "k=65 (m = 1+2^65  : A_T W (A_T^(2^65))^T, shared-mem LUT)"},
    };

    printf("[Stage 2: GPU Frobenius-Twisted Cauchy-Binet Gram Reduction G_k(w) + 8x8 Det (N = %u)]\n",
           N);
    bool cross_check_ok = true;
    for (const auto &tw : twists) {
        FrobeniusLut131 h_lut;
        if (tw.k >= 3) {
            frob_lut_init_host(&h_lut, tw.k);
            CUDA_CHECK(cudaMemcpy(d_lut, &h_lut, sizeof(FrobeniusLut131), cudaMemcpyHostToDevice));
        }
        const FrobeniusLut131 *lut_ptr = (tw.k >= 3) ? d_lut : nullptr;

        // Warmup & capture 2-stage determinant
        P131 gram_2s[64], gram_fu[64];
        P131 det_2s = rr131_cauchy_binet_moment_gpu(d_A, d_w, N, 8, tw.k, lut_ptr, d_gram,
                                                    prop.multiProcessorCount, gram_2s);
        CUDA_CHECK(cudaDeviceSynchronize());

        double best_gram_s = 1e9, sum_gram_s = 0.0;
        for (int r = 0; r < repeats; ++r) {
            const double t0 = now_seconds();
            P131 d_cur = rr131_cauchy_binet_moment_gpu(d_A, d_w, N, 8, tw.k, lut_ptr, d_gram,
                                                       prop.multiProcessorCount);
            CUDA_CHECK(cudaDeviceSynchronize());
            const double dt = now_seconds() - t0;
            best_gram_s = std::min(best_gram_s, dt);
            sum_gram_s += dt;
            if (!p131_eq(d_cur, det_2s)) cross_check_ok = false;
        }
        const double avg_gram_s = sum_gram_s / double(repeats);

        // Warmup & benchmark single-pass FUSED (Matrix Build + Gram Reduction + Det):
        P131 det_fu = rr131_fused_cauchy_binet_d8_gpu(spec, d_rx, d_ry, d_w, N, tw.k, lut_ptr,
                                                      d_gram, prop.multiProcessorCount, gram_fu);
        CUDA_CHECK(cudaDeviceSynchronize());

        for (int i = 0; i < 64; ++i) {
            if (!p131_eq(gram_2s[i], gram_fu[i])) cross_check_ok = false;
        }
        if (!p131_eq(det_2s, det_fu)) cross_check_ok = false;

        double best_fused_s = 1e9, sum_fused_s = 0.0;
        for (int r = 0; r < repeats; ++r) {
            const double t0 = now_seconds();
            P131 d_cur = rr131_fused_cauchy_binet_d8_gpu(spec, d_rx, d_ry, d_w, N, tw.k, lut_ptr,
                                                         d_gram, prop.multiProcessorCount);
            CUDA_CHECK(cudaDeviceSynchronize());
            const double dt = now_seconds() - t0;
            best_fused_s = std::min(best_fused_s, dt);
            sum_fused_s += dt;
            if (!p131_eq(d_cur, det_fu)) cross_check_ok = false;
        }
        const double avg_fused_s = sum_fused_s / double(repeats);

        char det_hex[36];
        CerticomBasisBridge::format_hex_p131(det_2s, det_hex);
        // 72 GF(2^131) products/col in Gram (8 w*a + 64 wa*ak unreduced products).
        const double gram_gmul_s = (double(N) * 72.0 / avg_gram_s) * 1e-9;
        const double two_stage_ms = (avg_mat_s + avg_gram_s) * 1e3;

        printf("  * %s:\n", tw.label);
        printf("      Gram-only   : avg = %.3f ms (best = %.3f ms) -> %.2f Mcols/s | %.2f Gmul/s\n",
               avg_gram_s * 1e3, best_gram_s * 1e3, (double(N) / avg_gram_s) * 1e-6, gram_gmul_s);
        printf("      Two-Stage   : avg = %.3f ms (Matrix %.3f ms + Gram %.3f ms) -> %.2f Mcols/s\n",
               two_stage_ms, avg_mat_s * 1e3, avg_gram_s * 1e3,
               (double(N) / (avg_mat_s + avg_gram_s)) * 1e-6);
        printf("      Fused 1-Pass: avg = %.3f ms (best = %.3f ms) -> %.2f Mcols/s [%.2fx vs 2-stage]\n",
               avg_fused_s * 1e3, best_fused_s * 1e3, (double(N) / avg_fused_s) * 1e-6,
               (avg_mat_s + avg_gram_s) / avg_fused_s);
        printf("      det(G_k(w)) = 0x%s (2-stage == fused bit-for-bit: %s)\n", det_hex,
               cross_check_ok ? "YES" : "NO");
    }

    cudaFree(d_lut);
    cudaFree(d_rx);
    cudaFree(d_ry);
    cudaFree(d_A);
    cudaFree(d_w);
    cudaFree(d_gram);

    if (!cross_check_ok) {
        fprintf(stderr, "ERROR: 2-stage vs fused Gram/det mismatch during benchmark!\n");
        return 1;
    }
    return 0;
}

// ============================================================================
// CLI Entrypoint
// ============================================================================

int main(int argc, char **argv)
{
    bool do_verify = false;
    bool do_bench = false;
    bool allow_6000 = false;
    int device = 1; // Default to idle local RTX PRO 4500 Blackwell
    int repeats = 16;

    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--verify") == 0) {
            do_verify = true;
        } else if (strcmp(argv[i], "--bench") == 0) {
            do_bench = true;
        } else if (strcmp(argv[i], "--allow-6000") == 0) {
            allow_6000 = true;
        } else if (strcmp(argv[i], "--device") == 0 && i + 1 < argc) {
            device = atoi(argv[++i]);
        } else if (strcmp(argv[i], "--repeats") == 0 && i + 1 < argc) {
            repeats = atoi(argv[++i]);
        } else {
            fprintf(stderr,
                    "Usage: %s [--verify] [--bench] [--device N (default 1)] [--repeats R]\n",
                    argv[0]);
            return 2;
        }
    }

    if (!do_verify && !do_bench) {
        do_verify = true;
    }

    int rc = 0;
    if (do_verify) {
        rc = run_verify(device, allow_6000);
        if (rc != 0) return rc;
    }
    if (do_bench) {
        rc = run_bench(device, allow_6000, repeats);
        if (rc != 0) return rc;
    }
    return 0;
}

