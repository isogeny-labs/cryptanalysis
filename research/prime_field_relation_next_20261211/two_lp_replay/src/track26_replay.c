/*
 * Instrumentation-only harness for the frozen Track 26 replay.
 *
 * The original translation unit is included unchanged. New code supplies fresh
 * public target coordinates, per-target/per-phase receipts, external fixture
 * generation, and the repository's strong same-target rho reference. No B/L1/L
 * schedule, S3 evaluation, gain-graph, Wiedemann, or descent algorithm is edited.
 */
#define main track26_original_main
#include "../../../prime_ecdlp_cuberoot_ic_20261209/src/phase6_42bit_montgomery_2lp_ic.c"
#undef main

#include "cryptanalysis/ca_curve.h"
#include "cryptanalysis/ca_rho.h"

#include <errno.h>
#include <inttypes.h>
#include <sys/resource.h>

#define REPLAY_TARGETS 5
#define REPLAY_WORKERS 12

typedef struct {
    int curve_index;
    int target_index;
    uint64_t x;
    uint64_t y;
    uint64_t rho_seed;
} PublicTarget;

typedef struct {
    long peak_rss_kib;
    double user_s;
    double sys_s;
} ProcessUsage;

static ProcessUsage process_usage(void)
{
    struct rusage ru;
    memset(&ru, 0, sizeof(ru));
    getrusage(RUSAGE_SELF, &ru);
    ProcessUsage out;
    out.peak_rss_kib = ru.ru_maxrss;
    out.user_s = (double)ru.ru_utime.tv_sec + (double)ru.ru_utime.tv_usec * 1e-6;
    out.sys_s = (double)ru.ru_stime.tv_sec + (double)ru.ru_stime.tv_usec * 1e-6;
    return out;
}

static uint64_t parse_u64(const char *s)
{
    char *end = NULL;
    errno = 0;
    unsigned long long v = strtoull(s, &end, 0);
    if (errno || end == s || *end != '\0') {
        fprintf(stderr, "invalid uint64: %s\n", s);
        exit(2);
    }
    return (uint64_t)v;
}

static int parse_curve_index(const char *s)
{
    uint64_t v = parse_u64(s);
    if (v >= NUM_ORDINARY_CURVES_P6) {
        fprintf(stderr, "curve index out of range: %s\n", s);
        exit(2);
    }
    return (int)v;
}

static int load_public_targets(const char *path, int curve_index, PublicTarget out[REPLAY_TARGETS])
{
    FILE *fp = fopen(path, "r");
    if (!fp) {
        perror("open public target panel");
        exit(2);
    }
    int seen[REPLAY_TARGETS] = {0};
    char line[1024];
    while (fgets(line, sizeof(line), fp)) {
        PublicTarget t;
        unsigned long long x, y, rho_seed;
        int matched = sscanf(line,
                             "{\"curve_index\":%d,\"target_index\":%d,\"x\":%llu,\"y\":%llu,\"rho_seed\":%llu}",
                             &t.curve_index, &t.target_index, &x, &y, &rho_seed);
        if (matched != 5) {
            fprintf(stderr, "malformed public target line: %s", line);
            fclose(fp);
            exit(2);
        }
        t.x = (uint64_t)x;
        t.y = (uint64_t)y;
        t.rho_seed = (uint64_t)rho_seed;
        if (t.curve_index != curve_index) continue;
        if (t.target_index < 0 || t.target_index >= REPLAY_TARGETS || seen[t.target_index]) {
            fprintf(stderr, "duplicate/out-of-range target index %d\n", t.target_index);
            fclose(fp);
            exit(2);
        }
        seen[t.target_index] = 1;
        out[t.target_index] = t;
    }
    fclose(fp);
    for (int i = 0; i < REPLAY_TARGETS; i++) {
        if (!seen[i]) {
            fprintf(stderr, "missing target %d for curve %d\n", i, curve_index);
            exit(2);
        }
    }
    return REPLAY_TARGETS;
}

static void validate_public_target(const OrdinaryCurveP6 *C, const PublicTarget *t)
{
    ECPoint Q = {t->x, t->y, 0};
    assert(ec_on_curve(Q, C->a, C->b, C->p) && "public target is not on curve");
    ECPoint nQ = ec_scalar_mul(C->n, Q, C->a, C->p, NULL);
    assert(nQ.inf == 1 && "public target is outside the order-n subgroup");
}

static int make_target(int argc, char **argv)
{
    if (argc != 6) {
        fprintf(stderr, "usage: %s make-target CURVE_INDEX TARGET_INDEX TARGET_SEED RHO_SEED\n", argv[0]);
        return 2;
    }
    int ci = parse_curve_index(argv[2]);
    uint64_t ti64 = parse_u64(argv[3]);
    if (ti64 >= REPLAY_TARGETS) return 2;
    int ti = (int)ti64;
    uint64_t target_seed = parse_u64(argv[4]);
    uint64_t rho_seed = parse_u64(argv[5]);
    const OrdinaryCurveP6 *C = &ORDINARY_CURVES_P6[ci];
    assert_ordinary_curve_p6(C);
    uint64_t state = target_seed;
    uint64_t d = (splitmix64(&state) % (C->n - 2)) + 1;
    ECPoint G = {C->gx, C->gy, 0};
    ECPoint Q = ec_scalar_mul(d, G, C->a, C->p, NULL);
    PublicTarget t = {ci, ti, Q.x, Q.y, rho_seed};
    validate_public_target(C, &t);
    printf("{\"curve_index\":%d,\"target_index\":%d,\"x\":%llu,\"y\":%llu,\"rho_seed\":%llu}\n",
           ci, ti, (unsigned long long)Q.x, (unsigned long long)Q.y,
           (unsigned long long)rho_seed);
    fprintf(stderr,
            "{\"curve_index\":%d,\"target_index\":%d,\"scalar\":%llu,\"target_seed\":\"0x%016llx\"}\n",
            ci, ti, (unsigned long long)d, (unsigned long long)target_seed);
    return 0;
}

static const char *engine_for_mode(int mode)
{
    return mode == 0   ? "PureIC_S3_FullFB_Baseline"
           : mode == 1 ? "PureIC_S3_1LP_GainGraph"
                       : "PureIC_S3_2LP_GainGraph";
}

static const char *arm_for_mode(int mode)
{
    return mode == 0 ? "0lp" : mode == 1 ? "1lp" : "2lp";
}

static int mode_applicable(const OrdinaryCurveP6 *C, int mode)
{
    if (mode == 0 && C->n > 35000000ULL) return 0;
    if (mode == 1 && C->n > 9000000000ULL) return 0;
    int max_sub_sqrt = (int)floor(0.47 * sqrt((double)C->n));
    int B;
    if (mode == 0) {
        B = (int)ceil(cbrt((double)C->n));
        if (B < 18) B = 18;
        return B < max_sub_sqrt;
    }
    if (mode == 1) {
        B = (int)ceil(0.85 * pow((double)C->n, 0.21));
        if (B < 14) B = 14;
        return max_sub_sqrt - B >= 16;
    }
    B = (int)ceil(0.55 * pow((double)C->n, 0.125));
    if (B < 12) B = 12;
    return max_sub_sqrt - B >= 32;
}

static int embedded_applicable(const OrdinaryCurveP6 *C)
{
    int max_sub_sqrt = (int)floor(0.47 * sqrt((double)C->n));
    int B = (int)ceil(0.50 * pow((double)C->n, 0.115));
    if (B < 10) B = 10;
    return max_sub_sqrt - B >= 32;
}

static void print_not_applicable(const OrdinaryCurveP6 *C, int ci, const char *arm,
                                 const char *engine, const char *replicate)
{
    printf("{\"schema\":\"track26-replay-row/v1\",\"replicate\":\"%s\",\"arm\":\"%s\","
           "\"engine\":\"%s\",\"curve\":\"%s\",\"curve_index\":%d,\"bits\":%d,"
           "\"p\":%llu,\"n\":%llu,\"status\":\"not_applicable\",\"verified\":false}\n",
           replicate, arm, engine, C->name, ci, C->bits, (unsigned long long)C->p,
           (unsigned long long)C->n);
}

static void run_two_stage_replay(const OrdinaryCurveP6 *C, int ci, int mode,
                                 const PublicTarget targets[REPLAY_TARGETS], const char *replicate)
{
    if (!mode_applicable(C, mode)) {
        print_not_applicable(C, ci, arm_for_mode(mode), engine_for_mode(mode), replicate);
        return;
    }
    const char *eng_name = engine_for_mode(mode);
    int max_sub_sqrt = (int)floor(0.47 * sqrt((double)C->n));
    int B = 0, L1 = 0, L = 0;
    if (mode == 0) {
        B = (int)ceil(cbrt((double)C->n));
        if (B < 18) B = 18;
    } else if (mode == 1) {
        B = (int)ceil(0.85 * pow((double)C->n, 0.21));
        if (B < 14) B = 14;
        L = (int)ceil(0.42 * pow((double)C->n, 0.44));
        if (B + L > max_sub_sqrt) L = max_sub_sqrt - B;
        if (L < B) L = B;
    } else {
        B = (int)ceil(0.55 * pow((double)C->n, 0.125));
        if (B < 12) B = 12;
        L1 = (int)ceil(0.65 * pow((double)C->n, 0.155));
        if (L1 < B) L1 = B;
        L = (int)ceil(0.465 * pow((double)C->n, 0.495));
        if (B + L > max_sub_sqrt) L = max_sub_sqrt - B;
        if (L < 2 * L1) {
            if (max_sub_sqrt - B >= 2 * L1) L = 2 * L1;
            else L1 = L / 2;
        }
    }

    double setup0 = now_ms();
    assert_ordinary_curve_p6(C);
    MontCtx mc;
    mont_init(&mc, C->p);
    double setup_ms = now_ms() - setup0;

    double loc0 = now_ms();
    AlgebraicLocusP6 loc;
    build_algebraic_locus_p6(C, &mc, B, L1, L, &loc);
    double locus_ms = now_ms() - loc0;

    int scan_lim = B + L1;
    uint64_t x_bound = (L > 0) ? loc.x_map_cap : loc.x_max_B;
    int min_rows = B + 40;
    int max_cap_rows = 8 * B + 512;
    SignedGainDSU dsu;
    dsu_init(&dsu, B, L, 0, C->n);
    SparseRow *rows = (SparseRow *)calloc((size_t)max_cap_rows, sizeof(SparseRow));
    int *col_deg = (int *)calloc((size_t)B, sizeof(int));
    pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
    int num_rows = 0, ready_cols = 0;

    double relation0 = now_ms();
    pthread_t th[NUM_THREADS_P6];
    GainGraphWorkerCtxP6 wctx[NUM_THREADS_P6];
    for (int t = 0; t < NUM_THREADS_P6; t++) {
        memset(&wctx[t], 0, sizeof(GainGraphWorkerCtxP6));
        wctx[t].C = C;
        wctx[t].mc = &mc;
        wctx[t].loc = &loc;
        wctx[t].scan_lim = scan_lim;
        wctx[t].x_upper_bound = x_bound;
        wctx[t].embed_target = 0;
        wctx[t].dsu = &dsu;
        wctx[t].lock = &lock;
        wctx[t].rows = rows;
        wctx[t].min_rows = min_rows;
        wctx[t].max_cap_rows = max_cap_rows;
        wctx[t].num_cols = B;
        wctx[t].num_rows_shared = &num_rows;
        wctx[t].col_deg = col_deg;
        wctx[t].ready_cols_shared = &ready_cols;
        wctx[t].seed = (0x50360000ULL ^ ((uint64_t)mode << 40)) ^
                       (C->p * 2654435761ULL) ^ (uint64_t)(t + 1);
        pthread_create(&th[t], NULL, gain_graph_sieve_worker_p6, &wctx[t]);
    }
    uint64_t rel_trials = 0, rel_s3 = 0, rel_ec = 0, rel_muls = 0, rel_invs = 0;
    for (int t = 0; t < NUM_THREADS_P6; t++) {
        pthread_join(th[t], NULL);
        rel_trials += wctx[t].trials;
        rel_s3 += wctx[t].s3_evals;
        rel_ec += wctx[t].ec_adds;
        rel_muls += wctx[t].fp_muls;
        rel_invs += wctx[t].fp_invs;
    }
    double relation_ms = now_ms() - relation0;

    double la0 = now_ms();
    uint64_t *z_fb = (uint64_t *)calloc((size_t)B, sizeof(uint64_t));
    OpStats la_st = {0};
    int ok = wiedemann_solve_inhomogeneous(rows, num_rows, B, C->n, z_fb,
                                           0x778899AAULL ^ C->p, &la_st);
    assert(ok == 1 && "Symmetrized Sparse Wiedemann failed in replay");
    double la_ms = now_ms() - la0;

    double post0 = now_ms();
    OpStats post_st = {0};
    ECPoint G = {C->gx, C->gy, 0};
    for (int i = 0; i < B; i++) {
        ECPoint lhs = ec_scalar_mul(z_fb[i], G, C->a, C->p, &post_st);
        ECPoint rhs = ec_scalar_mul(C->cofactor, loc.pts[i], C->a, C->p, &post_st);
        assert(ec_eq(lhs, rhs) && "core factor-base log replay failed");
    }
    uint8_t *known_mask = (uint8_t *)calloc((size_t)(loc.total_V + 4), sizeof(uint8_t));
    uint64_t *all_logs = (uint64_t *)calloc((size_t)(loc.total_V + 4), sizeof(uint64_t));
    for (int i = 0; i < B; i++) {
        known_mask[i] = 1;
        all_logs[i] = z_fb[i];
    }
    int known_lps = 0, known_l1 = 0;
    for (int u = 0; u < L; u++) {
        int eu = 1;
        uint64_t gu = 0, cu = 0;
        int r = dsu_find(&dsu, u, &eu, &gu, &cu);
        if (dsu.anchor_type[r] == ANCHOR_PIN) {
            all_logs[B + u] = mod_add(apply_sgn_mod(eu, dsu.pin_cst[r], C->n), cu, C->n);
            known_mask[B + u] = 1;
            known_lps++;
            if (u < L1) known_l1++;
        } else if (dsu.anchor_type[r] == ANCHOR_FB) {
            uint64_t z_r = mod_add(apply_sgn_mod((int)dsu.fb_sgn[r], z_fb[dsu.fb_col[r]], C->n),
                                   dsu.fb_cst[r], C->n);
            all_logs[B + u] = mod_add(apply_sgn_mod(eu, z_r, C->n), cu, C->n);
            known_mask[B + u] = 1;
            known_lps++;
            if (u < L1) known_l1++;
        }
    }
    int checked_lp = 0;
    for (int u = 0; u < L && checked_lp < 32; u++) {
        if (known_mask[B + u]) {
            ECPoint lhs = ec_scalar_mul(all_logs[B + u], G, C->a, C->p, &post_st);
            ECPoint rhs = ec_scalar_mul(C->cofactor, loc.pts[B + u], C->a, C->p, &post_st);
            assert(ec_eq(lhs, rhs) && "large-prime log replay failed");
            checked_lp++;
        }
    }
    int max_kscan = 512;
    CompactKnownScan kscan;
    kscan.orig_idx = (int32_t *)malloc((size_t)max_kscan * sizeof(int32_t));
    kscan.xi_m = (uint64_t *)malloc((size_t)max_kscan * sizeof(uint64_t));
    kscan.yi_m = (uint64_t *)malloc((size_t)max_kscan * sizeof(uint64_t));
    kscan.count = 0;
    for (int idx = 0; idx < loc.total_V && kscan.count < max_kscan; idx++) {
        if (known_mask[idx]) {
            kscan.orig_idx[kscan.count] = idx;
            kscan.xi_m[kscan.count] = loc.xi_m[idx];
            kscan.yi_m[kscan.count] = loc.yi_m[idx];
            kscan.count++;
        }
    }
    double post_la_ms = now_ms() - post0;

    uint64_t seed_q = (0xBEEFCAFE12340000ULL ^ ((uint64_t)mode << 32)) ^ C->n;
    for (int k = 0; k < REPLAY_TARGETS; k++) {
        (void)splitmix64(&seed_q); /* discard the original scalar fixture; Q is external */
        validate_public_target(C, &targets[k]);
        ECPoint Q = {targets[k].x, targets[k].y, 0};
        uint64_t on_ec = 0, on_muls = 0, on_invs = 0, on_s3 = 0, on_trials = 0;
        double descent0 = now_ms();
        uint64_t x_rec = online_descent_parallel_p6(C, &mc, &loc, &kscan, known_mask, all_logs, Q,
                                                    seed_q ^ (uint64_t)(k * 991), &on_ec, &on_muls,
                                                    &on_invs, &on_s3, &on_trials);
        double descent_ms = now_ms() - descent0;
        double replay0 = now_ms();
        OpStats replay_st = {0};
        ECPoint chkQ = ec_scalar_mul(x_rec, G, C->a, C->p, &replay_st);
        int verified = ec_eq(chkQ, Q);
        double replay_ms = now_ms() - replay0;
        assert(verified && "coordinate-only scalar replay failed");
        double online_ms = descent_ms + replay_ms;
        double cold_ms = setup_ms + locus_ms + relation_ms + la_ms + post_la_ms + online_ms;
        double legacy_cold_muls = (double)rel_muls + (double)la_st.fn_muls + (double)on_muls;
        double charged_muls = legacy_cold_muls + (double)post_st.fp_muls + (double)replay_st.fp_muls;
        ProcessUsage usage = process_usage();
        printf("{\"schema\":\"track26-replay-row/v1\",\"replicate\":\"%s\",\"arm\":\"%s\","
               "\"engine\":\"%s\",\"curve\":\"%s\",\"curve_index\":%d,\"family\":\"%s\","
               "\"bits\":%d,\"p\":%llu,\"n\":%llu,\"cofactor\":%llu,\"target_index\":%d,"
               "\"x\":%llu,\"y\":%llu,\"status\":\"completed\",\"verified\":true,"
               "\"recovered_scalar\":%llu,\"fb_B\":%d,\"lp_L1\":%d,\"lp_L\":%d,"
               "\"known_lps\":%d,\"known_l1\":%d,\"known_scan\":%d,\"rel_rows\":%d,"
               "\"rel_trials\":%llu,\"rel_s3_evals\":%llu,\"rel_ec_adds\":%llu,"
               "\"rel_fp_muls\":%llu,\"rel_fp_invs\":%llu,\"hits_0lp\":%llu,"
               "\"hits_1lp\":%llu,\"hits_2lp\":%llu,\"tree_merges_2lp\":%llu,"
               "\"frustrated_pins\":%llu,\"balanced_cycles\":%llu,\"setup_ms\":%.6f,"
               "\"locus_ms\":%.6f,\"relation_ms\":%.6f,\"la_ms\":%.6f,"
               "\"la_fn_muls\":%llu,\"post_la_ms\":%.6f,\"post_la_fp_muls\":%llu,"
               "\"online_trials\":%llu,\"online_s3_evals\":%llu,\"online_ec_adds\":%llu,"
               "\"online_fp_muls\":%llu,\"online_fp_invs\":%llu,\"descent_ms\":%.6f,"
               "\"replay_ms\":%.6f,\"replay_fp_muls\":%llu,\"online_ms\":%.6f,"
               "\"cold_total_ms\":%.6f,\"legacy_cold_total_muls\":%.3f,"
               "\"cold_total_fp_muls\":%.3f,"
               "\"counter_coverage\":\"legacy relation/LA/online plus post-LA and replay; locus and DSU internal modular operations not fully counted\","
               "\"workers_relation\":%d,\"workers_online\":%d,\"workers_max\":%d,"
               "\"peak_rss_kib\":%ld,\"user_s\":%.6f,\"sys_s\":%.6f}\n",
               replicate, arm_for_mode(mode), eng_name, C->name, ci, C->family, C->bits,
               (unsigned long long)C->p, (unsigned long long)C->n,
               (unsigned long long)C->cofactor, targets[k].target_index,
               (unsigned long long)targets[k].x, (unsigned long long)targets[k].y,
               (unsigned long long)x_rec, B, L1, L, known_lps, known_l1, kscan.count, num_rows,
               (unsigned long long)rel_trials, (unsigned long long)rel_s3,
               (unsigned long long)rel_ec, (unsigned long long)rel_muls,
               (unsigned long long)rel_invs, (unsigned long long)dsu.hits_0lp,
               (unsigned long long)dsu.hits_1lp, (unsigned long long)dsu.hits_2lp,
               (unsigned long long)dsu.tree_merges_2lp, (unsigned long long)dsu.frustrated_pins,
               (unsigned long long)dsu.balanced_cycles, setup_ms, locus_ms, relation_ms, la_ms,
               (unsigned long long)la_st.fn_muls, post_la_ms,
               (unsigned long long)post_st.fp_muls, (unsigned long long)on_trials,
               (unsigned long long)on_s3, (unsigned long long)on_ec,
               (unsigned long long)on_muls, (unsigned long long)on_invs, descent_ms, replay_ms,
               (unsigned long long)replay_st.fp_muls, online_ms, cold_ms, legacy_cold_muls,
               charged_muls, NUM_THREADS_P6, (C->bits >= 33) ? NUM_THREADS_P6 : 1,
               REPLAY_WORKERS, usage.peak_rss_kib, usage.user_s, usage.sys_s);
        fflush(stdout);
    }

    free(kscan.orig_idx);
    free(kscan.xi_m);
    free(kscan.yi_m);
    free(all_logs);
    free(known_mask);
    free(z_fb);
    free(col_deg);
    free(rows);
    dsu_free(&dsu);
    free_algebraic_locus_p6(&loc);
}

static void run_embedded_replay(const OrdinaryCurveP6 *C, int ci,
                                const PublicTarget targets[REPLAY_TARGETS], const char *replicate)
{
    if (!embedded_applicable(C)) {
        print_not_applicable(C, ci, "embed2lp", "PureIC_Cold_2LP_TargetEmbed", replicate);
        return;
    }
    int max_sub_sqrt = (int)floor(0.47 * sqrt((double)C->n));
    int B = (int)ceil(0.50 * pow((double)C->n, 0.115));
    if (B < 10) B = 10;
    int L1 = (int)ceil(0.60 * pow((double)C->n, 0.145));
    if (L1 < B) L1 = B;
    int L = (int)ceil(0.465 * pow((double)C->n, 0.495));
    if (B + L > max_sub_sqrt) L = max_sub_sqrt - B;
    if (L < 2 * L1) {
        if (max_sub_sqrt - B >= 2 * L1) L = 2 * L1;
        else L1 = L / 2;
    }

    double setup0 = now_ms();
    assert_ordinary_curve_p6(C);
    MontCtx mc;
    mont_init(&mc, C->p);
    double setup_ms = now_ms() - setup0;
    double loc0 = now_ms();
    AlgebraicLocusP6 loc;
    build_algebraic_locus_p6(C, &mc, B, L1, L, &loc);
    double locus_ms = now_ms() - loc0;
    int scan_lim = B + L1;
    int num_cols = B + 1;
    int min_rows = num_cols + 40;
    int max_cap_rows = 8 * num_cols + 512;
    ECPoint G = {C->gx, C->gy, 0};

    for (int ch = 0; ch < REPLAY_TARGETS; ch++) {
        validate_public_target(C, &targets[ch]);
        ECPoint Q = {targets[ch].x, targets[ch].y, 0};
        SignedGainDSU dsu;
        dsu_init(&dsu, B, L, 1, C->n);
        SparseRow *rows = (SparseRow *)calloc((size_t)max_cap_rows, sizeof(SparseRow));
        int *col_deg = (int *)calloc((size_t)num_cols, sizeof(int));
        pthread_mutex_t lock = PTHREAD_MUTEX_INITIALIZER;
        int num_rows = 0, ready_cols = 0;
        double relation0 = now_ms();
        pthread_t th[NUM_THREADS_P6];
        GainGraphWorkerCtxP6 wctx[NUM_THREADS_P6];
        for (int t = 0; t < NUM_THREADS_P6; t++) {
            memset(&wctx[t], 0, sizeof(GainGraphWorkerCtxP6));
            wctx[t].C = C;
            wctx[t].mc = &mc;
            wctx[t].loc = &loc;
            wctx[t].scan_lim = scan_lim;
            wctx[t].x_upper_bound = loc.x_map_cap;
            wctx[t].embed_target = 1;
            wctx[t].Q_target = Q;
            wctx[t].dsu = &dsu;
            wctx[t].lock = &lock;
            wctx[t].rows = rows;
            wctx[t].min_rows = min_rows;
            wctx[t].max_cap_rows = max_cap_rows;
            wctx[t].num_cols = num_cols;
            wctx[t].num_rows_shared = &num_rows;
            wctx[t].col_deg = col_deg;
            wctx[t].ready_cols_shared = &ready_cols;
            wctx[t].seed = (0xACE60000ULL ^ ((uint64_t)ch << 36)) ^
                           (C->p * 2246822519ULL) ^ (uint64_t)(t + 1);
            pthread_create(&th[t], NULL, gain_graph_sieve_worker_p6, &wctx[t]);
        }
        uint64_t rel_trials = 0, rel_s3 = 0, rel_ec = 0, rel_muls = 0, rel_invs = 0;
        for (int t = 0; t < NUM_THREADS_P6; t++) {
            pthread_join(th[t], NULL);
            rel_trials += wctx[t].trials;
            rel_s3 += wctx[t].s3_evals;
            rel_ec += wctx[t].ec_adds;
            rel_muls += wctx[t].fp_muls;
            rel_invs += wctx[t].fp_invs;
        }
        double relation_ms = now_ms() - relation0;

        double la0 = now_ms();
        uint64_t *z_sol = (uint64_t *)calloc((size_t)num_cols, sizeof(uint64_t));
        OpStats la_st = {0};
        int ok = wiedemann_solve_inhomogeneous(rows, num_rows, num_cols, C->n, z_sol,
                                               0x55AA55AAULL ^ C->p ^ (uint64_t)ch, &la_st);
        assert(ok == 1 && "target-embedded Wiedemann failed in replay");
        double la_ms = now_ms() - la0;

        double post0 = now_ms();
        OpStats post_st = {0};
        for (int i = 0; i < B; i++) {
            ECPoint lhs = ec_scalar_mul(z_sol[i], G, C->a, C->p, &post_st);
            ECPoint rhs = ec_scalar_mul(C->cofactor, loc.pts[i], C->a, C->p, &post_st);
            assert(ec_eq(lhs, rhs) && "embedded factor-base log replay failed");
        }
        double post_la_ms = now_ms() - post0;
        uint64_t x_rec = z_sol[B] % C->n;
        double replay0 = now_ms();
        OpStats replay_st = {0};
        ECPoint chkQ = ec_scalar_mul(x_rec, G, C->a, C->p, &replay_st);
        int verified = ec_eq(chkQ, Q);
        double replay_ms = now_ms() - replay0;
        assert(verified && "embedded coordinate-only scalar replay failed");
        double online_ms = relation_ms + la_ms + post_la_ms + replay_ms;
        double cold_ms = setup_ms + locus_ms + online_ms;
        double charged_muls = (double)rel_muls + (double)la_st.fn_muls +
                              (double)post_st.fp_muls + (double)replay_st.fp_muls;
        ProcessUsage usage = process_usage();
        printf("{\"schema\":\"track26-replay-row/v1\",\"replicate\":\"%s\",\"arm\":\"embed2lp\","
               "\"engine\":\"PureIC_Cold_2LP_TargetEmbed\",\"curve\":\"%s\",\"curve_index\":%d,"
               "\"family\":\"%s\",\"bits\":%d,\"p\":%llu,\"n\":%llu,\"cofactor\":%llu,"
               "\"target_index\":%d,\"x\":%llu,\"y\":%llu,\"status\":\"completed\","
               "\"verified\":true,\"recovered_scalar\":%llu,\"fb_B\":%d,\"lp_L1\":%d,"
               "\"lp_L\":%d,\"known_lps\":0,\"known_l1\":0,\"known_scan\":0,"
               "\"rel_rows\":%d,\"rel_trials\":%llu,\"rel_s3_evals\":%llu,"
               "\"rel_ec_adds\":%llu,\"rel_fp_muls\":%llu,\"rel_fp_invs\":%llu,"
               "\"hits_0lp\":%llu,\"hits_1lp\":%llu,\"hits_2lp\":%llu,"
               "\"tree_merges_2lp\":%llu,\"frustrated_pins\":%llu,\"balanced_cycles\":%llu,"
               "\"setup_ms\":%.6f,\"locus_ms\":%.6f,\"relation_ms\":%.6f,\"la_ms\":%.6f,"
               "\"la_fn_muls\":%llu,\"post_la_ms\":%.6f,\"post_la_fp_muls\":%llu,"
               "\"online_trials\":%llu,\"online_s3_evals\":%llu,\"online_ec_adds\":%llu,"
               "\"online_fp_muls\":%llu,\"online_fp_invs\":%llu,\"descent_ms\":0.0,"
               "\"replay_ms\":%.6f,\"replay_fp_muls\":%llu,\"online_ms\":%.6f,"
               "\"cold_total_ms\":%.6f,\"legacy_cold_total_muls\":%.3f,"
               "\"cold_total_fp_muls\":%.3f,"
               "\"counter_coverage\":\"legacy relation/LA plus post-LA and replay; locus and DSU internal modular operations not fully counted; descent is embedded in LA\","
               "\"workers_relation\":%d,\"workers_online\":%d,\"workers_max\":%d,"
               "\"peak_rss_kib\":%ld,\"user_s\":%.6f,\"sys_s\":%.6f}\n",
               replicate, C->name, ci, C->family, C->bits, (unsigned long long)C->p,
               (unsigned long long)C->n, (unsigned long long)C->cofactor,
               targets[ch].target_index, (unsigned long long)targets[ch].x,
               (unsigned long long)targets[ch].y, (unsigned long long)x_rec, B, L1, L, num_rows,
               (unsigned long long)rel_trials, (unsigned long long)rel_s3,
               (unsigned long long)rel_ec, (unsigned long long)rel_muls,
               (unsigned long long)rel_invs, (unsigned long long)dsu.hits_0lp,
               (unsigned long long)dsu.hits_1lp, (unsigned long long)dsu.hits_2lp,
               (unsigned long long)dsu.tree_merges_2lp, (unsigned long long)dsu.frustrated_pins,
               (unsigned long long)dsu.balanced_cycles, setup_ms, locus_ms, relation_ms, la_ms,
               (unsigned long long)la_st.fn_muls, post_la_ms,
               (unsigned long long)post_st.fp_muls, (unsigned long long)rel_trials,
               (unsigned long long)rel_s3, (unsigned long long)rel_ec,
               (unsigned long long)rel_muls, (unsigned long long)rel_invs, replay_ms,
               (unsigned long long)replay_st.fp_muls, online_ms, cold_ms, charged_muls,
               charged_muls, NUM_THREADS_P6, NUM_THREADS_P6, REPLAY_WORKERS,
               usage.peak_rss_kib, usage.user_s, usage.sys_s);
        fflush(stdout);
        free(z_sol);
        free(col_deg);
        free(rows);
        dsu_free(&dsu);
    }
    free_algebraic_locus_p6(&loc);
}

static void run_rho_replay(const OrdinaryCurveP6 *C, int ci,
                           const PublicTarget targets[REPLAY_TARGETS], const char *replicate)
{
    double setup0 = now_ms();
    ca_group group;
    ca_curve_info info;
    ca_status rc = ca_curve_group(&group, C->p, C->a, C->b, C->n, &info);
    if (rc != CA_OK) {
        fprintf(stderr, "ca_curve_group failed: %d\n", (int)rc);
        exit(1);
    }
    group.cofactor = C->cofactor;
    ca_elem base;
    uint64_t base_words[4] = {C->gx, C->gy, 0, 0};
    if (!ca_group_encode(&group, &base, base_words)) {
        fprintf(stderr, "generator encoding failed\n");
        exit(1);
    }
    double setup_ms = now_ms() - setup0;

    for (int k = 0; k < REPLAY_TARGETS; k++) {
        validate_public_target(C, &targets[k]);
        ca_elem target;
        uint64_t target_words[4] = {targets[k].x, targets[k].y, 0, 0};
        if (!ca_group_encode(&group, &target, target_words)) {
            fprintf(stderr, "target encoding failed\n");
            exit(1);
        }
        ca_rho_params rp;
        ca_rho_params_default(&rp);
        rp.threads = REPLAY_WORKERS;
        rp.r = 0;
        rp.dp_bits = -1;
        rp.walks_per_thread = 0;
        rp.negation_map = 1;
        rp.seed = targets[k].rho_seed;
        rp.max_ops = 0;
        rp.max_table_entries = 0;
        ca_stats st;
        memset(&st, 0, sizeof(st));
        uint64_t recovered = 0;
        double solve0 = now_ms();
        rc = ca_rho_solve(&group, &base, &target, &rp, &recovered, &st);
        double solve_ms = now_ms() - solve0;
        double replay0 = now_ms();
        ca_elem replay;
        uint64_t replay_ops = 0;
        int verified = 0;
        if (rc == CA_OK) {
            ca_group_mul(&group, &replay, &base, recovered, &replay_ops);
            verified = recovered < C->n && ca_group_equal(&group, &replay, &target);
        }
        double replay_ms = now_ms() - replay0;
        double online_ms = solve_ms + replay_ms;
        ProcessUsage usage = process_usage();
        printf("{\"schema\":\"track26-replay-row/v1\",\"replicate\":\"%s\",\"arm\":\"rho\","
               "\"engine\":\"ca_rho_solve_negmap_dp\",\"curve\":\"%s\",\"curve_index\":%d,"
               "\"family\":\"%s\",\"bits\":%d,\"p\":%llu,\"n\":%llu,\"cofactor\":%llu,"
               "\"target_index\":%d,\"x\":%llu,\"y\":%llu,\"status\":\"%s\","
               "\"verified\":%s,\"recovered_scalar\":%llu,\"rho_status\":%d,"
               "\"rho_seed\":%llu,\"rho_group_ops\":%llu,\"rho_dp_entries\":%llu,"
               "\"rho_restarts\":%llu,\"rho_table_bytes\":%llu,\"rho_library_s\":%.9f,"
               "\"rho_threads\":%u,\"rho_aut_order\":%u,\"setup_ms\":%.6f,"
               "\"solve_ms\":%.6f,\"replay_ms\":%.6f,\"replay_group_ops\":%llu,"
               "\"online_ms\":%.6f,\"cold_total_ms\":%.6f,\"workers_online\":%u,"
               "\"workers_max\":%d,\"peak_rss_kib\":%ld,\"user_s\":%.6f,\"sys_s\":%.6f}\n",
               replicate, C->name, ci, C->family, C->bits, (unsigned long long)C->p,
               (unsigned long long)C->n, (unsigned long long)C->cofactor,
               targets[k].target_index, (unsigned long long)targets[k].x,
               (unsigned long long)targets[k].y, rc == CA_OK ? "completed" : "failed",
               verified ? "true" : "false", (unsigned long long)recovered, (int)rc,
               (unsigned long long)targets[k].rho_seed, (unsigned long long)st.group_ops,
               (unsigned long long)st.table_entries, (unsigned long long)st.collisions,
               (unsigned long long)st.bytes_peak, st.seconds, st.threads, info.aut_order,
               setup_ms, solve_ms, replay_ms, (unsigned long long)replay_ops, online_ms,
               setup_ms + online_ms, st.threads, REPLAY_WORKERS, usage.peak_rss_kib,
               usage.user_s, usage.sys_s);
        fflush(stdout);
    }
}

int main(int argc, char **argv)
{
    if (argc >= 2 && strcmp(argv[1], "make-target") == 0) return make_target(argc, argv);
    if (argc != 6 || strcmp(argv[1], "run") != 0) {
        fprintf(stderr,
                "usage: %s run {0lp|1lp|2lp|embed2lp|rho} CURVE_INDEX PUBLIC_PANEL REPLICATE\n"
                "       %s make-target CURVE_INDEX TARGET_INDEX TARGET_SEED RHO_SEED\n",
                argv[0], argv[0]);
        return 2;
    }
    const char *arm = argv[2];
    int ci = parse_curve_index(argv[3]);
    PublicTarget targets[REPLAY_TARGETS];
    load_public_targets(argv[4], ci, targets);
    const OrdinaryCurveP6 *C = &ORDINARY_CURVES_P6[ci];
    if (strcmp(arm, "0lp") == 0) run_two_stage_replay(C, ci, 0, targets, argv[5]);
    else if (strcmp(arm, "1lp") == 0) run_two_stage_replay(C, ci, 1, targets, argv[5]);
    else if (strcmp(arm, "2lp") == 0) run_two_stage_replay(C, ci, 2, targets, argv[5]);
    else if (strcmp(arm, "embed2lp") == 0) run_embedded_replay(C, ci, targets, argv[5]);
    else if (strcmp(arm, "rho") == 0) run_rho_replay(C, ci, targets, argv[5]);
    else {
        fprintf(stderr, "unknown arm: %s\n", arm);
        return 2;
    }
    return 0;
}
