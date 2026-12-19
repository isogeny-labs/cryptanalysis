// ecdlp_test.cu - the check on the auxiliary-prime phase sum.
//
// Verification split.  The kernel and the host reference in
// include/ecdlp_phase.cuh compute the same sum, and the two checks below
// cover different failure modes:
//
//   1. Small boxes: the device kernel against `ecdlp_phase_sum_ref`, a
//      plain enumeration of the box with one modular exponentiation per
//      point.  That reference shares only the modular helpers with the
//      kernel, so it catches an error in the kernel's algebra (the ratio
//      identity, the row constants) and not only an indexing bug.
//
//   2. Large boxes: the device kernel against an independent host
//      transcription of the row algorithm written out in this file.  It
//      recomputes the row constants from scratch for every row, keeps no
//      shared table and walks the rows in a different order, so it catches
//      an error in the kernel's incremental odometer, its shared ratio
//      table or its row chunking.
//
//   3. The structural identity: with every coefficient zero the sum is
//      L^a, on the device.
//
//   4. The collapse of Section 6.4 (many quadratic forms into one) both
//      preserves the value of the sum and agrees with the direct weighted
//      combination.
//
// The device result is reduced on the host in index order, so it does not
// depend on the launch geometry.

#include <cstdio>
#include <cstdlib>
#include <cstdint>
#include <vector>

#include "ecdlp_phase.cuh"

extern "C" int ecdlp_phase_sum_cuda(const EcdlpPhaseForm *f, uint32_t L, int device,
                                     uint32_t *out_sum);
extern "C" int ecdlp_phase_sum_batch(const EcdlpPhaseBatch *b, uint32_t *out);

static uint64_t rng_state = 0x9E3779B97F4A7C15ull;
static uint64_t rng_next(void)
{
    rng_state ^= rng_state << 13;
    rng_state ^= rng_state >> 7;
    rng_state ^= rng_state << 17;
    return rng_state;
}
static uint32_t rng_below(uint32_t n) { return (uint32_t)(rng_next() % n); }

static std::vector<uint32_t> factors(uint32_t n)
{
    std::vector<uint32_t> f;
    for (uint32_t p = 2; (uint64_t)p * p <= n; p++) {
        if (n % p == 0) {
            f.push_back(p);
            while (n % p == 0) n /= p;
        }
    }
    if (n > 1) f.push_back(n);
    return f;
}

static uint32_t find_generator(uint32_t l)
{
    const std::vector<uint32_t> ps = factors(l - 1);
    for (uint32_t g = 2; g < l; g++) {
        bool ok = true;
        for (size_t i = 0; i < ps.size(); i++) {
            if (ecdlp_mod_pow(g, (l - 1) / ps[i], l) == 1u) {
                ok = false;
                break;
            }
        }
        if (ok) return g;
    }
    return 0;
}

static int failures = 0;

static void expect_eq(const char *what, uint32_t got, uint32_t want)
{
    if (got != want) {
        printf("FAIL %s: want %u got %u\n", what, want, got);
        failures++;
    }
}

// An independent host transcription of the row algorithm: the row constants
// are recomputed from scratch for every row, the inner loop keeps its own
// ratio chain instead of a shared table, and the rows are walked in
// lexicographic order with the last digit fastest.
static uint32_t phase_sum_rows_host(const EcdlpPhaseForm *f, uint32_t L)
{
    const uint32_t l = f->l, m = f->m;
    const int a = f->a;
    if (a <= 0 || L == 0) return 0;
    const uint32_t rows_dim = (uint32_t)(a - 1);

    uint32_t *z = (uint32_t *)calloc((size_t)a, sizeof(uint32_t));
    uint64_t rows = 1;
    for (uint32_t j = 0; j < rows_dim; j++) rows *= L;

    uint32_t acc = 0;
    for (uint64_t row = 0; row < rows; row++) {
        // Row constants from scratch.
        uint64_t A = f->e % m;
        uint64_t C = 0;
        for (uint32_t j = 0; j < rows_dim; j++) {
            const uint64_t zj = z[j];
            A += (uint64_t)f->d[j] * zj * zj;
            for (uint32_t k = j + 1; k < rows_dim; k++) {
                A += (uint64_t)f->c[(size_t)j * a + k] * zj * z[k];
            }
            C += (uint64_t)f->c[(size_t)j * a + rows_dim] * zj;
        }
        A %= m;
        C %= m;

        const uint32_t dlast = f->d[a - 1] % m;
        const uint32_t gA = ecdlp_mod_pow_m(f->gamma, (uint32_t)A, f);
        const uint32_t g1 = ecdlp_mod_pow_m(f->gamma, (uint32_t)((dlast + C) % m), f);
        const uint32_t g2d = ecdlp_mod_pow_m(f->gamma, (uint32_t)(((uint64_t)2 * dlast) % m), f);

        uint32_t term = gA;
        uint32_t ratio = g1;
        for (uint32_t t = 0; t < L; t++) {
            acc += term;
            if (acc >= l) acc -= l;
            if (t + 1 < L) {
                term = (uint32_t)(((uint64_t)term * ratio) % l);
                ratio = (uint32_t)(((uint64_t)ratio * g2d) % l);
            }
        }

        // Advance the odometer, last digit fastest.
        for (int j = (int)rows_dim - 1; j >= 0; j--) {
            if (++z[j] < L) break;
            z[j] = 0;
        }
    }
    free(z);
    return acc;
}

struct Instance {
    EcdlpPhaseForm f;
    uint32_t L;
    std::vector<uint32_t> d;
    std::vector<uint32_t> c;
};

static Instance make_instance(int a, uint32_t L, uint32_t l, uint32_t m, uint32_t gamma)
{
    Instance in;
    in.L = L;
    in.d.assign(a, 0);
    in.c.assign((size_t)a * a, 0);
    for (int i = 0; i < a; i++) in.d[i] = rng_below(m);
    for (int i = 0; i < a; i++)
        for (int j = i + 1; j < a; j++) in.c[(size_t)i * a + j] = rng_below(m);
    in.f.a = a;
    in.f.l = l;
    in.f.m = m;
    in.f.gamma = gamma;
    in.f.e = rng_below(m);
    in.f.d = in.d.data();
    in.f.c = in.c.data();
    return in;
}

// The device result against the plain reference (small boxes only: the
// reference costs one exponentiation per point).
static void case_against_reference(const char *tag, int a, uint32_t L, uint32_t l, int device)
{
    const uint32_t m = l - 1;
    const uint32_t gamma = find_generator(l);
    if (!gamma) {
        printf("FAIL %s: no generator for %u\n", tag, l);
        failures++;
        return;
    }
    Instance in = make_instance(a, L, l, m, gamma);
    const uint32_t want = ecdlp_phase_sum_ref(&in.f, L);
    uint32_t got = 0;
    const int rc = ecdlp_phase_sum_cuda(&in.f, L, device, &got);
    if (rc != 0) {
        printf("FAIL %s: cuda rc=%d\n", tag, rc);
        failures++;
        return;
    }
    if (got != want) {
        printf("FAIL %s: a=%d L=%u l=%u want %u got %u\n", tag, a, L, l, want, got);
        failures++;
    }
}

// The device result against the independent host row transcription.
static void case_against_rows(const char *tag, int a, uint32_t L, uint32_t l, int device)
{
    const uint32_t m = l - 1;
    const uint32_t gamma = find_generator(l);
    if (!gamma) return;
    Instance in = make_instance(a, L, l, m, gamma);
    const uint32_t want = phase_sum_rows_host(&in.f, L);
    uint32_t got = 0;
    const int rc = ecdlp_phase_sum_cuda(&in.f, L, device, &got);
    if (rc != 0) {
        printf("FAIL %s: cuda rc=%d\n", tag, rc);
        failures++;
        return;
    }
    if (got != want) {
        printf("FAIL %s: a=%d L=%u l=%u want %u got %u\n", tag, a, L, l, want, got);
        failures++;
    }
}

// With every coefficient zero the sum is L^a.
static void case_structural(int a, uint32_t L, uint32_t l, int device)
{
    const uint32_t m = l - 1;
    const uint32_t gamma = find_generator(l);
    if (!gamma) return;
    Instance in = make_instance(a, L, l, m, gamma);
    std::vector<uint32_t> zd(a, 0), zc((size_t)a * a, 0);
    in.f.d = zd.data();
    in.f.c = zc.data();
    in.f.e = 0;
    uint64_t n = 1;
    for (int j = 0; j < a; j++) n *= L;
    const uint32_t want = (uint32_t)(n % l);
    uint32_t got = 0;
    if (ecdlp_phase_sum_cuda(&in.f, L, device, &got) != 0) {
        printf("FAIL structural: cuda error\n");
        failures++;
        return;
    }
    expect_eq("sum with zero coefficients", got, want);
}


// The batched path: n forms in one launch.  Each form must give the same
// sum as the single-form path, which is what Section 6.4 relies on (one sum
// per node of the auxiliary prime).
static void case_batched(const char *tag, int a, uint32_t L, uint32_t l, int nforms, int device)
{
    const uint32_t m = l - 1;
    const uint32_t gamma = find_generator(l);
    if (!gamma) return;
    std::vector<uint32_t> d((size_t)nforms * a), c((size_t)nforms * a * a), e(nforms);
    std::vector<uint32_t> out(nforms);
    for (int i = 0; i < nforms; i++) {
        for (int j = 0; j < a; j++) d[(size_t)i * a + j] = rng_below(m);
        for (int j = 0; j < a; j++)
            for (int k = j + 1; k < a; k++) c[(size_t)i * a * a + (size_t)j * a + k] = rng_below(m);
        e[i] = rng_below(m);
    }
    EcdlpPhaseBatch b;
    b.n = nforms;
    b.a = a;
    b.L = L;
    b.l = l;
    b.m = m;
    b.gamma = gamma;
    b.d = d.data();
    b.c = c.data();
    b.e = e.data();
    if (ecdlp_phase_sum_batch(&b, out.data()) != 0) {
        printf("FAIL %s: batch error\n", tag);
        failures++;
        return;
    }
    int bad = 0;
    for (int i = 0; i < nforms; i++) {
        EcdlpPhaseForm one;
        one.a = a;
        one.l = l;
        one.m = m;
        one.gamma = gamma;
        one.d = d.data() + (size_t)i * a;
        one.c = c.data() + (size_t)i * a * a;
        one.e = e[i];
        uint32_t ref = 0;
        if (ecdlp_phase_sum_cuda(&one, L, device, &ref) != 0) {
            bad++;
            continue;
        }
        if (ref != out[i]) bad++;
    }
    if (bad) {
        printf("FAIL %s: %d of %d forms differ\n", tag, bad, nforms);
        failures++;
    }
}

int main(int argc, char **argv)
{
    int device = 0;
    if (argc > 1) device = atoi(argv[1]);
    int dev_count = 0;
    if (cudaGetDeviceCount(&dev_count) != cudaSuccess || dev_count == 0) {
        printf("no CUDA device; cannot run the device check\n");
        return 2;
    }
    printf("CUDA devices: %d, using %d\n", dev_count, device);

    const uint32_t primes[] = {65537u, 1000003u, 167772161u, 2147483647u};

    // 1. Device against the plain reference, small boxes.
    int n_small = 0;
    for (size_t pi = 0; pi < sizeof(primes) / sizeof(primes[0]); pi++) {
        const uint32_t l = primes[pi];
        for (int a = 1; a <= 4; a++) {
            for (uint32_t L = 1; L <= 6; L++) {
                uint64_t pts = 1;
                for (int j = 0; j < a; j++) pts *= L;
                if (pts > 400000ull) continue;
                case_against_reference("device-vs-reference", a, L, l, device);
                n_small++;
            }
        }
    }
    printf("device vs plain reference: %d cases\n", n_small);

    // 2. Device against the independent host row transcription, larger boxes.
    int n_rows = 0;
    for (size_t pi = 0; pi < sizeof(primes) / sizeof(primes[0]); pi++) {
        const uint32_t l = primes[pi];
        case_against_rows("device-vs-rows", 3, 64, l, device);
        case_against_rows("device-vs-rows", 3, 256, l, device);
        case_against_rows("device-vs-rows", 4, 32, l, device);
        case_against_rows("device-vs-rows", 2, 1024, l, device);
        case_against_rows("device-vs-rows", 5, 16, l, device);
        n_rows += 5;
    }
    printf("device vs host row transcription: %d cases\n", n_rows);

    // 3. The structural identity.
    for (size_t pi = 0; pi < sizeof(primes) / sizeof(primes[0]); pi++) {
        const uint32_t l = primes[pi];
        case_structural(1, 7, l, device);
        case_structural(2, 13, l, device);
        case_structural(3, 9, l, device);
        case_structural(4, 5, l, device);
    }
    printf("structural identity: checked\n");

    // 4. The collapse preserves the value and agrees with the direct
    //    weighted combination.
    {
        const int a = 4, s = 5, L = 7;
        const uint32_t l = 167772161u, m = l - 1;
        const uint32_t gamma = find_generator(l);
        std::vector<uint32_t> v(s), e(s);
        std::vector<uint32_t> diag((size_t)s * a), off((size_t)s * a * a);
        for (int i = 0; i < s; i++) {
            v[i] = rng_below(m);
            e[i] = rng_below(m);
            for (int j = 0; j < a; j++) diag[(size_t)i * a + j] = rng_below(m);
            for (int j = 0; j < a; j++)
                for (int k = j + 1; k < a; k++)
                    off[(size_t)i * a * a + (size_t)j * a + k] = rng_below(m);
        }
        EcdlpPhaseWeights w;
        w.s = s;
        w.a = a;
        w.m = m;
        w.v = v.data();
        w.e = e.data();
        w.diag = diag.data();
        w.off = off.data();

        uint32_t cd[64], cc[64 * 64], ce = 0;
        if (ecdlp_phase_collapse(&w, &ce, cd, cc) != 0) {
            printf("FAIL collapse returned an error\n");
            failures++;
        } else {
            std::vector<uint32_t> cdv(cd, cd + a);
            std::vector<uint32_t> ccv(cc, cc + (size_t)a * a);
            EcdlpPhaseForm cf;
            cf.a = a;
            cf.l = l;
            cf.m = m;
            cf.gamma = gamma;
            cf.e = ce;
            cf.d = cdv.data();
            cf.c = ccv.data();

            const uint32_t want = ecdlp_phase_sum_ref(&cf, L);
            uint32_t got = 0;
            if (ecdlp_phase_sum_cuda(&cf, L, device, &got) != 0) {
                printf("FAIL collapse: cuda error\n");
                failures++;
            } else {
                expect_eq("collapsed sum on the device", got, want);
            }

            // The direct weighted combination, built by hand.
            std::vector<uint32_t> md(a, 0), mc((size_t)a * a, 0);
            uint64_t me = 0;
            for (int r = 0; r < s; r++) {
                me += (uint64_t)v[r] * (uint64_t)(e[r] + 1u);
                for (int j = 0; j < a; j++) {
                    md[j] = (uint32_t)((md[j] + (uint64_t)v[r] * diag[(size_t)r * a + j]) % m);
                    for (int k = j + 1; k < a; k++) {
                        const size_t idx = (size_t)j * a + k;
                        mc[idx] = (uint32_t)((mc[idx] +
                                              (uint64_t)v[r] * off[(size_t)r * a * a + idx]) %
                                             m);
                    }
                }
            }
            EcdlpPhaseForm df;
            df.a = a;
            df.l = l;
            df.m = m;
            df.gamma = gamma;
            df.e = (uint32_t)(me % m);
            df.d = md.data();
            df.c = mc.data();
            expect_eq("collapse equals the direct combination", want,
                      ecdlp_phase_sum_ref(&df, L));
        }
    }
    printf("collapse: checked\n");

    // 5. The batched path.
    case_batched("batch", 3, 8, 167772161u, 1, device);
    case_batched("batch", 3, 8, 167772161u, 37, device);
    case_batched("batch", 4, 5, 167772161u, 256, device);
    case_batched("batch", 2, 16, 65537u, 1000, device);
    case_batched("batch", 3, 6, 2147483647u, 64, device);
    printf("batched path: checked\n");

    if (failures) {
        printf("FAILURES: %d\n", failures);
        return 1;
    }
    printf("PASS\n");
    return 0;
}
