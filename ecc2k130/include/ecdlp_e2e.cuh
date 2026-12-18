// ecdlp_e2e.cuh - Unified GPU / shared-kernel Section 7 reduced-period slab +
// Gauss-Legendre + lattice-Gaussian batch evaluator for Zhang's L[1/2] ECDLP
// pipeline (2612.02490v1), in both IEEE-754 f64 and 256-bit Q64.192 dyadic
// fixed-point complex arithmetic.
//
// Shared ABI between the Rust end-to-end driver
// (`suite/src/cryptanalysis/ecc2k130_l12_gpu_e2e.rs`) and the CUDA binary
// `ecc2k130/build/ecdlp/ecdlp-e2e`.
//
// Every array scratch buffer lives in caller-supplied storage (`__shared__`
// memory on the device, stack/struct on the host), guaranteeing 0 bytes stack
// frame and 0 bytes register spill on sm_120.

#pragma once

#include <cmath>
#include <cstdint>

#include "ecdlp_dyadic256.cuh"

namespace ecdlp_e2e
{

#if defined(__CUDACC__) || defined(__CUDA_ARCH__)
#    define E2E_HD __host__ __device__ __forceinline__
#else
#    define E2E_HD inline
#endif

constexpr uint64_t E2E_MAGIC_IN = 0x313753324532455AULL;  // "ZE2E2S71"
constexpr uint64_t E2E_MAGIC_OUT = 0x314F53324532455AULL; // "ZE2E2SO1"
constexpr uint32_t E2E_ABI_VERSION = 1u;

constexpr int E2E_MAX_DIM = 4;         // Section 7 reduced period rank r <= 4
constexpr int E2E_MAX_MAT = 16;        // E2E_MAX_DIM * E2E_MAX_DIM
constexpr int E2E_MAX_AXIS_NODES = 64; // <= 8 sub-intervals * 8 GL8 nodes per axis
constexpr int E2E_MAX_SLAB_SITES = 48; // retained LDL ellipsoid sites per unit/fine slab
constexpr uint32_t E2E_WARPS_PER_BLOCK = 4u;
constexpr uint32_t E2E_DYADIC_WARPS_PER_BLOCK = 2u;

E2E_HD void e2e_sincos_2pi_reduced(double turns_red, double *s, double *c)
{
#ifdef __CUDA_ARCH__
    sincospi(2.0 * turns_red, s, c);
#else
    constexpr double TWO_PI = 6.28318530717958647692528676655900576;
    const double rad = TWO_PI * turns_red;
    *s = std::sin(rad);
    *c = std::cos(rad);
#endif
}

struct E2eBatchHeader {
    uint64_t magic;
    uint32_t version;
    uint32_t flags; // bit 0: use Q64.192 dyadic kernel
    uint32_t num_transports;
    uint32_t num_slabs;
    uint32_t num_queries;
    uint32_t reserved;
};

struct E2eBatchResultHeader {
    uint64_t magic;
    uint32_t version;
    uint32_t exec_mode; // 0 = cuda_device, 1 = host_shared_kernel
    uint32_t num_queries;
    uint32_t dyadic_used;
    uint64_t elapsed_ns;
};

struct E2eTransport {
    uint32_t dim;
    uint32_t pad0;
    double pref_re;
    double pref_im;
    double tau_re[E2E_MAX_MAT];
    double tau_im[E2E_MAX_MAT];
    double ldl_l[E2E_MAX_MAT];
    double ldl_d[E2E_MAX_DIM];
    double m_a[E2E_MAX_MAT];
    double m_w[E2E_MAX_MAT];
    double q_phi[E2E_MAX_MAT];
    double site_bound;
    double pad1;
};

struct E2eSlab {
    uint32_t transport_id;
    uint32_t dim;
    double x_true_jac;
    double c0[E2E_MAX_DIM];
    double c_mid[E2E_MAX_DIM];
    uint32_t axis_len[E2E_MAX_DIM];
    double axis_c[E2E_MAX_DIM * E2E_MAX_AXIS_NODES];
    double axis_w[E2E_MAX_DIM * E2E_MAX_AXIS_NODES];
};

struct E2ePhaseQuery {
    uint32_t slab_begin;
    uint32_t slab_count;
    uint32_t dim;
    uint32_t flags;
    double d_turn;
    double v_a[E2E_MAX_DIM];
    double v_w[E2E_MAX_DIM];
    double b_phi[E2E_MAX_DIM];
    double c_phi;
    double pi_val;
};

// Caller-supplied shared/host workspace for one warp (0 thread-local arrays):
struct E2eWarpF64Shared {
    int count;
    int32_t coords[E2E_MAX_SLAB_SITES * E2E_MAX_DIM];
    double ang0_raw[E2E_MAX_SLAB_SITES];
    double ang0_red[E2E_MAX_SLAB_SITES];
    int32_t odom_y[E2E_MAX_DIM];
    int32_t odom_hi[E2E_MAX_DIM];
    double odom_rem[E2E_MAX_DIM];
    double odom_ceff[E2E_MAX_DIM];
    double a_mid[E2E_MAX_DIM];
    double w_mid[E2E_MAX_DIM];
    double a_0[E2E_MAX_DIM];
    double w_0[E2E_MAX_DIM];
    // Per-lane point buffers (32 lanes x 4 doubles = 1 KB):
    double lane_c[32 * E2E_MAX_DIM];
    double lane_a[32 * E2E_MAX_DIM];
    double lane_w[32 * E2E_MAX_DIM];
};

struct E2eWarpDyadicShared {
    E2eWarpF64Shared base;
    ecdlp_dyadic::Dyadic256 lane_cd[32 * E2E_MAX_DIM];
    ecdlp_dyadic::Dyadic256 lane_ad[32 * E2E_MAX_DIM];
    ecdlp_dyadic::Dyadic256 lane_wd[32 * E2E_MAX_DIM];
};

E2E_HD double e2e_state_at_f64(const E2eTransport &tr, const E2ePhaseQuery &q, const double *c,
                               double *a_out, double *w_out)
{
    const int n = static_cast<int>(tr.dim);
    double phi = q.c_phi;
    for (int i = 0; i < n; ++i) {
        double sa = q.v_a[i];
        double sw = q.v_w[i];
        double qc = 0.0;
        const int row = i * E2E_MAX_DIM;
        for (int j = 0; j < n; ++j) {
            const double cj = c[j];
            sa += tr.m_a[row + j] * cj;
            sw += tr.m_w[row + j] * cj;
            qc += tr.q_phi[row + j] * cj;
        }
        a_out[i] = sa;
        w_out[i] = sw;
        phi += c[i] * (qc + q.b_phi[i]);
    }
    return phi;
}

E2E_HD void e2e_site_ell_angle_f64(const E2eTransport &tr, const double *a, const double *w,
                                   double phi, const int32_t *y, double *out_ell,
                                   double *out_ang)
{
    const int n = static_cast<int>(tr.dim);
    double ell = 0.0;
    double ang = phi;
    for (int i = 0; i < n; ++i) {
        const double yi = static_cast<double>(y[i]);
        const double di = yi - a[i];
        ang += di * w[i];
        const int row = i * E2E_MAX_DIM;
        double tr_row = 0.0;
        double ti_row = 0.0;
        for (int j = 0; j < n; ++j) {
            const double dj = static_cast<double>(y[j]) - a[j];
            tr_row += tr.tau_re[row + j] * dj;
            ti_row += tr.tau_im[row + j] * dj;
        }
        ell += di * ti_row;
        ang += 0.5 * di * tr_row;
    }
    *out_ell = ell;
    *out_ang = ang;
}

E2E_HD void e2e_enumerate_slab_sites(const E2eTransport &tr, const E2ePhaseQuery &q,
                                     const E2eSlab &slab, E2eWarpF64Shared *ws)
{
    const int n = static_cast<int>(tr.dim);
    ws->count = 0;
    if (n <= 0 || n > E2E_MAX_DIM) return;
    const double bound = tr.site_bound + 1e-11;

    (void)e2e_state_at_f64(tr, q, slab.c_mid, ws->a_mid, ws->w_mid);
    const double phi_0 = e2e_state_at_f64(tr, q, slab.c0, ws->a_0, ws->w_0);

    int32_t *y = ws->odom_y;
    int32_t *hi = ws->odom_hi;
    double *rem = ws->odom_rem;
    double *ceff = ws->odom_ceff;

    int k = n - 1;
    rem[k] = bound;
    ceff[k] = ws->a_mid[k];
    const double rad_top = std::sqrt(rem[k] / tr.ldl_d[k]);
    y[k] = static_cast<int32_t>(std::floor(ceff[k] - rad_top)) - 1;
    hi[k] = static_cast<int32_t>(std::ceil(ceff[k] + rad_top)) + 1;

    while (k < n) {
        if (y[k] > hi[k]) {
            ++k;
            if (k < n) ++y[k];
            continue;
        }
        const double yv = static_cast<double>(y[k]) - ceff[k];
        const double used = tr.ldl_d[k] * yv * yv;
        if (used > rem[k]) {
            ++y[k];
            continue;
        }
        if (k == 0) {
            double ell_chk = 0.0;
            for (int i = 0; i < n; ++i) {
                const double di = static_cast<double>(y[i]) - ws->a_mid[i];
                for (int j = 0; j < n; ++j) {
                    ell_chk += di * tr.tau_im[i * E2E_MAX_DIM + j] *
                               (static_cast<double>(y[j]) - ws->a_mid[j]);
                }
            }
            if (ell_chk <= bound && ws->count < E2E_MAX_SLAB_SITES) {
                const int idx = ws->count++;
                for (int i = 0; i < n; ++i) {
                    ws->coords[idx * E2E_MAX_DIM + i] = y[i];
                }
                double ell0 = 0.0, ang0 = 0.0;
                e2e_site_ell_angle_f64(tr, ws->a_0, ws->w_0, phi_0, y, &ell0, &ang0);
                ws->ang0_raw[idx] = ang0;
                ws->ang0_red[idx] = ang0 - std::nearbyint(ang0);
            }
            ++y[0];
            continue;
        }
        const int kn = k - 1;
        double partial = 0.0;
        for (int i = kn + 1; i < n; ++i) {
            double u = static_cast<double>(y[i]) - ws->a_mid[i];
            for (int j = i + 1; j < n; ++j) {
                u += (static_cast<double>(y[j]) - ws->a_mid[j]) * tr.ldl_l[j * E2E_MAX_DIM + i];
            }
            partial += tr.ldl_d[i] * u * u;
        }
        if (partial > bound) {
            ++y[k];
            continue;
        }
        double c_next = ws->a_mid[kn];
        for (int j = kn + 1; j < n; ++j) {
            c_next += (static_cast<double>(y[j]) - ws->a_mid[j]) * tr.ldl_l[j * E2E_MAX_DIM + kn];
        }
        ceff[kn] = c_next;
        rem[kn] = bound - partial;
        const double rad = std::sqrt((rem[kn] > 0.0 ? rem[kn] : 0.0) / tr.ldl_d[kn]);
        y[kn] = static_cast<int32_t>(std::floor(c_next - rad)) - 1;
        hi[kn] = static_cast<int32_t>(std::ceil(c_next + rad)) + 1;
        k = kn;
    }
}

E2E_HD void e2e_eval_point_f64(const E2eTransport &tr, const E2ePhaseQuery &q,
                               const E2eWarpF64Shared &ws, int lane, const double *c_lane,
                               double *a_lane, double *w_lane, double *out_re, double *out_im)
{
    (void)lane;
    const double phi_x = e2e_state_at_f64(tr, q, c_lane, a_lane, w_lane);
    const double pi_v = q.pi_val;
    constexpr double INV_PI = 0.318309886183790671537767526745028724;
    const double pi_ratio = pi_v * INV_PI;
    double sr = 0.0, si = 0.0;
    for (int idx = 0; idx < ws.count; ++idx) {
        double ell_x = 0.0, ang_x = 0.0;
        e2e_site_ell_angle_f64(tr, a_lane, w_lane, phi_x, ws.coords + idx * E2E_MAX_DIM, &ell_x,
                               &ang_x);
        if (pi_v * ell_x <= 38.0) {
            const double mag = std::exp(-pi_v * ell_x);
            const double d_ang = (ang_x - ws.ang0_raw[idx]) * pi_ratio;
            double turns_red = ws.ang0_red[idx] + d_ang;
            turns_red -= std::nearbyint(turns_red);
            double s_term = 0.0, c_term = 0.0;
            e2e_sincos_2pi_reduced(turns_red, &s_term, &c_term);
            sr += mag * c_term;
            si += mag * s_term;
        }
    }
    *out_re = sr;
    *out_im = si;
}

E2E_HD void e2e_eval_point_dyadic(const E2eTransport &tr, const E2ePhaseQuery &q,
                                  E2eWarpDyadicShared *dws, int lane, const double *c_lane,
                                  ecdlp_dyadic::DyadicComplex256 *pt_out)
{
    using namespace ecdlp_dyadic;
    const int n = static_cast<int>(tr.dim);
    Dyadic256 *cd = dws->lane_cd + lane * E2E_MAX_DIM;
    Dyadic256 *a_d = dws->lane_ad + lane * E2E_MAX_DIM;
    Dyadic256 *w_d = dws->lane_wd + lane * E2E_MAX_DIM;

    for (int i = 0; i < n; ++i) cd[i] = d256_from_double(c_lane[i]);

    Dyadic256 phi_d = d256_from_double(q.c_phi);
    for (int i = 0; i < n; ++i) {
        Dyadic256 sa = d256_from_double(q.v_a[i]);
        Dyadic256 sw = d256_from_double(q.v_w[i]);
        Dyadic256 qc = d256_zero();
        const int row = i * E2E_MAX_DIM;
        for (int j = 0; j < n; ++j) {
            sa = d256_add(sa, d256_mul(d256_from_double(tr.m_a[row + j]), cd[j]));
            sw = d256_add(sw, d256_mul(d256_from_double(tr.m_w[row + j]), cd[j]));
            qc = d256_add(qc, d256_mul(d256_from_double(tr.q_phi[row + j]), cd[j]));
        }
        a_d[i] = sa;
        w_d[i] = sw;
        phi_d = d256_add(phi_d, d256_mul(cd[i], d256_add(qc, d256_from_double(q.b_phi[i]))));
    }

    const Dyadic256 half{0ULL, 0ULL, 1ULL << 63, 0ULL};
    const Dyadic256 pi_ratio =
        d256_from_double(q.pi_val / 3.14159265358979323846264338327950288);
    DyadicComplex256 sum = dc256_zero();

    for (int idx = 0; idx < dws->base.count; ++idx) {
        const int32_t *y = dws->base.coords + idx * E2E_MAX_DIM;
        Dyadic256 ell_d = d256_zero();
        Dyadic256 ang_d = phi_d;
        for (int i = 0; i < n; ++i) {
            const Dyadic256 yi = d256_from_i64(int64_t(y[i]));
            const Dyadic256 di = d256_sub(yi, a_d[i]);
            ang_d = d256_add(ang_d, d256_mul(w_d[i], di));
            const int row = i * E2E_MAX_DIM;
            Dyadic256 tr_row = d256_zero(), ti_row = d256_zero();
            for (int j = 0; j < n; ++j) {
                const Dyadic256 dj = d256_sub(d256_from_i64(int64_t(y[j])), a_d[j]);
                tr_row = d256_add(tr_row, d256_mul(d256_from_double(tr.tau_re[row + j]), dj));
                ti_row = d256_add(ti_row, d256_mul(d256_from_double(tr.tau_im[row + j]), dj));
            }
            ell_d = d256_add(ell_d, d256_mul(di, ti_row));
            ang_d = d256_add(ang_d, d256_mul(half, d256_mul(di, tr_row)));
        }
        const Dyadic256 dec = d256_mul(ell_d, pi_ratio);
        const Dyadic256 turns = d256_mul(ang_d, pi_ratio);
        sum = dc256_add(sum, dc256_polar_exp(dec, turns));
    }
    *pt_out = sum;
}

} // namespace ecdlp_e2e
