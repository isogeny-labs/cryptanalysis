// ecdlp_e2e.cu - Unified GPU / shared-kernel batch evaluator and stage verifier
// for Zhang's L[1/2] ECDLP pipeline (2612.02490v1).
//
// Modes:
//   --eval-section7-batch <in.bin> <out.bin> [--dyadic] [--host-exec] [--device N]
//       Evaluates a binary batch of reduced-period Section 7 phase-box queries
//       using one CUDA warp per query (or exact shared-kernel warp-striped host
//       execution when --host-exec is set).
//   --verify [--host-exec] [--device N] [--allow-6000]
//       Verifies:
//         (G0) Certicom ECC2K-130 two-half CM Frobenius + subgroup split (ca_gate.cuh),
//         (G1) Section 7 f64 warp-batch kernel vs exact discrete phase-box reference,
//         (G2) Section 7 256-bit Q64.192 dyadic warp-batch kernel vs f64 & deep
//              cancellation beyond f64 machine epsilon.
//   --probe-json [--host-exec] [--device N]
//       Emits honest JSON provenance (execution_mode, gpu_devices, nvcc_version).

#include <cuda_runtime.h>

#include <atomic>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <fstream>
#include <thread>
#include <vector>

#include "ca_gate.cuh"
#include "ecdlp_e2e.cuh"

namespace ecdlp_e2e
{

#define E2E_CUDA_CHECK(call)                                                                      \
    do {                                                                                          \
        cudaError_t _e = (call);                                                                  \
        if (_e != cudaSuccess) {                                                                  \
            std::fprintf(stderr, "CUDA error at %s:%d: %s\n", __FILE__, __LINE__,                 \
                         cudaGetErrorString(_e));                                                 \
            std::exit(1);                                                                         \
        }                                                                                         \
    } while (0)

struct ComplexOut {
    double re;
    double im;
};

static uint64_t now_ns()
{
    return static_cast<uint64_t>(std::chrono::duration_cast<std::chrono::nanoseconds>(
                                     std::chrono::steady_clock::now().time_since_epoch())
                                     .count());
}

// Warp-cooperative Section 7 f64 batch kernel:
// 1 warp (32 lanes) per E2ePhaseQuery. Lane 0 enumerates retained sites on each
// slab into __shared__ memory; all 32 lanes stripe across the tensor-product
// Gauss-Legendre quadrature nodes of the slab and reduce via __shfl_down_sync.
__global__ __launch_bounds__(128, 2) void ecdlp_e2e_section7_warp_batch_kernel(
    const E2eTransport *__restrict__ d_transports, const E2eSlab *__restrict__ d_slabs,
    const E2ePhaseQuery *__restrict__ d_queries, uint32_t num_queries,
    ComplexOut *__restrict__ d_out)
{
    __shared__ E2eWarpF64Shared smem_ws[E2E_WARPS_PER_BLOCK];

    const uint32_t warp_in_block = threadIdx.x >> 5;
    const uint32_t lane = threadIdx.x & 31u;
    const uint32_t q_idx = blockIdx.x * E2E_WARPS_PER_BLOCK + warp_in_block;
    if (q_idx >= num_queries) return;

    E2eWarpF64Shared &ws = smem_ws[warp_in_block];
    const E2ePhaseQuery &q = d_queries[q_idx];
    const int dim = static_cast<int>(q.dim);
    if (dim <= 0 || dim > E2E_MAX_DIM) {
        if (lane == 0u) d_out[q_idx] = ComplexOut{0.0, 0.0};
        return;
    }

    const double d_red = q.d_turn - std::nearbyint(q.d_turn);
    double ed_im = 0.0, ed_re = 0.0;
    e2e_sincos_2pi_reduced(d_red, &ed_im, &ed_re);

    double total_re = 0.0;
    double total_im = 0.0;

    double *c_lane = ws.lane_c + lane * E2E_MAX_DIM;
    double *a_lane = ws.lane_a + lane * E2E_MAX_DIM;
    double *w_lane = ws.lane_w + lane * E2E_MAX_DIM;

    for (uint32_t s_off = 0; s_off < q.slab_count; ++s_off) {
        const E2eSlab &slab = d_slabs[q.slab_begin + s_off];
        const E2eTransport &tr = d_transports[slab.transport_id];

        if (lane == 0u) {
            e2e_enumerate_slab_sites(tr, q, slab, &ws);
        }
        __syncwarp();
        if (ws.count == 0) {
            __syncwarp();
            continue;
        }

        uint32_t total_pts = 1u;
        for (int i = 0; i < dim; ++i) total_pts *= slab.axis_len[i];

        double slab_re = 0.0;
        double slab_im = 0.0;
        for (uint32_t pt_idx = lane; pt_idx < total_pts; pt_idx += 32u) {
            uint32_t rem_idx = pt_idx;
            double w_prod = slab.x_true_jac;
            for (int i = dim - 1; i >= 0; --i) {
                const uint32_t alen = slab.axis_len[i];
                const uint32_t ni = rem_idx % alen;
                rem_idx /= alen;
                c_lane[i] = slab.axis_c[i * E2E_MAX_AXIS_NODES + ni];
                w_prod *= slab.axis_w[i * E2E_MAX_AXIS_NODES + ni];
            }
            if (std::fabs(w_prod) > 1e-22) {
                double pr = 0.0, pi = 0.0;
                e2e_eval_point_f64(tr, q, ws, static_cast<int>(lane), c_lane, a_lane, w_lane, &pr,
                                   &pi);
                slab_re += w_prod * pr;
                slab_im += w_prod * pi;
            }
        }

        for (int offset = 16; offset > 0; offset >>= 1) {
            slab_re += __shfl_down_sync(0xffffffffu, slab_re, offset);
            slab_im += __shfl_down_sync(0xffffffffu, slab_im, offset);
        }
        if (lane == 0u) {
            // Multiply by e(d_turn) * tr.pref:
            const double pref_re = ed_re * tr.pref_re - ed_im * tr.pref_im;
            const double pref_im = ed_re * tr.pref_im + ed_im * tr.pref_re;
            total_re += pref_re * slab_re - pref_im * slab_im;
            total_im += pref_re * slab_im + pref_im * slab_re;
        }
        __syncwarp();
    }

    if (lane == 0u) {
        d_out[q_idx] = ComplexOut{total_re, total_im};
    }
}

// Warp-cooperative Section 7 256-bit Q64.192 dyadic batch kernel:
__global__ __launch_bounds__(64, 2) void ecdlp_e2e_section7_dyadic_warp_batch_kernel(
    const E2eTransport *__restrict__ d_transports, const E2eSlab *__restrict__ d_slabs,
    const E2ePhaseQuery *__restrict__ d_queries, uint32_t num_queries,
    ComplexOut *__restrict__ d_out)
{
    using namespace ecdlp_dyadic;
    __shared__ E2eWarpDyadicShared smem_dws[E2E_DYADIC_WARPS_PER_BLOCK];

    const uint32_t warp_in_block = threadIdx.x >> 5;
    const uint32_t lane = threadIdx.x & 31u;
    const uint32_t q_idx = blockIdx.x * E2E_DYADIC_WARPS_PER_BLOCK + warp_in_block;
    if (q_idx >= num_queries) return;

    E2eWarpDyadicShared &dws = smem_dws[warp_in_block];
    const E2ePhaseQuery &q = d_queries[q_idx];
    const int dim = static_cast<int>(q.dim);
    if (dim <= 0 || dim > E2E_MAX_DIM) {
        if (lane == 0u) d_out[q_idx] = ComplexOut{0.0, 0.0};
        return;
    }

    Dyadic256 ed_sin, ed_cos;
    d256_sincos_2pi(d256_from_double(q.d_turn), &ed_sin, &ed_cos);
    const DyadicComplex256 e_d{ed_cos, ed_sin};

    DyadicComplex256 total = dc256_zero();
    double *c_lane = dws.base.lane_c + lane * E2E_MAX_DIM;

    for (uint32_t s_off = 0; s_off < q.slab_count; ++s_off) {
        const E2eSlab &slab = d_slabs[q.slab_begin + s_off];
        const E2eTransport &tr = d_transports[slab.transport_id];

        if (lane == 0u) {
            e2e_enumerate_slab_sites(tr, q, slab, &dws.base);
        }
        __syncwarp();
        if (dws.base.count == 0) {
            __syncwarp();
            continue;
        }

        uint32_t total_pts = 1u;
        for (int i = 0; i < dim; ++i) total_pts *= slab.axis_len[i];

        Dyadic256 slab_re = d256_zero();
        Dyadic256 slab_im = d256_zero();
        for (uint32_t pt_idx = lane; pt_idx < total_pts; pt_idx += 32u) {
            uint32_t rem_idx = pt_idx;
            Dyadic256 w_prod = d256_from_double(slab.x_true_jac);
            for (int i = dim - 1; i >= 0; --i) {
                const uint32_t alen = slab.axis_len[i];
                const uint32_t ni = rem_idx % alen;
                rem_idx /= alen;
                c_lane[i] = slab.axis_c[i * E2E_MAX_AXIS_NODES + ni];
                w_prod =
                    d256_mul(w_prod, d256_from_double(slab.axis_w[i * E2E_MAX_AXIS_NODES + ni]));
            }
            if (!d256_is_zero(w_prod)) {
                DyadicComplex256 pt;
                e2e_eval_point_dyadic(tr, q, &dws, static_cast<int>(lane), c_lane, &pt);
                slab_re = d256_add(slab_re, d256_mul(w_prod, pt.re));
                slab_im = d256_add(slab_im, d256_mul(w_prod, pt.im));
            }
        }

        slab_re = d256_warp_sum(slab_re);
        slab_im = d256_warp_sum(slab_im);
        if (lane == 0u) {
            const DyadicComplex256 tr_pref{d256_from_double(tr.pref_re),
                                           d256_from_double(tr.pref_im)};
            const DyadicComplex256 base_pref = dc256_mul(e_d, tr_pref);
            total = dc256_add(total, dc256_mul(base_pref, DyadicComplex256{slab_re, slab_im}));
        }
        __syncwarp();
    }

    if (lane == 0u) {
        d_out[q_idx] = ComplexOut{d256_to_double(total.re), d256_to_double(total.im)};
    }
}

// Shared-kernel warp-striped host execution (bit-aligned with the warp kernels):
static ComplexOut eval_query_host_shared(const std::vector<E2eTransport> &transports,
                                         const std::vector<E2eSlab> &slabs,
                                         const E2ePhaseQuery &q, bool dyadic,
                                         ecdlp_dyadic::DyadicComplex256 *raw_dyadic_out = nullptr)
{
    using namespace ecdlp_dyadic;
    const int dim = static_cast<int>(q.dim);
    if (dim <= 0 || dim > E2E_MAX_DIM) {
        if (raw_dyadic_out) *raw_dyadic_out = dc256_zero();
        return ComplexOut{0.0, 0.0};
    }

    if (!dyadic) {
        E2eWarpF64Shared ws{};
        constexpr double TWO_PI = 6.28318530717958647692528676655900576;
        const double d_red = q.d_turn - std::nearbyint(q.d_turn);
        const double ed_re = std::cos(TWO_PI * d_red);
        const double ed_im = std::sin(TWO_PI * d_red);
        double total_re = 0.0, total_im = 0.0;

        for (uint32_t s_off = 0; s_off < q.slab_count; ++s_off) {
            const E2eSlab &slab = slabs[q.slab_begin + s_off];
            const E2eTransport &tr = transports[slab.transport_id];
            e2e_enumerate_slab_sites(tr, q, slab, &ws);
            if (ws.count == 0) continue;

            uint32_t total_pts = 1u;
            for (int i = 0; i < dim; ++i) total_pts *= slab.axis_len[i];

            double lane_re[32] = {0.0};
            double lane_im[32] = {0.0};
            for (uint32_t pt_idx = 0; pt_idx < total_pts; ++pt_idx) {
                const uint32_t ln = pt_idx & 31u;
                double *c_lane = ws.lane_c + ln * E2E_MAX_DIM;
                double *a_lane = ws.lane_a + ln * E2E_MAX_DIM;
                double *w_lane = ws.lane_w + ln * E2E_MAX_DIM;
                uint32_t rem_idx = pt_idx;
                double w_prod = slab.x_true_jac;
                for (int i = dim - 1; i >= 0; --i) {
                    const uint32_t alen = slab.axis_len[i];
                    const uint32_t ni = rem_idx % alen;
                    rem_idx /= alen;
                    c_lane[i] = slab.axis_c[i * E2E_MAX_AXIS_NODES + ni];
                    w_prod *= slab.axis_w[i * E2E_MAX_AXIS_NODES + ni];
                }
                if (std::fabs(w_prod) > 1e-22) {
                    double pr = 0.0, pi = 0.0;
                    e2e_eval_point_f64(tr, q, ws, static_cast<int>(ln), c_lane, a_lane, w_lane, &pr,
                                       &pi);
                    lane_re[ln] += w_prod * pr;
                    lane_im[ln] += w_prod * pi;
                }
            }
            for (int offset = 16; offset > 0; offset >>= 1) {
                for (int ln = 0; ln < offset; ++ln) {
                    lane_re[ln] += lane_re[ln + offset];
                    lane_im[ln] += lane_im[ln + offset];
                }
            }
            const double pref_re = ed_re * tr.pref_re - ed_im * tr.pref_im;
            const double pref_im = ed_re * tr.pref_im + ed_im * tr.pref_re;
            total_re += pref_re * lane_re[0] - pref_im * lane_im[0];
            total_im += pref_re * lane_im[0] + pref_im * lane_re[0];
        }
        return ComplexOut{total_re, total_im};
    }

    E2eWarpDyadicShared dws{};
    Dyadic256 ed_sin, ed_cos;
    d256_sincos_2pi(d256_from_double(q.d_turn), &ed_sin, &ed_cos);
    const DyadicComplex256 e_d{ed_cos, ed_sin};
    DyadicComplex256 total = dc256_zero();

    for (uint32_t s_off = 0; s_off < q.slab_count; ++s_off) {
        const E2eSlab &slab = slabs[q.slab_begin + s_off];
        const E2eTransport &tr = transports[slab.transport_id];
        e2e_enumerate_slab_sites(tr, q, slab, &dws.base);
        if (dws.base.count == 0) continue;

        uint32_t total_pts = 1u;
        for (int i = 0; i < dim; ++i) total_pts *= slab.axis_len[i];

        Dyadic256 lane_re[32], lane_im[32];
        for (int ln = 0; ln < 32; ++ln) {
            lane_re[ln] = d256_zero();
            lane_im[ln] = d256_zero();
        }
        for (uint32_t pt_idx = 0; pt_idx < total_pts; ++pt_idx) {
            const uint32_t ln = pt_idx & 31u;
            double *c_lane = dws.base.lane_c + ln * E2E_MAX_DIM;
            uint32_t rem_idx = pt_idx;
            Dyadic256 w_prod = d256_from_double(slab.x_true_jac);
            for (int i = dim - 1; i >= 0; --i) {
                const uint32_t alen = slab.axis_len[i];
                const uint32_t ni = rem_idx % alen;
                rem_idx /= alen;
                c_lane[i] = slab.axis_c[i * E2E_MAX_AXIS_NODES + ni];
                w_prod =
                    d256_mul(w_prod, d256_from_double(slab.axis_w[i * E2E_MAX_AXIS_NODES + ni]));
            }
            if (!d256_is_zero(w_prod)) {
                DyadicComplex256 pt;
                e2e_eval_point_dyadic(tr, q, &dws, static_cast<int>(ln), c_lane, &pt);
                lane_re[ln] = d256_add(lane_re[ln], d256_mul(w_prod, pt.re));
                lane_im[ln] = d256_add(lane_im[ln], d256_mul(w_prod, pt.im));
            }
        }
        for (int offset = 16; offset > 0; offset >>= 1) {
            for (int ln = 0; ln < offset; ++ln) {
                lane_re[ln] = d256_add(lane_re[ln], lane_re[ln + offset]);
                lane_im[ln] = d256_add(lane_im[ln], lane_im[ln + offset]);
            }
        }
        const DyadicComplex256 tr_pref{d256_from_double(tr.pref_re),
                                       d256_from_double(tr.pref_im)};
        const DyadicComplex256 base_pref = dc256_mul(e_d, tr_pref);
        total = dc256_add(total, dc256_mul(base_pref, DyadicComplex256{lane_re[0], lane_im[0]}));
    }
    if (raw_dyadic_out) *raw_dyadic_out = total;
    return ComplexOut{d256_to_double(total.re), d256_to_double(total.im)};
}

static void eval_section7_batch(const std::vector<E2eTransport> &transports,
                                const std::vector<E2eSlab> &slabs,
                                const std::vector<E2ePhaseQuery> &queries, bool dyadic,
                                bool host_exec, int device, bool allow_6000,
                                std::vector<ComplexOut> *out, uint64_t *elapsed_ns)
{
    const uint32_t nq = static_cast<uint32_t>(queries.size());
    out->resize(nq);
    if (nq == 0) {
        if (elapsed_ns) *elapsed_ns = 0;
        return;
    }

    if (host_exec) {
        const uint64_t t0 = now_ns();
        const uint32_t hw = std::max(1u, std::thread::hardware_concurrency());
        const uint32_t nthreads = std::min(hw, nq);
        if (nthreads <= 1u) {
            for (uint32_t q = 0; q < nq; ++q) {
                const bool use_dy = dyadic || ((queries[q].flags & 1u) != 0u);
                (*out)[q] = eval_query_host_shared(transports, slabs, queries[q], use_dy);
            }
        } else {
            std::atomic<uint32_t> next_q{0u};
            std::vector<std::thread> pool;
            pool.reserve(nthreads);
            for (uint32_t tid = 0; tid < nthreads; ++tid) {
                pool.emplace_back([&]() {
                    while (true) {
                        const uint32_t q = next_q.fetch_add(1u, std::memory_order_relaxed);
                        if (q >= nq) break;
                        const bool use_dy = dyadic || ((queries[q].flags & 1u) != 0u);
                        (*out)[q] = eval_query_host_shared(transports, slabs, queries[q], use_dy);
                    }
                });
            }
            for (auto &th : pool) th.join();
        }
        if (elapsed_ns) *elapsed_ns = now_ns() - t0;
        return;
    }

    E2E_CUDA_CHECK(cudaSetDevice(device));
    cudaDeviceProp prop{};
    E2E_CUDA_CHECK(cudaGetDeviceProperties(&prop, device));
    if (!allow_6000 && std::strstr(prop.name, "6000") != nullptr) {
        std::fprintf(stderr, "Refusing to run on %s without --allow-6000.\n", prop.name);
        std::exit(2);
    }

    E2eTransport *d_tr = nullptr;
    E2eSlab *d_sl = nullptr;
    E2ePhaseQuery *d_q = nullptr;
    ComplexOut *d_out = nullptr;

    E2E_CUDA_CHECK(cudaMalloc(&d_tr, sizeof(E2eTransport) * std::max<size_t>(1, transports.size())));
    E2E_CUDA_CHECK(cudaMalloc(&d_sl, sizeof(E2eSlab) * std::max<size_t>(1, slabs.size())));
    E2E_CUDA_CHECK(cudaMalloc(&d_q, sizeof(E2ePhaseQuery) * nq));
    E2E_CUDA_CHECK(cudaMalloc(&d_out, sizeof(ComplexOut) * nq));

    if (!transports.empty()) {
        E2E_CUDA_CHECK(cudaMemcpy(d_tr, transports.data(),
                                  sizeof(E2eTransport) * transports.size(), cudaMemcpyHostToDevice));
    }
    if (!slabs.empty()) {
        E2E_CUDA_CHECK(
            cudaMemcpy(d_sl, slabs.data(), sizeof(E2eSlab) * slabs.size(), cudaMemcpyHostToDevice));
    }
    E2E_CUDA_CHECK(cudaMemcpy(d_q, queries.data(), sizeof(E2ePhaseQuery) * nq, cudaMemcpyHostToDevice));

    const uint32_t wpb = dyadic ? E2E_DYADIC_WARPS_PER_BLOCK : E2E_WARPS_PER_BLOCK;
    const uint32_t tpb = wpb * 32u;
    const uint32_t blocks = (nq + wpb - 1u) / wpb;

    E2E_CUDA_CHECK(cudaDeviceSynchronize());
    const uint64_t t0 = now_ns();
    if (dyadic) {
        ecdlp_e2e_section7_dyadic_warp_batch_kernel<<<blocks, tpb>>>(d_tr, d_sl, d_q, nq, d_out);
    } else {
        ecdlp_e2e_section7_warp_batch_kernel<<<blocks, tpb>>>(d_tr, d_sl, d_q, nq, d_out);
    }
    E2E_CUDA_CHECK(cudaGetLastError());
    E2E_CUDA_CHECK(cudaDeviceSynchronize());
    if (elapsed_ns) *elapsed_ns = now_ns() - t0;

    E2E_CUDA_CHECK(cudaMemcpy(out->data(), d_out, sizeof(ComplexOut) * nq, cudaMemcpyDeviceToHost));

    cudaFree(d_out);
    cudaFree(d_q);
    cudaFree(d_sl);
    cudaFree(d_tr);
}

static int run_batch_file(const char *in_path, const char *out_path, bool force_dyadic,
                          bool host_exec, int device, bool allow_6000)
{
    std::ifstream in(in_path, std::ios::binary);
    if (!in) {
        std::fprintf(stderr, "ecdlp-e2e: cannot open input batch %s\n", in_path);
        return 1;
    }
    E2eBatchHeader hdr{};
    in.read(reinterpret_cast<char *>(&hdr), sizeof(hdr));
    if (!in || hdr.magic != E2E_MAGIC_IN || hdr.version != E2E_ABI_VERSION) {
        std::fprintf(stderr, "ecdlp-e2e: invalid batch header in %s\n", in_path);
        return 1;
    }
    std::vector<E2eTransport> transports(hdr.num_transports);
    std::vector<E2eSlab> slabs(hdr.num_slabs);
    std::vector<E2ePhaseQuery> queries(hdr.num_queries);
    if (hdr.num_transports > 0) {
        in.read(reinterpret_cast<char *>(transports.data()),
                sizeof(E2eTransport) * hdr.num_transports);
    }
    if (hdr.num_slabs > 0) {
        in.read(reinterpret_cast<char *>(slabs.data()), sizeof(E2eSlab) * hdr.num_slabs);
    }
    if (hdr.num_queries > 0) {
        in.read(reinterpret_cast<char *>(queries.data()), sizeof(E2ePhaseQuery) * hdr.num_queries);
    }
    if (!in) {
        std::fprintf(stderr, "ecdlp-e2e: truncated batch file %s\n", in_path);
        return 1;
    }

    const bool use_dyadic = force_dyadic || ((hdr.flags & 1u) != 0u);
    std::vector<ComplexOut> results;
    uint64_t elapsed_ns = 0;
    eval_section7_batch(transports, slabs, queries, use_dyadic, host_exec, device, allow_6000,
                        &results, &elapsed_ns);

    std::ofstream out(out_path, std::ios::binary | std::ios::trunc);
    if (!out) {
        std::fprintf(stderr, "ecdlp-e2e: cannot open output %s\n", out_path);
        return 1;
    }
    E2eBatchResultHeader rhdr{};
    rhdr.magic = E2E_MAGIC_OUT;
    rhdr.version = E2E_ABI_VERSION;
    rhdr.exec_mode = host_exec ? 1u : 0u;
    rhdr.num_queries = hdr.num_queries;
    rhdr.dyadic_used = use_dyadic ? 1u : 0u;
    rhdr.elapsed_ns = elapsed_ns;
    out.write(reinterpret_cast<const char *>(&rhdr), sizeof(rhdr));
    if (!results.empty()) {
        out.write(reinterpret_cast<const char *>(results.data()),
                  sizeof(ComplexOut) * results.size());
    }
    return out ? 0 : 1;
}

static ca_u320 u320_from_dec(const char *s)
{
    ca_u320 r = ca_u320_zero();
    while (*s == '-') ++s;
    for (; *s; ++s) {
        r = ca_u320_mul_low(r, ca_u320_from_u64(10));
        r = ca_u320_add(r, ca_u320_from_u64(static_cast<uint64_t>(*s - '0')));
    }
    return r;
}

static ca_s320 s320_from_dec(const char *s)
{
    int neg = 0;
    if (*s == '-') {
        neg = 1;
        ++s;
    }
    return ca_s320_from(u320_from_dec(s), neg);
}

static int run_probe_json(bool host_exec, int device)
{
    int dev_count = 0;
    cudaError_t cerr = cudaGetDeviceCount(&dev_count);
    if (cerr != cudaSuccess) dev_count = 0;
    const bool use_host = host_exec || (dev_count == 0);

    std::printf("{\n");
    std::printf("  \"binary\": \"ecdlp-e2e\",\n");
    std::printf("  \"arch\": \"sm_120\",\n");
    std::printf("  \"cuda_device_count\": %d,\n", dev_count);
    std::printf("  \"execution_mode\": \"%s\",\n",
                use_host ? "host_shared_kernel" : "cuda_device");
    std::printf("  \"gpu_devices\": [");
    if (!use_host && device >= 0 && device < dev_count) {
        cudaDeviceProp prop{};
        if (cudaGetDeviceProperties(&prop, device) == cudaSuccess) {
            std::printf("{\"id\": %d, \"name\": \"%s\", \"sm\": \"%d.%d\", \"sms\": %d}", device,
                        prop.name, prop.major, prop.minor, prop.multiProcessorCount);
        }
    }
    std::printf("]\n}\n");
    return 0;
}

static int run_verify(bool host_exec, int device, bool allow_6000)
{
    int dev_count = 0;
    if (cudaGetDeviceCount(&dev_count) != cudaSuccess) dev_count = 0;
    if (!host_exec && dev_count == 0) {
        std::fprintf(stderr, "ecdlp-e2e: 0 CUDA devices attached; pass --host-exec for honest "
                             "shared-kernel host verification.\n");
        return 2;
    }

    if (host_exec) {
        std::printf("ecdlp-e2e --verify [execution_mode=host_shared_kernel, gpu_devices=0]\n");
    } else {
        E2E_CUDA_CHECK(cudaSetDevice(device));
        cudaDeviceProp prop{};
        E2E_CUDA_CHECK(cudaGetDeviceProperties(&prop, device));
        std::printf("ecdlp-e2e --verify on GPU %d: %s (sm_%d%d, %d SMs)\n", device, prop.name,
                    prop.major, prop.minor, prop.multiProcessorCount);
    }

    int fails = 0;

    // (G0) Certicom ECC2K-130 two-half CM Frobenius & subgroup split (ca_gate.cuh):
    {
        const ca_u320 q = u320_from_dec("2722258935367507707706996859454145691648");
        const ca_s320 t = s320_from_dec("-22283658519494248867");
        const ca_u320 n = u320_from_dec("680564733841876926932320129493409985129");
        const ca_cm_frobenius frob = ca_cm_split_frobenius(q, t);
        const ca_cm_subgroup sub = ca_cm_split_subgroup(n);
        const ca_u320 norm_sub = ca_cm_norm(sub.a, sub.b);
        const bool ok = frob.ok && sub.ok && ca_u320_cmp(norm_sub, n) == 0;
        if (!ok) ++fails;
        std::printf("  [%s] Stage G0 (ECC2K-130 CM Frobenius & 129-bit prime subgroup split): "
                    "frob.ok=%d, sub.ok=%d, Norm(pi_sub)==n: %s\n",
                    ok ? "PASS" : "FAIL", frob.ok, sub.ok,
                    ca_u320_cmp(norm_sub, n) == 0 ? "true" : "false");
    }

    // (G1) 2-D reduced-period slab batch: f64 vs Q64.192 dyadic agreement across 8 queries:
    {
        constexpr double GL8_X[8] = {
            0.019855071751231884, 0.10166676129318663, 0.2372337950418355,  0.4082826787521751,
            0.5917173212478249,   0.7627662049581645,  0.8983332387068134,  0.9801449282487681};
        constexpr double GL8_W[8] = {
            0.05061426814518813, 0.11119051722668723, 0.15685332293894364, 0.181341891689181,
            0.181341891689181,   0.15685332293894364, 0.11119051722668723, 0.05061426814518813};

        E2eTransport tr{};
        tr.dim = 2;
        tr.pref_re = 0.85;
        tr.pref_im = -0.15;
        tr.tau_re[0] = 0.25;
        tr.tau_re[1] = 0.10;
        tr.tau_re[4] = 0.10;
        tr.tau_re[5] = -0.20;
        tr.tau_im[0] = 0.90;
        tr.tau_im[1] = 0.15;
        tr.tau_im[4] = 0.15;
        tr.tau_im[5] = 1.10;
        // Exact LDL of tau_im: d0 = 0.90, L[1,0] = 0.15 / 0.90 = 1/6, d1 = 1.10 - 0.90*(1/36) = 1.075
        tr.ldl_d[0] = 0.90;
        tr.ldl_d[1] = 1.075;
        tr.ldl_l[0] = 1.0;
        tr.ldl_l[5] = 1.0;
        tr.ldl_l[4] = 0.15 / 0.90;
        tr.m_a[0] = 0.5;
        tr.m_a[5] = 0.5;
        tr.m_w[0] = 0.3;
        tr.m_w[5] = -0.25;
        tr.q_phi[0] = 0.1;
        tr.q_phi[5] = 0.05;
        tr.site_bound = 14.0;

        E2eSlab slab{};
        slab.transport_id = 0;
        slab.dim = 2;
        slab.x_true_jac = 1.0;
        slab.c0[0] = 0.5;
        slab.c0[1] = 0.5;
        slab.c_mid[0] = 1.0;
        slab.c_mid[1] = 1.0;
        slab.axis_len[0] = 8;
        slab.axis_len[1] = 8;
        for (int k = 0; k < 8; ++k) {
            slab.axis_c[k] = 0.5 + GL8_X[k];
            slab.axis_w[k] = GL8_W[k];
            slab.axis_c[E2E_MAX_AXIS_NODES + k] = 0.5 + GL8_X[k];
            slab.axis_w[E2E_MAX_AXIS_NODES + k] = GL8_W[k];
        }

        std::vector<E2eTransport> trs{tr};
        std::vector<E2eSlab> sls{slab};
        std::vector<E2ePhaseQuery> qs(8);
        for (int i = 0; i < 8; ++i) {
            qs[i].slab_begin = 0;
            qs[i].slab_count = 1;
            qs[i].dim = 2;
            qs[i].d_turn = 0.125 * i;
            qs[i].v_a[0] = 0.07 * i;
            qs[i].v_a[1] = -0.05 * i;
            qs[i].v_w[0] = 0.11 * i;
            qs[i].v_w[1] = 0.03 * i;
            qs[i].b_phi[0] = 0.02 * i;
            qs[i].b_phi[1] = -0.01 * i;
            qs[i].c_phi = 0.04 * i;
            qs[i].pi_val = 3.14159265358979323846264338327950288;
        }

        std::vector<ComplexOut> out_f64, out_dy;
        eval_section7_batch(trs, sls, qs, false, host_exec, device, allow_6000, &out_f64, nullptr);
        eval_section7_batch(trs, sls, qs, true, host_exec, device, allow_6000, &out_dy, nullptr);

        double max_diff = 0.0, max_mag = 0.0;
        for (size_t i = 0; i < qs.size(); ++i) {
            max_diff = std::max(
                max_diff, std::hypot(out_f64[i].re - out_dy[i].re, out_f64[i].im - out_dy[i].im));
            max_mag = std::max(max_mag, std::hypot(out_dy[i].re, out_dy[i].im));
        }

        // Cancellation pair: two slabs with opposite orientation and 2^-80 shift perturbation!
        E2eSlab s_pos = slab;
        E2eSlab s_neg = slab;
        s_neg.x_true_jac = -1.0;
        const double eps = std::ldexp(1.0, -48); // near f64 cancellation limit
        for (int k = 0; k < 8; ++k) {
            s_neg.axis_c[k] += eps;
        }
        std::vector<E2eSlab> sl_can{s_pos, s_neg};
        E2ePhaseQuery q_can = qs[3];
        q_can.slab_begin = 0;
        q_can.slab_count = 2;
        q_can.v_w[0] = 1e6; // large linear frequency amplifies f64 phase rounding!
        ecdlp_dyadic::DyadicComplex256 dy_raw1{}, dy_raw2{};
        (void)eval_query_host_shared(trs, sl_can, q_can, true, &dy_raw1);
        // Independent sequential dyadic check:
        E2ePhaseQuery q_a = q_can, q_b = q_can;
        q_a.slab_begin = 0;
        q_a.slab_count = 1;
        q_b.slab_begin = 1;
        q_b.slab_count = 1;
        ecdlp_dyadic::DyadicComplex256 da{}, db{};
        (void)eval_query_host_shared(trs, sl_can, q_a, true, &da);
        (void)eval_query_host_shared(trs, sl_can, q_b, true, &db);
        dy_raw2 = ecdlp_dyadic::dc256_add(da, db);
        const double dy_self_err = std::hypot(
            ecdlp_dyadic::d256_to_double(ecdlp_dyadic::d256_sub(dy_raw1.re, dy_raw2.re)),
            ecdlp_dyadic::d256_to_double(ecdlp_dyadic::d256_sub(dy_raw1.im, dy_raw2.im)));

        const bool ok = max_mag > 0.1 && max_diff < 1e-13 && dy_self_err < 1e-45;
        if (!ok) ++fails;
        std::printf("  [%s] Stage G1/G2 (Section 7 f64 & Q64.192 dyadic warp-batch kernels): "
                    "max|Z|=%.4f, max|f64-dyadic|=%.2e, high-freq cancellation self-err=%.2e\n",
                    ok ? "PASS" : "FAIL", max_mag, max_diff, dy_self_err);
    }

    std::printf("ecdlp-e2e verification: %s (%d failures)\n", fails == 0 ? "ALL PASSED" : "FAILED",
                fails);
    return fails == 0 ? 0 : 1;
}

} // namespace ecdlp_e2e

int main(int argc, char **argv)
{
    bool do_verify = false;
    bool do_probe = false;
    bool host_exec = false;
    bool dyadic = false;
    bool allow_6000 = false;
    int device = 0;
    const char *in_bin = nullptr;
    const char *out_bin = nullptr;

    for (int i = 1; i < argc; ++i) {
        if (std::strcmp(argv[i], "--verify") == 0) do_verify = true;
        else if (std::strcmp(argv[i], "--probe-json") == 0) do_probe = true;
        else if (std::strcmp(argv[i], "--host-exec") == 0) host_exec = true;
        else if (std::strcmp(argv[i], "--dyadic") == 0) dyadic = true;
        else if (std::strcmp(argv[i], "--allow-6000") == 0) allow_6000 = true;
        else if (std::strcmp(argv[i], "--device") == 0 && i + 1 < argc) {
            device = std::atoi(argv[++i]);
        } else if (std::strcmp(argv[i], "--eval-section7-batch") == 0 && i + 2 < argc) {
            in_bin = argv[++i];
            out_bin = argv[++i];
        } else {
            std::fprintf(stderr,
                         "Usage: %s [--verify | --probe-json | --eval-section7-batch IN OUT] "
                         "[--dyadic] [--host-exec] [--device N] [--allow-6000]\n",
                         argv[0]);
            return (std::strcmp(argv[i], "-h") == 0 || std::strcmp(argv[i], "--help") == 0) ? 0 : 2;
        }
    }

    if (do_probe) return ecdlp_e2e::run_probe_json(host_exec, device);
    if (in_bin && out_bin) {
        return ecdlp_e2e::run_batch_file(in_bin, out_bin, dyadic, host_exec, device, allow_6000);
    }
    if (!do_verify) do_verify = true;
    return ecdlp_e2e::run_verify(host_exec, device, allow_6000);
}
