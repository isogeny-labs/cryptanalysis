// ecdlp_bench.cu - throughput of the auxiliary-prime phase sum.
//
// The device kernel and the host are timed on the same instance, so the
// numbers are directly comparable.  The host figure is the plain
// enumeration of the box with one modular exponentiation per point, which
// is what the kernel is meant to replace.
//
//   ecdlp-bench [device] [a] [L] [reps]
//
// defaults: device 0, a = 3, L = 256, reps = 20.

#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <ctime>
#include <vector>

#include "ecdlp_phase.cuh"

extern "C" int ecdlp_phase_sum_cuda(const EcdlpPhaseForm *f, uint32_t L, int device,
                                     uint32_t *out_sum);
extern "C" struct EcdlpPhaseCtx *ecdlp_phase_ctx_create(int device, int a, uint32_t L);
extern "C" void ecdlp_phase_ctx_destroy(struct EcdlpPhaseCtx *ctx);
extern "C" int ecdlp_phase_sum_ctx(struct EcdlpPhaseCtx *ctx, const EcdlpPhaseForm *f, uint32_t L,
                                   uint32_t *out_sum);
extern "C" int ecdlp_phase_sum_batch(const EcdlpPhaseBatch *b, uint32_t *out);

static double now_seconds(void)
{
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec + 1e-9 * (double)ts.tv_nsec;
}

static uint64_t rng_state = 0x243F6A8885A308D3ull;
static uint64_t rng_next(void)
{
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return rng_state;
}
static uint32_t rng_below(uint32_t n) { return (uint32_t)(rng_next() % n); }

int main(int argc, char **argv)
{
    int device = (argc > 1) ? atoi(argv[1]) : 0;
    int a = (argc > 2) ? atoi(argv[2]) : 3;
    uint32_t L = (argc > 3) ? (uint32_t)strtoul(argv[3], nullptr, 10) : 256u;
    int reps = (argc > 4) ? atoi(argv[4]) : 20;

    const uint32_t l = 167772161u; // an odd auxiliary prime
    const uint32_t m = l - 1;

    // A generator of F_l^*.
    uint32_t gamma = 0;
    for (uint32_t g = 2; g < l && !gamma; g++) {
        bool ok = true;
        const uint32_t ps[] = {3u, 5u, 7u, 11u, 13u, 17u, 19u, 23u, 29u, 31u, 37u, 41u, 43u, 47u};
        for (size_t i = 0; i < sizeof(ps) / sizeof(ps[0]); i++) {
            if ((l - 1) % ps[i] == 0 && ecdlp_mod_pow(g, (l - 1) / ps[i], l) == 1u) {
                ok = false;
                break;
            }
        }
        if (ok) gamma = g;
    }
    if (!gamma) {
        printf("no generator found\n");
        return 2;
    }

    std::vector<uint32_t> d(a), c((size_t)a * a);
    for (int i = 0; i < a; i++) d[i] = rng_below(m);
    for (int i = 0; i < a; i++)
        for (int j = i + 1; j < a; j++) c[(size_t)i * a + j] = rng_below(m);

    EcdlpPhaseForm f;
    f.a = a;
    f.l = l;
    f.m = m;
    f.gamma = gamma;
    f.e = rng_below(m);
    f.d = d.data();
    f.c = c.data();

    double points = 1.0;
    for (int i = 0; i < a; i++) points *= (double)L;

    printf("phase sum: a=%d L=%u l=%u gamma=%u  points=%.3g\n", a, L, l, gamma, points);

    // Device, one-shot (allocates and frees per call).
    uint32_t sum = 0;
    if (ecdlp_phase_sum_cuda(&f, L, device, &sum) != 0) {
        printf("device error\n");
        return 2;
    }
    const double t0 = now_seconds();
    for (int i = 0; i < reps; i++) {
        if (ecdlp_phase_sum_cuda(&f, L, device, &sum) != 0) {
            printf("device error\n");
            return 2;
        }
    }
    const double dt = (now_seconds() - t0) / reps;
    const double dpts = points / dt;

    // Device, with a persistent context (no allocation per call).
    EcdlpPhaseCtx *ctx = ecdlp_phase_ctx_create(device, a, L);
    uint32_t csum = 0;
    if (!ctx || ecdlp_phase_sum_ctx(ctx, &f, L, &csum) != 0) {
        printf("context error\n");
        return 2;
    }
    const double t1 = now_seconds();
    for (int i = 0; i < reps; i++) {
        if (ecdlp_phase_sum_ctx(ctx, &f, L, &csum) != 0) {
            printf("context error\n");
            return 2;
        }
    }
    const double ct = (now_seconds() - t1) / reps;
    const double cpts = points / ct;
    ecdlp_phase_ctx_destroy(ctx);

    // Host, the plain enumeration.
    const double h0 = now_seconds();
    const uint32_t hsum = ecdlp_phase_sum_ref(&f, L);
    const double hd = now_seconds() - h0;
    const double hpts = points / hd;

    // Batched: n forms in one launch, which is what Section 6.4 needs (one
    // sum per node of the auxiliary prime).
    int nbatch = (argc > 5) ? atoi(argv[5]) : 256;
    if (nbatch < 1) nbatch = 1;
    std::vector<uint32_t> bd((size_t)nbatch * a), bc((size_t)nbatch * a * a), be(nbatch);
    for (int i = 0; i < nbatch; i++) {
        for (int j = 0; j < a; j++) bd[(size_t)i * a + j] = rng_below(m);
        for (int j = 0; j < a; j++)
            for (int k = j + 1; k < a; k++) bc[(size_t)i * a * a + (size_t)j * a + k] = rng_below(m);
        be[i] = rng_below(m);
    }
    EcdlpPhaseBatch batch;
    batch.n = nbatch;
    batch.a = a;
    batch.L = L;
    batch.l = l;
    batch.m = m;
    batch.gamma = gamma;
    batch.d = bd.data();
    batch.c = bc.data();
    batch.e = be.data();
    std::vector<uint32_t> bout(nbatch);
    if (ecdlp_phase_sum_batch(&batch, bout.data()) != 0) {
        printf("batch error\n");
        return 2;
    }
    const double bt0 = now_seconds();
    for (int i = 0; i < reps; i++) {
        if (ecdlp_phase_sum_batch(&batch, bout.data()) != 0) {
            printf("batch error\n");
            return 2;
        }
    }
    const double bt = (now_seconds() - bt0) / reps;
    // Each form's own sum, checked against the single-form path.
    int batch_bad = 0;
    for (int i = 0; i < nbatch; i++) {
        EcdlpPhaseForm one;
        one.a = a; one.l = l; one.m = m; one.gamma = gamma;
        one.d = bd.data() + (size_t)i * a;
        one.c = bc.data() + (size_t)i * a * a;
        one.e = be[i];
        uint32_t ref = 0;
        if (ecdlp_phase_sum_cuda(&one, L, device, &ref) != 0) { batch_bad++; continue; }
        if (ref != bout[i]) batch_bad++;
    }
    printf("device (batched %d forms): %8.3f ms  %10.3g points/s  %s\n", nbatch, bt * 1e3,
           (double)nbatch * points / bt, batch_bad ? "BATCH MISMATCH" : "forms agree");
    if (batch_bad) return 1;

    printf("device (one-shot): %8.3f ms  %10.3g points/s  sum=%u\n", dt * 1e3, dpts, sum);
    printf("device (context) : %8.3f ms  %10.3g points/s  sum=%u\n", ct * 1e3, cpts, csum);
    printf("host             : %8.3f ms  %10.3g points/s  sum=%u\n", hd * 1e3, hpts, hsum);
    printf("speedup (context): %8.2fx   %s\n", hd / ct,
           (csum == hsum && sum == hsum) ? "sums agree" : "SUMS DIFFER");
    return (csum == hsum && sum == hsum) ? 0 : 1;
}
