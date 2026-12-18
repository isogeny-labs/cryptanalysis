// ecdlp_gauss131.cu - CUDA batched partial-Poisson middle-band lattice-Gaussian
// evaluator (`middle-lattice.md` eq. (6)) with a self-checking --verify and a --bench.
//
// Maps 1 warp (32 lanes) per (shift c_b, phase xi_b) query:
//   1. Cooperative 1-pass O(D) projection of c_b, xi_b into Q^T via __shfl_sync.
//   2. Iterative stackless ellipsoid odometer on dual prefix L_0 = R_00^{-T}
//      (h_i < 1/(2R)) and sparse suffix R_22 (h_i > 2R) — typically 1 node each.
//   3. Warp-striped traversal of the collapsed m-dimensional middle sublattice
//      Lambda_1 (m = l - k << D) using sincospi + 5-step __shfl_down_sync
//      double-precision complex reduction.
//
// Numerical contract
// ------------------
//  * Indices are 32-bit. A query whose shift needs |n| >= 2^31 - 2 in any enumerated
//    coordinate is REFUSED: the kernel writes NaN for that query and the host reference
//    returns NaN with EvalStats::index_overflow set. No lattice point is ever silently
//    dropped.
//  * Host and device are not bitwise equal: nvcc contracts a*b + c into an FMA on the
//    device and the warp stripes the accumulation. On well-conditioned inputs the
//    difference is rounding-level (measured <= 1.3e-14 of the summed term mass).
//  * Conditioning: every enumerated coordinate is y = c_q + R n, a sum of O(|c_q|) terms
//    whose absolute rounding error is ~|c_q| 2^-53, and that error enters the phase
//    multiplied by xi_q. Large shifts combined with large phases destroy the phase in
//    double precision (see the [INFO] "legacy" block of --verify for a measured example).

#include <cuda_runtime.h>

#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>

#include "ecdlp_gauss131.cuh"

namespace ecdlp_gauss131 {

#define G131_CUDA_CHECK(call)                                                                     \
    do {                                                                                          \
        cudaError_t err__ = (call);                                                               \
        if (err__ != cudaSuccess) {                                                               \
            std::fprintf(stderr, "CUDA error at %s:%d: %s\n", __FILE__, __LINE__,                 \
                         cudaGetErrorString(err__));                                              \
            std::exit(1);                                                                         \
        }                                                                                         \
    } while (0)

static double now_sec()
{
    using clock = std::chrono::steady_clock;
    return std::chrono::duration<double>(clock::now().time_since_epoch()).count();
}

// Largest index magnitude the 32-bit iterators accept: a candidate range [lo, hi] must lie
// strictly inside (-G131_IDX_LIM, G131_IDX_LIM) or the enumeration is refused.
constexpr double G131_IDX_LIM = 2147483646.0; // 2^31 - 2

G131_HD bool g131_idx_range_fits(double lo, double hi)
{
    return (lo > -G131_IDX_LIM) && (hi < G131_IDX_LIM);
}

G131_HD Complex64 c64_nan()
{
    return Complex64{nan(""), nan("")};
}

G131_HD double c64_dist(Complex64 a, Complex64 b)
{
    return hypot(a.re - b.re, a.im - b.im);
}

// ---- Stackless iterative upper-triangular ellipsoid stepper (host & device) -
// Enumerates n[0..len-1] (from len-1 down to 0) such that ||shift + U * n||^2 <= r_sq,
// where U is submatrix r_gs[(off + i) * MAX_DIM + (off + j)].
struct UpperEllipsoidIter {
    int len;
    int off;
    double r_sq;
    int n[MAX_DIM];
    int hi[MAX_DIM];
    double y[MAX_DIM];
    double rem[MAX_DIM + 1];
    int depth;  // 0 .. len (depth == len means full valid point ready)
    bool done;
    bool ovf;   // some coordinate range does not fit in 32-bit indices (enumeration aborted)

    G131_HD void init(int len_in, int off_in, const double *r_gs, const double *shift,
                      double r_sq_in)
    {
        len = len_in;
        off = off_in;
        r_sq = r_sq_in;
        done = false;
        ovf = false;
        if (len == 0) {
            depth = 0;
            return;
        }
        rem[0] = r_sq;
        depth = 0;
        descend_from(0, r_gs, shift);
    }

    G131_HD void descend_from(int start_d, const double *r_gs, const double *shift)
    {
        int d = start_d;
        while (true) {
            if (d == len) {
                depth = len;
                return;
            }
            const int i = len - 1 - d;
            double partial = shift[i];
            const double *row_ptr = r_gs + (off + i) * MAX_DIM + off;
            for (int j = i + 1; j < len; ++j) {
                partial += row_ptr[j] * double(n[j]);
            }
            const double diag = row_ptr[i];
            const double rad = sqrt(rem[d] > 0.0 ? rem[d] : 0.0) / diag;
            const double center = -partial / diag;
            const double lo_d = center - rad - 1e-9;
            const double hi_d = center + rad + 1e-9;
            if (!g131_idx_range_fits(lo_d, hi_d)) {
                ovf = true;
                done = true;
                return;
            }
            const int lo_i = int(ceil(lo_d));
            const int hi_i = int(floor(hi_d));
            if (lo_i <= hi_i) {
                n[i] = lo_i;
                hi[i] = hi_i;
                const double yi = partial + diag * double(lo_i);
                y[i] = yi;
                const double next_rem = rem[d] - yi * yi;
                if (next_rem >= -1e-11) {
                    rem[d + 1] = next_rem > 0.0 ? next_rem : 0.0;
                    ++d;
                    continue;
                }
            } else {
                n[i] = hi_i;
                hi[i] = hi_i;
            }
            // Advance at level d or backtrack.
            if (!advance_or_backtrack(&d, r_gs, shift)) {
                done = true;
                return;
            }
        }
    }

    G131_HD bool advance_or_backtrack(int *d_io, const double *r_gs, const double *shift)
    {
        int d = *d_io;
        while (d >= 0) {
            const int i = len - 1 - d;
            while (n[i] < hi[i]) {
                n[i] += 1;
                double partial = shift[i];
                const double *row_ptr = r_gs + (off + i) * MAX_DIM + off;
                for (int j = i + 1; j < len; ++j) partial += row_ptr[j] * double(n[j]);
                const double yi = partial + row_ptr[i] * double(n[i]);
                const double next_rem = rem[d] - yi * yi;
                if (next_rem >= -1e-11) {
                    y[i] = yi;
                    rem[d + 1] = next_rem > 0.0 ? next_rem : 0.0;
                    *d_io = d + 1;
                    return true;
                }
            }
            --d;
        }
        return false;
    }

    G131_HD void next(const double *r_gs, const double *shift)
    {
        if (len == 0) {
            done = true;
            return;
        }
        int d = len - 1;
        if (!advance_or_backtrack(&d, r_gs, shift)) {
            done = true;
            return;
        }
        descend_from(d, r_gs, shift);
    }
};

// Stackless iterative lower-triangular ellipsoid stepper for L_0 = R_00^{-T} (`0 .. k-1`).
struct LowerDualIter {
    int k;
    double r_sq;
    int u[MAX_DIM];
    int hi[MAX_DIM];
    double w[MAX_DIM];
    double rem[MAX_DIM + 1];
    bool done;
    bool ovf;

    G131_HD void init(int k_in, const double *l0_dual, const double *xi0, double r_sq_in)
    {
        k = k_in;
        r_sq = r_sq_in;
        done = false;
        ovf = false;
        if (k == 0) return;
        rem[0] = r_sq;
        descend_from(0, l0_dual, xi0);
    }

    G131_HD void descend_from(int start_i, const double *l0_dual, const double *xi0)
    {
        int i = start_i;
        while (true) {
            if (i == k) return;
            double partial = 0.0;
            const double *row_ptr = l0_dual + i * MAX_DIM;
            for (int j = 0; j < i; ++j) partial += row_ptr[j] * double(u[j]);
            const double diag = row_ptr[i];
            const double rad = sqrt(rem[i] > 0.0 ? rem[i] : 0.0) / diag;
            const double center = (xi0[i] - partial) / diag;
            const double lo_d = center - rad - 1e-9;
            const double hi_d = center + rad + 1e-9;
            if (!g131_idx_range_fits(lo_d, hi_d)) {
                ovf = true;
                done = true;
                return;
            }
            const int lo_i = int(ceil(lo_d));
            const int hi_i = int(floor(hi_d));
            if (lo_i <= hi_i) {
                u[i] = lo_i;
                hi[i] = hi_i;
                const double wi = partial + diag * double(lo_i);
                const double diff = wi - xi0[i];
                const double next_rem = rem[i] - diff * diff;
                if (next_rem >= -1e-11) {
                    w[i] = wi;
                    rem[i + 1] = next_rem > 0.0 ? next_rem : 0.0;
                    ++i;
                    continue;
                }
            } else {
                u[i] = hi_i;
                hi[i] = hi_i;
            }
            if (!advance_or_backtrack(&i, l0_dual, xi0)) {
                done = true;
                return;
            }
        }
    }

    G131_HD bool advance_or_backtrack(int *i_io, const double *l0_dual, const double *xi0)
    {
        int i = *i_io;
        while (i >= 0) {
            while (u[i] < hi[i]) {
                u[i] += 1;
                double partial = 0.0;
                const double *row_ptr = l0_dual + i * MAX_DIM;
                for (int j = 0; j < i; ++j) partial += row_ptr[j] * double(u[j]);
                const double wi = partial + row_ptr[i] * double(u[i]);
                const double diff = wi - xi0[i];
                const double next_rem = rem[i] - diff * diff;
                if (next_rem >= -1e-11) {
                    w[i] = wi;
                    rem[i + 1] = next_rem > 0.0 ? next_rem : 0.0;
                    *i_io = i + 1;
                    return true;
                }
            }
            --i;
        }
        return false;
    }

    G131_HD void next(const double *l0_dual, const double *xi0)
    {
        if (k == 0) {
            done = true;
            return;
        }
        int i = k - 1;
        if (!advance_or_backtrack(&i, l0_dual, xi0)) {
            done = true;
            return;
        }
        descend_from(i, l0_dual, xi0);
    }
};

// `st` (optional) collects verification statistics. `term_mass` is the sum of the magnitudes
// of all summed terms (in units of Z): the well-conditioned scale for error metrics, since
// |Z| can be orders of magnitude smaller than its terms when they cancel.
struct EvalStats {
    uint64_t nodes = 0;          // middle-lattice points summed (before the 1/vol(Lambda_0) scale)
    double term_mass = 0.0;      // sum of |term| over everything summed, in units of Z
    bool index_overflow = false; // refused: an enumerated coordinate needs |n| >= 2^31 - 2
};

G131_HD bool c64_finite(Complex64 a)
{
    return isfinite(a.re) && isfinite(a.im);
}

// Shared host reference evaluator using the exact same stackless iterators as the kernel.
static Complex64 eval_middle_host(const MiddleLatticePlan &plan, const double *c, const double *xi,
                                  EvalStats *st = nullptr)
{
    const int d = plan.d_total;
    const int k = plan.k_prefix;
    const int l = plan.l_end;
    const int m = plan.m_middle;
    const int s2 = d - l;
    const double r_sq = plan.radius_r * plan.radius_r;

    double c_q[MAX_DIM], xi_q[MAX_DIM];
    for (int i = 0; i < d; ++i) {
        double sc = 0.0, sx = 0.0;
        const double *qc = plan.q_cols + i * MAX_DIM;
        for (int row = 0; row < d; ++row) {
            sc += qc[row] * c[row];
            sx += qc[row] * xi[row];
        }
        c_q[i] = sc;
        xi_q[i] = sx;
    }

    Complex64 total = c64_zero();
    EvalStats local{};
    EvalStats &out = st ? *st : local;
    out = EvalStats{};
    bool ovf = false;

    UpperEllipsoidIter suf_it;
    for (suf_it.init(s2, l, plan.r_gs, c_q + l, r_sq); !suf_it.done;
         suf_it.next(plan.r_gs, c_q + l)) {
        double v2_sq = 0.0, phase_v2 = 0.0;
        for (int i = 0; i < s2; ++i) {
            v2_sq += suf_it.y[i] * suf_it.y[i];
            phase_v2 += xi_q[l + i] * suf_it.y[i];
        }

        double c1_shift[MAX_DIM];
        for (int i = 0; i < m; ++i) {
            double s = c_q[k + i];
            const double *r_row = plan.r_gs + (k + i) * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) s += r_row[j] * double(suf_it.n[j]);
            c1_shift[i] = s;
        }
        double c0_base[MAX_DIM];
        for (int i = 0; i < k; ++i) {
            double s = c_q[i];
            const double *r_row = plan.r_gs + i * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) s += r_row[j] * double(suf_it.n[j]);
            c0_base[i] = s;
        }

        const double mid_rsq = (r_sq - v2_sq > 4.0) ? (r_sq - v2_sq) : 4.0;

        LowerDualIter dual_it;
        for (dual_it.init(k, plan.l0_dual, xi_q, r_sq); !dual_it.done;
             dual_it.next(plan.l0_dual, xi_q)) {
            double w_diff_sq = 0.0, base_phase_w = 0.0;
            for (int i = 0; i < k; ++i) {
                const double df = dual_it.w[i] - xi_q[i];
                w_diff_sq += df * df;
                base_phase_w += dual_it.w[i] * c0_base[i];
            }
            double alpha_n1[MAX_DIM];
            for (int j = 0; j < m; ++j) {
                double s = 0.0;
                for (int i = 0; i < k; ++i) {
                    s += dual_it.w[i] * plan.r_gs[i * MAX_DIM + (k + j)];
                }
                alpha_n1[j] = s;
            }

            const double outer_decay = w_diff_sq + v2_sq;
            const double outer_turns = base_phase_w + phase_v2;

            UpperEllipsoidIter mid_it;
            for (mid_it.init(m, k, plan.r_gs, c1_shift, mid_rsq); !mid_it.done;
                 mid_it.next(plan.r_gs, c1_shift)) {
                ++out.nodes;
                double v1_sq = 0.0, p1 = 0.0, p_n1 = 0.0;
                for (int j = 0; j < m; ++j) {
                    v1_sq += mid_it.y[j] * mid_it.y[j];
                    p1 += xi_q[k + j] * mid_it.y[j];
                    p_n1 += alpha_n1[j] * double(mid_it.n[j]);
                }
                const double dec = outer_decay + v1_sq;
                out.term_mass += std::exp(-G131_PI * dec);
                total = c64_add(total, c64_polar_exp(dec, outer_turns + p1 + p_n1));
            }
            ovf = ovf || mid_it.ovf;
        }
        ovf = ovf || dual_it.ovf;
    }
    ovf = ovf || suf_it.ovf;

    out.term_mass *= plan.inv_vol0;
    out.index_overflow = ovf;
    if (ovf) return c64_nan();
    return c64_scale(total, plan.inv_vol0);
}

// ---- Independent references (share the plan with the evaluator under test, nothing else) ----

// Unsplit reference: textbook recursive ellipsoid enumeration in the Q-frame with 64-bit
// indices. Shares no iterator code, so it cross-checks both stackless iterators (host and
// device) and the partial-Poisson factorisation itself.
static void direct_enum_rec(const MiddleLatticePlan &p, int i, double rem, const double *c_q,
                            const double *xi_q, long long *n, Complex64 *acc, EvalStats *st)
{
    if (i < 0) {
        double nsq = 0.0, turns = 0.0;
        for (int j = 0; j < p.d_total; ++j) {
            double y = c_q[j];
            for (int t = j; t < p.d_total; ++t) y += p.r_gs[j * MAX_DIM + t] * double(n[t]);
            nsq += y * y;
            turns += xi_q[j] * y;
        }
        *acc = c64_add(*acc, c64_polar_exp(nsq, turns));
        ++st->nodes;
        st->term_mass += std::exp(-G131_PI * nsq);
        return;
    }
    double partial = c_q[i];
    for (int j = i + 1; j < p.d_total; ++j) partial += p.r_gs[i * MAX_DIM + j] * double(n[j]);
    const double diag = p.r_gs[i * MAX_DIM + i];
    const double rad = std::sqrt(rem > 0.0 ? rem : 0.0) / diag;
    const double center = -partial / diag;
    const long long lo = (long long)std::ceil(center - rad - 1e-9);
    const long long hi = (long long)std::floor(center + rad + 1e-9);
    for (long long ni = lo; ni <= hi; ++ni) {
        const double yi = partial + diag * double(ni);
        const double next_rem = rem - yi * yi;
        if (next_rem >= -1e-11) {
            n[i] = ni;
            direct_enum_rec(p, i - 1, next_rem > 0.0 ? next_rem : 0.0, c_q, xi_q, n, acc, st);
        }
    }
}

static Complex64 eval_direct_recursive_host(const MiddleLatticePlan &plan, const double *c,
                                            const double *xi, EvalStats *st)
{
    const int d = plan.d_total;
    double c_q[MAX_DIM], xi_q[MAX_DIM];
    for (int i = 0; i < d; ++i) {
        double sc = 0.0, sx = 0.0;
        for (int row = 0; row < d; ++row) {
            sc += plan.q_cols[i * MAX_DIM + row] * c[row];
            sx += plan.q_cols[i * MAX_DIM + row] * xi[row];
        }
        c_q[i] = sc;
        xi_q[i] = sx;
    }
    long long n[MAX_DIM];
    for (int i = 0; i < MAX_DIM; ++i) n[i] = 0;
    Complex64 acc = c64_zero();
    *st = EvalStats{};
    direct_enum_rec(plan, d - 1, plan.radius_r * plan.radius_r, c_q, xi_q, n, &acc, st);
    return acc;
}

// ---- Independent reference #2: the same partial-Poisson factorisation written as three ----
// ---- nested recursive enumerators with 64-bit indices. Shares the plan (LLL + QR) with ----
// ---- the evaluator under test but none of its iterator, accumulation or summation-order ----
// ---- code, so it cross-checks both stackless iterators at every evaluation (the unsplit ----
// ---- reference above is exhaustive but exponential in D and is run on a subset). ----
struct MidRef {
    const MiddleLatticePlan *p;
    const double *c_q;
    const double *xi_q;
    Complex64 acc;
    EvalStats *st;
    int d, k, l, m, s2;
    double r_sq;
    // Current suffix point:
    double v2_sq, phase_v2, mid_rsq;
    double c1_shift[MAX_DIM], c0_base[MAX_DIM];
    // Current dual point:
    double w[MAX_DIM], w_diff_sq, base_phase_w, alpha[MAX_DIM];
    long long n2[MAX_DIM], u0[MAX_DIM], n1[MAX_DIM];
};

static void mid_ref_middle(MidRef &R, int j, double rem)
{
    if (j < 0) {
        double v1_sq = 0.0, p1 = 0.0, p_n1 = 0.0;
        for (int t = 0; t < R.m; ++t) {
            double y = R.c1_shift[t];
            for (int s = t; s < R.m; ++s) {
                y += R.p->r_gs[(R.k + t) * MAX_DIM + (R.k + s)] * double(R.n1[s]);
            }
            v1_sq += y * y;
            p1 += R.xi_q[R.k + t] * y;
            p_n1 += R.alpha[t] * double(R.n1[t]);
        }
        const double dec = R.w_diff_sq + R.v2_sq + v1_sq;
        const double turns = R.base_phase_w + R.phase_v2 + p1 + p_n1;
        ++R.st->nodes;
        R.st->term_mass += std::exp(-G131_PI * dec);
        R.acc = c64_add(R.acc, c64_polar_exp(dec, turns));
        return;
    }
    double partial = R.c1_shift[j];
    for (int s = j + 1; s < R.m; ++s) {
        partial += R.p->r_gs[(R.k + j) * MAX_DIM + (R.k + s)] * double(R.n1[s]);
    }
    const double diag = R.p->r_gs[(R.k + j) * MAX_DIM + (R.k + j)];
    const double rad = std::sqrt(rem > 0.0 ? rem : 0.0) / diag;
    const double center = -partial / diag;
    const long long lo = (long long)std::ceil(center - rad - 1e-9);
    const long long hi = (long long)std::floor(center + rad + 1e-9);
    for (long long nj = lo; nj <= hi; ++nj) {
        const double yj = partial + diag * double(nj);
        const double next = rem - yj * yj;
        if (next >= -1e-11) {
            R.n1[j] = nj;
            mid_ref_middle(R, j - 1, next > 0.0 ? next : 0.0);
        }
    }
}

static void mid_ref_dual(MidRef &R, int i, double rem)
{
    if (i == R.k) {
        R.w_diff_sq = 0.0;
        R.base_phase_w = 0.0;
        for (int t = 0; t < R.k; ++t) {
            const double df = R.w[t] - R.xi_q[t];
            R.w_diff_sq += df * df;
            R.base_phase_w += R.w[t] * R.c0_base[t];
        }
        for (int j = 0; j < R.m; ++j) {
            double s = 0.0;
            for (int t = 0; t < R.k; ++t) s += R.w[t] * R.p->r_gs[t * MAX_DIM + (R.k + j)];
            R.alpha[j] = s;
        }
        mid_ref_middle(R, R.m - 1, R.mid_rsq);
        return;
    }
    double partial = 0.0;
    for (int j = 0; j < i; ++j) partial += R.p->l0_dual[i * MAX_DIM + j] * double(R.u0[j]);
    const double diag = R.p->l0_dual[i * MAX_DIM + i];
    const double rad = std::sqrt(rem > 0.0 ? rem : 0.0) / diag;
    const double center = (R.xi_q[i] - partial) / diag;
    const long long lo = (long long)std::ceil(center - rad - 1e-9);
    const long long hi = (long long)std::floor(center + rad + 1e-9);
    for (long long ui = lo; ui <= hi; ++ui) {
        const double wi = partial + diag * double(ui);
        const double diff = wi - R.xi_q[i];
        const double next = rem - diff * diff;
        if (next >= -1e-11) {
            R.u0[i] = ui;
            R.w[i] = wi;
            mid_ref_dual(R, i + 1, next > 0.0 ? next : 0.0);
        }
    }
}

static void mid_ref_suffix(MidRef &R, int i, double rem)
{
    if (i < 0) {
        R.v2_sq = 0.0;
        R.phase_v2 = 0.0;
        for (int t = 0; t < R.s2; ++t) {
            double y = R.c_q[R.l + t];
            for (int s = t; s < R.s2; ++s) {
                y += R.p->r_gs[(R.l + t) * MAX_DIM + (R.l + s)] * double(R.n2[s]);
            }
            R.v2_sq += y * y;
            R.phase_v2 += R.xi_q[R.l + t] * y;
        }
        for (int t = 0; t < R.m; ++t) {
            double s = R.c_q[R.k + t];
            for (int j = 0; j < R.s2; ++j) {
                s += R.p->r_gs[(R.k + t) * MAX_DIM + (R.l + j)] * double(R.n2[j]);
            }
            R.c1_shift[t] = s;
        }
        for (int t = 0; t < R.k; ++t) {
            double s = R.c_q[t];
            for (int j = 0; j < R.s2; ++j) s += R.p->r_gs[t * MAX_DIM + (R.l + j)] * double(R.n2[j]);
            R.c0_base[t] = s;
        }
        R.mid_rsq = (R.r_sq - R.v2_sq > 4.0) ? (R.r_sq - R.v2_sq) : 4.0;
        mid_ref_dual(R, 0, R.r_sq);
        return;
    }
    double partial = R.c_q[R.l + i];
    for (int j = i + 1; j < R.s2; ++j) {
        partial += R.p->r_gs[(R.l + i) * MAX_DIM + (R.l + j)] * double(R.n2[j]);
    }
    const double diag = R.p->r_gs[(R.l + i) * MAX_DIM + (R.l + i)];
    const double rad = std::sqrt(rem > 0.0 ? rem : 0.0) / diag;
    const double center = -partial / diag;
    const long long lo = (long long)std::ceil(center - rad - 1e-9);
    const long long hi = (long long)std::floor(center + rad + 1e-9);
    for (long long ni = lo; ni <= hi; ++ni) {
        const double yi = partial + diag * double(ni);
        const double next = rem - yi * yi;
        if (next >= -1e-11) {
            R.n2[i] = ni;
            mid_ref_suffix(R, i - 1, next > 0.0 ? next : 0.0);
        }
    }
}

static Complex64 eval_middle_recursive_host(const MiddleLatticePlan &plan, const double *c,
                                            const double *xi, EvalStats *st)
{
    const int d = plan.d_total;
    double c_q[MAX_DIM], xi_q[MAX_DIM];
    for (int i = 0; i < d; ++i) {
        double sc = 0.0, sx = 0.0;
        for (int row = 0; row < d; ++row) {
            sc += plan.q_cols[i * MAX_DIM + row] * c[row];
            sx += plan.q_cols[i * MAX_DIM + row] * xi[row];
        }
        c_q[i] = sc;
        xi_q[i] = sx;
    }
    *st = EvalStats{};
    MidRef R{};
    R.p = &plan;
    R.c_q = c_q;
    R.xi_q = xi_q;
    R.acc = c64_zero();
    R.st = st;
    R.d = d;
    R.k = plan.k_prefix;
    R.l = plan.l_end;
    R.m = plan.m_middle;
    R.s2 = d - plan.l_end;
    R.r_sq = plan.radius_r * plan.radius_r;
    mid_ref_suffix(R, R.s2 - 1, R.r_sq);
    st->term_mass *= plan.inv_vol0;
    return c64_scale(R.acc, plan.inv_vol0);
}

// Plan self-check (host LLL + Gram-Schmidt + plan builder). LLL only swaps columns and
// subtracts integer multiples, so the reduced basis must be B * U for a unimodular integer U
// (otherwise it would span a different lattice); furthermore B_red = Q * R_gs with orthonormal
// Q. Returns the largest normalised residual in `out_residual`.
static bool plan_integrity_ok(const std::vector<std::vector<double>> &b_in,
                              const MiddleLatticePlan &p, double *out_residual)
{
    const int d = static_cast<int>(b_in.size());
    std::vector<std::vector<double>> bred = b_in, qb, rb;
    lll_reduce_host(&bred, 0.99);
    qr_gram_schmidt_host(b_in, &qb, &rb);

    double ortho = 0.0, recon = 0.0, unimod = 0.0, r_scale = 1.0;
    std::vector<std::vector<double>> u(d, std::vector<double>(d, 0.0));
    for (int i = 0; i < d; ++i) {
        for (int j = 0; j < d; ++j) {
            double qiqj = 0.0, qtb = 0.0;
            for (int row = 0; row < d; ++row) {
                qiqj += p.q_cols[i * MAX_DIM + row] * p.q_cols[j * MAX_DIM + row];
                qtb += p.q_cols[i * MAX_DIM + row] * bred[j][row];
            }
            ortho = std::max(ortho, std::abs(qiqj - (i == j ? 1.0 : 0.0)));
            recon = std::max(recon, std::abs(qtb - p.r_gs[i * MAX_DIM + j]));
            r_scale = std::max(r_scale, std::abs(p.r_gs[i * MAX_DIM + j]));
        }
    }
    for (int j = 0; j < d; ++j) {
        // B = Qb * Rb  =>  U = Rb^{-1} * Qb^T * B_red (back substitution).
        for (int i = d - 1; i >= 0; --i) {
            double t = 0.0;
            for (int row = 0; row < d; ++row) t += qb[i][row] * bred[j][row];
            for (int j2 = i + 1; j2 < d; ++j2) t -= rb[i][j2] * u[j2][j];
            u[i][j] = t / rb[i][i];
            unimod = std::max(unimod, std::abs(u[i][j] - std::nearbyint(u[i][j])));
        }
    }
    double det = 1.0; // |det U| via LU on the rounded integer matrix.
    std::vector<std::vector<double>> a(d, std::vector<double>(d, 0.0));
    for (int i = 0; i < d; ++i) {
        for (int j = 0; j < d; ++j) a[i][j] = std::nearbyint(u[i][j]);
    }
    for (int k = 0; k < d && det != 0.0; ++k) {
        int piv = k;
        for (int i = k + 1; i < d; ++i) {
            if (std::abs(a[i][k]) > std::abs(a[piv][k])) piv = i;
        }
        if (a[piv][k] == 0.0) {
            det = 0.0;
            break;
        }
        if (piv != k) {
            std::swap(a[piv], a[k]);
            det = -det;
        }
        det *= a[k][k];
        for (int i = k + 1; i < d; ++i) {
            const double f = a[i][k] / a[k][k];
            for (int j = k; j < d; ++j) a[i][j] -= f * a[k][j];
        }
    }
    *out_residual = std::max(std::max(ortho, recon / r_scale), unimod);
    return ortho < 1e-12 && recon < 1e-12 * r_scale && unimod < 1e-6 &&
           std::abs(std::abs(det) - 1.0) < 1e-9;
}

// ---- Shared-memory warp workspace eliminating the 2,784-byte local frame ----
constexpr uint32_t G131_WARPS_PER_BLOCK = 4u;

struct WarpGaussShared {
    double c_q[MAX_DIM];
    double xi_q[MAX_DIM];
    double c1_shift[MAX_DIM];
    double c0_base[MAX_DIM];
    double alpha_n1[MAX_DIM];
    UpperEllipsoidIter suf_it;
    LowerDualIter dual_it;
    UpperEllipsoidIter top_mid;
    double v2_sq;
    double phase_v2;
    double mid_rsq;
    double outer_decay;
    double outer_turns;
    double top_sq;
    double top_turns;
    double partial0;
    double rem0;
    int lo0;
    int hi0;
    int step_state; // 0 = valid inner stripe, 1 = empty/skip, 2 = index overflow
    bool ovf;
};

// ---- Warp-cooperative CUDA batched middle-band kernel (1 warp = 1 query) ----
// All per-warp odometers and projected vectors live in `__shared__ WarpGaussShared`,
// eliminating all thread-local arrays (0 bytes stack frame, 0 bytes spill on sm_120).
__global__ __launch_bounds__(128, 3) void ecdlp_gauss131_warp_batch_kernel(
    const MiddleLatticePlan *__restrict__ d_plan, const double *__restrict__ c_batch,
    const double *__restrict__ xi_batch, uint32_t num_queries, Complex64 *__restrict__ out_batch)
{
    __shared__ WarpGaussShared smem_ws[G131_WARPS_PER_BLOCK];

    const uint32_t warp_in_block = threadIdx.x >> 5;
    const uint32_t warp_global = blockIdx.x * G131_WARPS_PER_BLOCK + warp_in_block;
    const int lane = int(threadIdx.x & 31u);
    if (warp_global >= num_queries) return;

    WarpGaussShared &ws = smem_ws[warp_in_block];

    const int d = d_plan->d_total;
    const int k = d_plan->k_prefix;
    const int l = d_plan->l_end;
    const int m = d_plan->m_middle;
    const int s2 = d - l;
    const double r_sq = d_plan->radius_r * d_plan->radius_r;

    const double *c_in = c_batch + size_t(warp_global) * d;
    const double *xi_in = xi_batch + size_t(warp_global) * d;

    if (lane < d) {
        const double *qc = d_plan->q_cols + lane * MAX_DIM;
        double my_cq = 0.0, my_xiq = 0.0;
        for (int row = 0; row < d; ++row) {
            my_cq += qc[row] * c_in[row];
            my_xiq += qc[row] * xi_in[row];
        }
        ws.c_q[lane] = my_cq;
        ws.xi_q[lane] = my_xiq;
    }
    if (lane == 0) {
        ws.ovf = false;
        ws.suf_it.init(s2, l, d_plan->r_gs, ws.c_q + l, r_sq);
    }
    __syncwarp();

    double acc_re = 0.0, acc_im = 0.0;

    while (!ws.suf_it.done) {
        if (lane < m) {
            double s = ws.c_q[k + lane];
            const double *r_row = d_plan->r_gs + (k + lane) * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) s += r_row[j] * double(ws.suf_it.n[j]);
            ws.c1_shift[lane] = s;
        }
        if (lane < k) {
            double s = ws.c_q[lane];
            const double *r_row = d_plan->r_gs + lane * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) s += r_row[j] * double(ws.suf_it.n[j]);
            ws.c0_base[lane] = s;
        }
        if (lane == 0) {
            double v2_sq = 0.0, phase_v2 = 0.0;
            for (int i = 0; i < s2; ++i) {
                v2_sq += ws.suf_it.y[i] * ws.suf_it.y[i];
                phase_v2 += ws.xi_q[l + i] * ws.suf_it.y[i];
            }
            ws.v2_sq = v2_sq;
            ws.phase_v2 = phase_v2;
            ws.mid_rsq = (r_sq - v2_sq > 4.0) ? (r_sq - v2_sq) : 4.0;
            ws.dual_it.init(k, d_plan->l0_dual, ws.xi_q, r_sq);
        }
        __syncwarp();

        while (!ws.dual_it.done) {
            if (lane < m) {
                double s = 0.0;
                for (int i = 0; i < k; ++i) {
                    s += ws.dual_it.w[i] * d_plan->r_gs[i * MAX_DIM + (k + lane)];
                }
                ws.alpha_n1[lane] = s;
            }
            if (lane == 0) {
                double w_diff_sq = 0.0, base_phase_w = 0.0;
                for (int i = 0; i < k; ++i) {
                    const double df = ws.dual_it.w[i] - ws.xi_q[i];
                    w_diff_sq += df * df;
                    base_phase_w += ws.dual_it.w[i] * ws.c0_base[i];
                }
                ws.outer_decay = w_diff_sq + ws.v2_sq;
                ws.outer_turns = base_phase_w + ws.phase_v2;
            }
            __syncwarp();

            if (m == 0) {
                if (lane == 0) {
                    Complex64 z = c64_polar_exp(ws.outer_decay, ws.outer_turns);
                    acc_re += z.re;
                    acc_im += z.im;
                }
            } else {
                const double r00_diag = d_plan->r_gs[k * MAX_DIM + k];
                const double *r0_row = d_plan->r_gs + k * MAX_DIM + k;
                const double xi_k0 = ws.xi_q[k];
                const double alpha0 = ws.alpha_n1[0];
                const double outer_dec = ws.outer_decay;
                const double outer_trn = ws.outer_turns;

                if (lane == 0) {
                    ws.top_mid.init(m - 1, k + 1, d_plan->r_gs, ws.c1_shift + 1, ws.mid_rsq);
                }
                __syncwarp();

                while (!ws.top_mid.done) {
                    if (lane == 0) {
                        double top_sq = 0.0, top_turns = 0.0, partial0 = ws.c1_shift[0];
                        for (int j = 1; j < m; ++j) {
                            const double yj = ws.top_mid.y[j - 1];
                            const int nj = ws.top_mid.n[j - 1];
                            top_sq += yj * yj;
                            top_turns += ws.xi_q[k + j] * yj + ws.alpha_n1[j] * double(nj);
                            partial0 += r0_row[j] * double(nj);
                        }
                        const double rem0 = ws.mid_rsq - top_sq;
                        ws.top_sq = top_sq;
                        ws.top_turns = top_turns;
                        ws.partial0 = partial0;
                        ws.rem0 = rem0;
                        if (rem0 < -1e-11) {
                            ws.step_state = 1;
                        } else {
                            const double rad0 = sqrt(rem0 > 0.0 ? rem0 : 0.0) / r00_diag;
                            const double ctr0 = -partial0 / r00_diag;
                            const double lo0_d = ctr0 - rad0 - 1e-9;
                            const double hi0_d = ctr0 + rad0 + 1e-9;
                            if (!g131_idx_range_fits(lo0_d, hi0_d)) {
                                ws.step_state = 2;
                                ws.ovf = true;
                            } else {
                                ws.lo0 = int(ceil(lo0_d));
                                ws.hi0 = int(floor(hi0_d));
                                ws.step_state = 0;
                            }
                        }
                    }
                    __syncwarp();

                    if (ws.step_state == 2) break;
                    if (ws.step_state == 0) {
                        const int lo0 = ws.lo0;
                        const int hi0 = ws.hi0;
                        const double partial0 = ws.partial0;
                        const double rem0 = ws.rem0;
                        const double base_dec = outer_dec + ws.top_sq;
                        const double base_trn = outer_trn + ws.top_turns;
                        for (int n0 = lo0 + lane; n0 <= hi0; n0 += 32) {
                            const double y0 = partial0 + r00_diag * double(n0);
                            if (y0 * y0 <= rem0 + 1e-11) {
                                const double dec = base_dec + y0 * y0;
                                const double trn = base_trn + xi_k0 * y0 + alpha0 * double(n0);
                                Complex64 z = c64_polar_exp(dec, trn);
                                acc_re += z.re;
                                acc_im += z.im;
                            }
                        }
                    }
                    __syncwarp();
                    if (lane == 0) {
                        ws.top_mid.next(d_plan->r_gs, ws.c1_shift + 1);
                    }
                    __syncwarp();
                }
                if (lane == 0 && ws.top_mid.ovf) ws.ovf = true;
            }
            __syncwarp();
            if (lane == 0) {
                ws.dual_it.next(d_plan->l0_dual, ws.xi_q);
            }
            __syncwarp();
        }
        if (lane == 0 && ws.dual_it.ovf) ws.ovf = true;
        __syncwarp();
        if (lane == 0) {
            ws.suf_it.next(d_plan->r_gs, ws.c_q + l);
        }
        __syncwarp();
    }
    if (lane == 0 && ws.suf_it.ovf) ws.ovf = true;
    __syncwarp();

    for (int offset = 16; offset > 0; offset >>= 1) {
        acc_re += __shfl_down_sync(0xffffffffu, acc_re, offset);
        acc_im += __shfl_down_sync(0xffffffffu, acc_im, offset);
    }
    if (lane == 0) {
        const double inv_v = d_plan->inv_vol0;
        out_batch[warp_global] =
            ws.ovf ? c64_nan() : Complex64{acc_re * inv_v, acc_im * inv_v};
    }
}

// Host execution of the exact 32-lane warp-striped state machine + 5-stage butterfly
// reduction (used when `--host-exec` runs on a machine without a physical GPU).
static Complex64 eval_warp_striped_host_one(const MiddleLatticePlan &plan, const double *c_in,
                                            const double *xi_in)
{
    WarpGaussShared ws{};
    const int d = plan.d_total;
    const int k = plan.k_prefix;
    const int l = plan.l_end;
    const int m = plan.m_middle;
    const int s2 = d - l;
    const double r_sq = plan.radius_r * plan.radius_r;

    for (int i = 0; i < d; ++i) {
        const double *qc = plan.q_cols + i * MAX_DIM;
        double my_cq = 0.0, my_xiq = 0.0;
        for (int row = 0; row < d; ++row) {
            my_cq += qc[row] * c_in[row];
            my_xiq += qc[row] * xi_in[row];
        }
        ws.c_q[i] = my_cq;
        ws.xi_q[i] = my_xiq;
    }
    ws.ovf = false;
    double lane_re[32] = {0.0}, lane_im[32] = {0.0};

    for (ws.suf_it.init(s2, l, plan.r_gs, ws.c_q + l, r_sq); !ws.suf_it.done;
         ws.suf_it.next(plan.r_gs, ws.c_q + l)) {
        for (int i = 0; i < m; ++i) {
            double s = ws.c_q[k + i];
            const double *r_row = plan.r_gs + (k + i) * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) s += r_row[j] * double(ws.suf_it.n[j]);
            ws.c1_shift[i] = s;
        }
        for (int i = 0; i < k; ++i) {
            double s = ws.c_q[i];
            const double *r_row = plan.r_gs + i * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) s += r_row[j] * double(ws.suf_it.n[j]);
            ws.c0_base[i] = s;
        }
        double v2_sq = 0.0, phase_v2 = 0.0;
        for (int i = 0; i < s2; ++i) {
            v2_sq += ws.suf_it.y[i] * ws.suf_it.y[i];
            phase_v2 += ws.xi_q[l + i] * ws.suf_it.y[i];
        }
        ws.mid_rsq = (r_sq - v2_sq > 4.0) ? (r_sq - v2_sq) : 4.0;

        for (ws.dual_it.init(k, plan.l0_dual, ws.xi_q, r_sq); !ws.dual_it.done;
             ws.dual_it.next(plan.l0_dual, ws.xi_q)) {
            for (int j = 0; j < m; ++j) {
                double s = 0.0;
                for (int i = 0; i < k; ++i) s += ws.dual_it.w[i] * plan.r_gs[i * MAX_DIM + (k + j)];
                ws.alpha_n1[j] = s;
            }
            double w_diff_sq = 0.0, base_phase_w = 0.0;
            for (int i = 0; i < k; ++i) {
                const double df = ws.dual_it.w[i] - ws.xi_q[i];
                w_diff_sq += df * df;
                base_phase_w += ws.dual_it.w[i] * ws.c0_base[i];
            }
            const double outer_dec = w_diff_sq + v2_sq;
            const double outer_trn = base_phase_w + phase_v2;

            if (m == 0) {
                Complex64 z = c64_polar_exp(outer_dec, outer_trn);
                lane_re[0] += z.re;
                lane_im[0] += z.im;
            } else {
                const double r00_diag = plan.r_gs[k * MAX_DIM + k];
                const double *r0_row = plan.r_gs + k * MAX_DIM + k;
                const double xi_k0 = ws.xi_q[k];
                const double alpha0 = ws.alpha_n1[0];
                for (ws.top_mid.init(m - 1, k + 1, plan.r_gs, ws.c1_shift + 1, ws.mid_rsq);
                     !ws.top_mid.done; ws.top_mid.next(plan.r_gs, ws.c1_shift + 1)) {
                    double top_sq = 0.0, top_turns = 0.0, partial0 = ws.c1_shift[0];
                    for (int j = 1; j < m; ++j) {
                        const double yj = ws.top_mid.y[j - 1];
                        const int nj = ws.top_mid.n[j - 1];
                        top_sq += yj * yj;
                        top_turns += ws.xi_q[k + j] * yj + ws.alpha_n1[j] * double(nj);
                        partial0 += r0_row[j] * double(nj);
                    }
                    const double rem0 = ws.mid_rsq - top_sq;
                    if (rem0 < -1e-11) continue;
                    const double rad0 = std::sqrt(rem0 > 0.0 ? rem0 : 0.0) / r00_diag;
                    const double ctr0 = -partial0 / r00_diag;
                    const double lo0_d = ctr0 - rad0 - 1e-9;
                    const double hi0_d = ctr0 + rad0 + 1e-9;
                    if (!g131_idx_range_fits(lo0_d, hi0_d)) {
                        ws.ovf = true;
                        break;
                    }
                    const int lo0 = int(std::ceil(lo0_d));
                    const int hi0 = int(std::floor(hi0_d));
                    for (int lane = 0; lane < 32; ++lane) {
                        for (int n0 = lo0 + lane; n0 <= hi0; n0 += 32) {
                            const double y0 = partial0 + r00_diag * double(n0);
                            if (y0 * y0 <= rem0 + 1e-11) {
                                const double dec = outer_dec + top_sq + y0 * y0;
                                const double trn =
                                    outer_trn + top_turns + xi_k0 * y0 + alpha0 * double(n0);
                                Complex64 z = c64_polar_exp(dec, trn);
                                lane_re[lane] += z.re;
                                lane_im[lane] += z.im;
                            }
                        }
                    }
                }
                ws.ovf = ws.ovf || ws.top_mid.ovf;
            }
        }
        ws.ovf = ws.ovf || ws.dual_it.ovf;
    }
    ws.ovf = ws.ovf || ws.suf_it.ovf;
    for (int offset = 16; offset > 0; offset >>= 1) {
        for (int lane = 0; lane < offset; ++lane) {
            lane_re[lane] += lane_re[lane + offset];
            lane_im[lane] += lane_im[lane + offset];
        }
    }
    if (ws.ovf) return c64_nan();
    return Complex64{lane_re[0] * plan.inv_vol0, lane_im[0] * plan.inv_vol0};
}

// ---- 256-bit Dyadic Fixed-Point (Q64.192) Warp-Cooperative Evaluators ----
// Eliminates both f64 coset-shift phase noise (|c| ~ 4.7e8, |xi| ~ 5.6e8) and
// f64 cancellation loss (|Z|/mass << 2^-53), with 0 bytes stack frame on sm_120.

G131_HD bool dyadic_idx_interval(ecdlp_dyadic::Dyadic256 neg_target,
                                 ecdlp_dyadic::Dyadic256 diag_d, double diag_f, double rad,
                                 int *lo_out, int *hi_out)
{
    using namespace ecdlp_dyadic;
    // We solve |neg_target + diag * n| <= rad  <=>  n near -neg_target / diag.
    const double approx_ctr = -d256_to_double(neg_target) / diag_f;
    if (!g131_idx_range_fits(approx_ctr - rad - 2.0, approx_ctr + rad + 2.0)) {
        return false;
    }
    const int64_t k0 = static_cast<int64_t>(nearbyint(approx_ctr));
    const Dyadic256 res_d = d256_add(neg_target, d256_mul_i64(diag_d, k0));
    const double delta_ctr = -d256_to_double(res_d) / diag_f;
    const double lo_d = double(k0) + delta_ctr - rad - 1e-9;
    const double hi_d = double(k0) + delta_ctr + rad + 1e-9;
    if (!g131_idx_range_fits(lo_d, hi_d)) {
        return false;
    }
    *lo_out = int(ceil(lo_d));
    *hi_out = int(floor(hi_d));
    return true;
}

struct DyadicUpperIter {
    int len;
    int off;
    double r_sq;
    int n[MAX_DIM];
    int hi[MAX_DIM];
    ecdlp_dyadic::Dyadic256 y[MAX_DIM];
    double rem[MAX_DIM + 1];
    int depth;
    bool done;
    bool ovf;

    G131_HD void init(int len_in, int off_in, const ecdlp_dyadic::Dyadic256 *r_gs,
                      const double *r_gs_f64, const ecdlp_dyadic::Dyadic256 *shift, double r_sq_in)
    {
        len = len_in;
        off = off_in;
        r_sq = r_sq_in;
        done = false;
        ovf = false;
        if (len == 0) {
            depth = 0;
            return;
        }
        rem[0] = r_sq;
        depth = 0;
        descend_from(0, r_gs, r_gs_f64, shift);
    }

    G131_HD void descend_from(int start_d, const ecdlp_dyadic::Dyadic256 *r_gs,
                              const double *r_gs_f64, const ecdlp_dyadic::Dyadic256 *shift)
    {
        using namespace ecdlp_dyadic;
        int d = start_d;
        while (true) {
            if (d == len) {
                depth = len;
                return;
            }
            const int i = len - 1 - d;
            Dyadic256 partial = shift[i];
            const Dyadic256 *row_d = r_gs + (off + i) * MAX_DIM + off;
            for (int j = i + 1; j < len; ++j) {
                partial = d256_add(partial, d256_mul_i64(row_d[j], int64_t(n[j])));
            }
            const double diag_f = r_gs_f64[(off + i) * MAX_DIM + (off + i)];
            const double rad = sqrt(rem[d] > 0.0 ? rem[d] : 0.0) / diag_f;
            int lo_i = 0, hi_i = -1;
            if (!dyadic_idx_interval(partial, row_d[i], diag_f, rad, &lo_i, &hi_i)) {
                ovf = true;
                done = true;
                return;
            }
            if (lo_i <= hi_i) {
                n[i] = lo_i;
                hi[i] = hi_i;
                const Dyadic256 yi = d256_add(partial, d256_mul_i64(row_d[i], int64_t(lo_i)));
                const double yf = d256_to_double(yi);
                y[i] = yi;
                const double next_rem = rem[d] - yf * yf;
                if (next_rem >= -1e-11) {
                    rem[d + 1] = next_rem > 0.0 ? next_rem : 0.0;
                    ++d;
                    continue;
                }
            } else {
                n[i] = hi_i;
                hi[i] = hi_i;
            }
            if (!advance_or_backtrack(&d, r_gs, shift)) {
                done = true;
                return;
            }
        }
    }

    G131_HD bool advance_or_backtrack(int *d_io, const ecdlp_dyadic::Dyadic256 *r_gs,
                                      const ecdlp_dyadic::Dyadic256 *shift)
    {
        using namespace ecdlp_dyadic;
        int d = *d_io;
        while (d >= 0) {
            const int i = len - 1 - d;
            while (n[i] < hi[i]) {
                n[i] += 1;
                Dyadic256 partial = shift[i];
                const Dyadic256 *row_d = r_gs + (off + i) * MAX_DIM + off;
                for (int j = i + 1; j < len; ++j) {
                    partial = d256_add(partial, d256_mul_i64(row_d[j], int64_t(n[j])));
                }
                const Dyadic256 yi = d256_add(partial, d256_mul_i64(row_d[i], int64_t(n[i])));
                const double yf = d256_to_double(yi);
                const double next_rem = rem[d] - yf * yf;
                if (next_rem >= -1e-11) {
                    y[i] = yi;
                    rem[d + 1] = next_rem > 0.0 ? next_rem : 0.0;
                    *d_io = d + 1;
                    return true;
                }
            }
            --d;
        }
        return false;
    }

    G131_HD void next(const ecdlp_dyadic::Dyadic256 *r_gs, const double *r_gs_f64,
                      const ecdlp_dyadic::Dyadic256 *shift)
    {
        if (len == 0) {
            done = true;
            return;
        }
        int d = len - 1;
        if (!advance_or_backtrack(&d, r_gs, shift)) {
            done = true;
            return;
        }
        descend_from(d, r_gs, r_gs_f64, shift);
    }
};

struct DyadicLowerIter {
    int k;
    double r_sq;
    int u[MAX_DIM];
    int hi[MAX_DIM];
    ecdlp_dyadic::Dyadic256 w[MAX_DIM];
    double rem[MAX_DIM + 1];
    bool done;
    bool ovf;

    G131_HD void init(int k_in, const ecdlp_dyadic::Dyadic256 *l0_dual, const double *l0_dual_f64,
                      const ecdlp_dyadic::Dyadic256 *xi0, double r_sq_in)
    {
        k = k_in;
        r_sq = r_sq_in;
        done = false;
        ovf = false;
        if (k == 0) return;
        rem[0] = r_sq;
        descend_from(0, l0_dual, l0_dual_f64, xi0);
    }

    G131_HD void descend_from(int start_i, const ecdlp_dyadic::Dyadic256 *l0_dual,
                              const double *l0_dual_f64, const ecdlp_dyadic::Dyadic256 *xi0)
    {
        using namespace ecdlp_dyadic;
        int i = start_i;
        while (true) {
            if (i == k) return;
            Dyadic256 partial = d256_zero();
            const Dyadic256 *row_d = l0_dual + i * MAX_DIM;
            for (int j = 0; j < i; ++j) {
                partial = d256_add(partial, d256_mul_i64(row_d[j], int64_t(u[j])));
            }
            const double diag_f = l0_dual_f64[i * MAX_DIM + i];
            const double rad = sqrt(rem[i] > 0.0 ? rem[i] : 0.0) / diag_f;
            const Dyadic256 neg_target = d256_sub(partial, xi0[i]);
            int lo_i = 0, hi_i = -1;
            if (!dyadic_idx_interval(neg_target, row_d[i], diag_f, rad, &lo_i, &hi_i)) {
                ovf = true;
                done = true;
                return;
            }
            if (lo_i <= hi_i) {
                u[i] = lo_i;
                hi[i] = hi_i;
                const Dyadic256 wi = d256_add(partial, d256_mul_i64(row_d[i], int64_t(lo_i)));
                const double df = d256_to_double(d256_sub(wi, xi0[i]));
                const double next_rem = rem[i] - df * df;
                if (next_rem >= -1e-11) {
                    w[i] = wi;
                    rem[i + 1] = next_rem > 0.0 ? next_rem : 0.0;
                    ++i;
                    continue;
                }
            } else {
                u[i] = hi_i;
                hi[i] = hi_i;
            }
            if (!advance_or_backtrack(&i, l0_dual, xi0)) {
                done = true;
                return;
            }
        }
    }

    G131_HD bool advance_or_backtrack(int *i_io, const ecdlp_dyadic::Dyadic256 *l0_dual,
                                      const ecdlp_dyadic::Dyadic256 *xi0)
    {
        using namespace ecdlp_dyadic;
        int i = *i_io;
        while (i >= 0) {
            while (u[i] < hi[i]) {
                u[i] += 1;
                Dyadic256 partial = d256_zero();
                const Dyadic256 *row_d = l0_dual + i * MAX_DIM;
                for (int j = 0; j < i; ++j) {
                    partial = d256_add(partial, d256_mul_i64(row_d[j], int64_t(u[j])));
                }
                const Dyadic256 wi = d256_add(partial, d256_mul_i64(row_d[i], int64_t(u[i])));
                const double df = d256_to_double(d256_sub(wi, xi0[i]));
                const double next_rem = rem[i] - df * diff_guard(df);
                if (next_rem >= -1e-11) {
                    w[i] = wi;
                    rem[i + 1] = next_rem > 0.0 ? next_rem : 0.0;
                    *i_io = i + 1;
                    return true;
                }
            }
            --i;
        }
        return false;
    }

    G131_HD static double diff_guard(double x) { return x; }

    G131_HD void next(const ecdlp_dyadic::Dyadic256 *l0_dual, const double *l0_dual_f64,
                      const ecdlp_dyadic::Dyadic256 *xi0)
    {
        if (k == 0) {
            done = true;
            return;
        }
        int i = k - 1;
        if (!advance_or_backtrack(&i, l0_dual, xi0)) {
            done = true;
            return;
        }
        descend_from(i, l0_dual, l0_dual_f64, xi0);
    }
};

struct WarpDyadicShared {
    ecdlp_dyadic::Dyadic256 c_q[MAX_DIM];
    ecdlp_dyadic::Dyadic256 xi_q[MAX_DIM];
    ecdlp_dyadic::Dyadic256 c1_shift[MAX_DIM];
    ecdlp_dyadic::Dyadic256 c0_base[MAX_DIM];
    ecdlp_dyadic::Dyadic256 alpha_n1[MAX_DIM];
    DyadicUpperIter suf_it;
    DyadicLowerIter dual_it;
    DyadicUpperIter top_mid;
    ecdlp_dyadic::Dyadic256 v2_sq;
    ecdlp_dyadic::Dyadic256 phase_v2;
    double mid_rsq;
    ecdlp_dyadic::Dyadic256 outer_decay;
    ecdlp_dyadic::Dyadic256 outer_turns;
    ecdlp_dyadic::Dyadic256 top_sq;
    ecdlp_dyadic::Dyadic256 top_turns;
    ecdlp_dyadic::Dyadic256 partial0;
    double rem0;
    int lo0;
    int hi0;
    int step_state;
    bool ovf;
};

__global__ __launch_bounds__(128, 2) void ecdlp_gauss131_dyadic_warp_batch_kernel(
    const DyadicMiddleLatticePlan *__restrict__ d_plan,
    const ecdlp_dyadic::Dyadic256 *__restrict__ c_batch,
    const ecdlp_dyadic::Dyadic256 *__restrict__ xi_batch, uint32_t num_queries,
    ecdlp_dyadic::DyadicComplex256 *__restrict__ out_dyadic, uint8_t *__restrict__ out_ovf)
{
    using namespace ecdlp_dyadic;
    __shared__ WarpDyadicShared smem_ws[G131_WARPS_PER_BLOCK];

    const uint32_t warp_in_block = threadIdx.x >> 5;
    const uint32_t warp_global = blockIdx.x * G131_WARPS_PER_BLOCK + warp_in_block;
    const int lane = int(threadIdx.x & 31u);
    if (warp_global >= num_queries) return;

    WarpDyadicShared &ws = smem_ws[warp_in_block];
    const int d = d_plan->d_total;
    const int k = d_plan->k_prefix;
    const int l = d_plan->l_end;
    const int m = d_plan->m_middle;
    const int s2 = d - l;
    const double r_sq = d_plan->radius_r * d_plan->radius_r;

    const Dyadic256 *c_in = c_batch + size_t(warp_global) * d;
    const Dyadic256 *xi_in = xi_batch + size_t(warp_global) * d;

    if (lane < d) {
        const Dyadic256 *qc = d_plan->q_cols + lane * MAX_DIM;
        Dyadic256 my_cq = d256_zero(), my_xiq = d256_zero();
        for (int row = 0; row < d; ++row) {
            my_cq = d256_add(my_cq, d256_mul(qc[row], c_in[row]));
            my_xiq = d256_add(my_xiq, d256_mul(qc[row], xi_in[row]));
        }
        ws.c_q[lane] = my_cq;
        ws.xi_q[lane] = my_xiq;
    }
    if (lane == 0) {
        ws.ovf = false;
        ws.suf_it.init(s2, l, d_plan->r_gs, d_plan->r_gs_f64, ws.c_q + l, r_sq);
    }
    __syncwarp();

    Dyadic256 acc_re = d256_zero(), acc_im = d256_zero();

    while (!ws.suf_it.done) {
        if (lane < m) {
            Dyadic256 s = ws.c_q[k + lane];
            const Dyadic256 *r_row = d_plan->r_gs + (k + lane) * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) {
                s = d256_add(s, d256_mul_i64(r_row[j], int64_t(ws.suf_it.n[j])));
            }
            ws.c1_shift[lane] = s;
        }
        if (lane < k) {
            Dyadic256 s = ws.c_q[lane];
            const Dyadic256 *r_row = d_plan->r_gs + lane * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) {
                s = d256_add(s, d256_mul_i64(r_row[j], int64_t(ws.suf_it.n[j])));
            }
            ws.c0_base[lane] = s;
        }
        if (lane == 0) {
            Dyadic256 v2_sq = d256_zero(), phase_v2 = d256_zero();
            for (int i = 0; i < s2; ++i) {
                const Dyadic256 yi = ws.suf_it.y[i];
                v2_sq = d256_add(v2_sq, d256_mul(yi, yi));
                phase_v2 = d256_add(phase_v2, d256_mul(ws.xi_q[l + i], yi));
            }
            ws.v2_sq = v2_sq;
            ws.phase_v2 = phase_v2;
            const double v2_f = d256_to_double(v2_sq);
            ws.mid_rsq = (r_sq - v2_f > 4.0) ? (r_sq - v2_f) : 4.0;
            ws.dual_it.init(k, d_plan->l0_dual, d_plan->l0_dual_f64, ws.xi_q, r_sq);
        }
        __syncwarp();

        while (!ws.dual_it.done) {
            if (lane < m) {
                Dyadic256 s = d256_zero();
                for (int i = 0; i < k; ++i) {
                    s = d256_add(s, d256_mul(ws.dual_it.w[i],
                                             d_plan->r_gs[i * MAX_DIM + (k + lane)]));
                }
                ws.alpha_n1[lane] = s;
            }
            if (lane == 0) {
                Dyadic256 w_diff_sq = d256_zero(), base_phase_w = d256_zero();
                for (int i = 0; i < k; ++i) {
                    const Dyadic256 df = d256_sub(ws.dual_it.w[i], ws.xi_q[i]);
                    w_diff_sq = d256_add(w_diff_sq, d256_mul(df, df));
                    base_phase_w = d256_add(base_phase_w, d256_mul(ws.dual_it.w[i], ws.c0_base[i]));
                }
                ws.outer_decay = d256_add(w_diff_sq, ws.v2_sq);
                ws.outer_turns = d256_add(base_phase_w, ws.phase_v2);
            }
            __syncwarp();

            if (m == 0) {
                if (lane == 0) {
                    DyadicComplex256 z = dc256_polar_exp(ws.outer_decay, ws.outer_turns);
                    acc_re = d256_add(acc_re, z.re);
                    acc_im = d256_add(acc_im, z.im);
                }
            } else {
                const Dyadic256 r00_d = d_plan->r_gs[k * MAX_DIM + k];
                const double r00_f = d_plan->r_gs_f64[k * MAX_DIM + k];
                const Dyadic256 *r0_row = d_plan->r_gs + k * MAX_DIM + k;
                const Dyadic256 xi_k0 = ws.xi_q[k];
                const Dyadic256 alpha0 = ws.alpha_n1[0];

                if (lane == 0) {
                    ws.top_mid.init(m - 1, k + 1, d_plan->r_gs, d_plan->r_gs_f64, ws.c1_shift + 1,
                                    ws.mid_rsq);
                }
                __syncwarp();

                while (!ws.top_mid.done) {
                    if (lane == 0) {
                        Dyadic256 top_sq = d256_zero(), top_turns = d256_zero();
                        Dyadic256 partial0 = ws.c1_shift[0];
                        for (int j = 1; j < m; ++j) {
                            const Dyadic256 yj = ws.top_mid.y[j - 1];
                            const int nj = ws.top_mid.n[j - 1];
                            top_sq = d256_add(top_sq, d256_mul(yj, yj));
                            top_turns = d256_add(
                                top_turns,
                                d256_add(d256_mul(ws.xi_q[k + j], yj),
                                         d256_mul_i64(ws.alpha_n1[j], int64_t(nj))));
                            partial0 = d256_add(partial0, d256_mul_i64(r0_row[j], int64_t(nj)));
                        }
                        const double rem0 = ws.mid_rsq - d256_to_double(top_sq);
                        ws.top_sq = top_sq;
                        ws.top_turns = top_turns;
                        ws.partial0 = partial0;
                        ws.rem0 = rem0;
                        if (rem0 < -1e-11) {
                            ws.step_state = 1;
                        } else {
                            const double rad0 = sqrt(rem0 > 0.0 ? rem0 : 0.0) / r00_f;
                            int lo0 = 0, hi0 = -1;
                            if (!dyadic_idx_interval(partial0, r00_d, r00_f, rad0, &lo0, &hi0)) {
                                ws.step_state = 2;
                                ws.ovf = true;
                            } else {
                                ws.lo0 = lo0;
                                ws.hi0 = hi0;
                                ws.step_state = 0;
                            }
                        }
                    }
                    __syncwarp();

                    if (ws.step_state == 2) break;
                    if (ws.step_state == 0) {
                        const int lo0 = ws.lo0;
                        const int hi0 = ws.hi0;
                        const Dyadic256 partial0 = ws.partial0;
                        const double rem0 = ws.rem0;
                        const Dyadic256 base_dec = d256_add(ws.outer_decay, ws.top_sq);
                        const Dyadic256 base_trn = d256_add(ws.outer_turns, ws.top_turns);
                        for (int n0 = lo0 + lane; n0 <= hi0; n0 += 32) {
                            const Dyadic256 y0 =
                                d256_add(partial0, d256_mul_i64(r00_d, int64_t(n0)));
                            const double y0_f = d256_to_double(y0);
                            if (y0_f * y0_f <= rem0 + 1e-11) {
                                const Dyadic256 dec = d256_add(base_dec, d256_mul(y0, y0));
                                const Dyadic256 trn = d256_add(
                                    base_trn,
                                    d256_add(d256_mul(xi_k0, y0), d256_mul_i64(alpha0, int64_t(n0))));
                                DyadicComplex256 z = dc256_polar_exp(dec, trn);
                                acc_re = d256_add(acc_re, z.re);
                                acc_im = d256_add(acc_im, z.im);
                            }
                        }
                    }
                    __syncwarp();
                    if (lane == 0) {
                        ws.top_mid.next(d_plan->r_gs, d_plan->r_gs_f64, ws.c1_shift + 1);
                    }
                    __syncwarp();
                }
                if (lane == 0 && ws.top_mid.ovf) ws.ovf = true;
            }
            __syncwarp();
            if (lane == 0) {
                ws.dual_it.next(d_plan->l0_dual, d_plan->l0_dual_f64, ws.xi_q);
            }
            __syncwarp();
        }
        if (lane == 0 && ws.dual_it.ovf) ws.ovf = true;
        __syncwarp();
        if (lane == 0) {
            ws.suf_it.next(d_plan->r_gs, d_plan->r_gs_f64, ws.c_q + l);
        }
        __syncwarp();
    }
    if (lane == 0 && ws.suf_it.ovf) ws.ovf = true;
    __syncwarp();

    acc_re = d256_warp_sum(acc_re);
    acc_im = d256_warp_sum(acc_im);
    if (lane == 0) {
        out_ovf[warp_global] = ws.ovf ? 1u : 0u;
        out_dyadic[warp_global] =
            ws.ovf ? dc256_zero()
                   : dc256_scale(DyadicComplex256{acc_re, acc_im}, d_plan->inv_vol0);
    }
}

// Host odometer evaluator in Q64.192 (exact bitwise partner of ecdlp_gauss131_dyadic_warp_batch_kernel).
static ecdlp_dyadic::DyadicComplex256 eval_dyadic_host(
    const DyadicMiddleLatticePlan &plan, const ecdlp_dyadic::Dyadic256 *c,
    const ecdlp_dyadic::Dyadic256 *xi, EvalStats *st = nullptr)
{
    using namespace ecdlp_dyadic;
    const int d = plan.d_total;
    const int k = plan.k_prefix;
    const int l = plan.l_end;
    const int m = plan.m_middle;
    const int s2 = d - l;
    const double r_sq = plan.radius_r * plan.radius_r;

    Dyadic256 c_q[MAX_DIM], xi_q[MAX_DIM];
    for (int i = 0; i < d; ++i) {
        Dyadic256 sc = d256_zero(), sx = d256_zero();
        const Dyadic256 *qc = plan.q_cols + i * MAX_DIM;
        for (int row = 0; row < d; ++row) {
            sc = d256_add(sc, d256_mul(qc[row], c[row]));
            sx = d256_add(sx, d256_mul(qc[row], xi[row]));
        }
        c_q[i] = sc;
        xi_q[i] = sx;
    }

    DyadicComplex256 total = dc256_zero();
    EvalStats local{};
    EvalStats &out = st ? *st : local;
    out = EvalStats{};
    bool ovf = false;

    DyadicUpperIter suf_it;
    for (suf_it.init(s2, l, plan.r_gs, plan.r_gs_f64, c_q + l, r_sq); !suf_it.done;
         suf_it.next(plan.r_gs, plan.r_gs_f64, c_q + l)) {
        Dyadic256 v2_sq = d256_zero(), phase_v2 = d256_zero();
        for (int i = 0; i < s2; ++i) {
            v2_sq = d256_add(v2_sq, d256_mul(suf_it.y[i], suf_it.y[i]));
            phase_v2 = d256_add(phase_v2, d256_mul(xi_q[l + i], suf_it.y[i]));
        }
        Dyadic256 c1_shift[MAX_DIM], c0_base[MAX_DIM];
        for (int i = 0; i < m; ++i) {
            Dyadic256 s = c_q[k + i];
            const Dyadic256 *r_row = plan.r_gs + (k + i) * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) s = d256_add(s, d256_mul_i64(r_row[j], int64_t(suf_it.n[j])));
            c1_shift[i] = s;
        }
        for (int i = 0; i < k; ++i) {
            Dyadic256 s = c_q[i];
            const Dyadic256 *r_row = plan.r_gs + i * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) s = d256_add(s, d256_mul_i64(r_row[j], int64_t(suf_it.n[j])));
            c0_base[i] = s;
        }
        const double v2_f = d256_to_double(v2_sq);
        const double mid_rsq = (r_sq - v2_f > 4.0) ? (r_sq - v2_f) : 4.0;

        DyadicLowerIter dual_it;
        for (dual_it.init(k, plan.l0_dual, plan.l0_dual_f64, xi_q, r_sq); !dual_it.done;
             dual_it.next(plan.l0_dual, plan.l0_dual_f64, xi_q)) {
            Dyadic256 w_diff_sq = d256_zero(), base_phase_w = d256_zero();
            for (int i = 0; i < k; ++i) {
                const Dyadic256 df = d256_sub(dual_it.w[i], xi_q[i]);
                w_diff_sq = d256_add(w_diff_sq, d256_mul(df, df));
                base_phase_w = d256_add(base_phase_w, d256_mul(dual_it.w[i], c0_base[i]));
            }
            Dyadic256 alpha_n1[MAX_DIM];
            for (int j = 0; j < m; ++j) {
                Dyadic256 s = d256_zero();
                for (int i = 0; i < k; ++i) {
                    s = d256_add(s, d256_mul(dual_it.w[i], plan.r_gs[i * MAX_DIM + (k + j)]));
                }
                alpha_n1[j] = s;
            }
            const Dyadic256 outer_dec = d256_add(w_diff_sq, v2_sq);
            const Dyadic256 outer_trn = d256_add(base_phase_w, phase_v2);

            DyadicUpperIter mid_it;
            for (mid_it.init(m, k, plan.r_gs, plan.r_gs_f64, c1_shift, mid_rsq); !mid_it.done;
                 mid_it.next(plan.r_gs, plan.r_gs_f64, c1_shift)) {
                ++out.nodes;
                Dyadic256 v1_sq = d256_zero(), p1 = d256_zero(), p_n1 = d256_zero();
                for (int j = 0; j < m; ++j) {
                    v1_sq = d256_add(v1_sq, d256_mul(mid_it.y[j], mid_it.y[j]));
                    p1 = d256_add(p1, d256_mul(xi_q[k + j], mid_it.y[j]));
                    p_n1 = d256_add(p_n1, d256_mul_i64(alpha_n1[j], int64_t(mid_it.n[j])));
                }
                const Dyadic256 dec = d256_add(outer_dec, v1_sq);
                const Dyadic256 trn = d256_add(outer_trn, d256_add(p1, p_n1));
                out.term_mass += std::exp(-G131_PI * d256_to_double(dec));
                total = dc256_add(total, dc256_polar_exp(dec, trn));
            }
            ovf = ovf || mid_it.ovf;
        }
        ovf = ovf || dual_it.ovf;
    }
    ovf = ovf || suf_it.ovf;
    out.term_mass *= d256_to_double(plan.inv_vol0);
    out.index_overflow = ovf;
    if (ovf) return dc256_zero();
    return dc256_scale(total, plan.inv_vol0);
}

static void eval_middle_gpu_batch(const MiddleLatticePlan &plan, const std::vector<double> &c_flat,
                                  const std::vector<double> &xi_flat, uint32_t num_queries,
                                  std::vector<Complex64> *out, double *out_kernel_sec = nullptr,
                                  bool host_exec = false)
{
    out->resize(num_queries);
    if (num_queries == 0) return;

    if (host_exec) {
        const double t0 = now_sec();
        const int d = plan.d_total;
        for (uint32_t q = 0; q < num_queries; ++q) {
            (*out)[q] = eval_warp_striped_host_one(
                plan, c_flat.data() + size_t(q) * d, xi_flat.data() + size_t(q) * d);
        }
        if (out_kernel_sec) *out_kernel_sec = now_sec() - t0;
        return;
    }

    const size_t vec_bytes = sizeof(double) * size_t(num_queries) * size_t(plan.d_total);

    MiddleLatticePlan *d_plan = nullptr;
    double *d_c = nullptr, *d_xi = nullptr;
    Complex64 *d_out = nullptr;

    G131_CUDA_CHECK(cudaMalloc(&d_plan, sizeof(MiddleLatticePlan)));
    G131_CUDA_CHECK(cudaMemcpy(d_plan, &plan, sizeof(MiddleLatticePlan), cudaMemcpyHostToDevice));
    G131_CUDA_CHECK(cudaMalloc(&d_c, vec_bytes));
    G131_CUDA_CHECK(cudaMalloc(&d_xi, vec_bytes));
    G131_CUDA_CHECK(cudaMemcpy(d_c, c_flat.data(), vec_bytes, cudaMemcpyHostToDevice));
    G131_CUDA_CHECK(cudaMemcpy(d_xi, xi_flat.data(), vec_bytes, cudaMemcpyHostToDevice));
    G131_CUDA_CHECK(cudaMalloc(&d_out, sizeof(Complex64) * num_queries));

    const uint32_t tpb = G131_WARPS_PER_BLOCK * 32u;
    const uint32_t blocks = (num_queries + G131_WARPS_PER_BLOCK - 1u) / G131_WARPS_PER_BLOCK;

    G131_CUDA_CHECK(cudaDeviceSynchronize());
    const double t0 = now_sec();
    ecdlp_gauss131_warp_batch_kernel<<<blocks, tpb>>>(d_plan, d_c, d_xi, num_queries, d_out);
    G131_CUDA_CHECK(cudaGetLastError());
    G131_CUDA_CHECK(cudaDeviceSynchronize());
    const double elapsed = now_sec() - t0;
    if (out_kernel_sec) *out_kernel_sec = elapsed;

    G131_CUDA_CHECK(
        cudaMemcpy(out->data(), d_out, sizeof(Complex64) * num_queries, cudaMemcpyDeviceToHost));

    cudaFree(d_out);
    cudaFree(d_xi);
    cudaFree(d_c);
    cudaFree(d_plan);
}

static ecdlp_dyadic::DyadicComplex256 eval_dyadic_warp_striped_host_one(
    const DyadicMiddleLatticePlan &plan, const ecdlp_dyadic::Dyadic256 *c,
    const ecdlp_dyadic::Dyadic256 *xi, bool *out_ovf)
{
    using namespace ecdlp_dyadic;
    const int d = plan.d_total;
    const int k = plan.k_prefix;
    const int l = plan.l_end;
    const int m = plan.m_middle;
    const int s2 = d - l;
    const double r_sq = plan.radius_r * plan.radius_r;

    Dyadic256 c_q[MAX_DIM], xi_q[MAX_DIM];
    for (int i = 0; i < d; ++i) {
        Dyadic256 sc = d256_zero(), sx = d256_zero();
        const Dyadic256 *qc = plan.q_cols + i * MAX_DIM;
        for (int row = 0; row < d; ++row) {
            sc = d256_add(sc, d256_mul(qc[row], c[row]));
            sx = d256_add(sx, d256_mul(qc[row], xi[row]));
        }
        c_q[i] = sc;
        xi_q[i] = sx;
    }

    DyadicComplex256 lane_acc[32];
    for (int ln = 0; ln < 32; ++ln) lane_acc[ln] = dc256_zero();
    uint32_t node_counter = 0;
    bool ovf = false;

    DyadicUpperIter suf_it;
    for (suf_it.init(s2, l, plan.r_gs, plan.r_gs_f64, c_q + l, r_sq); !suf_it.done;
         suf_it.next(plan.r_gs, plan.r_gs_f64, c_q + l)) {
        Dyadic256 v2_sq = d256_zero(), phase_v2 = d256_zero();
        for (int i = 0; i < s2; ++i) {
            v2_sq = d256_add(v2_sq, d256_mul(suf_it.y[i], suf_it.y[i]));
            phase_v2 = d256_add(phase_v2, d256_mul(xi_q[l + i], suf_it.y[i]));
        }
        Dyadic256 c1_shift[MAX_DIM], c0_base[MAX_DIM];
        for (int i = 0; i < m; ++i) {
            Dyadic256 s = c_q[k + i];
            const Dyadic256 *r_row = plan.r_gs + (k + i) * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) {
                s = d256_add(s, d256_mul_i64(r_row[j], int64_t(suf_it.n[j])));
            }
            c1_shift[i] = s;
        }
        for (int i = 0; i < k; ++i) {
            Dyadic256 s = c_q[i];
            const Dyadic256 *r_row = plan.r_gs + i * MAX_DIM + l;
            for (int j = 0; j < s2; ++j) {
                s = d256_add(s, d256_mul_i64(r_row[j], int64_t(suf_it.n[j])));
            }
            c0_base[i] = s;
        }
        const double v2_f = d256_to_double(v2_sq);
        const double mid_rsq = (r_sq - v2_f > 4.0) ? (r_sq - v2_f) : 4.0;

        DyadicLowerIter dual_it;
        for (dual_it.init(k, plan.l0_dual, plan.l0_dual_f64, xi_q, r_sq); !dual_it.done;
             dual_it.next(plan.l0_dual, plan.l0_dual_f64, xi_q)) {
            Dyadic256 w_diff_sq = d256_zero(), base_phase_w = d256_zero();
            for (int i = 0; i < k; ++i) {
                const Dyadic256 df = d256_sub(dual_it.w[i], xi_q[i]);
                w_diff_sq = d256_add(w_diff_sq, d256_mul(df, df));
                base_phase_w = d256_add(base_phase_w, d256_mul(dual_it.w[i], c0_base[i]));
            }
            Dyadic256 alpha_n1[MAX_DIM];
            for (int j = 0; j < m; ++j) {
                Dyadic256 s = d256_zero();
                for (int i = 0; i < k; ++i) {
                    s = d256_add(s, d256_mul(dual_it.w[i], plan.r_gs[i * MAX_DIM + (k + j)]));
                }
                alpha_n1[j] = s;
            }
            const Dyadic256 outer_dec = d256_add(w_diff_sq, v2_sq);
            const Dyadic256 outer_trn = d256_add(base_phase_w, phase_v2);

            DyadicUpperIter mid_it;
            for (mid_it.init(m, k, plan.r_gs, plan.r_gs_f64, c1_shift, mid_rsq); !mid_it.done;
                 mid_it.next(plan.r_gs, plan.r_gs_f64, c1_shift)) {
                const int ln = int(node_counter & 31u);
                ++node_counter;
                Dyadic256 v1_sq = d256_zero(), p1 = d256_zero(), p_n1 = d256_zero();
                for (int j = 0; j < m; ++j) {
                    v1_sq = d256_add(v1_sq, d256_mul(mid_it.y[j], mid_it.y[j]));
                    p1 = d256_add(p1, d256_mul(xi_q[k + j], mid_it.y[j]));
                    p_n1 = d256_add(p_n1, d256_mul_i64(alpha_n1[j], int64_t(mid_it.n[j])));
                }
                const Dyadic256 dec = d256_add(outer_dec, v1_sq);
                const Dyadic256 trn = d256_add(outer_trn, d256_add(p1, p_n1));
                lane_acc[ln] = dc256_add(lane_acc[ln], dc256_polar_exp(dec, trn));
            }
            ovf = ovf || mid_it.ovf;
        }
        ovf = ovf || dual_it.ovf;
    }
    ovf = ovf || suf_it.ovf;
    *out_ovf = ovf;
    if (ovf) return dc256_zero();
    for (int offset = 16; offset > 0; offset >>= 1) {
        for (int ln = 0; ln < offset; ++ln) {
            lane_acc[ln] = dc256_add(lane_acc[ln], lane_acc[ln + offset]);
        }
    }
    return dc256_scale(lane_acc[0], plan.inv_vol0);
}

static void eval_dyadic_gpu_batch(const DyadicMiddleLatticePlan &plan,
                                  const std::vector<ecdlp_dyadic::Dyadic256> &c_flat,
                                  const std::vector<ecdlp_dyadic::Dyadic256> &xi_flat,
                                  uint32_t num_queries,
                                  std::vector<ecdlp_dyadic::DyadicComplex256> *out,
                                  std::vector<uint8_t> *out_ovf, bool host_exec = false)
{
    out->resize(num_queries);
    out_ovf->assign(num_queries, 0u);
    if (num_queries == 0) return;

    if (host_exec) {
        const int d = plan.d_total;
        for (uint32_t q = 0; q < num_queries; ++q) {
            bool ovf = false;
            (*out)[q] = eval_dyadic_warp_striped_host_one(
                plan, c_flat.data() + size_t(q) * d, xi_flat.data() + size_t(q) * d, &ovf);
            (*out_ovf)[q] = ovf ? 1u : 0u;
        }
        return;
    }

    const size_t vec_bytes =
        sizeof(ecdlp_dyadic::Dyadic256) * size_t(num_queries) * size_t(plan.d_total);

    DyadicMiddleLatticePlan *d_plan = nullptr;
    ecdlp_dyadic::Dyadic256 *d_c = nullptr, *d_xi = nullptr;
    ecdlp_dyadic::DyadicComplex256 *d_out = nullptr;
    uint8_t *d_ovf = nullptr;

    G131_CUDA_CHECK(cudaMalloc(&d_plan, sizeof(DyadicMiddleLatticePlan)));
    G131_CUDA_CHECK(
        cudaMemcpy(d_plan, &plan, sizeof(DyadicMiddleLatticePlan), cudaMemcpyHostToDevice));
    G131_CUDA_CHECK(cudaMalloc(&d_c, vec_bytes));
    G131_CUDA_CHECK(cudaMalloc(&d_xi, vec_bytes));
    G131_CUDA_CHECK(cudaMemcpy(d_c, c_flat.data(), vec_bytes, cudaMemcpyHostToDevice));
    G131_CUDA_CHECK(cudaMemcpy(d_xi, xi_flat.data(), vec_bytes, cudaMemcpyHostToDevice));
    G131_CUDA_CHECK(cudaMalloc(&d_out, sizeof(ecdlp_dyadic::DyadicComplex256) * num_queries));
    G131_CUDA_CHECK(cudaMalloc(&d_ovf, sizeof(uint8_t) * num_queries));

    const uint32_t tpb = G131_WARPS_PER_BLOCK * 32u;
    const uint32_t blocks = (num_queries + G131_WARPS_PER_BLOCK - 1u) / G131_WARPS_PER_BLOCK;

    ecdlp_gauss131_dyadic_warp_batch_kernel<<<blocks, tpb>>>(d_plan, d_c, d_xi, num_queries, d_out,
                                                             d_ovf);
    G131_CUDA_CHECK(cudaGetLastError());
    G131_CUDA_CHECK(cudaDeviceSynchronize());

    G131_CUDA_CHECK(cudaMemcpy(out->data(), d_out,
                               sizeof(ecdlp_dyadic::DyadicComplex256) * num_queries,
                               cudaMemcpyDeviceToHost));
    G131_CUDA_CHECK(
        cudaMemcpy(out_ovf->data(), d_ovf, sizeof(uint8_t) * num_queries, cudaMemcpyDeviceToHost));

    cudaFree(d_ovf);
    cudaFree(d_out);
    cudaFree(d_xi);
    cudaFree(d_c);
    cudaFree(d_plan);
}

// ---- Verification data ----
//
// Intended shifts/phases (signed arithmetic, the generator of the Rust reference
// `suite/tests/ecdlp_global_middle_probe.rs`):
//     c_i  = (((q*7 + i*3 + cid) % 11) - 5) * 0.11     in [-0.55, 0.55]
//     xi_i = (((q*5 + i*9 + cid) % 13) - 6) * 0.13     in [-0.78, 0.78]
// and, for the ECC2K-130 block regime (Check 2 / --bench),
//     c_i  = (((q*11 + i*7) % 17) - 8) * 0.07,  xi_i = (((q*13 + i*5) % 19) - 9) * 0.09.
//
// The original harness looped `uint32_t q`, so `(... % 11) - 5` was evaluated modulo 2^32 and
// every residue below 5 wrapped to ~4.29e9: it fed shifts of |c| ~ 4.7e8 and phases of
// |xi| ~ 5.6e8 to both evaluators (Check 2 / --bench likewise, |c| ~ 3.4e8). That data is
// kept byte-for-byte in gen_query_legacy() and reported in the [INFO] blocks of --verify.

static void gen_query_signed(int cid, int q, int d, bool ecc_regime, double *c, double *xi)
{
    for (int i = 0; i < d; ++i) {
        if (ecc_regime) {
            c[i] = double(((q * 11 + i * 7) % 17) - 8) * 0.07;
            xi[i] = double(((q * 13 + i * 5) % 19) - 9) * 0.09;
        } else {
            c[i] = double(((q * 7 + i * 3 + cid) % 11) - 5) * 0.11;
            xi[i] = double(((q * 5 + i * 9 + cid) % 13) - 6) * 0.13;
        }
    }
}

// Byte-exact replica of the original generator with its uint32_t wraparound (see above).
static void gen_query_legacy(int cid, int q, int d, bool ecc_regime, double *c, double *xi)
{
    const uint32_t uq = uint32_t(q);
    for (int i = 0; i < d; ++i) {
        if (ecc_regime) {
            c[i] = double(((uq * 11 + i * 7) % 17) - 8) * 0.07;
            xi[i] = double(((uq * 13 + i * 5) % 19) - 9) * 0.09;
        } else {
            c[i] = double(((uq * 7 + i * 3 + cid) % 11) - 5) * 0.11;
            xi[i] = double(((uq * 5 + i * 9 + cid) % 13) - 6) * 0.13;
        }
    }
}

// Anisotropic Gram-doubled quadratic-phase lattice `cid` of Check 1 (D = 4, 6, 8).
static std::vector<std::vector<double>> build_check1_basis(int cid)
{
    const int s = (cid < 8) ? 2 : (cid < 16) ? 3 : 4;
    std::vector<double> u_w(s), v_w(s);
    std::vector<std::vector<double>> a_mat(s, std::vector<double>(s, 0.0));
    for (int i = 0; i < s; ++i) {
        int mode = (cid + i) % 3;
        u_w[i] = (mode == 0) ? (0.15 + 0.03 * i) : (mode == 1) ? (0.9 + 0.2 * i) : (4.2 + i);
        v_w[i] = 1.0 / u_w[i];
        for (int j = 0; j < s; ++j) {
            a_mat[i][j] = double(((cid + 1) * (3 * i + 5 * j + 7)) % 19 - 9) / 19.0;
        }
    }
    return build_gram_doubled_basis(u_w, v_w, a_mat);
}

// ECC2K-130 block-regime lattice (D = 2 d_blk) of Check 2 / --bench.
static std::vector<std::vector<double>> build_ecc_basis(int d_blk)
{
    std::vector<double> u_w(d_blk), v_w(d_blk);
    std::vector<std::vector<double>> a_mat(d_blk, std::vector<double>(d_blk, 0.0));
    for (int i = 0; i < d_blk; ++i) {
        int j_sc = (i * 13) / d_blk;
        u_w[i] = std::ldexp(1.0, j_sc - 2) / 12.0;
        v_w[i] = 1.0 / u_w[i];
        for (int j = 0; j < d_blk; ++j) {
            a_mat[i][j] = double((17 * (i + 1) * (j + 2) + 31 * i + 13) % 257) / 65537.0;
        }
    }
    return build_gram_doubled_basis(u_w, v_w, a_mat);
}

// Pass/fail tolerance, as |GPU - reference| / (sum of |term|). Measured errors on these inputs
// are at most ~1e-14 (rounding of 1e3..1e6-term sums, device FMA, warp-striped order), so
// this leaves two orders of magnitude; it is NOT relative to |Z|, which cancels to 2e-3
// (Check 1) and 4e-11 (Check 1C) of the term mass.
constexpr double G131_TOL_MASS = 1e-12;

// Aggregated error / term-mass statistics of one batch of checked queries.
struct BatchErr {
    double gh = 0.0;          // GPU vs host odometers (max)
    double gr = 0.0;          // GPU vs recursive middle-band reference (max)
    double hr = 0.0;          // host odometers vs recursive middle-band reference (max)
    double dir_host = 0.0;    // host odometers vs unsplit reference (max)
    double dir_gpu = 0.0;     // GPU vs unsplit reference (max)
    double min_gh = 1e300;    // GPU vs host (min; shows the error is not identically zero)
    double min_mass = 1e300, max_abs_z = 0.0, min_ratio = 1e300;
    uint64_t nodes = 0;
    uint32_t evals = 0, direct_evals = 0, refused = 0;
};

// One batch of queries on one lattice: GPU vs host odometers vs the recursive middle-band
// reference on the first `n_check` queries, plus the exhaustive unsplit reference on the first
// `n_direct <= n_check` of them (it is exponential in D, hence the subset). Every failure is
// printed (at most G131_MAX_FAIL_LINES of them) and counted in *fails.
constexpr int G131_MAX_FAIL_LINES = 12;

static void check_batch(const char *tag, int cid, const MiddleLatticePlan &plan,
                        const std::vector<double> &c_flat, const std::vector<double> &xi_flat,
                        const std::vector<Complex64> &gpu_out, int n_check, int n_direct,
                        int *fails, BatchErr *e)
{
    const int d = plan.d_total;
    const int nq = int(gpu_out.size());
    const int nchk = std::min(n_check, nq);
    for (int q = 0; q < nchk; ++q) {
        const double *cp = c_flat.data() + size_t(q) * d;
        const double *xp = xi_flat.data() + size_t(q) * d;
        EvalStats sh, sr, sd;
        const Complex64 hm = eval_middle_host(plan, cp, xp, &sh);
        const Complex64 hr = eval_middle_recursive_host(plan, cp, xp, &sr);
        const bool do_dir = q < n_direct;
        Complex64 hd = c64_zero();
        if (do_dir) hd = eval_direct_recursive_host(plan, cp, xp, &sd);
        const Complex64 hg = gpu_out[size_t(q)];
        const double mass = std::max(sh.term_mass, std::max(sr.term_mass, sd.term_mass));
        const bool finite =
            c64_finite(hg) && c64_finite(hm) && c64_finite(hr) && c64_finite(hd);
        if (!finite) ++e->refused;
        const bool informative =
            finite && sh.nodes > 0 && sr.nodes > 0 && mass > 0.0 && (!do_dir || sd.nodes > 0);
        double e_gh = 0.0, e_gr = 0.0, e_hr = 0.0, e_dh = 0.0, e_dg = 0.0;
        if (informative) {
            e_gh = c64_dist(hg, hm) / mass;
            e_gr = c64_dist(hg, hr) / mass;
            e_hr = c64_dist(hm, hr) / mass;
            if (do_dir) {
                e_dh = c64_dist(hm, hd) / mass;
                e_dg = c64_dist(hg, hd) / mass;
            }
        }
        const bool ok = informative && e_gh <= G131_TOL_MASS && e_gr <= G131_TOL_MASS &&
                        e_hr <= G131_TOL_MASS && e_dh <= G131_TOL_MASS && e_dg <= G131_TOL_MASS;
        if (!ok) {
            ++*fails;
            if (*fails <= G131_MAX_FAIL_LINES) {
                std::printf("    FAIL %s cid=%d q=%d d=%d k=%d m=%d l=%d: gpu=(%.9g,%.9g) "
                            "host=(%.9g,%.9g) ref=(%.9g,%.9g) direct=(%.9g,%.9g)%s mass=%.3e "
                            "err/mass gpu-host=%.3e gpu-ref=%.3e host-ref=%.3e host-direct=%.3e "
                            "gpu-direct=%.3e\n",
                            tag, cid, q, d, plan.k_prefix, plan.m_middle, plan.l_end, hg.re, hg.im,
                            hm.re, hm.im, hr.re, hr.im, hd.re, hd.im, do_dir ? "" : "(n/a)",
                            mass, e_gh, e_gr, e_hr, e_dh, e_dg);
            }
        }
        e->gh = std::max(e->gh, e_gh);
        e->gr = std::max(e->gr, e_gr);
        e->hr = std::max(e->hr, e_hr);
        e->dir_host = std::max(e->dir_host, e_dh);
        e->dir_gpu = std::max(e->dir_gpu, e_dg);
        e->nodes += sh.nodes;
        ++e->evals;
        if (do_dir) ++e->direct_evals;
        if (informative) {
            e->min_gh = std::min(e->min_gh, e_gh);
            e->min_mass = std::min(e->min_mass, mass);
            e->max_abs_z = std::max(e->max_abs_z, c64_abs(hr));
            e->min_ratio = std::min(e->min_ratio, c64_abs(hr) / mass);
        }
    }
}

static void dyadic_direct_enum_rec(const DyadicMiddleLatticePlan &p, int i, double rem,
                                   const ecdlp_dyadic::Dyadic256 *c_q,
                                   const ecdlp_dyadic::Dyadic256 *xi_q, int64_t *n,
                                   ecdlp_dyadic::DyadicComplex256 *acc, EvalStats *st)
{
    using namespace ecdlp_dyadic;
    if (i < 0) {
        Dyadic256 nsq = d256_zero(), turns = d256_zero();
        for (int j = 0; j < p.d_total; ++j) {
            Dyadic256 y = c_q[j];
            for (int t = j; t < p.d_total; ++t) {
                y = d256_add(y, d256_mul_i64(p.r_gs[j * MAX_DIM + t], n[t]));
            }
            nsq = d256_add(nsq, d256_mul(y, y));
            turns = d256_add(turns, d256_mul(xi_q[j], y));
        }
        *acc = dc256_add(*acc, dc256_polar_exp(nsq, turns));
        ++st->nodes;
        st->term_mass += std::exp(-G131_PI * d256_to_double(nsq));
        return;
    }
    Dyadic256 partial = c_q[i];
    for (int j = i + 1; j < p.d_total; ++j) {
        partial = d256_add(partial, d256_mul_i64(p.r_gs[i * MAX_DIM + j], n[j]));
    }
    const double diag_f = p.r_gs_f64[i * MAX_DIM + i];
    const Dyadic256 diag_d = p.r_gs[i * MAX_DIM + i];
    const double rad = std::sqrt(rem > 0.0 ? rem : 0.0) / diag_f;
    int lo = 0, hi = -1;
    if (!dyadic_idx_interval(partial, diag_d, diag_f, rad, &lo, &hi)) {
        st->index_overflow = true;
        return;
    }
    for (int ni = lo; ni <= hi; ++ni) {
        const Dyadic256 yi = d256_add(partial, d256_mul_i64(diag_d, int64_t(ni)));
        const double yf = d256_to_double(yi);
        const double next_rem = rem - yf * yf;
        if (next_rem >= -1e-11) {
            n[i] = int64_t(ni);
            dyadic_direct_enum_rec(p, i - 1, next_rem > 0.0 ? next_rem : 0.0, c_q, xi_q, n, acc, st);
        }
    }
}

static ecdlp_dyadic::DyadicComplex256 eval_dyadic_direct_recursive_host(
    const DyadicMiddleLatticePlan &plan, const ecdlp_dyadic::Dyadic256 *c,
    const ecdlp_dyadic::Dyadic256 *xi, EvalStats *st)
{
    using namespace ecdlp_dyadic;
    const int d = plan.d_total;
    Dyadic256 c_q[MAX_DIM], xi_q[MAX_DIM];
    for (int i = 0; i < d; ++i) {
        Dyadic256 sc = d256_zero(), sx = d256_zero();
        for (int row = 0; row < d; ++row) {
            sc = d256_add(sc, d256_mul(plan.q_cols[i * MAX_DIM + row], c[row]));
            sx = d256_add(sx, d256_mul(plan.q_cols[i * MAX_DIM + row], xi[row]));
        }
        c_q[i] = sc;
        xi_q[i] = sx;
    }
    int64_t n[MAX_DIM] = {0};
    DyadicComplex256 acc = dc256_zero();
    *st = EvalStats{};
    dyadic_direct_enum_rec(plan, d - 1, plan.radius_r * plan.radius_r, c_q, xi_q, n, &acc, st);
    return acc;
}

static double dc256_dist(ecdlp_dyadic::DyadicComplex256 a, ecdlp_dyadic::DyadicComplex256 b)
{
    using namespace ecdlp_dyadic;
    const double dr = d256_to_double(d256_sub(a.re, b.re));
    const double di = d256_to_double(d256_sub(a.im, b.im));
    return std::hypot(dr, di);
}

static int run_verify(int device, bool allow_6000, bool verbose, bool full, bool host_exec)
{
    if (host_exec) {
        std::printf("ecdlp-gauss131 --verify [execution_mode=host_shared_kernel, gpu_devices=0]\n");
    } else {
        G131_CUDA_CHECK(cudaSetDevice(device));
        cudaDeviceProp prop{};
        G131_CUDA_CHECK(cudaGetDeviceProperties(&prop, device));
        if (!allow_6000 && std::strstr(prop.name, "6000") != nullptr) {
            std::fprintf(stderr,
                         "Refusing to run on %s (--device %d) without --allow-6000; pass --device 1 "
                         "for RTX PRO 4500.\n",
                         prop.name, device);
            return 2;
        }
        std::printf("ecdlp-gauss131 --verify on GPU %d: %s (sm_%d%d, %d SMs)\n", device, prop.name,
                    prop.major, prop.minor, prop.multiProcessorCount);
    }

    int fails = 0;
    const double t0 = now_sec();

    // ---- Check 0: the plan itself (shared by every evaluator below, so it is never ----
    // ---- cross-checked by host/GPU/direct agreement and must be validated directly). ----
    {
        double max_res = 0.0;
        int bad = 0, n_lat = 0;
        for (int cid = 0; cid < 24; ++cid) {
            auto basis = build_check1_basis(cid);
            MiddleLatticePlan plan = prepare_middle_lattice_plan(basis, 4.5);
            double res = 0.0;
            if (!plan_integrity_ok(basis, plan, &res)) ++bad;
            max_res = std::max(max_res, res);
            ++n_lat;
        }
        for (int d_blk : {10, 12}) {
            auto basis = build_ecc_basis(d_blk);
            MiddleLatticePlan plan = prepare_middle_lattice_plan(basis, 4.0);
            double res = 0.0;
            if (!plan_integrity_ok(basis, plan, &res)) ++bad;
            max_res = std::max(max_res, res);
            ++n_lat;
        }
        const bool ok = bad == 0;
        if (!ok) ++fails;
        std::printf("  [%s] Check 0 (plan integrity on %d lattices: LLL basis = B*U, U integer, "
                    "|det U| = 1; B_red = Q*R, Q^T Q = I): max residual %.2e, %d bad\n",
                    ok ? "PASS" : "FAIL", n_lat, max_res, bad);
    }

    // ---- Check 1: intended data. 24 anisotropic Gram-doubled lattices (D = 4, 6, 8) x 32 ----
    // ---- queries = 768 evaluations: GPU vs host odometers vs recursive reference on all, ----
    // ---- plus the exhaustive unsplit enumeration (all queries for D <= 6; at D = 8 only ----
    // ---- the first query unless --full, it is exponential in D). Metric: error / term mass. ----
    BatchErr e1{};
    int n_direct_d8 = 0;
    for (int cid = 0; cid < 24; ++cid) {
        const int d = (cid < 8) ? 4 : (cid < 16) ? 6 : 8;
        MiddleLatticePlan plan = prepare_middle_lattice_plan(build_check1_basis(cid), 4.5);
        const int nq = 32;
        const int n_direct = (d <= 6 || full) ? nq : 1;
        n_direct_d8 = (d == 8) ? n_direct : n_direct_d8;
        std::vector<double> c_flat(size_t(nq) * d), xi_flat(size_t(nq) * d);
        for (int q = 0; q < nq; ++q) {
            gen_query_signed(cid, q, d, false, c_flat.data() + size_t(q) * d,
                             xi_flat.data() + size_t(q) * d);
        }
        std::vector<Complex64> gpu_out;
        eval_middle_gpu_batch(plan, c_flat, xi_flat, uint32_t(nq), &gpu_out, nullptr, host_exec);
        BatchErr l{};
        check_batch("Check 1", cid, plan, c_flat, xi_flat, gpu_out, nq, n_direct, &fails, &l);
        if (verbose) {
            std::printf("    cid=%2d d=%d k=%d m=%d l=%d: err/mass gpu-host=%.2e gpu-ref=%.2e "
                        "host-ref=%.2e host-direct=%.2e; min_mass=%.3e mid-nodes/eval=%.0f\n",
                        cid, d, plan.k_prefix, plan.m_middle, plan.l_end, l.gh, l.gr, l.hr,
                        l.dir_host, l.min_mass, double(l.nodes) / double(nq));
        }
        e1.gh = std::max(e1.gh, l.gh);
        e1.gr = std::max(e1.gr, l.gr);
        e1.hr = std::max(e1.hr, l.hr);
        e1.dir_host = std::max(e1.dir_host, l.dir_host);
        e1.dir_gpu = std::max(e1.dir_gpu, l.dir_gpu);
        e1.min_gh = std::min(e1.min_gh, l.min_gh);
        e1.min_mass = std::min(e1.min_mass, l.min_mass);
        e1.max_abs_z = std::max(e1.max_abs_z, l.max_abs_z);
        e1.min_ratio = std::min(e1.min_ratio, l.min_ratio);
        e1.nodes += l.nodes;
        e1.evals += l.evals;
        e1.direct_evals += l.direct_evals;
        e1.refused += l.refused;
    }
    {
        const bool ok = e1.gh <= G131_TOL_MASS && e1.gr <= G131_TOL_MASS &&
                        e1.hr <= G131_TOL_MASS && e1.dir_host <= G131_TOL_MASS &&
                        e1.dir_gpu <= G131_TOL_MASS && e1.refused == 0 &&
                        e1.direct_evals == 512 + 8 * uint32_t(n_direct_d8);
        if (!ok) ++fails;
        std::printf("  [%s] Check 1 (24 anisotropic lattices D=4,6,8 x 32 intended queries = %u "
                    "evals), error / term mass (tol %.0e):\n"
                    "         max GPU-vs-host=%.2e, GPU-vs-ref=%.2e, host-vs-ref=%.2e; "
                    "unsplit direct on %u evals: host-vs-direct=%.2e, GPU-vs-direct=%.2e;\n"
                    "         max|Z|=%.3e, min |Z|/mass=%.2e, mid-nodes/eval=%.0f, refused=%u\n",
                    ok ? "PASS" : "FAIL", e1.evals, G131_TOL_MASS, e1.gh, e1.gr, e1.hr,
                    e1.direct_evals, e1.dir_host, e1.dir_gpu, e1.max_abs_z, e1.min_ratio,
                    double(e1.nodes) / double(e1.evals), e1.refused);
    }

    // ---- Check 1C: cancellation. Same lattices and shifts, phases chosen so that the ----
    // ---- middle-band terms alternate in sign along every middle coordinate (theta_4- ----
    // ---- like): |Z| is a small fraction of the term mass, so an error relative to |Z| ----
    // ---- would be meaningless while error / term mass stays sound. ----
    BatchErr e1c{};
    for (int cid = 0; cid < 24; ++cid) {
        const int d = (cid < 8) ? 4 : (cid < 16) ? 6 : 8;
        MiddleLatticePlan plan = prepare_middle_lattice_plan(build_check1_basis(cid), 4.5);
        const int k = plan.k_prefix, m = plan.m_middle;
        // R_11^T x = 1 (forward substitution) => <xi_q, R_11 e_j> = 1/2 for every middle j.
        double x[MAX_DIM];
        for (int i = 0; i < m; ++i) {
            double s = 1.0;
            for (int j = 0; j < i; ++j) s -= plan.r_gs[(k + j) * MAX_DIM + (k + i)] * x[j];
            x[i] = s / plan.r_gs[(k + i) * MAX_DIM + (k + i)];
        }
        const int nq = 8;
        const int n_direct = (d <= 6 || full) ? nq : 0;
        std::vector<double> c_flat(size_t(nq) * d), xi_flat(size_t(nq) * d);
        for (int q = 0; q < nq; ++q) {
            double *cp = c_flat.data() + size_t(q) * d;
            double *xp = xi_flat.data() + size_t(q) * d;
            gen_query_signed(cid, 2 * q + 1, d, false, cp, xp);
            double xi_q[MAX_DIM];
            for (int i = 0; i < d; ++i) xi_q[i] = (i >= k && i < k + m) ? 0.5 * x[i - k] : 0.0;
            for (int row = 0; row < d; ++row) {
                double s = 0.0;
                for (int i = 0; i < d; ++i) s += plan.q_cols[i * MAX_DIM + row] * xi_q[i];
                xp[row] = s;
            }
        }
        std::vector<Complex64> gpu_out;
        eval_middle_gpu_batch(plan, c_flat, xi_flat, uint32_t(nq), &gpu_out, nullptr, host_exec);
        BatchErr l{};
        check_batch("Check 1C", cid, plan, c_flat, xi_flat, gpu_out, nq, n_direct, &fails, &l);
        if (verbose) {
            std::printf("    cid=%2d d=%d k=%d m=%d l=%d: err/mass gpu-host=%.2e gpu-ref=%.2e "
                        "host-ref=%.2e host-direct=%.2e; |Z|/mass=%.2e\n",
                        cid, d, plan.k_prefix, plan.m_middle, plan.l_end, l.gh, l.gr, l.hr,
                        l.dir_host, l.min_ratio);
        }
        e1c.gh = std::max(e1c.gh, l.gh);
        e1c.gr = std::max(e1c.gr, l.gr);
        e1c.hr = std::max(e1c.hr, l.hr);
        e1c.dir_host = std::max(e1c.dir_host, l.dir_host);
        e1c.dir_gpu = std::max(e1c.dir_gpu, l.dir_gpu);
        e1c.min_ratio = std::min(e1c.min_ratio, l.min_ratio);
        e1c.evals += l.evals;
        e1c.direct_evals += l.direct_evals;
        e1c.refused += l.refused;
    }
    {
        const bool ok = e1c.gh <= G131_TOL_MASS && e1c.gr <= G131_TOL_MASS &&
                        e1c.hr <= G131_TOL_MASS && e1c.dir_host <= G131_TOL_MASS &&
                        e1c.dir_gpu <= G131_TOL_MASS && e1c.refused == 0;
        if (!ok) ++fails;
        std::printf("  [%s] Check 1C (cancellation: same lattices, alternating-sign middle "
                    "phases, %u evals), error / term mass (tol %.0e):\n"
                    "         max GPU-vs-host=%.2e, GPU-vs-ref=%.2e, host-vs-ref=%.2e; "
                    "unsplit direct on %u evals: host-vs-direct=%.2e, GPU-vs-direct=%.2e; "
                    "min |Z|/mass=%.2e\n",
                    ok ? "PASS" : "FAIL", e1c.evals, G131_TOL_MASS, e1c.gh, e1c.gr, e1c.hr,
                    e1c.direct_evals, e1c.dir_host, e1c.dir_gpu, e1c.min_ratio);
    }

    // ---- Check 2: ECC2K-130 block regime d=10 (D=20 -> m_mid=6) and d=12 (D=24 -> m_mid=8) ----
    // ---- on intended data. The GPU-vs-host error is non-zero by construction: the warp ----
    // ---- stripes the accumulation over 32 lanes + a shuffle tree, the host sums ----
    // ---- sequentially, and the device contracts products into FMAs. ----
    for (int d_blk : {10, 12}) {
        const int full_d = 2 * d_blk;
        MiddleLatticePlan plan = prepare_middle_lattice_plan(build_ecc_basis(d_blk), 4.0);
        const int nq = 256, nchk = full ? 256 : 32;
        std::vector<double> c_flat(size_t(nq) * full_d), xi_flat(size_t(nq) * full_d);
        for (int q = 0; q < nq; ++q) {
            gen_query_signed(0, q, full_d, true, c_flat.data() + size_t(q) * full_d,
                             xi_flat.data() + size_t(q) * full_d);
        }
        std::vector<Complex64> gpu_out;
        eval_middle_gpu_batch(plan, c_flat, xi_flat, uint32_t(nq), &gpu_out, nullptr, host_exec);
        uint32_t zero = 0, nonfinite = 0;
        for (int q = 0; q < nq; ++q) {
            if (!c64_finite(gpu_out[size_t(q)])) ++nonfinite;
            else if (gpu_out[size_t(q)].re == 0.0 && gpu_out[size_t(q)].im == 0.0) ++zero;
        }
        const int fails_before = fails;
        BatchErr e2{};
        check_batch("Check 2", 0, plan, c_flat, xi_flat, gpu_out, nchk, 0, &fails, &e2);
        const double hkz_bits = double(d_blk + 1) * std::log2(double(d_blk + 1));
        const double mid_bits = std::log2(plan.integer_cost_bound);
        const bool ok = fails == fails_before && nonfinite == 0 && zero == 0 && e2.min_gh > 0.0 &&
                        e2.max_abs_z > 0.0 && plan.m_middle < full_d;
        if (!ok) ++fails;
        std::printf("  [%s] Check 2 (ECC2K-130 d=%d, D=%d -> k=%d, m_mid=%d, l=%d): "
                    "cost=2^%.2f vs HKZ 2^%.2f (%+.2f bits saved)\n"
                    "         %u checked queries, error / term mass: GPU-vs-host max=%.2e "
                    "min=%.2e (nonzero: warp-striped summation order + device FMA), "
                    "GPU-vs-ref=%.2e, host-vs-ref=%.2e; max|Z|=%.4g, mid-nodes/eval=%.0f; "
                    "zero=%u non-finite=%u of %d\n",
                    ok ? "PASS" : "FAIL", d_blk, full_d, plan.k_prefix, plan.m_middle,
                    plan.l_end, mid_bits, hkz_bits, hkz_bits - mid_bits, e2.evals, e2.gh,
                    e2.min_gh, e2.gr, e2.hr, e2.max_abs_z,
                    double(e2.nodes) / double(e2.evals), zero, nonfinite, nq);
    }

    // ---- Check 3: 256-bit Dyadic Fixed-Point (Q64.192) kernel & host verification ----
    // 3A: Intended & legacy |c| ~ 4.7e8, |xi| ~ 5.6e8 queries (where f64 loses ~20 turns of
    //     phase): Dyadic256 warp kernel vs Dyadic256 odometer vs unsplit Q64.192 direct sum,
    //     plus stability under a 2^-100 perturbation of c.
    // 3B: Deep cancellation past f64 epsilon (|Z| / mass < 1e-22, 7 orders of magnitude below
    //     2^-53) verified against unsplit Q64.192 direct enumeration.
    {
        using namespace ecdlp_dyadic;
        double max_dy_gh = 0.0, max_dy_dir = 0.0, max_leg_gh = 0.0, max_leg_pert = 0.0;
        uint32_t dy_evals = 0, leg_inf = 0;

        for (int cid = 0; cid < 8; ++cid) {
            const int d = 4;
            MiddleLatticePlan plan = prepare_middle_lattice_plan(build_check1_basis(cid), 5.5);
            DyadicMiddleLatticePlan dplan = prepare_dyadic_middle_lattice_plan(plan);
            const int nq = 4;
            std::vector<Dyadic256> c_dy(size_t(nq) * d), xi_dy(size_t(nq) * d);
            for (int q = 0; q < nq; ++q) {
                double cf[MAX_DIM], xif[MAX_DIM];
                gen_query_signed(cid, q, d, false, cf, xif);
                for (int i = 0; i < d; ++i) {
                    c_dy[size_t(q) * d + i] = d256_from_double(cf[i]);
                    xi_dy[size_t(q) * d + i] = d256_from_double(xif[i]);
                }
            }
            std::vector<DyadicComplex256> dy_out;
            std::vector<uint8_t> dy_ovf;
            eval_dyadic_gpu_batch(dplan, c_dy, xi_dy, uint32_t(nq), &dy_out, &dy_ovf, host_exec);
            for (int q = 0; q < nq; ++q) {
                EvalStats sh, sd;
                const DyadicComplex256 hm =
                    eval_dyadic_host(dplan, c_dy.data() + size_t(q) * d,
                                     xi_dy.data() + size_t(q) * d, &sh);
                const DyadicComplex256 hd =
                    eval_dyadic_direct_recursive_host(dplan, c_dy.data() + size_t(q) * d,
                                                      xi_dy.data() + size_t(q) * d, &sd);
                const double mass = std::max(sh.term_mass, sd.term_mass);
                if (mass > 0.0 && !dy_ovf[q] && !sh.index_overflow) {
                    max_dy_gh = std::max(max_dy_gh, dc256_dist(dy_out[q], hm) / mass);
                    // Partial-Poisson truncation tail at R=4.5 is exp(-pi * 20.25) ~ 2.4e-28.
                    max_dy_dir = std::max(max_dy_dir, dc256_dist(dy_out[q], hd) / mass);
                    ++dy_evals;
                }
            }

            // Legacy large-shift queries (|c| ~ 4.7e8, |xi| ~ 5.6e8):
            std::vector<Dyadic256> cl_dy(size_t(nq) * d), xil_dy(size_t(nq) * d);
            for (int q = 0; q < nq; ++q) {
                double cf[MAX_DIM], xif[MAX_DIM];
                gen_query_legacy(cid, q, d, false, cf, xif);
                for (int i = 0; i < d; ++i) {
                    cl_dy[size_t(q) * d + i] = d256_from_double(cf[i]);
                    xil_dy[size_t(q) * d + i] = d256_from_double(xif[i]);
                }
            }
            eval_dyadic_gpu_batch(dplan, cl_dy, xil_dy, uint32_t(nq), &dy_out, &dy_ovf, host_exec);
            // 2^-100 perturbation in Q64.192 = bit 92 (limb w1 bit 28):
            const Dyadic256 eps_2m100{0ULL, 1ULL << 28, 0ULL, 0ULL};
            for (int q = 0; q < nq; ++q) {
                EvalStats sh, sp;
                const Dyadic256 *cp = cl_dy.data() + size_t(q) * d;
                const Dyadic256 *xp = xil_dy.data() + size_t(q) * d;
                const DyadicComplex256 hm = eval_dyadic_host(dplan, cp, xp, &sh);
                if (dy_ovf[q] || sh.index_overflow || sh.term_mass <= 0.0) continue;
                std::vector<Dyadic256> cp_pert(d);
                for (int i = 0; i < d; ++i) cp_pert[i] = d256_add(cp[i], eps_2m100);
                const DyadicComplex256 hp = eval_dyadic_host(dplan, cp_pert.data(), xp, &sp);
                if (sp.index_overflow) continue;
                max_leg_gh = std::max(max_leg_gh, dc256_dist(dy_out[q], hm) / sh.term_mass);
                max_leg_pert = std::max(max_leg_pert, dc256_dist(hp, hm) / sh.term_mass);
                ++leg_inf;
            }
        }

        // 3B: Deep cancellation on an orthogonal lattice with R=6.0 (exp(-pi*36) ~ 7e-50)
        // where shift c = (0.5 + 2^-85, 0, ...) pairs n and -1-n with phase 1/2 along axis 0:
        // every pair cancels to O(2^-85) ~ 2.6e-26 of mass, 10 orders below f64 epsilon!
        std::vector<std::vector<double>> orth_b(4, std::vector<double>(4, 0.0));
        orth_b[0][0] = 0.85; orth_b[1][1] = 1.15; orth_b[2][2] = 1.35; orth_b[3][3] = 1.65;
        MiddleLatticePlan cplan = prepare_middle_lattice_plan(orth_b, 6.0);
        DyadicMiddleLatticePlan dcplan = prepare_dyadic_middle_lattice_plan(cplan);
        // Find smallest-norm column axis in Q-frame; set c_q = (0.5*diag0 + 2^-85, 0, 0, 0)
        // and xi_q = (0.5 / diag0, 0, 0, 0) so n0 = -1 and n0 = 0 cancel to O(2^-85)!
        const Dyadic256 diag0 = dcplan.r_gs[0];
        const Dyadic256 half{0ULL, 0ULL, 1ULL << 63, 0ULL};
        const Dyadic256 eps_2m85{0ULL, 1ULL << 43, 0ULL, 0ULL}; // 2^(43+64-192) = 2^-85
        Dyadic256 cq_can[4] = {d256_add(d256_mul(diag0, half), eps_2m85),
                               d256_zero(), d256_zero(), d256_zero()};
        Dyadic256 xiq_can[4] = {d256_div(half, diag0),
                                d256_zero(), d256_zero(), d256_zero()};
        // Map back c = Q * cq_can, xi = Q * xiq_can:
        std::vector<Dyadic256> c_can(4, d256_zero()), xi_can(4, d256_zero());
        std::vector<double> cf_can(4, 0.0), xif_can(4, 0.0);
        for (int row = 0; row < 4; ++row) {
            for (int col = 0; col < 4; ++col) {
                c_can[row] =
                    d256_add(c_can[row], d256_mul(dcplan.q_cols[col * MAX_DIM + row], cq_can[col]));
                xi_can[row] = d256_add(
                    xi_can[row], d256_mul(dcplan.q_cols[col * MAX_DIM + row], xiq_can[col]));
            }
            cf_can[row] = d256_to_double(c_can[row]);
            xif_can[row] = d256_to_double(xi_can[row]);
        }
        std::vector<DyadicComplex256> dy_can_out;
        std::vector<uint8_t> dy_can_ovf;
        eval_dyadic_gpu_batch(dcplan, c_can, xi_can, 1u, &dy_can_out, &dy_can_ovf, host_exec);
        EvalStats sd_can{};
        const DyadicComplex256 hd_can =
            eval_dyadic_direct_recursive_host(dcplan, c_can.data(), xi_can.data(), &sd_can);
        const Complex64 f64_can = eval_middle_host(cplan, cf_can.data(), xif_can.data());
        const double z_can_abs =
            std::hypot(d256_to_double(hd_can.re), d256_to_double(hd_can.im));
        const double dy_can_rel_z = dc256_dist(dy_can_out[0], hd_can) / z_can_abs;
        const double f64_can_rel_z =
            std::hypot(f64_can.re - d256_to_double(hd_can.re),
                       f64_can.im - d256_to_double(hd_can.im)) /
            z_can_abs;

        const bool ok = dy_evals == 32 && leg_inf > 0 && max_dy_gh <= 1e-50 &&
                        max_dy_dir <= 1e-24 && max_leg_gh <= 1e-50 && max_leg_pert <= 1e-18 &&
                        z_can_abs > 0.0 && z_can_abs / sd_can.term_mass < 1e-22 &&
                        dy_can_rel_z <= 1e-20;
        if (!ok) ++fails;
        std::printf(
            "  [%s] Check 3 (256-bit Q64.192 Dyadic kernel & host, %u intended + %u legacy |c|~4.7e8 "
            "+ deep cancellation):\n"
            "         intended: GPU-vs-host=%.2e, GPU-vs-direct=%.2e (R=5.5 Poisson tail);\n"
            "         legacy |c|~4.7e8,|xi|~5.6e8: GPU-vs-host=%.2e, 2^-100 shift-pert=%.2e;\n"
            "         deep cancellation (|Z|/mass=%.2e): Dyadic rel-err on Z=%.2e (f64 rel-err=%.2e)\n",
            ok ? "PASS" : "FAIL", dy_evals, leg_inf, max_dy_gh, max_dy_dir, max_leg_gh,
            max_leg_pert, z_can_abs / sd_can.term_mass, dy_can_rel_z, f64_can_rel_z);
    }

    // ---- [INFO] Legacy data: what the original harness actually fed both evaluators ----
    // ---- (its `uint32_t q` generator, see above). NOT a pass/fail criterion. ----
    {
        double max_gap = 0.0, max_self = 0.0, sum_gap = 0.0, sum_self = 0.0;
        const int nq_l = 4;
        uint32_t n_inf = 0, refused_h = 0, refused_g = 0;
        for (int cid = 0; cid < 24; ++cid) {
            const int d = (cid < 8) ? 4 : (cid < 16) ? 6 : 8;
            MiddleLatticePlan plan = prepare_middle_lattice_plan(build_check1_basis(cid), 4.5);
            const int nq = nq_l;
            std::vector<double> c_flat(size_t(nq) * d), xi_flat(size_t(nq) * d);
            for (int q = 0; q < nq; ++q) {
                gen_query_legacy(cid, q, d, false, c_flat.data() + size_t(q) * d,
                                 xi_flat.data() + size_t(q) * d);
            }
            std::vector<Complex64> gpu_out;
            eval_middle_gpu_batch(plan, c_flat, xi_flat, uint32_t(nq), &gpu_out, nullptr,
                                  host_exec);
            for (int q = 0; q < nq; ++q) {
                const double *cp = c_flat.data() + size_t(q) * d;
                const double *xp = xi_flat.data() + size_t(q) * d;
                EvalStats sh;
                const Complex64 hm = eval_middle_host(plan, cp, xp, &sh);
                if (sh.index_overflow) ++refused_h;
                if (!c64_finite(gpu_out[size_t(q)])) ++refused_g;
                if (!c64_finite(hm) || !c64_finite(gpu_out[size_t(q)]) || sh.term_mass <= 0.0) {
                    continue;
                }
                std::vector<double> cp_up(cp, cp + d), cp_dn(cp, cp + d);
                for (int i = 0; i < d; ++i) {
                    cp_up[i] = std::nextafter(cp[i], HUGE_VAL);
                    cp_dn[i] = std::nextafter(cp[i], -HUGE_VAL);
                }
                const Complex64 hu = eval_middle_host(plan, cp_up.data(), xp);
                const Complex64 hd = eval_middle_host(plan, cp_dn.data(), xp);
                if (!c64_finite(hu) || !c64_finite(hd)) continue;
                const double gap = c64_dist(gpu_out[size_t(q)], hm) / sh.term_mass;
                const double self =
                    std::max(c64_dist(hu, hm), c64_dist(hd, hm)) / sh.term_mass;
                max_gap = std::max(max_gap, gap);
                max_self = std::max(max_self, self);
                sum_gap += gap;
                sum_self += self;
                ++n_inf;
            }
        }
        std::printf("  [INFO] Legacy f64 data (kept byte-for-byte, NOT an f64 criterion).\n"
                    "         Check 1L (24 lattices x 4 legacy queries): |GPU-host| / term mass "
                    "max=%.2f mean=%.2f; f64 host 1-ulp shift change: max=%.2f mean=%.2f.\n"
                    "         Refused (|n| >= 2^31-2, reported as NaN): host=%u GPU=%u; "
                    "informative evals=%u of %u.\n",
                    max_gap, n_inf ? sum_gap / double(n_inf) : 0.0, max_self,
                    n_inf ? sum_self / double(n_inf) : 0.0, refused_h, refused_g, n_inf,
                    24u * uint32_t(nq_l));
    }
    for (int d_blk : {10, 12}) {
        const int full_d = 2 * d_blk;
        MiddleLatticePlan plan = prepare_middle_lattice_plan(build_ecc_basis(d_blk), 4.0);
        const int nq = 256;
        std::vector<double> c_flat(size_t(nq) * full_d), xi_flat(size_t(nq) * full_d);
        for (int q = 0; q < nq; ++q) {
            gen_query_legacy(0, q, full_d, true, c_flat.data() + size_t(q) * full_d,
                             xi_flat.data() + size_t(q) * full_d);
        }
        std::vector<Complex64> gpu_out;
        eval_middle_gpu_batch(plan, c_flat, xi_flat, uint32_t(nq), &gpu_out, nullptr, host_exec);
        uint32_t hz = 0, gz = 0, h_ref = 0, g_ref = 0, d_ref_pts = 0;
        uint64_t nodes = 0;
        const int nq_unsplit = 4;
        for (int q = 0; q < nq; ++q) {
            EvalStats sh;
            const Complex64 hm =
                eval_middle_host(plan, c_flat.data() + size_t(q) * full_d,
                                 xi_flat.data() + size_t(q) * full_d, &sh);
            if (sh.index_overflow) ++h_ref;
            else if (hm.re == 0.0 && hm.im == 0.0) ++hz;
            if (!c64_finite(gpu_out[size_t(q)])) ++g_ref;
            else if (gpu_out[size_t(q)].re == 0.0 && gpu_out[size_t(q)].im == 0.0) ++gz;
            nodes += sh.nodes;
            if (q < nq_unsplit) {
                EvalStats sd;
                eval_direct_recursive_host(plan, c_flat.data() + size_t(q) * full_d,
                                           xi_flat.data() + size_t(q) * full_d, &sd);
                d_ref_pts += uint32_t(sd.nodes);
            }
        }
        std::printf("  [INFO] Check 2L (legacy Check-2 data, D=%d): host exactly (0,0) on %u/%u "
                    "queries, GPU exactly (0,0) on %u/%u; middle nodes total=%llu; unsplit 64-bit "
                    "reference on the first %d queries: %u lattice points in the ball; refused "
                    "host=%u GPU=%u.\n",
                    full_d, hz, nq, gz, nq, (unsigned long long)nodes, nq_unsplit, d_ref_pts,
                    h_ref, g_ref);
    }

    std::printf("Verification summary: %s (%d failures, %.1f s)\n",
                fails == 0 ? "ALL PASSED" : "FAILED", fails, now_sec() - t0);
    return fails == 0 ? 0 : 1;
}

static int run_bench(int device, bool allow_6000, bool host_exec)
{
    if (host_exec) {
        std::printf("ecdlp-gauss131 --bench [execution_mode=host_shared_kernel, gpu_devices=0]\n");
    } else {
        G131_CUDA_CHECK(cudaSetDevice(device));
        cudaDeviceProp prop{};
        G131_CUDA_CHECK(cudaGetDeviceProperties(&prop, device));
        if (!allow_6000 && std::strstr(prop.name, "6000") != nullptr) {
            std::fprintf(stderr, "Refusing to benchmark on %s without --allow-6000.\n", prop.name);
            return 2;
        }
        std::printf("ecdlp-gauss131 --bench on GPU %d: %s (sm_%d%d, %d SMs)\n", device, prop.name,
                    prop.major, prop.minor, prop.multiProcessorCount);
    }

    for (int d_blk : {6, 10, 12}) {
        const int full_d = 2 * d_blk;
        MiddleLatticePlan plan = prepare_middle_lattice_plan(build_ecc_basis(d_blk), 4.0);

        const uint32_t nq = host_exec ? 128u : ((d_blk <= 10) ? 16384u : 4096u);
        std::vector<double> c_flat(size_t(nq) * full_d), xi_flat(size_t(nq) * full_d);
        for (int q = 0; q < int(nq); ++q) {
            gen_query_signed(0, q, full_d, true, c_flat.data() + size_t(q) * full_d,
                             xi_flat.data() + size_t(q) * full_d);
        }

        uint64_t host_nodes = 0;
        const uint32_t host_q = 32;
        const double th0 = now_sec();
        double host_sink = 0.0;
        for (int q = 0; q < int(host_q); ++q) {
            EvalStats st;
            Complex64 z = eval_middle_host(plan, c_flat.data() + size_t(q) * full_d,
                                           xi_flat.data() + size_t(q) * full_d, &st);
            if (st.index_overflow) std::fprintf(stderr, "bench: host query %d refused\n", q);
            host_nodes += st.nodes;
            host_sink += z.re;
        }
        const double host_sec = now_sec() - th0;
        const double avg_nodes = double(host_nodes) / double(host_q);
        const double host_qps = double(host_q) / host_sec;

        std::vector<Complex64> gpu_out;
        eval_middle_gpu_batch(plan, c_flat, xi_flat, nq, &gpu_out, nullptr, host_exec);
        double ksec = 0.0;
        eval_middle_gpu_batch(plan, c_flat, xi_flat, nq, &gpu_out, &ksec, host_exec);
        uint32_t nonfinite = 0;
        for (uint32_t q = 0; q < nq; ++q) {
            if (!c64_finite(gpu_out[q])) ++nonfinite;
        }
        const double gpu_qps = double(nq) / ksec;
        const double gpu_nodes_ps = gpu_qps * avg_nodes;

        std::printf("  [d=%2d, D=%2d -> m_mid=%d] batch=%5u: %s=%.3f ms | "
                    "%.0f queries/s (%.2f M mid-lattice-pts/s, %.1fx 1-core host, "
                    "mid-nodes/eval=%.0f, sink=%.2e%s)\n",
                    d_blk, full_d, plan.m_middle, nq, host_exec ? "host_emul" : "kernel",
                    ksec * 1e3, gpu_qps, gpu_nodes_ps / 1e6, gpu_qps / host_qps, avg_nodes,
                    host_sink + gpu_out[0].re, nonfinite ? ", REFUSED QUERIES PRESENT" : "");
    }
    return 0;
}

} // namespace ecdlp_gauss131

int main(int argc, char **argv)
{
    int device = 1;
    bool do_verify = false;
    bool do_bench = false;
    bool allow_6000 = false;
    bool verbose = false;
    bool full = false;
    bool host_exec = false;

    for (int i = 1; i < argc; ++i) {
        if (std::strcmp(argv[i], "--verify") == 0) do_verify = true;
        else if (std::strcmp(argv[i], "--bench") == 0) do_bench = true;
        else if (std::strcmp(argv[i], "--verbose") == 0) verbose = true;
        else if (std::strcmp(argv[i], "--full") == 0) full = true;
        else if (std::strcmp(argv[i], "--allow-6000") == 0) allow_6000 = true;
        else if (std::strcmp(argv[i], "--host-exec") == 0) host_exec = true;
        else if (std::strcmp(argv[i], "--device") == 0 && i + 1 < argc) {
            device = std::atoi(argv[++i]);
        } else {
            std::printf("Usage: %s [--verify] [--bench] [--verbose] [--full] [--device N] "
                        "[--allow-6000] [--host-exec]\n",
                        argv[0]);
            return (std::strcmp(argv[i], "-h") == 0 || std::strcmp(argv[i], "--help") == 0) ? 0 : 2;
        }
    }
    if (!do_verify && !do_bench) do_verify = true;

    if (do_verify) {
        int rc = ecdlp_gauss131::run_verify(device, allow_6000, verbose, full, host_exec);
        if (rc != 0) return rc;
    }
    if (do_bench) {
        int rc = ecdlp_gauss131::run_bench(device, allow_6000, host_exec);
        if (rc != 0) return rc;
    }
    return 0;
}
