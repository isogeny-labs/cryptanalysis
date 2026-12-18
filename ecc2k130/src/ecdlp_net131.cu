// ecdlp_net131.cu - CUDA GF(2^131) rank-2 elliptic net & Omega indicator
// for ECC2K-130 (y^2 + xy = x^3 + 1 over F_{2^131}).
//
// CLI:
//   ecdlp-net131 --verify [--device N]
//   ecdlp-net131 --bench  [--device N] [--seconds S]
//   ecdlp-net131 --probe-range START:COUNT [--device N] [--target-k K]
//   ecdlp-net131 --dump-vectors [--device N]

#include <cuda_runtime.h>

#include <algorithm>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <ctime>
#include <map>
#include <string>
#include <utility>
#include <vector>

#include "ecdlp_net131.cuh"

using namespace ecdlp_net131;

// ---- CUDA error check helper -----------------------------------------------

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

// ---- Hit record returned by device kernels ---------------------------------

struct NetHit {
    U131 index;
    P131 u_m1;
    P131 u_0;
    P131 u_p1;
    P131 omega;
};

// ---- Kernel 1: Arbitrary 130-bit index list evaluator (Stange DoubleAndAdd)

__global__ void ecdlp_net_eval_list_kernel(Net131Context ctx, const U131 *indices, P131 *out_w,
                                           P131 *out_omega, uint32_t *hit_count, NetHit *hits,
                                           uint32_t max_hits, uint32_t count,
                                           int compute_omega_on_hit)
{
    const uint32_t tid = blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= count) return;

    const U131 idx = indices[tid];
    P131 um1, u0, up1;
    net131_eval_ray(ctx, idx, &um1, &u0, &up1);

    if (out_w) out_w[tid] = u0;

    P131 om = p131_zero();
    if (p131_is_zero(u0)) {
        if (compute_omega_on_hit) om = net131_omega_from_triple(ctx, idx, um1, u0, up1);
        if (hit_count && hits) {
            uint32_t slot = atomicAdd(hit_count, 1u);
            if (slot < max_hits) {
                hits[slot] = NetHit{idx, um1, u0, up1, om};
            }
        }
    }
    if (out_omega) out_omega[tid] = om;
}

// ---- Kernel 2: General 2D net evaluator (for verifying net131_eval_2d) -----

__global__ void ecdlp_net_eval_2d_kernel(Net131Context ctx, const I320 *as, const I320 *bs,
                                         P131 *out_w, uint32_t count)
{
    const uint32_t tid = blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= count) return;
    out_w[tid] = net131_eval_2d(ctx, as[tid], bs[tid]);
}

// ---- Kernel 3: Device field-inversion cross-check --------------------------

__global__ void ecdlp_field_inv_check_kernel(const P131 *in, P131 *out, uint32_t count)
{
    const uint32_t tid = blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= count) return;
    out[tid] = p131_inv(in[tid]);
}

// ---- Kernel 3b: Device check of the call-free ("_hot") field operations ----
//
// The range stepper's hot loop computes with the force-inlined p131_*_hot
// copies instead of the __noinline__ originals.  They must be bit-identical.

__global__ void ecdlp_net_hot_ops_check_kernel(const P131 *__restrict__ in, uint32_t count,
                                                uint32_t *bad)
{
    const uint32_t tid = blockIdx.x * blockDim.x + threadIdx.x;
    if (tid >= count) return;
    const P131 a = in[tid];
    const P131 b = in[(tid + 1u) % count];
    const P131 c = in[(tid + 2u) % count];
    uint32_t e = 0u;
    e += uint32_t(!p131_eq(p131_mul_hot(a, b), p131_mul(a, b)));
    const PolynomialPair p = p131_mul_pair_hot(a, b, c);
    const PolynomialPair q = p131_mul_pair(a, b, c);
    e += uint32_t(!p131_eq(p.first, q.first)) + uint32_t(!p131_eq(p.second, q.second));
    e += uint32_t(!p131_eq(p131_mul_onb_hot(a, b), eccPacked131::mul131(a, b)));
    e += uint32_t(!p131_eq(p131_sigma_inv_net_hot<0>(a), eccPacked131::sigmaInvNetwork131(a, 0)));
    e += uint32_t(!p131_eq(p131_sigma_inv_net_hot<1>(a), eccPacked131::sigmaInvNetwork131(a, 1)));
    e += uint32_t(!p131_eq(p131_sigma_inv_net_hot<2>(a), eccPacked131::sigmaInvNetwork131(a, 2)));
    e += uint32_t(!p131_eq(p131_inv_hot(a), p131_inv(a)));
    if (e) atomicAdd(bad, e);
}

// ---- Kernel 4: Batched linear range prober (Elliptic Somos-4 stepping) -----
//
// Along the 1D coset (m, -1), f_m = W_{(m,-1)} is a translated elliptic
// divisibility sequence satisfying the exact 4-step elliptic Somos-4 recurrence:
//
//     f_{m+2} * f_{m-2} = W_{(2,0)}^2 * (f_{m+1} * f_{m-1}) + W_{(3,0)} * f_m^2
//
// (Stange's 3-term net identity: the 1D sequences W_{(m,0)} and W_{(m,-1)} share
// the translation-invariant Somos-4 coefficients alpha = W_{(2,0)}^2 = x_1^2,
// beta = W_{(3,0)}).  With alpha = w2_sq, beta = w3 and N = alpha f_{m+1} f_{m-1}
// + beta f_m^2, one step is f_{m+2} = N / f_{m-2}: 4 products + 1 square and a
// division.  A field inversion costs ~25 products, so divisions are batched
// (Montgomery: 3(B-1) products and ONE inversion per batch of B).
//
// This stepper advances TWO steps per iteration over a common divisor.  With
// D = 1 / (f_{m-2} f_{m-1}):
//
//     f_{m+2} = (alpha f_{m+1} f_{m-1} + beta f_m^2) * f_{m-1} * D
//     f_{m+3} = (alpha f_m * N + beta f_{m+1}^2 * f_{m-2}) * D
//
// so one batch inversion of B values serves 2B steps instead of B.  Per sequence
// and iteration: 10 products (8 of them in 4 share-an-operand pairs), 2 squares,
// 2.625 products of Montgomery overhead and 1/8 of an inversion -- ~1,600
// instructions per sequence-step against ~2,100 for the previous stepper, which
// kept six P131[B] arrays in local memory and made 65 __noinline__ calls per
// step.  Everything is exact field arithmetic, so the values are bit-identical
// to the one-step recurrence.
//
// Structure:
//  * Register-resident state.  Per sequence: the window (a, b, c, d) =
//    (f_{m-2}, f_{m-1}, f_m, f_{m+1}) at the first step m of the current block
//    and D = 1/(f_{m-2} f_{m-1}) (0 when f_{m-2} f_{m-1} == 0).  Every lane loop
//    is fully unrolled, so the arrays are registers (25 per sequence).
//  * No call in the hot loop: the field operations are the force-inlined
//    p131_*_hot copies (ecdlp_net131.cuh).  The hot loop holds no array in local
//    memory; what local traffic remains (424 words per 2-step iteration of
//    25,163 instructions, 1.7%, against 1,284 per 2 steps in the previous stepper)
//    is ptxas spilling around the multiplies, since 8 x 25 registers of state
//    leave little room for their temporaries.  The stack frame (2,160 bytes,
//    2,288 before) is dominated by those spill slots and by the save area the
//    cold seed path needs around its __noinline__ calls.
//  * Two-phase cold path.  W_{(m,-1)} == 0 happens only at the solution.  It
//    needs a cold DoubleAndAdd (to record Omega, and because f_{m+4} divides by
//    that zero two steps later).  Instead of calling out of the hot loop, the
//    stepper notes which lane raised the event, finishes the block's sink /
//    output work for every lane, leaves the loop, handles the event with
//    nothing live, and re-seeds all B lanes two steps later.  The hot loop
//    therefore contains no call, and no register is live across one.
//  * A zero divisor is replaced by 1 in the Montgomery product, so the batch
//    inversion never divides by zero; the lane's D is forced to 0, which is
//    what raises the event on the next block.

#ifndef NET_RANGE_BATCH
#    define NET_RANGE_BATCH 8
#endif
// Threads per block of the range stepper.
#ifndef NET_RANGE_TPB
#    define NET_RANGE_TPB 128
#endif
// Minimum resident blocks per SM for __launch_bounds__ (caps registers).
#ifndef NET_RANGE_MINB
#    define NET_RANGE_MINB 2
#endif
// 1: one inversion per warp per iteration (prefix products across the 32 lanes,
// warp_batch_invert below) instead of one per thread per iteration.  Bit-identical,
// but measured 7% slower: a warp executes one instruction stream, so the 32
// per-thread inversions already cost what a single one does, and the split adds
// 12 products and 65 shuffles per lane per iteration.
#ifndef NET_RANGE_WINV
#    define NET_RANGE_WINV 0
#endif

// Cold: everything a lane needs to start a block at index k0: the four
// consecutive values (W_{(k0-2,-1)}, W_{(k0-1,-1)}, W_{(k0,-1)}, W_{(k0+1,-1)})
// by one DoubleAndAdd ladder, and D = 1/(W_{(k0-2,-1)} W_{(k0-1,-1)}).
struct LaneSeed {
    P131 um2, um1, u0, up1, dinv;
};

__device__ __noinline__ LaneSeed seed_lane_cold(const Net131Context *ctx_ptr, U131 k0)
{
    LaneSeed q;
    net131_eval_ray_quad(*ctx_ptr, k0, &q.um2, &q.um1, &q.u0, &q.up1);
    const P131 den = p131_mul(q.um2, q.um1);
    q.dinv = p131_is_zero(den) ? p131_zero() : p131_inv(den);
    return q;
}

// Cold: record the hit at range_start + rel with its exact Omega.  W_{(idx-1,-1)}
// and W_{(idx+1,-1)} are re-evaluated by DoubleAndAdd instead of kept in
// registers across the hot loop; they are the same field elements the stepper
// holds at that index.
__device__ __noinline__ void record_range_hit_cold(const Net131Context *ctx_ptr, U131 range_start,
                                                    uint64_t rel, uint32_t *hit_count,
                                                    NetHit *hits, uint32_t max_hits)
{
    const U131 idx = u131_add_u64(range_start, rel);
    P131 um1, u0, up1;
    net131_eval_ray(*ctx_ptr, idx, &um1, &u0, &up1);
    const P131 om = net131_omega_from_triple(*ctx_ptr, idx, um1, u0, up1);
    if (hit_count && hits) {
        const uint32_t slot = atomicAdd(hit_count, 1u);
        if (slot < max_hits) hits[slot] = NetHit{idx, um1, u0, up1, om};
    }
}

#if NET_RANGE_WINV
// Montgomery batch inversion split across the warp, with ONE inversion per warp.
// Lane t arrives with total_t = den_{t,0} .. den_{t,B-1} and must leave with
// 1/total_t, so that the per-thread back-substitution
//     (g_s, run) = (run * pref_{s-1}, run * den_s)      (s = B-1 .. 1),  g_0 = run
// runs unchanged.  1/total_t is "the inverse from the product of all the
// others": with P_t = total_0 .. total_{t-1} and S_{t+1} = total_{t+1} .. total_31,
//     1/total_t = (1 / (P_t total_t S_{t+1})) * P_t * S_{t+1}.
// An inclusive Hillis-Steele scan with shfl_up gives lane t total_0 .. total_t
// (5 shuffle + product), hence P_t (lane t-1) and the warp total T (lane 31);
// every lane inverts T (a warp executes one instruction stream, so that is one
// inversion for the warp); an inclusive reverse scan gives S_t (5 shuffle +
// product); two products finish.
// All 32 lanes must be active: the caller keeps the cold exits warp-uniform.
ECC_DEV P131 warp_batch_invert(P131 total)
{
    const uint32_t lane = threadIdx.x & 31u;
    // inc_t = total_0 .. total_t.
    P131 inc = total;
#pragma unroll
    for (int d = 1; d < 32; d <<= 1) {
        P131 other = inc;
#pragma unroll
        for (int w = 0; w < 5; ++w) other.v[w] = __shfl_up_sync(0xffffffffu, other.v[w], d);
        inc = p131_select(lane >= uint32_t(d), inc, p131_mul_hot(inc, other));
    }
    // P_t = inc_{t-1} (lane 0: the empty product) and T = inc_31.
    P131 p_prev = inc;
#pragma unroll
    for (int w = 0; w < 5; ++w) p_prev.v[w] = __shfl_up_sync(0xffffffffu, p_prev.v[w], 1);
    if (lane == 0u) p_prev = p131_one();
    P131 inv_total = inc;
#pragma unroll
    for (int w = 0; w < 5; ++w) inv_total.v[w] = __shfl_sync(0xffffffffu, inv_total.v[w], 31);
    inv_total = p131_inv_hot(inv_total);
    // Inclusive reverse scan: a lane holding total_t .. total_u takes the product of
    // lane u+1, so lane t combines in every round with t + d < 32 (SIMT executes the
    // product for all lanes; the select keeps it where it is meaningful).  Lane t is
    // then left with S_t = total_t .. total_31.
    P131 suf = total;
#pragma unroll
    for (int d = 1; d < 32; d <<= 1) {
        P131 other = suf;
#pragma unroll
        for (int w = 0; w < 5; ++w) other.v[w] = __shfl_down_sync(0xffffffffu, other.v[w], d);
        suf = p131_select((lane + uint32_t(d)) < 32u, suf, p131_mul_hot(suf, other));
    }
    // S_{t+1} (lane 31: the empty product, 1).
    P131 suf_next;
#pragma unroll
    for (int w = 0; w < 5; ++w) suf_next.v[w] = __shfl_down_sync(0xffffffffu, suf.v[w], 1);
    if (lane == 31u) suf_next = p131_one();
    return p131_mul_hot(inv_total, p131_mul_hot(p_prev, suf_next));
}
#endif

template <int B>
__global__ __launch_bounds__(NET_RANGE_TPB, NET_RANGE_MINB) void ecdlp_net_range_kernel(
    const Net131Context *__restrict__ d_ctx, U131 range_start, uint64_t steps_per_lane,
    uint64_t total_count, uint32_t *hit_count, NetHit *hits, uint32_t max_hits,
    P131 *out_w_optional, uint32_t *out_xor_sink)
{
    static_assert(B >= 1 && B <= 16, "B must be in [1, 16]");
    const uint64_t lane_base = (uint64_t(blockIdx.x) * blockDim.x + threadIdx.x) * uint64_t(B);
    const P131 w2_sq = d_ctx->w2_sq;
    const P131 w3 = d_ctx->w3;

    // Per-sequence state, register-resident (every lane loop below is unrolled).
    P131 st_a[B], st_b[B], st_c[B], st_d[B];
    P131 dinv[B]; // 1/(f_{m-2} f_{m-1}); reused for the next divisor inside a block
    P131 pref[B];

    uint32_t xor_acc = 0u;
    uint64_t step = 0u;

    // Restart loop: the seed phase (cold) is re-entered after every cold event.
    while (step < steps_per_lane) {
        // ---- Seed: nothing is live across this cold call; the state is built here.
#pragma unroll
        for (int s = 0; s < B; ++s) {
            const uint64_t rel = (lane_base + uint64_t(s)) * steps_per_lane + step;
            const LaneSeed q = seed_lane_cold(d_ctx, u131_add_u64(range_start, rel));
            st_a[s] = q.um2;
            st_b[s] = q.um1;
            st_c[s] = q.u0;
            st_d[s] = q.up1;
            dinv[s] = q.dinv;
        }

        // ---- Hot loop: 2 steps per iteration, no call, all state in registers.
        uint32_t ev = 0u;        // bit s: lane s divides by zero in this block
        uint32_t hits_here = 0u; // bit s: W == 0 at the block's first step; bit B+s: second step
        for (; step < steps_per_lane; step += 2u) {
            const bool any = step < total_count;
            const uint64_t avail = any ? (total_count - step) : 0ull;
            const bool second = (step + 1u) < steps_per_lane;

            // R: record both steps of every lane, then advance the window by 2.
#pragma unroll
            for (int s = 0; s < B; ++s) {
                const uint64_t rb = (lane_base + uint64_t(s)) * steps_per_lane;
                const bool in0 = rb < avail;
                const bool in1 = second && (rb + 1u < avail);
                const uint32_t m0 = 0u - uint32_t(in0), m1 = 0u - uint32_t(in1);
                xor_acc ^= (st_c[s].v[0] & m0) ^ (st_d[s].v[0] & m1);
                if (out_w_optional) {
                    if (in0) out_w_optional[rb + step] = st_c[s];
                    if (in1) out_w_optional[rb + step + 1u] = st_d[s];
                }
                hits_here |= (uint32_t(in0) & uint32_t(p131_is_zero(st_c[s]))) << s;
                hits_here |= (uint32_t(in1) & uint32_t(p131_is_zero(st_d[s]))) << (B + s);
                ev |= uint32_t(p131_is_zero(dinv[s])) << s;

                // N = alpha f_{m+1} f_{m-1} + beta f_m^2, sharing alpha with
                // alpha f_m and beta with beta f_{m+1}^2.
                const P131 padj = p131_mul_hot(st_d[s], st_b[s]);
                const P131 usq = p131_sqr(st_c[s]);
                const P131 usq2 = p131_sqr(st_d[s]);
                const PolynomialPair t1 = p131_mul_pair_hot(w2_sq, padj, st_c[s]); // (alpha padj, alpha f_m)
                const PolynomialPair t2 = p131_mul_pair_hot(w3, usq, usq2);        // (beta f_m^2, beta f_{m+1}^2)
                const P131 n2 = p131_add(t1.first, t2.first);
                const PolynomialPair mk = p131_mul_pair_hot(n2, st_b[s], t1.second);  // (N f_{m-1}, alpha f_m N)
                const P131 n3 = p131_add(mk.second, p131_mul_hot(t2.second, st_a[s])); // + beta f_{m+1}^2 f_{m-2}
                const PolynomialPair ef = p131_mul_pair_hot(dinv[s], mk.first, n3);     // (f_{m+2}, f_{m+3})
                const P131 e = ef.first, f = ef.second;
                // Commit: (a, b, c, d) <- (c, d, f_{m+2}, f_{m+3}).
                st_a[s] = st_c[s];
                st_b[s] = st_d[s];
                st_c[s] = e;
                st_d[s] = f;
            }
#if NET_RANGE_WINV
            if (__any_sync(0xffffffffu, (ev | hits_here) != 0u)) break; // warp-uniform exit
#else
            if (ev | hits_here) break;
#endif

            // P: this block's divisor products den_s = f_m f_{m+1} (a zero becomes 1:
            //    never divide by zero) and their prefix products.
            uint32_t zden = 0u;
#pragma unroll
            for (int s = 0; s < B; ++s) {
                const P131 den = p131_mul_hot(st_a[s], st_b[s]);
                const bool z = p131_is_zero(den);
                zden |= uint32_t(z) << s;
                dinv[s] = den;
                const P131 dz = p131_select(z, den, p131_one());
                pref[s] = (s == 0) ? dz : p131_mul_hot(pref[s - 1], dz);
            }

            // I: one inversion per thread per iteration (or one per warp).
            P131 run;
            {
#if NET_RANGE_WINV
                run = warp_batch_invert(pref[B - 1]);
#else
                run = p131_inv_hot(pref[B - 1]);
#endif
            }

            // Bw: on entry for lane s, run = 1/(den_0 .. den_s);
            //     g_s = run * pref_{s-1} = 1/den_s;  run <- run * den_s.
            //     g_s is the divisor inverse the next block starts with.
#pragma unroll
            for (int s = B - 1; s >= 0; --s) {
                P131 g = run;
                if (s > 0) {
                    const PolynomialPair ip = p131_mul_pair_hot(run, pref[s - 1], dinv[s]);
                    g = ip.first;
                    run = ip.second;
                }
                dinv[s] = p131_select((zden >> s) & 1u, g, p131_zero());
            }
        }

        // Ran out of steps (warp-uniform), or a cold event: handle it, then re-seed.
#if NET_RANGE_WINV
        if (!__any_sync(0xffffffffu, (ev | hits_here) != 0u)) break;
#else
        if (!(ev | hits_here)) break;
#endif

        // ---- Cold phase: nothing is live across this call; everything is re-seeded.
#pragma unroll
        for (int s = 0; s < B; ++s) {
            const uint64_t rb = (lane_base + uint64_t(s)) * steps_per_lane;
            if ((hits_here >> s) & 1u)
                record_range_hit_cold(d_ctx, range_start, rb + step, hit_count, hits, max_hits);
            if ((hits_here >> (B + s)) & 1u)
                record_range_hit_cold(d_ctx, range_start, rb + step + 1u, hit_count, hits, max_hits);
        }
        // The event's block recorded both of its steps above, so resume two steps
        // later whatever the event was: a hit at the block's first step leaves
        // f_m = 0 as the next block's a, whose zero divisor raises `ev` there and
        // hands f_{m+4}, f_{m+5} to the re-seed ladder.
        step += 2u;
    }

    if (out_xor_sink) atomicXor(out_xor_sink, xor_acc);
}

// ---- Kernel 5: Pure 130-bit DoubleAndAdd throughput benchmark kernel -------

#ifndef NET_RAY_LB
#    define NET_RAY_LB 2
#endif

__global__ __launch_bounds__(128, NET_RAY_LB) void ecdlp_net_bench_ray_kernel(
    const Net131Context *__restrict__ d_ctx, U131 base_seed, uint64_t stride,
    uint32_t iters_per_thread, uint32_t *out_hits, uint32_t *out_xor_sink)
{
    const uint64_t tid = uint64_t(blockIdx.x) * blockDim.x + threadIdx.x;
    // Generate distinct 130-bit indices per thread (bit 129 set -> full 130-bit ladder).
    uint64_t idx0 = base_seed.w[0] + tid * stride;
    uint64_t c0 = (idx0 < base_seed.w[0]) ? 1ull : 0ull;
    uint64_t idx1 = base_seed.w[1] + c0;
    uint64_t idx2 = (base_seed.w[2] + ((idx1 < base_seed.w[1]) ? 1ull : 0ull)) | 2ull;

    // Only keep the 3 per-bit constants in registers across the loop; reload V/U seed
    // from L1/constant cache once per outer iter to free 30 registers (zero spills at 3 blocks/SM!).
    const P131 w2_inv = d_ctx->w2_inv;
    const P131 u1_inv = d_ctx->u1_inv;
    const P131 w21_inv = d_ctx->w21_inv;

    uint32_t xor_acc = 0u;
    uint32_t local_hits = 0u;

    for (uint32_t it = 0; it < iters_per_thread; ++it) {
        P131 V[8] = {d_ctx->w2, p131_one(), p131_zero(), p131_one(),
                     d_ctx->w2, d_ctx->w3,  d_ctx->w4,   d_ctx->w5};
        P131 U[3] = {p131_one(), d_ctx->u1, d_ctx->u2};

        // Single unified 129-step loop (b = 128 down to 0) so net131_ray_step is inlined ONCE!
#pragma unroll 1
        for (int b = 128; b >= 0; --b) {
            const uint64_t limb = (b == 128) ? idx2 : (b >= 64) ? idx1 : idx0;
            const uint32_t bit = uint32_t((limb >> (b & 63)) & 1ull);
            net131_ray_step(V, U, bit, w2_inv, u1_inv, w21_inv, b > 0);
        }
        xor_acc ^= U[1].v[0] ^ U[0].v[1] ^ U[2].v[2];
        if (p131_is_zero(U[1])) ++local_hits;
        uint64_t n0 = idx0 + 0x9e3779b97f4a7c15ull;
        uint64_t nc0 = (n0 < idx0) ? 1ull : 0ull;
        uint64_t n1 = idx1 + nc0;
        uint64_t nc1 = (n1 < idx1) ? 1ull : 0ull;
        idx0 = n0;
        idx1 = n1;
        idx2 = ((idx2 + nc1) & 1ull) | 2ull;
    }

    if (local_hits && out_hits) atomicAdd(out_hits, local_hits);
    if (out_xor_sink) atomicXor(out_xor_sink, xor_acc);
}

// ============================================================================
// Independent Host Reference in Certicom's Public Polynomial Basis
// F_2[t] / (t^131 + t^13 + t^2 + t + 1)
//
// Shares ZERO field arithmetic with packed131.h: directly multiplies polynomials
// and reduces modulo t^131 + t^13 + t^2 + t + 1, matching Rust's Ecc2k130Net2
// and Ecc2k130Omega in suite/src/cryptanalysis/ecc2k130_l12.rs.
// ============================================================================

namespace certicom_ref
{

struct F2 {
    uint64_t w[3]; // 131 bits: w[0], w[1], w[2]&7
};

static inline F2 f2_zero() { return F2{{0, 0, 0}}; }
static inline F2 f2_one() { return F2{{1, 0, 0}}; }
static inline bool f2_is_zero(const F2 &a) { return (a.w[0] | a.w[1] | (a.w[2] & 7ull)) == 0ull; }
static inline bool f2_eq(const F2 &a, const F2 &b)
{
    return a.w[0] == b.w[0] && a.w[1] == b.w[1] && (a.w[2] & 7ull) == (b.w[2] & 7ull);
}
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

static inline P131 f2_to_p131(const F2 &a) { return p131_from_u64x3(a.w[0], a.w[1], a.w[2] & 7ull); }

static inline void f2_xor_bit(uint64_t acc[5], int bit) { acc[bit >> 6] ^= (1ull << (bit & 63)); }
static inline int f2_get_bit(const uint64_t acc[5], int bit)
{
    return int((acc[bit >> 6] >> (bit & 63)) & 1ull);
}

// Schoolbook multiply + reduction modulo t^131 + t^13 + t^2 + t + 1.
static F2 f2_mul(const F2 &a, const F2 &b)
{
    uint64_t prod[5] = {0, 0, 0, 0, 0};
    for (int i = 0; i < 131; ++i) {
        if (!((a.w[i >> 6] >> (i & 63)) & 1ull)) continue;
        // XOR b shifted left by i into prod.
        int ws = i >> 6;
        int bs = i & 63;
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
    // Reduce top bits 260 down to 131 modulo t^131 + t^13 + t^2 + t + 1.
    for (int bit = 260; bit >= 131; --bit) {
        if (f2_get_bit(prod, bit)) {
            int d = bit - 131;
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

static F2 f2_pow_u131(F2 base, const U131 &exp)
{
    int bits = u131_bitlen(exp);
    F2 acc = f2_one();
    for (int b = bits - 1; b >= 0; --b) {
        acc = f2_sqr(acc);
        if (u131_get_bit(exp, b)) acc = f2_mul(acc, base);
    }
    return acc;
}

static F2 f2_inv(const F2 &a)
{
    if (f2_is_zero(a)) return f2_zero();
    // Fermat inverse a^(2^131 - 2).
    const U131 exp = {{~0ull - 1ull, ~0ull, 7ull}};
    return f2_pow_u131(a, exp);
}

// Signed 320-bit key for memoized recursion (exact match to Rust Ecc2k130Net2).
struct Key2D {
    I320 a, b;
    bool operator<(const Key2D &o) const
    {
        for (int i = 4; i >= 0; --i) {
            if (a.w[i] != o.a.w[i]) return a.w[i] < o.a.w[i];
        }
        for (int i = 4; i >= 0; --i) {
            if (b.w[i] != o.b.w[i]) return b.w[i] < o.b.w[i];
        }
        return false;
    }
};

static bool i320_is_zero_h(const I320 &x)
{
    return (x.w[0] | x.w[1] | x.w[2] | x.w[3] | x.w[4]) == 0ull;
}

static bool i320_small_abs(const I320 &x, int &out)
{
    if (!i320_is_neg(x)) {
        if ((x.w[1] | x.w[2] | x.w[3] | x.w[4]) == 0ull && x.w[0] <= 4ull) {
            out = int(x.w[0]);
            return true;
        }
        return false;
    } else {
        I320 nx = i320_neg(x);
        if ((nx.w[1] | nx.w[2] | nx.w[3] | nx.w[4]) == 0ull && nx.w[0] <= 4ull) {
            out = -int(nx.w[0]);
            return true;
        }
        return false;
    }
}

static I320 i320_add_h(const I320 &a, const I320 &b)
{
    I320 r;
    uint64_t carry = 0;
    for (int i = 0; i < 5; ++i) {
        uint64_t s1 = a.w[i] + b.w[i];
        uint64_t c1 = (s1 < a.w[i]) ? 1ull : 0ull;
        uint64_t s2 = s1 + carry;
        uint64_t c2 = (s2 < s1) ? 1ull : 0ull;
        r.w[i] = s2;
        carry = c1 + c2;
    }
    return r;
}

static I320 i320_sub_h(const I320 &a, const I320 &b) { return i320_add_h(a, i320_neg(b)); }

// Exact division by 2 for an even I320.
static I320 i320_shr1_exact(const I320 &a)
{
    I320 r;
    for (int i = 0; i < 4; ++i) r.w[i] = (a.w[i] >> 1) | (a.w[i + 1] << 63);
    r.w[4] = uint64_t(int64_t(a.w[4]) >> 1);
    return r;
}

struct RefNet2 {
    F2 x1, y1, z1_inv;
    F2 x2, y2;
    U131 ell, l_mod;
    std::map<Key2D, F2> memo;

    RefNet2(F2 x1_, F2 y1_, F2 x2_, F2 y2_, U131 ell_)
        : x1(x1_), y1(y1_), z1_inv(f2_inv(x1_)), x2(x2_), y2(y2_), ell(ell_),
          l_mod(compute_l_mod_131(ell_))
    {}

    F2 det_small(F2 mat[9][9], int n) const
    {
        F2 det = f2_one();
        for (int i = 0; i < n; ++i) {
            int piv = i;
            while (piv < n && f2_is_zero(mat[piv][i])) ++piv;
            if (piv == n) return f2_zero();
            if (piv != i) {
                for (int k = i; k < n; ++k) std::swap(mat[i][k], mat[piv][k]);
            }
            F2 pv = mat[i][i];
            det = f2_mul(det, pv);
            F2 inv = f2_inv(pv);
            for (int j = i + 1; j < n; ++j) {
                if (f2_is_zero(mat[j][i])) continue;
                F2 fac = f2_mul(mat[j][i], inv);
                for (int k = i; k < n; ++k) mat[j][k] = f2_add(mat[j][k], f2_mul(fac, mat[i][k]));
            }
        }
        return det;
    }

    F2 w_det(int a, int b) const
    {
        if (a == 0 && b == 0) return f2_zero();
        struct E {
            F2 x, y;
            bool neg;
            int m;
        };
        E ent[2];
        int ne = 0;
        if (a != 0) ent[ne++] = E{x1, y1, a < 0, a < 0 ? -a : a};
        if (b != 0) ent[ne++] = E{x2, y2, b < 0, b < 0 ? -b : b};
        int u = 0;
        for (int i = 0; i < ne; ++i) u += ent[i].m;

        int px[9];
        bool hy[9];
        px[0] = 0;
        hy[0] = false;
        int ord = 2, idx = 1;
        while (idx < u) {
            if ((ord & 1) == 0) {
                px[idx] = ord / 2;
                hy[idx] = false;
            } else {
                px[idx] = (ord - 3) / 2;
                hy[idx] = true;
            }
            ++idx;
            ++ord;
        }

        F2 mat[9][9];
        int row = 0;
        F2 zfac = f2_one();
        for (int e = 0; e < ne; ++e) {
            F2 eta[9];
            eta[0] = ent[e].neg ? f2_add(ent[e].x, ent[e].y) : ent[e].y;
            F2 n1 = f2_sqr(ent[e].x), n2 = ent[e].x, n3 = f2_one();
            F2 pref = f2_inv(ent[e].x);
            for (int h = 1; h < ent[e].m; ++h) {
                F2 ins = (h == 1) ? n1 : (h == 2) ? n2 : (h == 3) ? n3 : f2_zero();
                ins = f2_add(ins, eta[h - 1]);
                for (int j = 1; j < h; ++j) ins = f2_add(ins, f2_mul(eta[j], eta[h - j]));
                eta[h] = f2_mul(pref, ins);
            }
            for (int h = 0; h < ent[e].m; ++h) {
                for (int c = 0; c < u; ++c) {
                    F2 xp[9];
                    for (int t = 0; t < ent[e].m; ++t) xp[t] = f2_zero();
                    int lim = std::min(ent[e].m - 1, px[c]);
                    for (int t = 0; t <= lim; ++t) {
                        if ((px[c] & t) != t) continue;
                        F2 v = f2_one();
                        for (int r = 0; r < px[c] - t; ++r) v = f2_mul(v, ent[e].x);
                        xp[t] = v;
                    }
                    if (!hy[c]) {
                        mat[row][c] = xp[h];
                    } else {
                        F2 acc = f2_zero();
                        for (int j = 0; j <= h; ++j) acc = f2_add(acc, f2_mul(xp[h - j], eta[j]));
                        mat[row][c] = acc;
                    }
                }
                ++row;
            }
            int hi = ent[e].m * (ent[e].m - 1) / 2;
            for (int r = 0; r < hi; ++r) zfac = f2_mul(zfac, ent[e].x);
        }

        F2 det = det_small(mat, u);
        F2 den = f2_one();
        if (ne == 2 && ent[0].neg == ent[1].neg) {
            F2 diff = f2_add(ent[1].x, ent[0].x);
            int ex = ent[0].m * ent[1].m;
            for (int r = 0; r < ex; ++r) den = f2_mul(den, diff);
        }
        return f2_mul(f2_mul(det, zfac), f2_inv(den));
    }

    F2 w(I320 a, I320 b)
    {
        if (i320_is_zero_h(a) && i320_is_zero_h(b)) return f2_zero();
        if (i320_is_neg(a) && i320_is_neg(b)) return w(i320_neg(a), i320_neg(b));
        Key2D key{a, b};
        auto it = memo.find(key);
        if (it != memo.end()) return it->second;

        int sa = 0, sb = 0;
        F2 val;
        if (i320_small_abs(a, sa) && i320_small_abs(b, sb)) {
            val = w_det(sa, sb);
        } else {
            bool a_even = (a.w[0] & 1ull) == 0ull;
            bool b_even = (b.w[0] & 1ull) == 0ull;
            int ba_i, bb_i;
            if (a_even && b_even) {
                ba_i = 2;
                bb_i = 0;
            } else {
                ba_i = a_even ? 0 : 1;
                bb_i = b_even ? 0 : 1;
            }
            I320 ba = i320_from_i64(ba_i), bb = i320_from_i64(bb_i);
            I320 ua = i320_shr1_exact(i320_add_h(a, ba));
            I320 ub = i320_shr1_exact(i320_add_h(b, bb));
            I320 wa = i320_shr1_exact(i320_sub_h(a, ba));
            I320 wb = i320_shr1_exact(i320_sub_h(b, bb));
            I320 one = i320_from_i64(1);

            F2 up = w(i320_add_h(ua, one), ub);
            F2 um = w(i320_sub_h(ua, one), ub);
            F2 wp = w(i320_add_h(wa, one), wb);
            F2 wm = w(i320_sub_h(wa, one), wb);
            F2 wu = w(ua, ub);
            F2 ww = w(wa, wb);

            F2 t1 = f2_mul(f2_mul(up, um), f2_sqr(ww));
            F2 t2 = f2_mul(f2_mul(wp, wm), f2_sqr(wu));
            F2 num = f2_add(t1, t2);
            val = (ba_i == 2 && bb_i == 0) ? f2_mul(num, z1_inv) : num;
        }
        memo.emplace(key, val);
        return val;
    }

    F2 omega(const U131 &i)
    {
        I320 ai = i320_from_u131(i);
        I320 m1 = i320_from_i64(-1);
        F2 wi = w(ai, m1);
        if (!f2_is_zero(wi)) return f2_zero();
        F2 wp = w(i320_add_h(ai, i320_from_i64(1)), m1);
        F2 wm = w(i320_sub_h(ai, i320_from_i64(1)), m1);
        F2 xv = f2_mul(wp, wm);
        F2 c = f2_pow_u131(xv, l_mod);
        I320 huge_a = i320_add_u64(i320_mul_u131(ell, i), 2ull);
        I320 huge_b = i320_neg(i320_from_u131(ell));
        F2 last = w(huge_a, huge_b);
        return f2_mul(c, last);
    }
};

} // namespace certicom_ref

// ---- Parsing / formatting helpers for U131 ---------------------------------

static bool parse_u131(const char *s, U131 *out)
{
    if (!s || !*s) return false;
    U131 r = u131_zero();
    if (s[0] == '0' && (s[1] == 'x' || s[1] == 'X')) {
        for (const char *p = s + 2; *p; ++p) {
            if (*p == '_') continue;
            uint64_t nib = 0;
            if (*p >= '0' && *p <= '9') nib = uint64_t(*p - '0');
            else if (*p >= 'a' && *p <= 'f') nib = uint64_t(*p - 'a' + 10);
            else if (*p >= 'A' && *p <= 'F') nib = uint64_t(*p - 'A' + 10);
            else return false;
            r.w[2] = (r.w[2] << 4) | (r.w[1] >> 60);
            r.w[1] = (r.w[1] << 4) | (r.w[0] >> 60);
            r.w[0] = (r.w[0] << 4) | nib;
        }
    } else {
        for (const char *p = s; *p; ++p) {
            if (*p == '_') continue;
            if (*p < '0' || *p > '9') return false;
            // r = r * 10 + digit
            uint64_t carry = uint64_t(*p - '0');
            for (int i = 0; i < 3; ++i) {
                __uint128_t prod = (__uint128_t)r.w[i] * 10u + carry;
                r.w[i] = uint64_t(prod);
                carry = uint64_t(prod >> 64);
            }
        }
    }
    *out = r;
    return true;
}

static void format_u131_hex(const U131 &a, char out[40])
{
    snprintf(out, 40, "0x%llx%016llx%016llx", (unsigned long long)a.w[2],
             (unsigned long long)a.w[1], (unsigned long long)a.w[0]);
}

// ---- Host driver for GPU list evaluation -----------------------------------

static void gpu_eval_list(const Net131Context &ctx, const std::vector<U131> &indices,
                          std::vector<P131> *out_w, std::vector<P131> *out_omega,
                          std::vector<NetHit> *out_hits, int compute_omega_on_hit)
{
    const uint32_t n = uint32_t(indices.size());
    if (n == 0) return;

    U131 *d_idx = nullptr;
    P131 *d_w = nullptr;
    P131 *d_om = nullptr;
    uint32_t *d_hc = nullptr;
    NetHit *d_hits = nullptr;
    const uint32_t max_hits = 1024u;

    CUDA_CHECK(cudaMalloc(&d_idx, sizeof(U131) * n));
    CUDA_CHECK(cudaMemcpy(d_idx, indices.data(), sizeof(U131) * n, cudaMemcpyHostToDevice));
    if (out_w) CUDA_CHECK(cudaMalloc(&d_w, sizeof(P131) * n));
    if (out_omega) CUDA_CHECK(cudaMalloc(&d_om, sizeof(P131) * n));
    if (out_hits) {
        CUDA_CHECK(cudaMalloc(&d_hc, sizeof(uint32_t)));
        CUDA_CHECK(cudaMemset(d_hc, 0, sizeof(uint32_t)));
        CUDA_CHECK(cudaMalloc(&d_hits, sizeof(NetHit) * max_hits));
    }

    const uint32_t tpb = 128u;
    const uint32_t blocks = (n + tpb - 1u) / tpb;
    ecdlp_net_eval_list_kernel<<<blocks, tpb>>>(ctx, d_idx, d_w, d_om, d_hc, d_hits, max_hits, n,
                                                compute_omega_on_hit);
    CUDA_CHECK(cudaGetLastError());
    CUDA_CHECK(cudaDeviceSynchronize());

    if (out_w) {
        out_w->resize(n);
        CUDA_CHECK(cudaMemcpy(out_w->data(), d_w, sizeof(P131) * n, cudaMemcpyDeviceToHost));
    }
    if (out_omega) {
        out_omega->resize(n);
        CUDA_CHECK(cudaMemcpy(out_omega->data(), d_om, sizeof(P131) * n, cudaMemcpyDeviceToHost));
    }
    if (out_hits) {
        uint32_t hc = 0;
        CUDA_CHECK(cudaMemcpy(&hc, d_hc, sizeof(uint32_t), cudaMemcpyDeviceToHost));
        uint32_t copy_n = std::min(hc, max_hits);
        out_hits->resize(copy_n);
        if (copy_n)
            CUDA_CHECK(
                cudaMemcpy(out_hits->data(), d_hits, sizeof(NetHit) * copy_n, cudaMemcpyDeviceToHost));
    }

    cudaFree(d_idx);
    cudaFree(d_w);
    cudaFree(d_om);
    cudaFree(d_hc);
    cudaFree(d_hits);
}

// ---- Host driver for GPU range probing [start, start + count) --------------

// force_steps > 0 fixes steps_per_lane (the verification suite uses it to run
// many steps per lane on small ranges); 0 derives it from the grid.
static double gpu_probe_range(const Net131Context &ctx, U131 range_start, uint64_t total_count,
                              std::vector<NetHit> *out_hits, std::vector<P131> *out_w_optional,
                              uint32_t *out_xor_sink, int sm_count, uint64_t force_steps = 0ull)
{
    if (total_count == 0) return 0.0;
    if (out_hits) out_hits->clear();
    if (out_w_optional) out_w_optional->resize(size_t(total_count));

    const double t0 = now_seconds();

    // Handle edge indices k < 3 with DoubleAndAdd so linear stepper always has m >= 3.
    uint64_t prefix_handled = 0;
    if (range_start.w[2] == 0 && range_start.w[1] == 0 && range_start.w[0] < 3ull) {
        uint64_t need = std::min<uint64_t>(3ull - range_start.w[0], total_count);
        std::vector<U131> edge_idx(static_cast<size_t>(need));
        for (uint64_t j = 0; j < need; ++j) edge_idx[size_t(j)] = u131_add_u64(range_start, j);
        std::vector<P131> edge_w;
        std::vector<NetHit> edge_hits;
        gpu_eval_list(ctx, edge_idx, out_w_optional ? &edge_w : nullptr, nullptr, &edge_hits, 1);
        if (out_w_optional) {
            for (uint64_t j = 0; j < need; ++j) (*out_w_optional)[size_t(j)] = edge_w[size_t(j)];
        }
        if (out_hits) {
            for (const auto &h : edge_hits) out_hits->push_back(h);
        }
        prefix_handled = need;
    }

    uint64_t rem = total_count - prefix_handled;
    if (rem == 0) return now_seconds() - t0;

    U131 lin_start = u131_add_u64(range_start, prefix_handled);

    const uint32_t tpb = NET_RANGE_TPB;
    const uint32_t target_blocks = uint32_t(sm_count) * 4u;
    const uint64_t max_lanes = uint64_t(target_blocks) * tpb * NET_RANGE_BATCH;

    uint64_t steps_per_lane =
        force_steps ? force_steps : (rem + max_lanes - 1ull) / max_lanes;
    if (steps_per_lane < 1ull) steps_per_lane = 1ull;
    // Choose minimum grid covering `rem` at `steps_per_lane`.
    uint64_t lanes_needed = (rem + steps_per_lane - 1ull) / steps_per_lane;
    uint64_t threads_needed = (lanes_needed + NET_RANGE_BATCH - 1ull) / NET_RANGE_BATCH;
    uint32_t blocks = uint32_t((threads_needed + tpb - 1ull) / tpb);

    const uint32_t max_hits = 1024u;
    uint32_t *d_hc = nullptr;
    NetHit *d_hits = nullptr;
    P131 *d_w = nullptr;
    uint32_t *d_xor = nullptr;
    Net131Context *d_ctx = nullptr;

    CUDA_CHECK(cudaMalloc(&d_ctx, sizeof(Net131Context)));
    CUDA_CHECK(cudaMemcpy(d_ctx, &ctx, sizeof(Net131Context), cudaMemcpyHostToDevice));
    CUDA_CHECK(cudaMalloc(&d_hc, sizeof(uint32_t)));
    CUDA_CHECK(cudaMemset(d_hc, 0, sizeof(uint32_t)));
    CUDA_CHECK(cudaMalloc(&d_hits, sizeof(NetHit) * max_hits));
    CUDA_CHECK(cudaMalloc(&d_xor, sizeof(uint32_t)));
    CUDA_CHECK(cudaMemset(d_xor, 0, sizeof(uint32_t)));
    if (out_w_optional) CUDA_CHECK(cudaMalloc(&d_w, sizeof(P131) * size_t(rem)));

    ecdlp_net_range_kernel<NET_RANGE_BATCH><<<blocks, tpb>>>(
        d_ctx, lin_start, steps_per_lane, rem, d_hc, d_hits, max_hits, d_w, d_xor);
    CUDA_CHECK(cudaGetLastError());
    CUDA_CHECK(cudaDeviceSynchronize());

    const double elapsed = now_seconds() - t0;

    uint32_t hc = 0, xval = 0;
    CUDA_CHECK(cudaMemcpy(&hc, d_hc, sizeof(uint32_t), cudaMemcpyDeviceToHost));
    CUDA_CHECK(cudaMemcpy(&xval, d_xor, sizeof(uint32_t), cudaMemcpyDeviceToHost));
    if (out_xor_sink) *out_xor_sink = xval;
    if (out_hits && hc > 0) {
        uint32_t copy_n = std::min(hc, max_hits);
        std::vector<NetHit> tmp(copy_n);
        CUDA_CHECK(cudaMemcpy(tmp.data(), d_hits, sizeof(NetHit) * copy_n, cudaMemcpyDeviceToHost));
        for (const auto &h : tmp) out_hits->push_back(h);
    }
    if (out_w_optional) {
        CUDA_CHECK(cudaMemcpy(out_w_optional->data() + prefix_handled, d_w,
                              sizeof(P131) * size_t(rem), cudaMemcpyDeviceToHost));
    }

    cudaFree(d_ctx);
    cudaFree(d_hc);
    cudaFree(d_hits);
    cudaFree(d_xor);
    cudaFree(d_w);
    return elapsed;
}

// ============================================================================
// Verification Suite (--verify)
// ============================================================================

static int run_verify(int device)
{
    int failures = 0;
    auto check = [&](bool cond, const char *msg) {
        if (!cond) {
            fprintf(stderr, "FAIL: %s\n", msg);
            ++failures;
        } else {
            printf("  PASS: %s\n", msg);
        }
    };

    CUDA_CHECK(cudaSetDevice(device));
    cudaDeviceProp prop;
    CUDA_CHECK(cudaGetDeviceProperties(&prop, device));
    printf("ecdlp-net131 --verify on GPU %d: %s (sm_%d%d, %d SMs)\n", device, prop.name, prop.major,
           prop.minor, prop.multiProcessorCount);

    // 1. Certicom <-> packed131.h field isomorphism bridge.
    CerticomBasisBridge bridge;
    check(bridge.init(), "CerticomBasisBridge init & t^131 + t^13 + t^2 + t + 1 == 0");

    // Verify exact Certicom public polynomial-basis challenge points match hostcheck.h ONB points.
    P131 gx_cert = CerticomBasisBridge::parse_hex_p131("051C99BFA6F18DE467C80C23B98C7994AA");
    P131 gy_cert = CerticomBasisBridge::parse_hex_p131("042EA2D112ECEC71FCF7E000D7EFC978BD");
    P131 qx_cert = CerticomBasisBridge::parse_hex_p131("06C997F3E7F2C66A4A5D2FDA13756A37B1");
    P131 qy_cert = CerticomBasisBridge::parse_hex_p131("04A38D11829D32D347BD0C0F584D546E9A");

    PolyPoint G = ecc2k130_challenge_G_poly();
    PolyPoint Q_chal = ecc2k130_challenge_Q_poly();
    check(p131_eq(bridge.cert_to_poly(gx_cert), G.x) && p131_eq(bridge.cert_to_poly(gy_cert), G.y),
          "Certicom public poly-basis G == toPolynomial131(ONB G)");
    check(p131_eq(bridge.cert_to_poly(qx_cert), Q_chal.x) &&
              p131_eq(bridge.cert_to_poly(qy_cert), Q_chal.y),
          "Certicom public poly-basis Q == toPolynomial131(ONB Q)");
    check(p131_eq(bridge.poly_to_cert(G.x), gx_cert) && p131_eq(bridge.poly_to_cert(Q_chal.y), qy_cert),
          "poly_to_cert(cert_to_poly(x)) == x round-trip");

    // 2. Curve & subgroup order checks in packed_poly.
    U131 ell = ecc2k130_ell();
    check(pt_on_curve(G) && pt_on_curve(Q_chal), "Challenge G and Q lie on y^2 + xy = x^3 + 1");
    check(pt_mul(G, ell).inf == 1 && pt_mul(Q_chal, ell).inf == 1,
          "[ell]G == O and [ell]Q == O in packed_poly");

    // 3. Device p131_inv (ONB inv131) vs host p131_inv (poly Itoh-Tsujii) & Certicom f2_inv.
    {
        const uint32_t N = 256;
        std::vector<P131> h_in(N), h_dev(N);
        P131 cur = G.x;
        for (uint32_t i = 0; i < N; ++i) {
            h_in[i] = cur;
            cur = p131_add(p131_mul(cur, Q_chal.x), p131_one());
        }
        P131 *d_in = nullptr, *d_out = nullptr;
        CUDA_CHECK(cudaMalloc(&d_in, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_out, sizeof(P131) * N));
        CUDA_CHECK(cudaMemcpy(d_in, h_in.data(), sizeof(P131) * N, cudaMemcpyHostToDevice));
        ecdlp_field_inv_check_kernel<<<2, 128>>>(d_in, d_out, N);
        CUDA_CHECK(cudaDeviceSynchronize());
        CUDA_CHECK(cudaMemcpy(h_dev.data(), d_out, sizeof(P131) * N, cudaMemcpyDeviceToHost));
        cudaFree(d_in);
        cudaFree(d_out);

        bool ok = true;
        for (uint32_t i = 0; i < N; ++i) {
            P131 hi = p131_inv(h_in[i]);
            if (!p131_eq(h_dev[i], hi) || !p131_eq(p131_mul(h_in[i], h_dev[i]), p131_one())) {
                ok = false;
                break;
            }
            // Cross-check against independent Certicom polynomial-basis f2_inv!
            certicom_ref::F2 c_in = certicom_ref::f2_from_p131(bridge.poly_to_cert(h_in[i]));
            certicom_ref::F2 c_inv = certicom_ref::f2_inv(c_in);
            P131 back = bridge.cert_to_poly(certicom_ref::f2_to_p131(c_inv));
            if (!p131_eq(back, h_dev[i])) {
                ok = false;
                break;
            }
        }
        check(ok, "Device inv131 == host poly inv == independent Certicom f2_inv (256 elements)");
    }

    // 3b. Call-free ("_hot") field operations used by the range stepper's hot loop
    //     are bit-identical to the __noinline__ originals (mul, pair, normal-basis
    //     mul, the three sigma networks, inversion), including a == 0 and a == 1.
    {
        const uint32_t N = 1024;
        std::vector<P131> h_in(N);
        P131 cur = p131_zero();
        for (uint32_t i = 0; i < N; ++i) {
            h_in[i] = (i == 1) ? p131_one() : cur;
            cur = p131_add(p131_mul(cur, Q_chal.x), p131_add(p131_mul(G.y, Q_chal.y), p131_one()));
        }
        P131 *d_in = nullptr;
        uint32_t *d_bad = nullptr;
        CUDA_CHECK(cudaMalloc(&d_in, sizeof(P131) * N));
        CUDA_CHECK(cudaMalloc(&d_bad, sizeof(uint32_t)));
        CUDA_CHECK(cudaMemcpy(d_in, h_in.data(), sizeof(P131) * N, cudaMemcpyHostToDevice));
        CUDA_CHECK(cudaMemset(d_bad, 0, sizeof(uint32_t)));
        ecdlp_net_hot_ops_check_kernel<<<(N + 127u) / 128u, 128u>>>(d_in, N, d_bad);
        uint32_t bad = 1u;
        CUDA_CHECK(cudaGetLastError());
        CUDA_CHECK(cudaDeviceSynchronize());
        CUDA_CHECK(cudaMemcpy(&bad, d_bad, sizeof(uint32_t), cudaMemcpyDeviceToHost));
        cudaFree(d_in);
        cudaFree(d_bad);
        check(bad == 0u, "Stepper's call-free p131_*_hot ops == __noinline__ originals bit-for-bit (1024 elements)");
    }

    // 4. Known multiples Q = [k]G (small, medium, and full 130-bit scalars):
    //    Check bit-for-bit agreement with independent Certicom-basis RefNet2 + Omega!
    struct TestScalar {
        const char *label;
        U131 k;
    };
    U131 k_130_a = {{0x92a3b4c5d6e7f809ull, 0x1a2b3c4d5e6f7081ull, 0x1ull}};
    U131 k_130_b = {{0x123456789abcdef1ull, 0x0ull, 0x2ull}}; // > 2^129, < ell
    U131 k_near_ell = u131_sub_u64(ell, 5ull);
    std::vector<TestScalar> scalars = {
        {"k=2", u131_from_u64(2ull)},
        {"k=3 (Rust unit test)", u131_from_u64(3ull)},
        {"k=7", u131_from_u64(7ull)},
        {"k=1000", u131_from_u64(1000ull)},
        {"k=2^64+1337", U131{{1337ull, 1ull, 0ull}}},
        {"k=129-bit random", k_130_a},
        {"k=130-bit (>2^129)", k_130_b},
        {"k=ell-5 (130-bit)", k_near_ell},
    };

    for (const auto &ts : scalars) {
        PolyPoint Q = pt_mul(G, ts.k);
        Net131Context ctx;
        bool init_ok = net131_context_init(&ctx, G, Q, ell);
        if (!init_ok) {
            fprintf(stderr, "FAIL: net131_context_init failed for %s\n", ts.label);
            ++failures;
            continue;
        }

        // Verify closed-form W_2, W_3, W_4 match w_det.
        bool base_ok = p131_eq(ctx.w2, ctx.init_neg[1][5]) && p131_eq(ctx.w3, ctx.init_neg[1][6]) &&
                       p131_eq(ctx.w4, ctx.init_neg[1][7]) && p131_eq(ctx.u1, ctx.init_neg[0][4]);

        // Test indices: k-1, k, k+1, plus non-solutions 0, 1, 4, 19, and a random 130-bit index.
        std::vector<U131> test_i = {
            u131_sub_u64(ts.k, 1ull),
            ts.k,
            u131_add_u64(ts.k, 1ull),
            u131_from_u64(0ull),
            u131_from_u64(1ull),
            u131_from_u64(4ull),
            u131_from_u64(19ull),
            u131_add_u64(k_130_a, 777ull),
        };

        std::vector<P131> gpu_w, gpu_om;
        std::vector<NetHit> gpu_hits;
        gpu_eval_list(ctx, test_i, &gpu_w, &gpu_om, &gpu_hits, 1);

        // Independent Certicom-basis reference!
        certicom_ref::F2 qx_c = certicom_ref::f2_from_p131(bridge.poly_to_cert(Q.x));
        certicom_ref::F2 qy_c = certicom_ref::f2_from_p131(bridge.poly_to_cert(Q.y));
        certicom_ref::RefNet2 ref(certicom_ref::f2_from_p131(gx_cert),
                                  certicom_ref::f2_from_p131(gy_cert), qx_c, qy_c, ell);

        bool all_match = base_ok;
        for (size_t j = 0; j < test_i.size(); ++j) {
            // 1. Check GPU W_{(i,-1)} vs Certicom-basis RefNet2 bit-for-bit!
            certicom_ref::F2 ref_w = ref.w(i320_from_u131(test_i[j]), i320_from_i64(-1));
            P131 gpu_w_cert = bridge.poly_to_cert(gpu_w[j]);
            if (!certicom_ref::f2_eq(ref_w, certicom_ref::f2_from_p131(gpu_w_cert))) {
                fprintf(stderr, "  MISMATCH W for %s idx#%zu\n", ts.label, j);
                all_match = false;
            }
            // 2. Check GPU Omega((i,-1)) vs Certicom-basis RefNet2::omega bit-for-bit!
            certicom_ref::F2 ref_om = ref.omega(test_i[j]);
            P131 gpu_om_cert = bridge.poly_to_cert(gpu_om[j]);
            if (!certicom_ref::f2_eq(ref_om, certicom_ref::f2_from_p131(gpu_om_cert))) {
                fprintf(stderr, "  MISMATCH Omega for %s idx#%zu\n", ts.label, j);
                all_match = false;
            }
            // 3. Check indicator semantics: W == 0 & Omega != 0 iff i == k!
            bool is_sol = (u131_cmp(test_i[j], ts.k) == 0);
            if (is_sol) {
                if (!p131_is_zero(gpu_w[j]) || p131_is_zero(gpu_om[j])) all_match = false;
            } else {
                if (p131_is_zero(gpu_w[j]) || !p131_is_zero(gpu_om[j])) all_match = false;
            }
        }
        if (gpu_hits.size() != 1 || u131_cmp(gpu_hits[0].index, ts.k) != 0) all_match = false;

        char msg[160];
        snprintf(msg, sizeof(msg),
                 "Known multiple %s: GPU W & Omega match Certicom-basis ref bit-for-bit (hit=%zu)",
                 ts.label, gpu_hits.size());
        check(all_match, msg);
    }

    // 5. Real Certicom ECC2K-130 challenge target Q:
    //    Check GPU ray ladder, GPU 2D ladder, and Certicom-basis RefNet2 agree bit-for-bit!
    {
        Net131Context ctx;
        check(net131_context_init(&ctx, G, Q_chal, ell),
              "Net131Context init for real Certicom challenge (G, Q)");

        certicom_ref::RefNet2 ref(certicom_ref::f2_from_p131(gx_cert),
                                  certicom_ref::f2_from_p131(gy_cert),
                                  certicom_ref::f2_from_p131(qx_cert),
                                  certicom_ref::f2_from_p131(qy_cert), ell);

        std::vector<U131> chal_idx = {
            u131_from_u64(0ull),
            u131_from_u64(1ull),
            u131_from_u64(2ull),
            u131_from_u64(3ull),
            u131_from_u64(4ull),
            u131_from_u64(5ull),
            u131_from_u64(100ull),
            u131_from_u64(123456789ull),
            U131{{0xdeadbeefcafebabeull, 0x0123456789abcdefull, 0x1ull}},
            U131{{0x0102030405060708ull, 0x0ull, 0x2ull}},
            u131_sub_u64(ell, 1ull),
        };
        std::vector<P131> gpu_w;
        gpu_eval_list(ctx, chal_idx, &gpu_w, nullptr, nullptr, 0);

        // Also test GPU general 2D kernel on (a, b) with both positive and negative huge b.
        std::vector<I320> as_2d, bs_2d;
        for (const auto &u : chal_idx) {
            as_2d.push_back(i320_from_u131(u));
            bs_2d.push_back(i320_from_i64(-1));
        }
        // Add 260-bit (M*i+2, -M) points to verify general 2D kernel on GPU!
        as_2d.push_back(i320_add_u64(i320_mul_u131(ell, u131_from_u64(3ull)), 2ull));
        bs_2d.push_back(i320_neg(i320_from_u131(ell)));
        as_2d.push_back(i320_add_u64(i320_mul_u131(ell, k_130_a), 2ull));
        bs_2d.push_back(i320_neg(i320_from_u131(ell)));

        I320 *d_a = nullptr, *d_b = nullptr;
        P131 *d_out2d = nullptr;
        const uint32_t n2d = uint32_t(as_2d.size());
        CUDA_CHECK(cudaMalloc(&d_a, sizeof(I320) * n2d));
        CUDA_CHECK(cudaMalloc(&d_b, sizeof(I320) * n2d));
        CUDA_CHECK(cudaMalloc(&d_out2d, sizeof(P131) * n2d));
        CUDA_CHECK(cudaMemcpy(d_a, as_2d.data(), sizeof(I320) * n2d, cudaMemcpyHostToDevice));
        CUDA_CHECK(cudaMemcpy(d_b, bs_2d.data(), sizeof(I320) * n2d, cudaMemcpyHostToDevice));
        ecdlp_net_eval_2d_kernel<<<1, 64>>>(ctx, d_a, d_b, d_out2d, n2d);
        CUDA_CHECK(cudaDeviceSynchronize());
        std::vector<P131> gpu_2d(n2d);
        CUDA_CHECK(cudaMemcpy(gpu_2d.data(), d_out2d, sizeof(P131) * n2d, cudaMemcpyDeviceToHost));
        cudaFree(d_a);
        cudaFree(d_b);
        cudaFree(d_out2d);

        bool chal_ok = true;
        for (size_t j = 0; j < chal_idx.size(); ++j) {
            certicom_ref::F2 rw = ref.w(i320_from_u131(chal_idx[j]), i320_from_i64(-1));
            P131 gw_c = bridge.poly_to_cert(gpu_w[j]);
            if (!certicom_ref::f2_eq(rw, certicom_ref::f2_from_p131(gw_c)) ||
                !p131_eq(gpu_w[j], gpu_2d[j]) || p131_is_zero(gpu_w[j])) {
                chal_ok = false;
            }
        }
        // Verify 260-bit 2D evaluations against Certicom-basis RefNet2!
        for (size_t j = chal_idx.size(); j < n2d; ++j) {
            certicom_ref::F2 rw = ref.w(as_2d[j], bs_2d[j]);
            P131 g2d_c = bridge.poly_to_cert(gpu_2d[j]);
            if (!certicom_ref::f2_eq(rw, certicom_ref::f2_from_p131(g2d_c))) {
                fprintf(stderr, "  MISMATCH 2D huge idx#%zu\n", j);
                chal_ok = false;
            }
        }
        check(chal_ok,
              "Real Certicom challenge (G,Q): GPU ray == GPU 2D == Certicom-basis ref (incl. 260-bit)");
    }

    // 6. Batched linear range kernel vs DoubleAndAdd list kernel:
    //    (a) Edge window [0, 2048) on challenge Q
    //    (b) 130-bit window [k_planted - 1234, k_planted + 2862) with planted 130-bit solution!
    {
        Net131Context ctx_chal;
        net131_context_init(&ctx_chal, G, Q_chal, ell);
        const uint64_t N = 2048;
        std::vector<P131> range_w, list_w;
        std::vector<NetHit> hits;
        gpu_probe_range(ctx_chal, u131_from_u64(0ull), N, &hits, &range_w, nullptr,
                        prop.multiProcessorCount);
        std::vector<U131> idxs(N);
        for (uint64_t j = 0; j < N; ++j) idxs[size_t(j)] = u131_from_u64(j);
        gpu_eval_list(ctx_chal, idxs, &list_w, nullptr, nullptr, 0);

        bool eq = (hits.empty() && range_w.size() == N && list_w.size() == N);
        for (uint64_t j = 0; j < N; ++j) {
            if (!p131_eq(range_w[size_t(j)], list_w[size_t(j)])) {
                eq = false;
                break;
            }
        }
        check(eq, "Range stepper [0, 2048) == DoubleAndAdd bit-for-bit on challenge Q (0 hits)");
    }

    {
        // Planted 130-bit target inside a 4096-element scanned window!
        U131 k_planted = k_130_b; // 130-bit (> 2^129)
        PolyPoint Q_planted = pt_mul(G, k_planted);
        Net131Context ctx_p;
        net131_context_init(&ctx_p, G, Q_planted, ell);

        U131 win_start = u131_sub_u64(k_planted, 1234ull);
        const uint64_t N = 4096;
        std::vector<P131> range_w, list_w;
        std::vector<NetHit> hits;
        gpu_probe_range(ctx_p, win_start, N, &hits, &range_w, nullptr, prop.multiProcessorCount);
        std::vector<U131> idxs(N);
        for (uint64_t j = 0; j < N; ++j) idxs[size_t(j)] = u131_add_u64(win_start, j);
        gpu_eval_list(ctx_p, idxs, &list_w, nullptr, nullptr, 0);

        bool eq = (range_w.size() == N && list_w.size() == N);
        for (uint64_t j = 0; j < N; ++j) {
            if (!p131_eq(range_w[size_t(j)], list_w[size_t(j)])) {
                eq = false;
                break;
            }
        }
        bool hit_ok = (hits.size() == 1 && u131_cmp(hits[0].index, k_planted) == 0 &&
                       p131_is_zero(hits[0].u_0) && !p131_is_zero(hits[0].omega) &&
                       pt_eq(pt_mul(G, hits[0].index), Q_planted));
        check(eq && hit_ok,
              "Range stepper 130-bit window (4096 pts) == DoubleAndAdd & recovers planted 130-bit k + Omega");
    }

    // 7. Stepper stress: many Somos-4 steps per lane, a planted 130-bit hit in the
    //    middle of a run (at a block's first and at its second step), odd
    //    steps_per_lane, and a long run without a hit.  Every W_{(i,-1)} must equal
    //    the DoubleAndAdd list kernel bit-for-bit, including after the hit, and the
    //    xor sink must equal the xor of those values.
    {
        struct Case {
            uint64_t n, steps;
            int64_t hit_off;
            const char *label;
        };
        const Case cases[] = {
            {65536ull, 64ull, 32768, "64 steps/lane, hit at a block's first step"},
            {65536ull, 64ull, 32769, "64 steps/lane, hit at a block's second step"},
            {65536ull, 64ull, 17, "64 steps/lane, hit in the first block"},
            {65536ull, 64ull, 65535, "64 steps/lane, hit at the last step of the last lane"},
            {4096ull, 3ull, 1001, "3 steps/lane (odd), hit at a lane's last step"},
            {2048ull, 2048ull, -1, "2048 steps/lane, no hit (challenge Q)"},
        };
        const U131 start = u131_sub_u64(k_130_b, 12344ull); // 130-bit window start
        for (const Case &tc : cases) {
            Net131Context ctx_c;
            // Planted target: Q = [start + hit_off]G lies inside the scanned range.
            const U131 k_hit = u131_add_u64(start, uint64_t(tc.hit_off));
            net131_context_init(&ctx_c, G, tc.hit_off >= 0 ? pt_mul(G, k_hit) : Q_chal, ell);
            std::vector<P131> range_w, list_w;
            std::vector<NetHit> hits;
            uint32_t sink = 0u;
            gpu_probe_range(ctx_c, start, tc.n, &hits, &range_w, &sink, prop.multiProcessorCount,
                            tc.steps);
            std::vector<U131> idxs(size_t(tc.n));
            for (uint64_t j = 0; j < tc.n; ++j) idxs[size_t(j)] = u131_add_u64(start, j);
            gpu_eval_list(ctx_c, idxs, &list_w, nullptr, nullptr, 0);

            bool eq = range_w.size() == tc.n && list_w.size() == tc.n;
            uint32_t sink_ref = 0u;
            for (uint64_t j = 0; j < tc.n && eq; ++j) {
                eq = p131_eq(range_w[size_t(j)], list_w[size_t(j)]);
                sink_ref ^= list_w[size_t(j)].v[0];
            }
            eq = eq && (sink == sink_ref);
            if (tc.hit_off >= 0) {
                eq = eq && hits.size() == 1 && u131_cmp(hits[0].index, k_hit) == 0 &&
                     p131_is_zero(hits[0].u_0) && !p131_is_zero(hits[0].omega) &&
                     pt_eq(pt_mul(G, hits[0].index), pt_mul(G, k_hit));
            } else {
                eq = eq && hits.empty();
            }
            char msg[200];
            snprintf(msg, sizeof(msg), "Stepper stress: %s == DoubleAndAdd bit-for-bit (hits=%zu)", tc.label,
                     hits.size());
            check(eq, msg);
        }
    }

    printf("\nVerification summary: %s (%d failures)\n", failures == 0 ? "ALL PASSED" : "FAILED",
           failures);
    return failures == 0 ? 0 : 1;
}

// ============================================================================
// Dump exact Certicom-basis vectors (--dump-vectors) for Rust cross-check
// ============================================================================

static int run_dump_vectors(int device)
{
    CUDA_CHECK(cudaSetDevice(device));
    CerticomBasisBridge bridge;
    if (!bridge.init()) {
        fprintf(stderr, "bridge init failed\n");
        return 1;
    }
    PolyPoint G = ecc2k130_challenge_G_poly();
    PolyPoint Q_chal = ecc2k130_challenge_Q_poly();
    U131 ell = ecc2k130_ell();

    auto dump_case = [&](const char *name, const PolyPoint &Q, const std::vector<U131> &indices) {
        Net131Context ctx;
        net131_context_init(&ctx, G, Q, ell);
        std::vector<P131> ws, oms;
        gpu_eval_list(ctx, indices, &ws, &oms, nullptr, 1);
        printf("CASE %s\n", name);
        for (size_t j = 0; j < indices.size(); ++j) {
            char ih[40], wh[36], omh[36];
            format_u131_hex(indices[j], ih);
            CerticomBasisBridge::format_hex_p131(bridge.poly_to_cert(ws[j]), wh);
            CerticomBasisBridge::format_hex_p131(bridge.poly_to_cert(oms[j]), omh);
            printf("  i=%s W=%s Omega=%s\n", ih, wh, omh);
        }
    };

    dump_case("Q=[3]G", pt_mul(G, u131_from_u64(3ull)),
              {u131_from_u64(2ull), u131_from_u64(3ull), u131_from_u64(4ull)});
    U131 kbig = {{0x123456789abcdef1ull, 0x0ull, 0x2ull}};
    dump_case("Q=[kbig]G", pt_mul(G, kbig),
              {u131_sub_u64(kbig, 1ull), kbig, u131_add_u64(kbig, 1ull)});
    dump_case("Q=challenge", Q_chal,
              {u131_from_u64(3ull), u131_from_u64(100ull), kbig});
    return 0;
}

// ============================================================================
// Benchmark Suite (--bench)
// ============================================================================

static int run_bench(int device, double target_secs)
{
    CUDA_CHECK(cudaSetDevice(device));
    cudaDeviceProp prop;
    CUDA_CHECK(cudaGetDeviceProperties(&prop, device));

    printf("ecdlp-net131 --bench on GPU %d: %s (sm_%d%d, %d SMs, %.2f s/mode)\n", device, prop.name,
           prop.major, prop.minor, prop.multiProcessorCount, target_secs);
    printf("Config: CLMAD=%d DIRECT_REDUCE=%d ALU_SQUARE=%d PAIR_ILP=%d INLINE_POLY=%d "
           "RANGE_BATCH=%d\n\n",
           ECC_PACKED_CLMAD, ECC_PACKED_DIRECT_REDUCE, ECC_PACKED_ALU_SQUARE, ECC_PACKED_PAIR_ILP,
           ECC_PACKED_INLINE_POLY, NET_RANGE_BATCH);

    PolyPoint G = ecc2k130_challenge_G_poly();
    PolyPoint Q = ecc2k130_challenge_Q_poly();
    Net131Context ctx;
    net131_context_init(&ctx, G, Q, ecc2k130_ell());

    // --- Benchmark 1: Arbitrary 130-bit DoubleAndAdd W_{(i,-1)} ---
    {
        const uint32_t tpb = 128u;
        const uint32_t blocks = uint32_t(prop.multiProcessorCount) * 8u;
        const uint32_t threads = blocks * tpb;
        const uint32_t iters_per_launch = 32u;
        const uint64_t evals_per_launch = uint64_t(threads) * iters_per_launch;

        uint32_t *d_hits = nullptr, *d_xor = nullptr;
        Net131Context *d_ctx = nullptr;
        CUDA_CHECK(cudaMalloc(&d_ctx, sizeof(Net131Context)));
        CUDA_CHECK(cudaMemcpy(d_ctx, &ctx, sizeof(Net131Context), cudaMemcpyHostToDevice));
        CUDA_CHECK(cudaMalloc(&d_hits, sizeof(uint32_t)));
        CUDA_CHECK(cudaMalloc(&d_xor, sizeof(uint32_t)));
        CUDA_CHECK(cudaMemset(d_hits, 0, sizeof(uint32_t)));
        CUDA_CHECK(cudaMemset(d_xor, 0, sizeof(uint32_t)));

        U131 seed = {{0x13579bdf2468ace0ull, 0x0fedcba987654321ull, 0x2ull}};

        // Warmup.
        ecdlp_net_bench_ray_kernel<<<blocks, tpb>>>(d_ctx, seed, 0x1000003ull, 4u, d_hits, d_xor);
        CUDA_CHECK(cudaDeviceSynchronize());

        uint64_t total_evals = 0;
        const double t0 = now_seconds();
        double elapsed = 0.0;
        int launches = 0;
        while (elapsed < target_secs) {
            ecdlp_net_bench_ray_kernel<<<blocks, tpb>>>(d_ctx, seed, 0x1000003ull, iters_per_launch,
                                                        d_hits, d_xor);
            CUDA_CHECK(cudaDeviceSynchronize());
            total_evals += evals_per_launch;
            seed = u131_add_u64(seed, evals_per_launch);
            ++launches;
            elapsed = now_seconds() - t0;
        }
        uint32_t h_hits = 0, h_xor = 0;
        CUDA_CHECK(cudaMemcpy(&h_hits, d_hits, sizeof(uint32_t), cudaMemcpyDeviceToHost));
        CUDA_CHECK(cudaMemcpy(&h_xor, d_xor, sizeof(uint32_t), cudaMemcpyDeviceToHost));
        cudaFree(d_ctx);
        cudaFree(d_hits);
        cudaFree(d_xor);

        // Exact op count for 130-bit scalar (129 bit steps: 128 full + 1 final U-only):
        //   Full step:  34 muls + 7 sqrs + 11 adds (down from 35 muls/bit!)
        //   Final step: 11 muls + 4 sqrs +  3 adds (down from 14 muls + 7 sqrs!)
        const double muls_per_eval = 128.0 * 34.0 + 11.0; // 4363 muls
        const double sqrs_per_eval = 128.0 * 7.0 + 4.0;   //  900 sqrs
        const double rate = double(total_evals) / elapsed;
        printf("[Mode 1: Arbitrary 130-bit Stange DoubleAndAdd W_{(i,-1)}]\n");
        printf("  grid=%ux%u (%u threads), launches=%d, total_evals=%llu, elapsed=%.4f s\n", blocks,
               tpb, threads, launches, (unsigned long long)total_evals, elapsed);
        printf("  throughput: %.3f M net-evals/sec (%.1f ns/eval)\n", rate / 1e6, 1e9 / rate);
        printf("  field ops/eval: %.0f muls + %.0f sqrs + 0 invs  =>  %.3f Gmul/s + %.3f Gsqr/s\n",
               muls_per_eval, sqrs_per_eval, (rate * muls_per_eval) / 1e9,
               (rate * sqrs_per_eval) / 1e9);
        printf("  sink=0x%08x hits=%u\n\n", h_xor, h_hits);
    }

    // --- Benchmark 2: Batched Linear Range Probing W_{(i,-1)} ---
    {
        const uint32_t tpb = 128u;
        const uint32_t blocks = uint32_t(prop.multiProcessorCount) * 4u;
        const uint64_t lanes = uint64_t(blocks) * tpb * NET_RANGE_BATCH;
        const uint64_t steps_per_lane = 4096ull;
        const uint64_t evals_per_launch = lanes * steps_per_lane;

        uint32_t *d_hc = nullptr, *d_xor = nullptr;
        NetHit *d_hits = nullptr;
        Net131Context *d_ctx = nullptr;

        CUDA_CHECK(cudaMalloc(&d_ctx, sizeof(Net131Context)));
        CUDA_CHECK(cudaMemcpy(d_ctx, &ctx, sizeof(Net131Context), cudaMemcpyHostToDevice));
        CUDA_CHECK(cudaMalloc(&d_hc, sizeof(uint32_t)));
        CUDA_CHECK(cudaMalloc(&d_hits, sizeof(NetHit) * 64));
        CUDA_CHECK(cudaMalloc(&d_xor, sizeof(uint32_t)));
        CUDA_CHECK(cudaMemset(d_hc, 0, sizeof(uint32_t)));
        CUDA_CHECK(cudaMemset(d_xor, 0, sizeof(uint32_t)));

        U131 start = {{0x100000000ull, 0x0ull, 0x1ull}};

        // Warmup.
        ecdlp_net_range_kernel<NET_RANGE_BATCH>
            <<<blocks, tpb>>>(d_ctx, start, 64ull, lanes * 64ull, d_hc, d_hits, 64u, nullptr, d_xor);
        CUDA_CHECK(cudaDeviceSynchronize());

        uint64_t total_evals = 0;
        const double t0 = now_seconds();
        double elapsed = 0.0;
        int launches = 0;
        while (elapsed < target_secs) {
            ecdlp_net_range_kernel<NET_RANGE_BATCH><<<blocks, tpb>>>(
                d_ctx, start, steps_per_lane, evals_per_launch, d_hc, d_hits, 64u, nullptr, d_xor);
            CUDA_CHECK(cudaDeviceSynchronize());
            total_evals += evals_per_launch;
            start = u131_add_u64(start, evals_per_launch);
            ++launches;
            elapsed = now_seconds() - t0;
        }
        uint32_t h_hits = 0, h_xor = 0;
        CUDA_CHECK(cudaMemcpy(&h_hits, d_hc, sizeof(uint32_t), cudaMemcpyDeviceToHost));
        CUDA_CHECK(cudaMemcpy(&h_xor, d_xor, sizeof(uint32_t), cudaMemcpyDeviceToHost));
        cudaFree(d_ctx);
        cudaFree(d_hc);
        cudaFree(d_hits);
        cudaFree(d_xor);

        // Steady-state ops/eval inside the elliptic Somos-4 range stepper (2 steps per
        // iteration over a common divisor, see kernel 4):
        //   5 products (recurrence) + 1 + 3*(B-1)/2 products (divisor + Montgomery)
        //   + 1 sqr + (1/(2B)) inv131 (~25 products each);
        //   plus amortized DoubleAndAdd seeding (4370 / steps_per_lane).
        const double Bn = double(NET_RANGE_BATCH);
        const double steady_muls = 5.0 + 1.0 + 1.5 * (Bn - 1.0) / Bn + 12.5 / Bn;
        const double init_amort_muls = 4370.0 / double(steps_per_lane);
        const double muls_per_eval = steady_muls + init_amort_muls;
        const double sqrs_per_eval = 1.0 + 903.0 / double(steps_per_lane);
        const double rate = double(total_evals) / elapsed;
        printf("[Mode 2: Batched Range Probing W_{(i,-1)} (B=%d, %llu steps/lane)]\n",
               NET_RANGE_BATCH, (unsigned long long)steps_per_lane);
        printf("  grid=%ux%u (%llu lanes), launches=%d, total_evals=%llu, elapsed=%.4f s\n", blocks,
               tpb, (unsigned long long)lanes, launches, (unsigned long long)total_evals, elapsed);
        printf("  throughput: %.3f M net-evals/sec (%.2f ns/eval)\n", rate / 1e6, 1e9 / rate);
        printf("  field ops/eval: %.2f muls (%.2f steady + %.2f init) + %.2f sqrs + %.4f inv  =>  "
               "%.3f Gmul/s\n",
               muls_per_eval, steady_muls, init_amort_muls, sqrs_per_eval,
               0.5 / double(NET_RANGE_BATCH), (rate * muls_per_eval) / 1e9);
        printf("  sink=0x%08x hits=%u\n", h_xor, h_hits);
    }

    return 0;
}

// ============================================================================
// Zhang Section 4 GPU Sphere Sum & Section 4.4 Witness Extraction (--sphere-solve)
// ============================================================================

__global__ void ecdlp_net_sphere_sum_kernel(const Net131Context *__restrict__ d_ctx,
                                            const U131 *__restrict__ d_indices, uint32_t n,
                                            uint32_t *__restrict__ d_xor_sum5)
{
    const uint32_t tid = blockIdx.x * blockDim.x + threadIdx.x;
    P131 om = p131_zero();
    if (tid < n) {
        const U131 idx = d_indices[tid];
        P131 wm1, w0, wp1;
        net131_eval_ray(*d_ctx, idx, &wm1, &w0, &wp1);
        if (__builtin_expect(p131_is_zero(w0), 0)) {
            om = net131_omega_from_triple(*d_ctx, idx, wm1, w0, wp1);
        }
    }

    uint32_t v0 = om.v[0], v1 = om.v[1], v2 = om.v[2], v3 = om.v[3], v4 = om.v[4] & 7u;
    for (int offset = 16; offset > 0; offset >>= 1) {
        v0 ^= __shfl_down_sync(0xffffffffu, v0, offset);
        v1 ^= __shfl_down_sync(0xffffffffu, v1, offset);
        v2 ^= __shfl_down_sync(0xffffffffu, v2, offset);
        v3 ^= __shfl_down_sync(0xffffffffu, v3, offset);
        v4 ^= __shfl_down_sync(0xffffffffu, v4, offset);
    }
    if ((threadIdx.x & 31u) == 0u) {
        if (v0) atomicXor(&d_xor_sum5[0], v0);
        if (v1) atomicXor(&d_xor_sum5[1], v1);
        if (v2) atomicXor(&d_xor_sum5[2], v2);
        if (v3) atomicXor(&d_xor_sum5[3], v3);
        if (v4) atomicXor(&d_xor_sum5[4], v4);
    }
}

static void enum_sphere_recursive(int dim, int rem_j, const std::vector<U131> &b_pows,
                                  U131 cur_center, const U131 &ell, std::vector<U131> *out)
{
    if (dim == 0) {
        if (rem_j == 0) out->push_back(cur_center);
        return;
    }
    int max_x = 0;
    while ((max_x + 1) * (max_x + 1) <= rem_j) ++max_x;
    const U131 &bp = b_pows[size_t(dim - 1)];
    for (int x = -max_x; x <= max_x; ++x) {
        uint64_t ax = (x < 0) ? uint64_t(-x) : uint64_t(x);
        U131 term = u131_mul_u64(bp, ax);
        U131 next_c = u131_add_signed_mod_ell(cur_center, term, x < 0, ell);
        enum_sphere_recursive(dim - 1, rem_j - x * x, b_pows, next_c, ell, out);
    }
}

struct SphereSolveStats {
    bool found;
    U131 recovered_scalar;
    int found_j;
    std::vector<int> digits;
    uint64_t sphere_queries;
    uint64_t total_points_evaluated;
    double elapsed_sec;
};

// Coordinate-only Zhang Section 4 sphere solver on GPU: receives ONLY (G, Q)
// curve coordinates, center C, radix B, dimension k0, and norm ceiling j_max.
static SphereSolveStats gpu_sphere_solve_coord_only(const PolyPoint &G, const PolyPoint &Q,
                                                    const U131 &center, uint64_t radix_b, int k0,
                                                    int j_max)
{
    SphereSolveStats st{};
    st.found = false;
    st.found_j = -1;
    const double t0 = now_seconds();
    const U131 ell = ecc2k130_ell();

    // Direct endpoint check Q == +-G (excluded from Net131Context base).
    if (pt_eq(Q, G)) {
        st.found = true;
        st.recovered_scalar = u131_from_u64(1ull);
        st.elapsed_sec = now_seconds() - t0;
        return st;
    }
    if (pt_eq(Q, pt_neg(G))) {
        st.found = true;
        st.recovered_scalar = u131_sub(ell, u131_from_u64(1ull));
        st.elapsed_sec = now_seconds() - t0;
        return st;
    }

    Net131Context h_ctx;
    if (!net131_context_init(&h_ctx, G, Q, ell)) {
        st.elapsed_sec = now_seconds() - t0;
        return st;
    }

    // Precompute powers B^0, B^1, ..., B^{k0-1} mod ell.
    std::vector<U131> b_pows(size_t(std::max(1, k0)));
    b_pows[0] = u131_from_u64(1ull);
    for (int j = 1; j < k0; ++j) {
        U131 prod = u131_mul_u64(b_pows[size_t(j - 1)], radix_b);
        b_pows[size_t(j)] = u131_add_signed_mod_ell(u131_zero(), prod, false, ell);
    }

    Net131Context *d_ctx = nullptr;
    uint32_t *d_sum5 = nullptr;
    U131 *d_idx = nullptr;
    size_t d_cap = 0;

    CUDA_CHECK(cudaMalloc(&d_ctx, sizeof(Net131Context)));
    CUDA_CHECK(cudaMemcpy(d_ctx, &h_ctx, sizeof(Net131Context), cudaMemcpyHostToDevice));
    CUDA_CHECK(cudaMalloc(&d_sum5, sizeof(uint32_t) * 5));

    std::vector<U131> pts;
    auto eval_sphere_gpu = [&](int dim, int j_norm, U131 c_cur) -> P131 {
        pts.clear();
        enum_sphere_recursive(dim, j_norm, b_pows, c_cur, ell, &pts);
        if (pts.empty()) return p131_zero();
        st.sphere_queries += 1;
        st.total_points_evaluated += pts.size();
        if (pts.size() > d_cap) {
            if (d_idx) cudaFree(d_idx);
            d_cap = std::max(pts.size(), size_t(4096));
            CUDA_CHECK(cudaMalloc(&d_idx, sizeof(U131) * d_cap));
        }
        CUDA_CHECK(cudaMemcpy(d_idx, pts.data(), sizeof(U131) * pts.size(), cudaMemcpyHostToDevice));
        CUDA_CHECK(cudaMemset(d_sum5, 0, sizeof(uint32_t) * 5));
        const uint32_t n = uint32_t(pts.size());
        const uint32_t tpb = 128u;
        const uint32_t blocks = (n + tpb - 1u) / tpb;
        ecdlp_net_sphere_sum_kernel<<<blocks, tpb>>>(d_ctx, d_idx, n, d_sum5);
        CUDA_CHECK(cudaGetLastError());
        uint32_t h_sum[5] = {0, 0, 0, 0, 0};
        CUDA_CHECK(cudaMemcpy(h_sum, d_sum5, sizeof(uint32_t) * 5, cudaMemcpyDeviceToHost));
        return P131{{h_sum[0], h_sum[1], h_sum[2], h_sum[3], h_sum[4] & 7u}};
    };

    // Phase 1 (Section 4.3): sweep J = 0 .. j_max until sphere sum S(C, J, k0) != 0.
    int hit_j = -1;
    for (int j = 0; j <= j_max; ++j) {
        P131 s_val = eval_sphere_gpu(k0, j, center);
        if (!p131_is_zero(s_val)) {
            hit_j = j;
            break;
        }
    }

    if (hit_j >= 0) {
        // Phase 2 (Section 4.4): digit-by-digit witness extraction from d = k0-1 down to 0.
        st.digits.assign(size_t(k0), 0);
        U131 cur_c = center;
        int rem_j = hit_j;
        bool ok = true;
        for (int d = k0 - 1; d >= 0; --d) {
            int max_x = 0;
            while ((max_x + 1) * (max_x + 1) <= rem_j) ++max_x;
            bool digit_locked = false;
            for (int x = -max_x; x <= max_x; ++x) {
                if (d == 0 && x * x != rem_j) continue;
                uint64_t ax = (x < 0) ? uint64_t(-x) : uint64_t(x);
                U131 term = u131_mul_u64(b_pows[size_t(d)], ax);
                U131 cand_c = u131_add_signed_mod_ell(cur_c, term, x < 0, ell);
                P131 sub_s = eval_sphere_gpu(d, rem_j - x * x, cand_c);
                if (!p131_is_zero(sub_s)) {
                    st.digits[size_t(d)] = x;
                    cur_c = cand_c;
                    rem_j -= x * x;
                    digit_locked = true;
                    break;
                }
            }
            if (!digit_locked) {
                ok = false;
                break;
            }
        }
        if (ok && rem_j == 0) {
            st.found = true;
            st.found_j = hit_j;
            st.recovered_scalar = cur_c;
        }
    }

    if (d_idx) cudaFree(d_idx);
    cudaFree(d_sum5);
    cudaFree(d_ctx);
    st.elapsed_sec = now_seconds() - t0;
    return st;
}

static int run_sphere_solve(int device)
{
    CUDA_CHECK(cudaSetDevice(device));
    cudaDeviceProp prop;
    CUDA_CHECK(cudaGetDeviceProperties(&prop, device));
    printf("ecdlp-net131 --sphere-solve on GPU %d: %s (radix B=4097, coordinate-only)\n", device,
           prop.name);

    const PolyPoint G = ecc2k130_challenge_G_poly();
    const U131 ell = ecc2k130_ell();
    const uint64_t B = 4097ull; // Exact ECC2K-130 Section 4.1 radix!

    auto build_fixture_point = [&](const U131 &center, const std::vector<int> &digits,
                                   U131 *out_true_k) -> PolyPoint {
        U131 cur = center;
        U131 bp = u131_from_u64(1ull);
        for (size_t j = 0; j < digits.size(); ++j) {
            int x = digits[j];
            uint64_t ax = (x < 0) ? uint64_t(-x) : uint64_t(x);
            U131 term = u131_mul_u64(bp, ax);
            cur = u131_add_signed_mod_ell(cur, term, x < 0, ell);
            U131 next_bp = u131_mul_u64(bp, B);
            bp = u131_add_signed_mod_ell(u131_zero(), next_bp, false, ell);
        }
        *out_true_k = cur;
        return pt_mul(G, cur);
    };

    int fails = 0;

    // Case 1: 4-digit radix-4097 (B^4 = 2.81e14 ~ 2^48) shifted to 129-bit center, J* = 18.
    {
        U131 center{{0x0000000000000000ull, 0x5555555555555555ull, 0x1ull}};
        std::vector<int> secret_digits = {-2, 1, -3, 2}; // J = 4 + 1 + 9 + 4 = 18
        U131 secret_k;
        PolyPoint Q_only = build_fixture_point(center, secret_digits, &secret_k);
        // Pass ONLY (G, Q_only) coordinates into gpu_sphere_solve_coord_only!
        SphereSolveStats st = gpu_sphere_solve_coord_only(G, Q_only, center, B, 4, 20);
        bool match = st.found && (u131_cmp(st.recovered_scalar, secret_k) == 0) &&
                     pt_eq(pt_mul(G, st.recovered_scalar), Q_only);
        char kh[40];
        format_u131_hex(st.recovered_scalar, kh);
        printf("  [%s] Case 1 (k0=4, B=4097, span=2^48, 129-bit center): J*=%d queries=%llu "
               "pts=%llu time=%.4f s recovered=%s [i]G==Q:%s\n",
               match ? "PASS" : "FAIL", st.found_j, (unsigned long long)st.sphere_queries,
               (unsigned long long)st.total_points_evaluated, st.elapsed_sec, kh,
               match ? "YES" : "NO");
        if (!match) ++fails;
    }

    // Case 2: 6-digit radix-4097 (B^6 = 4.72e21 ~ 2^72) shifted to 130-bit center, J* = 8.
    {
        U131 center{{0x123456789abcdef0ull, 0x23456789abcdef01ull, 0x1ull}};
        std::vector<int> secret_digits = {1, -1, 2, 0, -1, 1}; // J = 1+1+4+0+1+1 = 8
        U131 secret_k;
        PolyPoint Q_only = build_fixture_point(center, secret_digits, &secret_k);
        SphereSolveStats st = gpu_sphere_solve_coord_only(G, Q_only, center, B, 6, 10);
        bool match = st.found && (u131_cmp(st.recovered_scalar, secret_k) == 0) &&
                     pt_eq(pt_mul(G, st.recovered_scalar), Q_only);
        char kh[40];
        format_u131_hex(st.recovered_scalar, kh);
        printf("  [%s] Case 2 (k0=6, B=4097, span=2^72, 130-bit center): J*=%d queries=%llu "
               "pts=%llu time=%.4f s recovered=%s [i]G==Q:%s\n",
               match ? "PASS" : "FAIL", st.found_j, (unsigned long long)st.sphere_queries,
               (unsigned long long)st.total_points_evaluated, st.elapsed_sec, kh,
               match ? "YES" : "NO");
        if (!match) ++fails;
    }

    // Case 3: Absent / out-of-ball negative control (real Certicom challenge Q at center=1000, J<=8).
    {
        PolyPoint Q_chal = ecc2k130_challenge_Q_poly();
        SphereSolveStats st =
            gpu_sphere_solve_coord_only(G, Q_chal, u131_from_u64(100000ull), B, 4, 8);
        bool ok_absent = !st.found;
        printf("  [%s] Case 3 (Absent negative control on challenge Q, k0=4, J<=8): found=%d "
               "queries=%llu pts=%llu time=%.4f s\n",
               ok_absent ? "PASS" : "FAIL", st.found ? 1 : 0,
               (unsigned long long)st.sphere_queries, (unsigned long long)st.total_points_evaluated,
               st.elapsed_sec);
        if (!ok_absent) ++fails;
    }

    return fails == 0 ? 0 : 1;
}

// ============================================================================
// Range Probing CLI (--probe-range START:COUNT [--target-k K])
// ============================================================================

static int run_probe_range(int device, const char *spec, const char *target_k_str)
{
    const char *colon = strchr(spec, ':');
    if (!colon) {
        fprintf(stderr, "invalid --probe-range format (expected START:COUNT): %s\n", spec);
        return 2;
    }
    std::string start_s(spec, size_t(colon - spec));
    std::string count_s(colon + 1);
    U131 start_u;
    if (!parse_u131(start_s.c_str(), &start_u)) {
        fprintf(stderr, "invalid START in --probe-range: %s\n", start_s.c_str());
        return 2;
    }
    uint64_t count = strtoull(count_s.c_str(), nullptr, 0);
    if (count == 0) {
        fprintf(stderr, "COUNT must be > 0\n");
        return 2;
    }

    CUDA_CHECK(cudaSetDevice(device));
    cudaDeviceProp prop;
    CUDA_CHECK(cudaGetDeviceProperties(&prop, device));

    CerticomBasisBridge bridge;
    bridge.init();

    PolyPoint G = ecc2k130_challenge_G_poly();
    PolyPoint Q = ecc2k130_challenge_Q_poly();
    if (target_k_str) {
        U131 tk;
        if (!parse_u131(target_k_str, &tk)) {
            fprintf(stderr, "invalid --target-k: %s\n", target_k_str);
            return 2;
        }
        Q = pt_mul(G, tk);
    }

    Net131Context ctx;
    if (!net131_context_init(&ctx, G, Q, ecc2k130_ell())) {
        fprintf(stderr, "net131_context_init failed (check target Q != +-G)\n");
        return 2;
    }

    char sh[40];
    format_u131_hex(start_u, sh);
    printf("Probing range [%s, +%llu) on GPU %d (%s, %d SMs), target=%s\n", sh,
           (unsigned long long)count, device, prop.name, prop.multiProcessorCount,
           target_k_str ? target_k_str : "Certicom-challenge");

    std::vector<NetHit> hits;
    uint32_t xor_sink = 0;
    double elapsed =
        gpu_probe_range(ctx, start_u, count, &hits, nullptr, &xor_sink, prop.multiProcessorCount);

    printf("Scanned %llu indices in %.4f s (%.3f M evals/sec), hits=%zu (sink=0x%08x)\n",
           (unsigned long long)count, elapsed, double(count) / elapsed / 1e6, hits.size(),
           xor_sink);
    for (const auto &h : hits) {
        char ih[40], omh[36];
        format_u131_hex(h.index, ih);
        CerticomBasisBridge::format_hex_p131(bridge.poly_to_cert(h.omega), omh);
        bool verified = pt_eq(pt_mul(G, h.index), Q);
        printf("  HIT i=%s  Omega_cert=%s  [i]G==Q: %s\n", ih, omh, verified ? "YES" : "NO");
    }
    return 0;
}

static void print_usage(const char *prog)
{
    printf("Usage: %s [options]\n"
           "  --verify                     Run full host/GPU/Certicom-ref verification suite\n"
           "  --bench [--seconds S]        Benchmark DoubleAndAdd and batched range probing\n"
           "  --sphere-solve               Run coordinate-only Zhang Sec. 4 GPU sphere-sum solver\n"
           "  --probe-range START:COUNT    Scan [START, START+COUNT) for W_{(i,-1)} == 0\n"
           "    [--target-k K]             Optional known-scalar target Q=[K]G (default: challenge Q)\n"
           "  --dump-vectors               Print Certicom-basis hex outputs for Rust cross-check\n"
           "  --device N                   CUDA device index (default: 0)\n",
           prog);
}

int main(int argc, char **argv)
{
    int device = 0;
    bool do_verify = false;
    bool do_bench = false;
    bool do_dump = false;
    bool do_sphere = false;
    double bench_secs = 2.0;
    const char *probe_spec = nullptr;
    const char *target_k = nullptr;

    for (int i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "--verify") == 0) do_verify = true;
        else if (strcmp(argv[i], "--bench") == 0) do_bench = true;
        else if (strcmp(argv[i], "--sphere-solve") == 0) do_sphere = true;
        else if (strcmp(argv[i], "--dump-vectors") == 0) do_dump = true;
        else if (strcmp(argv[i], "--device") == 0 && i + 1 < argc) device = atoi(argv[++i]);
        else if (strcmp(argv[i], "--seconds") == 0 && i + 1 < argc) bench_secs = atof(argv[++i]);
        else if (strcmp(argv[i], "--probe-range") == 0 && i + 1 < argc) probe_spec = argv[++i];
        else if (strcmp(argv[i], "--target-k") == 0 && i + 1 < argc) target_k = argv[++i];
        else if (strcmp(argv[i], "-h") == 0 || strcmp(argv[i], "--help") == 0) {
            print_usage(argv[0]);
            return 0;
        } else {
            fprintf(stderr, "Unknown option: %s\n", argv[i]);
            print_usage(argv[0]);
            return 2;
        }
    }

    if (!do_verify && !do_bench && !do_dump && !do_sphere && !probe_spec) {
        print_usage(argv[0]);
        return 1;
    }

    if (do_verify) {
        int rc = run_verify(device);
        if (rc != 0) return rc;
    }
    if (do_sphere) {
        int rc = run_sphere_solve(device);
        if (rc != 0) return rc;
    }
    if (do_dump) {
        int rc = run_dump_vectors(device);
        if (rc != 0) return rc;
    }
    if (probe_spec) {
        int rc = run_probe_range(device, probe_spec, target_k);
        if (rc != 0) return rc;
    }
    if (do_bench) {
        int rc = run_bench(device, bench_secs);
        if (rc != 0) return rc;
    }
    return 0;
}
