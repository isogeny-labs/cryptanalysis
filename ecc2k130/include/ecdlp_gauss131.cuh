// ecdlp_gauss131.cuh - Dual host/device Section-7 & middle-lattice.md eq. (6)
// partial-Poisson middle-band lattice-Gaussian evaluator for ECC2K-130 L[1/2].
//
// Eliminates the (d+1)^(d+1) HKZ inner lattice prefactor by orthogonalizing an
// LLL-reduced basis B = Q * R_gs (diagonal h_0 .. h_{D-1}, D <= 24), dualizing
// the dense prefix h_i < 1/(2R) via partial Poisson summation on L_0 = R_00^{-T},
// truncating the sparse suffix h_i > 2R on R_22, and evaluating theta on GPU
// ONLY over the active middle sublattice Lambda_1 of rank m = l - k << D.

#pragma once

#include <cmath>
#include <cstdint>
#include <vector>

#include "ecdlp_dyadic256.cuh"

#ifdef __CUDACC__
#    define G131_HD __host__ __device__ __forceinline__
#else
#    define G131_HD inline
#endif

namespace ecdlp_gauss131 {

constexpr int MAX_DIM = 24;
constexpr double G131_PI = 3.14159265358979323846264338327950288;

struct Complex64 {
    double re;
    double im;
};

G131_HD Complex64 c64_zero() { return Complex64{0.0, 0.0}; }

G131_HD Complex64 c64_add(Complex64 a, Complex64 b)
{
    return Complex64{a.re + b.re, a.im + b.im};
}

G131_HD Complex64 c64_scale(Complex64 a, double s)
{
    return Complex64{a.re * s, a.im * s};
}

G131_HD double c64_abs(Complex64 a) { return hypot(a.re, a.im); }

G131_HD Complex64 c64_polar_exp(double decay, double turns)
{
    const double mag = exp(-G131_PI * decay);
    const double red = turns - nearbyint(turns);
    double s = 0.0, c = 1.0;
#ifdef __CUDA_ARCH__
    sincospi(2.0 * red, &s, &c);
#else
    const double ang = 2.0 * G131_PI * red;
    s = std::sin(ang);
    c = std::cos(ang);
#endif
    return Complex64{mag * c, mag * s};
}

// Prepared reduced-period middle-band lattice descriptor (supports D <= 24).
struct MiddleLatticePlan {
    int d_total;
    int k_prefix;
    int l_end;
    int m_middle;
    double radius_r;
    double inv_vol0;
    double integer_cost_bound;

    // Orthonormal frame Q (column i stored at q_cols[i * MAX_DIM + row]):
    double q_cols[MAX_DIM * MAX_DIM];
    // Upper-triangular Gram-Schmidt factor R_gs (r_gs[i * MAX_DIM + j]):
    double r_gs[MAX_DIM * MAX_DIM];
    // Dual lower-triangular prefix matrix L_0 = R_00^{-T} (l0_dual[i * MAX_DIM + j]):
    double l0_dual[MAX_DIM * MAX_DIM];
};

// Re-orthogonalized Gram-Schmidt QR decomposition B = Q * R_gs (`b_cols[col][row]`).
inline void qr_gram_schmidt_host(const std::vector<std::vector<double>> &b_cols,
                                 std::vector<std::vector<double>> *q_out,
                                 std::vector<std::vector<double>> *r_out)
{
    const int d = static_cast<int>(b_cols.size());
    q_out->assign(d, std::vector<double>(d, 0.0));
    r_out->assign(d, std::vector<double>(d, 0.0));
    for (int j = 0; j < d; ++j) {
        std::vector<double> v = b_cols[j];
        for (int pass = 0; pass < 2; ++pass) {
            for (int i = 0; i < j; ++i) {
                double dot = 0.0;
                for (int row = 0; row < d; ++row) dot += v[row] * (*q_out)[i][row];
                (*r_out)[i][j] += dot;
                for (int row = 0; row < d; ++row) v[row] -= dot * (*q_out)[i][row];
            }
        }
        double norm_sq = 0.0;
        for (int row = 0; row < d; ++row) norm_sq += v[row] * v[row];
        const double norm = std::sqrt(norm_sq);
        (*r_out)[j][j] = norm;
        const double inv_n = (norm > 1e-15) ? (1.0 / norm) : 0.0;
        for (int row = 0; row < d; ++row) (*q_out)[j][row] = v[row] * inv_n;
    }
}

// Host 0.99-LLL reduction on column basis `b_cols`.
inline void lll_reduce_host(std::vector<std::vector<double>> *b_cols, double delta = 0.99)
{
    const int d = static_cast<int>(b_cols->size());
    if (d <= 1) return;
    std::vector<std::vector<double>> q, r;
    int k = 1;
    int guard = 0;
    while (k < d && guard < 50000) {
        ++guard;
        qr_gram_schmidt_host(*b_cols, &q, &r);
        std::vector<double> r_col(k + 1, 0.0);
        for (int i = 0; i <= k; ++i) r_col[i] = r[i][k];
        for (int j = k - 1; j >= 0; --j) {
            const double mu = std::nearbyint(r_col[j] / r[j][j]);
            if (mu != 0.0) {
                for (int row = 0; row < d; ++row) (*b_cols)[k][row] -= mu * (*b_cols)[j][row];
                for (int i = 0; i <= j; ++i) r_col[i] -= mu * r[i][j];
            }
        }
        qr_gram_schmidt_host(*b_cols, &q, &r);
        const double lhs = r[k][k] * r[k][k] + r[k - 1][k] * r[k - 1][k];
        const double rhs = delta * r[k - 1][k - 1] * r[k - 1][k - 1];
        if (lhs + 1e-12 < rhs) {
            std::swap((*b_cols)[k - 1], (*b_cols)[k]);
            k = (k > 1) ? (k - 1) : 1;
        } else {
            ++k;
        }
    }
}

// Build MiddleLatticePlan from an arbitrary full-rank column basis `b_in` (D <= 24).
inline MiddleLatticePlan prepare_middle_lattice_plan(
    const std::vector<std::vector<double>> &b_in, double radius_r)
{
    MiddleLatticePlan plan{};
    const int d = static_cast<int>(b_in.size());
    plan.d_total = d;
    plan.radius_r = radius_r;

    std::vector<std::vector<double>> b_cols = b_in;
    lll_reduce_host(&b_cols, 0.99);
    std::vector<std::vector<double>> q_cols, r_gs;
    qr_gram_schmidt_host(b_cols, &q_cols, &r_gs);

    // Choose optimal (k, l) minimizing 2^(l-k) * prod_{i<k} floor(1+2Rh_i) * prod_{i>=l} floor(1+2R/h_i).
    int best_k = 0, best_l = d;
    double best_cost = 1e300;
    for (int k = 0; k <= d; ++k) {
        double pref = 1.0;
        for (int i = 0; i < k; ++i) {
            double f = std::floor(1.0 + 2.0 * radius_r * r_gs[i][i]);
            if (f < 1.0) f = 1.0;
            pref *= f;
        }
        for (int l = k; l <= d; ++l) {
            double suf = 1.0;
            for (int i = l; i < d; ++i) {
                double f = std::floor(1.0 + 2.0 * radius_r / r_gs[i][i]);
                if (f < 1.0) f = 1.0;
                suf *= f;
            }
            const int m = l - k;
            const double cost = std::ldexp(pref * suf, m);
            if (cost < best_cost || (std::abs(cost - best_cost) < 1e-9 && m < (best_l - best_k))) {
                best_cost = cost;
                best_k = k;
                best_l = l;
            }
        }
    }

    plan.k_prefix = best_k;
    plan.l_end = best_l;
    plan.m_middle = best_l - best_k;
    plan.integer_cost_bound = best_cost;

    for (int i = 0; i < d; ++i) {
        for (int j = 0; j < d; ++j) {
            plan.q_cols[i * MAX_DIM + j] = q_cols[i][j];
            plan.r_gs[i * MAX_DIM + j] = r_gs[i][j];
        }
    }

    // Compute vol(Lambda_0) and L_0 = R_00^{-T} (lower triangular, k x k).
    double vol0 = 1.0;
    std::vector<std::vector<double>> r00_inv(best_k, std::vector<double>(best_k, 0.0));
    for (int i = 0; i < best_k; ++i) vol0 *= r_gs[i][i];
    for (int i = best_k - 1; i >= 0; --i) {
        r00_inv[i][i] = 1.0 / r_gs[i][i];
        for (int j = i + 1; j < best_k; ++j) {
            double s = 0.0;
            for (int t = i + 1; t <= j; ++t) s += r_gs[i][t] * r00_inv[t][j];
            r00_inv[i][j] = -s / r_gs[i][i];
        }
    }
    for (int i = 0; i < best_k; ++i) {
        for (int j = 0; j <= i; ++j) {
            plan.l0_dual[i * MAX_DIM + j] = r00_inv[j][i];
        }
    }
    plan.inv_vol0 = 1.0 / vol0;
    return plan;
}

// Build rank-2s Gram-doubled anisotropic quadratic-phase basis (`middle-lattice.md` eq. (10)).
inline std::vector<std::vector<double>> build_gram_doubled_basis(
    const std::vector<double> &u_widths, const std::vector<double> &v_widths,
    const std::vector<std::vector<double>> &a_mat)
{
    const int s = static_cast<int>(u_widths.size());
    const int d = 2 * s;
    std::vector<std::vector<double>> cols(d, std::vector<double>(d, 0.0));
    for (int j = 0; j < s; ++j) {
        cols[j][j] = 1.0 / u_widths[j];
        for (int i = 0; i < s; ++i) cols[j][s + i] = -v_widths[i] * a_mat[i][j];
    }
    for (int i = 0; i < s; ++i) cols[s + i][s + i] = v_widths[i];
    return cols;
}

// 256-bit dyadic fixed-point (Q64.192) mirror of MiddleLatticePlan for high-shift
// and high-cancellation lattice-Gaussian evaluation without f64 phase loss.
struct DyadicMiddleLatticePlan {
    int d_total;
    int k_prefix;
    int l_end;
    int m_middle;
    double radius_r;
    ecdlp_dyadic::Dyadic256 inv_vol0;

    // Scalar-kept double copies of diagonals for fast ellipsoid radius bounds:
    double r_gs_f64[MAX_DIM * MAX_DIM];
    double l0_dual_f64[MAX_DIM * MAX_DIM];

    // Exact Q64.192 matrices matching the f64 plan bit-for-bit:
    ecdlp_dyadic::Dyadic256 q_cols[MAX_DIM * MAX_DIM];
    ecdlp_dyadic::Dyadic256 r_gs[MAX_DIM * MAX_DIM];
    ecdlp_dyadic::Dyadic256 l0_dual[MAX_DIM * MAX_DIM];
};

inline DyadicMiddleLatticePlan prepare_dyadic_middle_lattice_plan(const MiddleLatticePlan &p)
{
    using namespace ecdlp_dyadic;
    DyadicMiddleLatticePlan dp{};
    const int d = p.d_total;
    const int k = p.k_prefix;
    dp.d_total = d;
    dp.k_prefix = k;
    dp.l_end = p.l_end;
    dp.m_middle = p.m_middle;
    dp.radius_r = p.radius_r;

    // Reconstruct the exact reduced lattice columns B_red = p.q_cols * p.r_gs from f64
    // into Q64.192, then perform 192-bit Modified Gram-Schmidt QR so that
    // dp.q_cols^T * dp.q_cols = I and dp.l0_dual = dp.r_gs[0..k, 0..k]^{-T} hold to ~190 bits!
    Dyadic256 b_cols[MAX_DIM * MAX_DIM];
    for (int idx = 0; idx < MAX_DIM * MAX_DIM; ++idx) {
        b_cols[idx] = d256_zero();
        dp.q_cols[idx] = d256_zero();
        dp.r_gs[idx] = d256_zero();
        dp.l0_dual[idx] = d256_zero();
        dp.r_gs_f64[idx] = 0.0;
        dp.l0_dual_f64[idx] = 0.0;
    }
    for (int col = 0; col < d; ++col) {
        for (int row = 0; row < d; ++row) {
            double s = 0.0;
            for (int t = 0; t <= col; ++t) {
                s += p.q_cols[t * MAX_DIM + row] * p.r_gs[t * MAX_DIM + col];
            }
            b_cols[col * MAX_DIM + row] = d256_from_double(s);
        }
    }

    // Two-pass Modified Gram-Schmidt in Q64.192 for full 190-bit orthogonality:
    for (int j = 0; j < d; ++j) {
        Dyadic256 v[MAX_DIM];
        for (int row = 0; row < d; ++row) v[row] = b_cols[j * MAX_DIM + row];
        for (int pass = 0; pass < 2; ++pass) {
            for (int i = 0; i < j; ++i) {
                Dyadic256 dot = d256_zero();
                for (int row = 0; row < d; ++row) {
                    dot = d256_add(dot, d256_mul(dp.q_cols[i * MAX_DIM + row], v[row]));
                }
                dp.r_gs[i * MAX_DIM + j] = d256_add(dp.r_gs[i * MAX_DIM + j], dot);
                for (int row = 0; row < d; ++row) {
                    v[row] = d256_sub(v[row], d256_mul(dot, dp.q_cols[i * MAX_DIM + row]));
                }
            }
        }
        Dyadic256 nsq = d256_zero();
        for (int row = 0; row < d; ++row) nsq = d256_add(nsq, d256_mul(v[row], v[row]));
        const Dyadic256 nrm = d256_sqrt(nsq);
        dp.r_gs[j * MAX_DIM + j] = nrm;
        for (int row = 0; row < d; ++row) {
            dp.q_cols[j * MAX_DIM + row] = d256_div(v[row], nrm);
        }
    }

    // Dual lower-triangular L_0 = R_00^{-T} and inv_vol0 = 1 / prod_{i=0}^{k-1} R_ii in Q64.192:
    Dyadic256 vol0 = d256_one();
    for (int i = 0; i < k; ++i) {
        const Dyadic256 rii = dp.r_gs[i * MAX_DIM + i];
        vol0 = d256_mul(vol0, rii);
        dp.l0_dual[i * MAX_DIM + i] = d256_div(d256_one(), rii);
        for (int j = i - 1; j >= 0; --j) {
            Dyadic256 s = d256_zero();
            for (int t = j + 1; t <= i; ++t) {
                s = d256_add(s, d256_mul(dp.r_gs[j * MAX_DIM + t], dp.l0_dual[i * MAX_DIM + t]));
            }
            dp.l0_dual[i * MAX_DIM + j] =
                d256_neg(d256_div(s, dp.r_gs[j * MAX_DIM + j]));
        }
    }
    dp.inv_vol0 = (k > 0) ? d256_div(d256_one(), vol0) : d256_one();

    for (int idx = 0; idx < MAX_DIM * MAX_DIM; ++idx) {
        dp.r_gs_f64[idx] = d256_to_double(dp.r_gs[idx]);
        dp.l0_dual_f64[idx] = d256_to_double(dp.l0_dual[idx]);
    }
    return dp;
}

} // namespace ecdlp_gauss131
