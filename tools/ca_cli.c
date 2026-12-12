/*
 * ca_cli.c - command line front end for libcryptanalysis.
 *
 *   ca version
 *   ca factor N
 *   ca prime N
 *   ca ec-order --p P --a A --b B
 *   ca gen   --group zp|ec --p P [--a A --b B] [--order N] [--x X] [--seed S]
 *   ca gpu-info
 *   ca curve --name NAME | (--group ec --p P --a A --b B [--order N]) | --list
 *            report a curve's endomorphism structure (GLV) and chosen solver
 *   cryptanalysis bsgs|rho --group zp|ec --p P --order N --g G --h H
 *   cryptanalysis rho --curve ecc2k130 [campaign walk options]
 *   ca solve --alg bsgs|rho|kangaroo|grumpy|precomp|glv|dlog|gpu-rho --group zp|ec --p P [--a A --b
 * B]
 *            --order N --g G --h H [--lo L --hi U] [--threads T] [--seed S]
 *            [--dp-bits D] [--r R] [--walks W] [--no-negation] [--m M] [--alpha F]
 *            [--solver auto|bsgs|rho|kangaroo|grumpy] [--max-ops K]
 *            gpu-rho also takes [--backend auto|cuda|emulate] [--device D]
 *            [--tpb T] [--blocks B] [--steps S]
 *            precomp also takes [--table CHAINS] [--coverage F] [--threads T]
 *            [--walks W] [--early-abort|--no-early-abort]
 *            [--max-precomp-ops K] [--max-online-ops K]
 *   ca cheon --group zp|ec --p P [--a A --b B] --order Q --g G --d D
 *            (--ga GA --gad GAD | --alpha X)
 *   ca ic    --p P --g G --h H [--method lsieve|rexp] [--B B] [--C C]
 *            [--threads T] [--seed S] [--verbose]
 *   ca crypto <args...>        dispatch to the Rust crypto CLI
 *   ca crax <args...>          dispatch to the unified cryptanalysis CLI
 *   ca icx <args...>           dispatch to the Rust elliptic-curve IC CLI
 *   ca summation-gb --p P --target-x T --domain X,... [--a A --b B] [--json]
 *   ca isogeny-walk <args...>  dispatch to the Rust isogeny walker
 *   ca num <op>   the number-theory surface of ca_modarith.h:
 *            powmod --base B --exp E --mod M | invmod --a A --mod M
 *            gcd --a A --b B | isqrt --n N | iroot --n N --k K
 *            sqrtmod --a A --p P | legendre --a A --p P
 *            crt --r1 R --m1 M --r2 R --m2 M | next-prime --n N
 *            order --a A --p P | primitive-root --p P | sieve --bound B
 *            mont --p P --a A --b B
 *   ca group <op> --group zp|ec --p P [--a A --b B] [--order N] ... :
 *            exp --elem X --k K | div --a A --b B | order --elem X
 *            generator [--seed S] | random [--seed S] | lift-x --x X
 *
 *   ca coord-job  --group zp|ec --p P [--a A --b B] --order N --g G --h H
 *                 [--dp-bits D] [--r R] [--negation] [--unit-size U] [--seed S]
 *                 [--out FILE]
 *   ca work       [--job FILE] [--coordinator URL] [--token T | --token-file F]
 *                 [--node NAME] [--threads T] [--max-seconds S] [--max-walkers W]
 *                 [--checkin-every N] [--lease-secs S] [--idle-when-solved]
 *   ca coord-status [--coordinator URL] [--token T | --token-file F]
 *
 * The distributed commands: `coord-job` writes the document every
 * participant shares and `work` is an agent that dials out to a
 * coordinator and needs no inbound reachability of its own.
 * --coordinator and --token fall back to $CA_COORDINATOR_URL and
 * $CA_COORDINATOR_TOKEN.
 *
 * The coordinator itself is a separate service, in Go:
 * bindings/go/cmd/ca-coordinator (Helm chart in deploy/helm).
 *
 * Elements: Z_p^* "123"; E(F_p) "x,y" or "inf". Native commands write one
 * JSON object on stdout; delegated Rust commands retain their own format.
 * Errors go to stderr.
 *
 * Exit status distinguishes three outcomes, so a shell caller can branch on
 * them without parsing the JSON:
 *
 *   0  an answer
 *   1  a well-posed question whose answer is that there is none: the element
 *      is not invertible, the residue is not a square, the x does not lift to
 *      a curve point, the search found no generator, the log was not found
 *   2  a malformed invocation: unknown command, missing or unparseable option
 *
 * Coverage of the public headers is checked by scripts/cli_smoke.sh, which is
 * where a newly exported function that no command reaches will show up.
 */
#include "cryptanalysis/cryptanalysis.h"
#include "ca_device.cuh"
#include "ca_internal.h" /* ca_now: the CLI already links the static library */

#include <fcntl.h>
#include <dirent.h>
#include <errno.h>
#include <limits.h>
#include <pthread.h>
#include <signal.h>
#include <spawn.h>
#include <stdatomic.h>
#include <time.h>
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/file.h>
#include <sys/wait.h>
#include <unistd.h>

static int argc_g;
static char **argv_g;

static _Noreturn void die(const char *msg);

/* C11 5.1.2.2.1p2 guarantees argv[0]..argv[argc-1] are non-null, but a static
 * analyser only sees a char ** of unknown provenance.  Say it once, here. */
static int arg_is(int i, const char *name)
{
    const char *a = argv_g[i];
    return a != NULL && strcmp(a, name) == 0;
}

static const char *opt(const char *name)
{
    for (int i = 2; i < argc_g; i++) {
        if (!arg_is(i, name)) continue;
        if (i + 1 == argc_g) die("option requires a value");
        return argv_g[i + 1];
    }
    return NULL;
}

static int flag(const char *name)
{
    for (int i = 2; i < argc_g; i++)
        if (arg_is(i, name)) return 1;
    return 0;
}

static uint64_t opt_u64(const char *name, uint64_t def)
{
    const char *v = opt(name);
    if (!v) return def;
    if (v[0] == '-') die("option value must be nonnegative");
    char *end = NULL;
    errno = 0;
    unsigned long long u = strtoull(v, &end, 0);
    if (end == v || *end != '\0' || errno == ERANGE) die("option value is not a valid uint64 integer");
    return (uint64_t)u;
}

static uint32_t opt_u32(const char *name, uint32_t def)
{
    uint64_t value = opt_u64(name, def);
    if (value > UINT32_MAX) die("option value exceeds uint32 range");
    return (uint32_t)value;
}

/* Optional nonnegative int32 option: absent => -1 (choose automatically). */
static int32_t opt_i32_auto(const char *name)
{
    if (!opt(name)) return -1;
    uint64_t value = opt_u64(name, 0);
    if (value > INT32_MAX) die("option value exceeds int32 range");
    return (int32_t)value;
}

/* strtod, not atof: atof cannot report a malformed value (cert-err34-c). */
static double opt_f(const char *name, double def)
{
    const char *v = opt(name);
    if (!v) return def;
    char *end = NULL;
    double d = strtod(v, &end);
    if (end == v || *end != '\0') die("option value is not a number");
    return d;
}

static _Noreturn void die(const char *msg)
{
    fprintf(stderr, "error: %s\n", msg);
    exit(2);
}

static _Noreturn void die_status(ca_status rc)
{
    const char *m = ca_last_error();
    fprintf(stderr, "error: %s%s%s\n", ca_status_string(rc), m && *m ? ": " : "", m ? m : "");
    printf("{\"status\":\"%s\"}\n", ca_status_string(rc));
    exit(1);
}

static _Noreturn void usage(void)
{
    fprintf(
        stderr,
        "usage: cryptanalysis <command> [options]  (ca is a compatible alias)\n"
        "  bsgs  --group zp|ec --p P --order N --g G --h H [--lo L --hi U]\n"
        "        [--table M] [--verbose] [--state-dir DIR] [--resume] [--s3-uri URI]\n"
        "        [--progress-every SEC] [--checkpoint-every SEC] [--sync-every SEC]\n"
        "  rho   --group zp|ec --p P --order N --g G --h H [--threads T]\n"
        "        [--verbose] [--progress-every SEC] [--state-dir DIR] [--resume]\n"
        "        [--checkpoint-every SEC] [--s3-uri s3://BUCKET/PREFIX] [--sync-every SEC]\n"
        "  solve --alg glv --group ec --p P --a A --b B --order N --g G --h H\n"
        "        [--seed S] [--max-ops K] [--verbose] [--progress-every SEC]\n"
        "        [--state-dir DIR] [--resume] [--checkpoint-every SEC]\n"
        "        [--s3-uri s3://BUCKET/PREFIX] [--sync-every SEC]\n"
        "  solve --alg gpu-rho --group zp|ec --p P --order N --g G --h H\n"
        "        [--backend auto|cuda|emulate] [--device D] [--tpb T] [--blocks B]\n"
        "        [--steps S] [--max-ops K] [--verbose] [--progress-every SEC]\n"
        "        [--state-dir DIR] [--resume] [--checkpoint-every SEC]\n"
        "        [--s3-uri s3://BUCKET/PREFIX] [--sync-every SEC]\n"
        "  grumpy --group zp|ec --p P --order N --g G --h H --lo L --hi U\n"
        "        [--m M] [--alpha A] [--verbose] [--state-dir DIR] [--resume] [--s3-uri URI]\n"
        "        [--progress-every SEC] [--checkpoint-every SEC] [--sync-every SEC]\n"
        "  kangaroo --group zp|ec --p P --order N --g G --h H --lo L --hi U\n"
        "        [--herd H] [--jumps J] [--dp-bits D] [--max-ops K]\n"
        "        [--verbose] [--progress-every SEC] [--state-dir DIR] [--resume]\n"
        "        [--checkpoint-every SEC] [--s3-uri s3://BUCKET/PREFIX] [--sync-every SEC]\n"
        "  solve --alg precomp --group zp|ec --p P --order N --g G --h H\n"
        "        [--table M] [--coverage F] [--threads T] [--verbose]\n"
        "        [--progress-every SEC] [--checkpoint-every SEC] [--state-dir DIR]\n"
        "        [--resume] [--s3-uri s3://BUCKET/PREFIX] [--sync-every SEC]\n"
        "  solve --alg dlog --group zp|ec --p P --order N --g G --h H\n"
        "        [--solver auto|bsgs|rho|kangaroo|grumpy] [--verbose]\n"
        "        [--progress-every SEC] [--checkpoint-every SEC] [--state-dir DIR]\n"
        "        [--resume] [--s3-uri s3://BUCKET/PREFIX] [--sync-every SEC]\n"
        "  rho   --curve ecc2k130 [--backend cuda|metal] [walk options]\n"
        "        cuda: campaign sigma walk; metal: separate table walk\n"
        "        --check [--kat F] checks the selected backend (KAT: cuda only)\n"
        "  version | factor N | prime N | ec-order --p P --a A --b B | gpu-info\n"
        "  gen   --group zp|ec --p P [--a A --b B] [--order N] [--x X] [--seed S]\n"
        "  solve --alg bsgs|rho|kangaroo|grumpy|precomp|glv|dlog|gpu-rho --group zp|ec --p P [--a "
        "A "
        "--b B]\n"
        "        --order N --g G --h H [--lo L --hi U] [--threads T] [--seed S] ...\n"
        "  curve --name NAME | (--group ec --p P --a A --b B [--order N]) | --list\n"
        "  cheon --group zp|ec --p P [--a A --b B] --order Q --g G --d D (--ga GA --gad GAD | "
        "--alpha X)\n"
        "  ic    --p P --g G --h H [--method lsieve|rexp] [--B B] [--C C] [--threads T] "
        "[--verbose]\n"
        "        [--progress-every SEC] [--state-dir DIR] [--resume]\n"
        "        [--max-relation-tries K]  (rexp only)\n"
        "        [--s3-uri s3://BUCKET/PREFIX] [--sync-every SEC]  (lsieve or rexp state)\n"
        "        index calculus in the multiplicative group of a prime field\n"
        "  summation-gb --p P --target-x T --domain X,... [--a A --b B] [--json]\n"
        "        S4 reduced lex basis and field counts via ca-icx (override: CA_ICX_BIN)\n"
        "  m4gb  --input FILE [--field Q] [--vars N] [--format default|mqchallenge]\n"
        "        [--bin PATH | --bin-dir DIR] [--threads T] [--timeout SEC] [--out FILE]\n"
        "        [--keep] [--verbose]  (env: CA_M4GB_BIN, CA_M4GB_DIR)\n"
        "        Groebner basis / root of a polynomial system over GF(q), q < 2^16 prime or 2^k,\n"
        "        by the external M4GB solver (scripts/m4gb_build.sh)\n"
        "  crypto <args...> | crax <args...> | icx <args...> | isogeny-walk <args...>\n"
        "        delegate to the corresponding Rust CLI (binary override: CA_CRYPTO_BIN,\n"
        "        CA_CRAX_BIN, CA_ICX_BIN, or CA_ISOGENY_WALK_BIN)\n"
        "  num   powmod|invmod|gcd|isqrt|iroot|sqrtmod|legendre|crt|next-prime|order|\n"
        "        primitive-root|sieve|mont  (see the header comment for each op's options)\n"
        "  group exp|div|order|generator|random|lift-x --group zp|ec --p P [--a A --b B] ...\n"
        "  coord-job --group zp|ec --p P --order N --g G --h H [--dp-bits D] [--r R]\n"
        "            [--negation] [--unit-size U] [--seed S] [--out FILE]\n"
        "  work      [--coordinator URL] [--token-file F] [--node NAME] [--threads T]\n"
        "            [--max-seconds S] [--max-walkers W] [--checkin-every N]\n"
        "            [--lease-secs S] [--idle-when-solved]\n"
        "  coord-status [--coordinator URL] [--token-file F]\n"
        "  wide  gen|bsgs|kangaroo|rho|dlog --group zp|ec --p P [--a A --b B] [--order N]\n"
        "        [--cofactor C] --g G --h H [--lo LO --width W] [--q Q] [--x X] [--seed S]\n"
        "        groups and discrete logs for primes, orders and scalars up to 2^256\n"
        "        (P, N, scalars: decimal or 0x hex; EC points: \"x,y\" or O; width, q < 2^64)\n");
    exit(2);
}

/* Keep the C number-theory API distinct while making the sibling Rust
 * analysis tools reachable from the ca front door. execvp forwards the
 * argument vector directly: no shell, quoting change, or copied credentials.
 * The child owns stdout, stderr, and the exit status. */
static int delegate_cli(const char *env_name, const char *default_binary, char *fallback_binary,
                        int first_arg)
{
    if (first_arg < 1 || first_arg > argc_g) {
        fprintf(stderr, "error: delegated command is missing\n");
        return 2;
    }
    const char *configured = getenv(env_name);
    const char *binary = configured && *configured ? configured : default_binary;
    size_t count = (size_t)(argc_g - first_arg);
    char **child = calloc(count + 2, sizeof(*child));
    if (!child) {
        fprintf(stderr, "error: cannot allocate argument vector\n");
        return 2;
    }
    /* Preserve the launcher name in help and errors for top-level commands. */
    const char *program = first_arg == 1 ? argv_g[0] : binary;
    char *binary_copy = malloc(strlen(program) + 1);
    if (!binary_copy) {
        free(child);
        fprintf(stderr, "error: cannot allocate binary name\n");
        return 2;
    }
    memcpy(binary_copy, program, strlen(program) + 1);
    child[0] = binary_copy;
    memcpy(child + 1, argv_g + first_arg, count * sizeof(*child));
    child[count + 1] = NULL;
    /* The operator explicitly selects this delegate through the documented
     * environment override; it is intentionally an executable, not remote input. */
    // NOLINTNEXTLINE(clang-analyzer-optin.taint.GenericTaint)
    execvp(binary, child);
    int saved_errno = errno;
    if (saved_errno == ENOENT && fallback_binary && binary == default_binary) {
        child[0] = fallback_binary;
        // NOLINTNEXTLINE(clang-analyzer-optin.taint.GenericTaint)
        execvp(fallback_binary, child);
        saved_errno = errno;
    }
    fprintf(stderr, "error: cannot execute %s for %s: %s\n", binary, env_name,
            strerror(saved_errno));
    free(binary_copy);
    free(child);
    return saved_errno == ENOENT ? 127 : 126;
}

static void make_group(ca_group *g)
{
    const char *kind = opt("--group");
    uint64_t p = opt_u64("--p", 0);
    uint64_t order = opt_u64("--order", 0);
    if (!kind || !p) die("--group and --p are required");
    ca_status rc;
    if (strcmp(kind, "zp") == 0)
        rc = ca_group_zp_init(g, p, order);
    else if (strcmp(kind, "ec") == 0)
        rc = ca_group_ec_init(g, p, opt_u64("--a", 0), opt_u64("--b", 0), order);
    else
        die("--group must be zp or ec");
    if (rc != CA_OK) die_status(rc);
}

static uint64_t parse_elem_component(const char *s, char **end)
{
    if (!s || s[0] < '0' || s[0] > '9') die("element coordinate is not an unsigned integer");
    errno = 0;
    unsigned long long value = strtoull(s, end, 0);
    if (errno == ERANGE) die("element coordinate exceeds uint64 range");
    return (uint64_t)value;
}

static void parse_elem(const ca_group *g, const char *s, ca_elem *e)
{
    uint64_t w[4] = {0, 0, 0, 0};
    if (!s) die("missing element");
    char *end;
    if (g->kind == CA_GROUP_ZP) {
        w[0] = parse_elem_component(s, &end);
        if (*end != '\0') die("Zp element must be an unsigned integer");
    } else if (strcmp(s, "inf") == 0 || strcmp(s, "O") == 0) {
        w[2] = 1;
    } else {
        w[0] = parse_elem_component(s, &end);
        if (*end != ',') die("EC element must be x,y or inf");
        w[1] = parse_elem_component(end + 1, &end);
        if (*end != '\0') die("EC element must be x,y or inf");
    }
    if (!ca_group_encode(g, e, w)) die("element is not in the group");
}

static void print_elem(const ca_group *g, const ca_elem *e)
{
    uint64_t w[4];
    ca_group_decode(g, w, e);
    if (g->kind == CA_GROUP_ZP)
        printf("\"%" PRIu64 "\"", w[0]);
    else if (w[2])
        printf("\"inf\"");
    else
        printf("\"%" PRIu64 ",%" PRIu64 "\"", w[0], w[1]);
}

static void print_stats(const ca_stats *st)
{
    printf("\"ops\":%" PRIu64 ",\"iterations\":%" PRIu64 ",\"table_entries\":%" PRIu64
           ",\"collisions\":%" PRIu64 ",\"bytes_peak\":%" PRIu64 ",\"seconds\":%.6f,\"threads\":%u",
           st->group_ops, st->iterations, st->table_entries, st->collisions, st->bytes_peak,
           st->seconds, st->threads);
}

static int cmd_gen(void)
{
    ca_group g;
    make_group(&g);
    uint64_t seed = opt_u64("--seed", 0);
    if (g.kind == CA_GROUP_EC && g.order == 0) {
        uint64_t n;
        ca_status rc = ca_ec_count_points(g.p, g.a, g.b, &n, NULL);
        if (rc != CA_OK) die_status(rc);
        ca_factorization f;
        ca_factorize(n, &f);
        g.order = f.f[f.count - 1].p;
        g.cofactor = n / g.order;
    }
    ca_elem gen, h;
    ca_status rc = ca_group_find_generator(&g, &gen, seed);
    if (rc != CA_OK) die_status(rc);
    uint64_t x = opt("--x") ? opt_u64("--x", 0) : 0;
    if (!opt("--x"))
        ca_group_random_power(&g, &h, &gen, seed ? seed + 1 : 0, &x);
    else
        ca_group_mul(&g, &h, &gen, x, NULL);
    printf("{\"status\":\"ok\",\"group\":\"%s\",\"p\":%" PRIu64 ",",
           g.kind == CA_GROUP_ZP ? "zp" : "ec", g.p);
    if (g.kind == CA_GROUP_EC) printf("\"a\":%" PRIu64 ",\"b\":%" PRIu64 ",", g.a, g.b);
    printf("\"order\":%" PRIu64 ",\"cofactor\":%" PRIu64 ",\"g\":", g.order, g.cofactor);
    print_elem(&g, &gen);
    printf(",\"h\":");
    print_elem(&g, &h);
    printf(",\"x\":%" PRIu64 "}\n", x);
    return 0;
}

static int cmd_rho_durable(const ca_group *g, const ca_elem *base, const ca_elem *target,
                           const ca_rho_params *params, int glv);
static int cmd_gpu_rho_durable(const ca_group *g, const ca_elem *base,
                               const ca_elem *target, const ca_gpu_rho_params *params);
static int cmd_kangaroo_durable(const ca_group *g, const ca_elem *base, const ca_elem *target,
                                uint64_t lo, uint64_t hi, const ca_kangaroo_params *params);
static int cmd_interval_durable(const char *alg, const ca_group *g,
                                 const ca_elem *base, const ca_elem *target,
                                 uint64_t lo, uint64_t hi, const ca_bsgs_params *bp,
                                 const ca_grumpy_params *gp);
static int cmd_precomp_durable(const ca_group *g, const ca_elem *base,
                                const ca_elem *target, const ca_precomp_params *params);
static int cmd_dlog_durable(const ca_group *g, const ca_elem *base,
                            const ca_elem *target, const ca_dlog_params *params);

static int cmd_solve(const char *selected_alg)
{
    ca_group g;
    make_group(&g);
    if (selected_alg && opt("--alg")) die("--alg belongs to solve, not an algorithm subcommand");
    const char *alg = selected_alg ? selected_alg : opt("--alg");
    if (!alg) die("--alg is required");
    int durable = flag("--verbose") || flag("-v") || opt("--progress-every") ||
                  opt("--checkpoint-every") || opt("--state-dir") || flag("--resume") ||
                  opt("--s3-uri") || opt("--sync-every");
    if (durable && strcmp(alg, "rho") && strcmp(alg, "glv") &&
        strcmp(alg, "gpu-rho") && strcmp(alg, "kangaroo") &&
        strcmp(alg, "bsgs") && strcmp(alg, "grumpy") &&
        strcmp(alg, "precomp") && strcmp(alg, "dlog"))
        die("live progress and resumable state require --alg rho, glv, gpu-rho, kangaroo, bsgs, grumpy, precomp or dlog");
    ca_elem base, target;
    parse_elem(&g, opt("--g"), &base);
    parse_elem(&g, opt("--h"), &target);
    uint64_t lo = opt_u64("--lo", 0), hi = opt_u64("--hi", 0);
    ca_dlog_params dp;
    ca_dlog_params_default(&dp);
    dp.rho.threads = opt_u32("--threads", 1);
    dp.rho.seed = dp.kangaroo.seed = opt_u64("--seed", 0);
    dp.rho.dp_bits = opt_i32_auto("--dp-bits");
    dp.rho.r = opt_u32("--r", 0);
    dp.rho.walks_per_thread = opt_u32("--walks", 0);
    dp.rho.negation_map = !flag("--no-negation");
    dp.rho.max_ops = dp.bsgs.max_ops = dp.kangaroo.max_ops = dp.grumpy.max_ops =
        opt_u64("--max-ops", 0);
    dp.bsgs.table_size = opt_u64("--table", 0);
    dp.kangaroo.dp_bits = opt_i32_auto("--dp-bits");
    dp.kangaroo.herd_size = opt_u32("--herd", 0);
    dp.kangaroo.jumps = opt_u32("--jumps", 0);
    dp.grumpy.m = opt_u64("--m", 0);
    dp.grumpy.alpha = opt_f("--alpha", 0.7);
    const char *solver = opt("--solver");
    if (solver) {
        if (!strcmp(solver, "auto"))
            dp.solver = CA_SOLVER_AUTO;
        else if (!strcmp(solver, "bsgs"))
            dp.solver = CA_SOLVER_BSGS;
        else if (!strcmp(solver, "rho"))
            dp.solver = CA_SOLVER_RHO;
        else if (!strcmp(solver, "kangaroo"))
            dp.solver = CA_SOLVER_KANGAROO;
        else if (!strcmp(solver, "grumpy"))
            dp.solver = CA_SOLVER_GRUMPY;
        else
            die("unknown --solver");
    }
    uint64_t x = 0;
    ca_stats st = {0};
    ca_status rc;
    if (durable && !strcmp(alg, "rho"))
        return cmd_rho_durable(&g, &base, &target, &dp.rho, 0);
    if (durable && !strcmp(alg, "kangaroo"))
        return cmd_kangaroo_durable(&g, &base, &target, lo, hi, &dp.kangaroo);
    if (durable && (!strcmp(alg, "bsgs") || !strcmp(alg, "grumpy")))
        return cmd_interval_durable(alg, &g, &base, &target, lo, hi,
                                    &dp.bsgs, &dp.grumpy);
    if (durable && !strcmp(alg, "dlog"))
        return cmd_dlog_durable(&g, &base, &target, &dp);
    if (!strcmp(alg, "gpu-rho")) {
        ca_gpu_rho_params gp;
        ca_gpu_rho_params_default(&gp);
        const char *be = opt("--backend");
        if (be) {
            if (!strcmp(be, "auto"))
                gp.backend = CA_GPU_BACKEND_AUTO;
            else if (!strcmp(be, "cuda"))
                gp.backend = CA_GPU_BACKEND_CUDA;
            else if (!strcmp(be, "emulate"))
                gp.backend = CA_GPU_BACKEND_EMULATE;
            else
                die("--backend must be auto, cuda or emulate");
        }
        gp.device = opt("--device") ? opt_i32_auto("--device") : 0;
        gp.threads_per_block = opt_u32("--tpb", 0);
        gp.blocks = opt_u32("--blocks", 0);
        gp.steps_per_launch = opt_u32("--steps", 0);
        gp.r = opt_u32("--r", 0);
        gp.dp_bits = opt_i32_auto("--dp-bits");
        gp.negation_map = !flag("--no-negation");
        gp.seed = opt_u64("--seed", 0);
        gp.max_ops = opt_u64("--max-ops", 0);
        if (durable) return cmd_gpu_rho_durable(&g, &base, &target, &gp);
        rc = ca_gpu_rho_solve(&g, &base, &target, &gp, &x, &st);
        if (rc == CA_OK) {
            printf("{\"status\":\"ok\",\"alg\":\"gpu-rho\",\"x\":%" PRIu64 ",\"launches\":%u,", x,
                   st.reserved);
            print_stats(&st);
            printf("}\n");
            return 0;
        }
        printf("{\"status\":\"%s\",\"alg\":\"gpu-rho\",", ca_status_string(rc));
        print_stats(&st);
        printf("}\n");
        fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
        return 1;
    }
    if (!strcmp(alg, "glv")) {
        if (g.kind != CA_GROUP_EC) die("--alg glv needs --group ec");
        ca_group cg;
        ca_curve_info info;
        rc = ca_curve_group(&cg, g.p, g.a, g.b, g.order, &info);
        if (rc != CA_OK) die_status(rc);
        /* base/target are valid in cg: identical curve and Montgomery domain. */
        if (durable || opt("--max-ops"))
            return cmd_rho_durable(&cg, &base, &target, &dp.rho, 1);
        rc = ca_curve_solve(&cg, &base, &target, opt_u64("--seed", 0), &x, &info, &st);
        const char *ek = info.endo == CA_CURVE_ENDO_J0      ? "j0"
                         : info.endo == CA_CURVE_ENDO_J1728 ? "j1728"
                                                            : "none";
        if (rc == CA_OK) {
            printf("{\"status\":\"ok\",\"alg\":\"glv\",\"x\":%" PRIu64
                   ",\"endomorphism\":\"%s\",\"aut_order\":%u,\"lambda\":%" PRIu64
                   ",\"rho_speedup\":%.4f,",
                   x, ek, info.aut_order, info.lambda, info.rho_speedup);
            print_stats(&st);
            printf("}\n");
            return 0;
        }
        printf("{\"status\":\"%s\",\"alg\":\"glv\",", ca_status_string(rc));
        print_stats(&st);
        printf("}\n");
        fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
        return 1;
    }
    if (!strcmp(alg, "precomp")) {
        ca_precomp_params pp;
        ca_precomp_params_default(&pp);
        pp.seed = opt_u64("--seed", 0);
        pp.dp_bits = opt_i32_auto("--dp-bits");
        pp.r = opt_u32("--r", 0);
        pp.table_size = opt_u64("--table", 0);
        pp.coverage = opt_f("--coverage", 0);
        pp.threads = opt_u32("--threads", 1);
        pp.walks = opt_u32("--walks", 0);
        pp.early_abort = flag("--early-abort") ? 1 : (flag("--no-early-abort") ? 0 : -1);
        pp.max_precomp_ops = opt_u64("--max-precomp-ops", 0);
        pp.max_online_ops = opt_u64("--max-online-ops", 0);
        if (durable) return cmd_precomp_durable(&g, &base, &target, &pp);
        ca_stats build = {0}, online = {0};
        ca_precomp_table *ptab = NULL;
        rc = ca_precomp_table_new(&g, &base, &pp, &ptab, &build);
        if (rc != CA_OK) {
            printf("{\"status\":\"%s\",\"alg\":\"precomp\"}\n", ca_status_string(rc));
            fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
            return 1;
        }
        int32_t dp_bits = 0;
        uint64_t chains = 0, precomp_ops = 0;
        uint32_t rr = 0;
        ca_precomp_table_info(ptab, &dp_bits, &chains, &rr, &precomp_ops);
        rc = ca_precomp_table_solve(ptab, &target, &x, &online);
        if (rc == CA_OK) {
            printf("{\"status\":\"ok\",\"alg\":\"precomp\",\"x\":%" PRIu64
                   ",\"precomp_ops\":%" PRIu64 ",\"chains\":%" PRIu64 ",\"dp_bits\":%" PRId32
                   ",\"r\":%u,",
                   x, precomp_ops, chains, dp_bits, rr);
            print_stats(&online);
            printf("}\n");
            ca_precomp_table_free(ptab);
            return 0;
        }
        printf("{\"status\":\"%s\",\"alg\":\"precomp\",\"precomp_ops\":%" PRIu64 ",",
               ca_status_string(rc), precomp_ops);
        print_stats(&online);
        printf("}\n");
        fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
        ca_precomp_table_free(ptab);
        return 1;
    }
    if (!strcmp(alg, "bsgs"))
        rc = ca_bsgs_solve(&g, &base, &target, lo, hi, &dp.bsgs, &x, &st);
    else if (!strcmp(alg, "rho"))
        rc = ca_rho_solve(&g, &base, &target, &dp.rho, &x, &st);
    else if (!strcmp(alg, "kangaroo"))
        rc = ca_kangaroo_solve(&g, &base, &target, lo, hi, &dp.kangaroo, &x, &st);
    else if (!strcmp(alg, "grumpy"))
        rc = ca_grumpy_solve(&g, &base, &target, lo, hi, &dp.grumpy, &x, &st);
    else if (!strcmp(alg, "dlog"))
        rc = ca_pohlig_hellman(&g, &base, &target, &dp, &x, &st);
    else
        die("unknown --alg");
    if (rc != CA_OK) {
        printf("{\"status\":\"%s\",\"alg\":\"%s\",", ca_status_string(rc), alg);
        print_stats(&st);
        printf("}\n");
        fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
        return 1;
    }
    printf("{\"status\":\"ok\",\"alg\":\"%s\",\"x\":%" PRIu64 ",", alg, x);
    print_stats(&st);
    printf("}\n");
    return 0;
}

/* ECC2K-130 walks use private curve-specific backends. CUDA uses the live
 * campaign's sigma walk; Metal uses a separate table walk and corpus. This is
 * a walk, not a general arbitrary-target DLP solver. */
static int cmd_ecc2k130_rho(void)
{
    const char *selected_backend = flag("--backend") ? opt("--backend") : "cuda";
    if (!selected_backend ||
        (strcmp(selected_backend, "cuda") && strcmp(selected_backend, "metal")))
        die("--backend must be cuda or metal");
    if (!strcmp(selected_backend, "metal") && (flag("--kat") || flag("--checkpoint")))
        die("Metal table walk has no campaign KAT or CUDA checkpoint format");
    char self[PATH_MAX];
#ifdef __linux__
    ssize_t n = readlink("/proc/self/exe", self, sizeof(self) - 1);
    if (n > 0) {
        self[n] = '\0';
    } else if (!realpath(argv_g[0], self)) {
        die("cannot locate cryptanalysis executable");
    }
#else
    if (!realpath(argv_g[0], self)) die("cannot locate cryptanalysis executable");
#endif
    char *slash = strrchr(self, '/');
    if (!slash) die("cannot locate cryptanalysis executable directory");
    *slash = '\0';
    char backend[PATH_MAX];
    int npath = snprintf(backend, sizeof(backend), "%s/../libexec/cryptanalysis/ecc2k130-rho-%s",
                         self, selected_backend);
    if (npath < 0 || (size_t)npath >= sizeof(backend)) die("backend path is too long");
    if (access(backend, X_OK) != 0)
        die("selected ECC2K-130 rho backend is not installed beside cryptanalysis");
    char **args = calloc((size_t)argc_g + 1, sizeof(*args));
    if (!args) die("cannot allocate backend arguments");
    int j = 0;
    args[j++] = backend;
    if (flag("--check") && flag("--bench")) die("choose only one of --check and --bench");
    args[j++] = flag("--check") ? "check" : flag("--bench") ? "bench" : "walk";
    for (int i = 2; i < argc_g; ++i) {
        if (!strcmp(argv_g[i], "--check") || !strcmp(argv_g[i], "--bench")) continue;
        if (!strcmp(argv_g[i], "--backend")) {
            ++i;
            if (i >= argc_g || strcmp(argv_g[i], selected_backend)) die("invalid --backend value");
            continue;
        }
        if (!strcmp(argv_g[i], "--curve")) {
            ++i;
            if (i >= argc_g || strcmp(argv_g[i], "ecc2k130")) die("--curve must be ecc2k130");
            continue;
        }
        args[j++] = argv_g[i];
    }
    args[j] = NULL;
    execv(backend, args);
    die("cannot execute ECC2K-130 rho kernel");
}

static int cmd_cheon(void)
{
    ca_group g;
    make_group(&g);
    ca_elem gen, ga, gad;
    parse_elem(&g, opt("--g"), &gen);
    uint64_t d = opt_u64("--d", 0);
    if (!d) {
        double cost;
        d = ca_cheon_best_divisor(g.order, &cost);
    }
    if (opt("--alpha")) {
        ca_status rc = ca_cheon_make_instance(&g, &gen, opt_u64("--alpha", 0), d, &ga, &gad);
        if (rc != CA_OK) die_status(rc);
    } else {
        parse_elem(&g, opt("--ga"), &ga);
        parse_elem(&g, opt("--gad"), &gad);
    }
    uint64_t alpha = 0;
    ca_stats st = {0};
    ca_cheon_params cp;
    ca_cheon_params_default(&cp);
    cp.max_exps = opt_u64("--max-exps", 0);
    ca_status rc = ca_cheon_solve(&g, &gen, &ga, &gad, d, &cp, &alpha, &st);
    if (rc != CA_OK) die_status(rc);
    printf("{\"status\":\"ok\",\"alpha\":%" PRIu64 ",\"d\":%" PRIu64 ",\"exponentiations\":%" PRIu64
           ",",
           alpha, d, st.iterations);
    print_stats(&st);
    printf(",\"g_alpha\":");
    print_elem(&g, &ga);
    printf(",\"g_alpha_d\":");
    print_elem(&g, &gad);
    printf("}\n");
    return 0;
}

static char *ic_path(const char *dir, const char *name)
{
    size_t n = strlen(dir) + strlen(name) + 2;
    char *p = malloc(n);
    if (p) snprintf(p, n, "%s/%s", dir, name);
    return p;
}

static int ic_atomic_file(const char *dir, const char *name, const char *body)
{
    char *path = ic_path(dir, name), *tmp = ic_path(dir, ".writing.tmp.XXXXXX");
    if (!path || !tmp) { free(path); free(tmp); return 0; }
    int fd = mkstemp(tmp);
    size_t n = strlen(body);
    int ok = fd >= 0;
    size_t written = 0;
    while (ok && written < n) {
        ssize_t m = write(fd, body + written, n - written);
        if (m < 0 && errno == EINTR) continue;
        if (m <= 0) { ok = 0; break; }
        written += (size_t)m;
    }
    if (ok) ok = fsync(fd) == 0;
    if (fd >= 0 && close(fd) != 0) ok = 0;
    if (ok && rename(tmp, path) != 0) ok = 0;
    if (ok) {
        int dfd = open(dir, O_RDONLY);
        if (dfd < 0 || fsync(dfd) != 0) ok = 0;
        if (dfd >= 0) close(dfd);
    }
    if (!ok) unlink(tmp);
    free(path); free(tmp);
    return ok;
}

static int ic_manifest_matches(const char *dir, const char *expected, size_t capacity)
{
    char *path = ic_path(dir, "manifest.json");
    if (!path) return 0;
    FILE *f = fopen(path, "rb");
    free(path);
    if (!f) return 0;
    size_t n = strnlen(expected, capacity);
    if (n == capacity) {
        fclose(f);
        return 0;
    }
    char *got = malloc(n ? n : 1);
    int ok = got && fread(got, 1, n, f) == n && fgetc(f) == EOF &&
             memcmp(got, expected, n) == 0;
    free(got);
    fclose(f);
    return ok;
}

static int ic_dir_empty(const char *dir)
{
    DIR *d = opendir(dir);
    if (!d) return 0;
    const struct dirent *e;
    int empty = 1;
    while ((e = readdir(d))) {
        if (strcmp(e->d_name, ".") && strcmp(e->d_name, "..") &&
            strcmp(e->d_name, ".run.lock")) { empty = 0; break; }
    }
    closedir(d);
    return empty;
}

static int ic_s3_sync(const char *from, const char *to)
{
    /* Sync can run beside allocator-using sieve threads.  Do not allocate
     * in a forked child, where another thread may have held malloc's lock. */
    extern char **environ;
    char *src = strdup(from), *dst = strdup(to);
    if (!src || !dst) { free(src); free(dst); return 0; }
    char *const args[] = {"aws", "s3", "sync", src, dst,
                          "--only-show-errors", "--exclude", "*.tmp",
                          "--exclude", "*.tmp.*", "--exclude", "*.lock", NULL};
    pid_t pid;
    int spawn_error = posix_spawnp(&pid, "aws", NULL, NULL, args, environ);
    free(src); free(dst);
    if (spawn_error != 0) return 0;
    int status = 0;
    while (waitpid(pid, &status, 0) < 0) {
        if (errno != EINTR) return 0;
    }
    return WIFEXITED(status) && WEXITSTATUS(status) == 0;
}

typedef struct ic_sync_state {
    const char *dir, *uri;
    const char *label;
    uint32_t interval;
    int verbose;
    atomic_int stop;
} ic_sync_state;

static void *ic_sync_worker(void *arg)
{
    ic_sync_state *s = arg;
    uint32_t elapsed = 0;
    while (!atomic_load(&s->stop)) {
        sleep(1);
        if (atomic_load(&s->stop)) break;
        if (++elapsed < s->interval) continue;
        elapsed = 0;
        int ok = ic_s3_sync(s->dir, s->uri);
        if (s->verbose) fprintf(stderr, "[%s] S3 sync %s\n", s->label,
                                ok ? "complete" : "failed; will retry");
    }
    return NULL;
}

static int cmd_rho_durable(const ca_group *g, const ca_elem *base, const ca_elem *target,
                           const ca_rho_params *params, int glv)
{
    const char *alg = glv ? "glv" : "rho";
    int verbose = flag("--verbose") || flag("-v") || opt("--progress-every");
    const char *state_dir = opt("--state-dir"), *s3_uri = opt("--s3-uri");
    int resume = flag("--resume");
    uint32_t progress_interval = opt_u32("--progress-every", 5);
    uint32_t checkpoint_interval = opt_u32("--checkpoint-every", 60);
    uint32_t sync_interval = opt_u32("--sync-every", 60);
    if (!progress_interval || !checkpoint_interval || !sync_interval)
        die("progress, checkpoint and sync intervals must be positive");
    if ((resume || s3_uri || opt("--checkpoint-every") || opt("--sync-every")) && !state_dir)
        die("--resume, --s3-uri, --checkpoint-every and --sync-every require --state-dir");
    if (opt("--sync-every") && !s3_uri) die("--sync-every requires --s3-uri");
    if (s3_uri) {
        if (strncmp(s3_uri, "s3://", 5)) die("--s3-uri must be s3://BUCKET/PREFIX");
        const char *sep = strchr(s3_uri + 5, '/');
        if (!sep || sep == s3_uri + 5 || !sep[1])
            die("--s3-uri must be s3://BUCKET/PREFIX");
    }
    uint64_t gw[4], hw[4];
    ca_group_decode(g, gw, base);
    ca_group_decode(g, hw, target);
    char manifest[2048];
    int ml = snprintf(manifest, sizeof(manifest),
        "{\"schema\":1,\"command\":\"%s\",\"kind\":%u,\"p\":%" PRIu64
        ",\"a\":%" PRIu64 ",\"b\":%" PRIu64 ",\"order\":%" PRIu64
        ",\"cofactor\":%" PRIu64 ",\"g\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"h\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"threads\":%u,\"r\":%u,\"dp_bits\":%d,\"walks\":%u,"
        "\"negation\":%d,\"seed\":%" PRIu64 "}\n",
        alg, (unsigned)g->kind, g->p, g->a, g->b, g->order, g->cofactor,
        gw[0], gw[1], gw[2], gw[3], hw[0], hw[1], hw[2], hw[3],
        params->threads, params->r, params->dp_bits, params->walks_per_thread,
        params->negation_map, params->seed);
    if (ml < 0 || (size_t)ml >= sizeof(manifest)) die("manifest is too long");
    int lock_fd = -1;
    char *checkpoint = NULL;
    if (state_dir) {
        if (mkdir(state_dir, 0700) != 0 && errno != EEXIST) die("cannot create --state-dir");
        struct stat ds;
        if (stat(state_dir, &ds) != 0 || !S_ISDIR(ds.st_mode)) die("--state-dir is not a directory");
        char *lock_path = ic_path(state_dir, ".run.lock");
        if (!lock_path) die("out of memory");
        lock_fd = open(lock_path, O_RDWR | O_CREAT, 0600);
        free(lock_path);
        if (lock_fd < 0 || flock(lock_fd, LOCK_EX | LOCK_NB) != 0)
            die("state directory is already in use");
        checkpoint = ic_path(state_dir, glv ? "glv.ckpt" : "rho.dp");
        if (!checkpoint) die("out of memory");
        if (!resume) {
            if (!ic_dir_empty(state_dir)) die("--state-dir is not empty; use --resume for this run");
            if (s3_uri && !ic_s3_sync(s3_uri, state_dir)) die("cannot inspect S3 prefix");
            if (!ic_dir_empty(state_dir)) die("S3 prefix is not empty; use a new prefix or --resume");
            if (!ic_atomic_file(state_dir, "manifest.json", manifest)) die("cannot persist run manifest");
        } else {
            char *manifest_path = ic_path(state_dir, "manifest.json");
            if (!manifest_path) die("out of memory");
            int have_local = access(manifest_path, F_OK) == 0;
            free(manifest_path);
            if (have_local && !ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (!have_local && !ic_dir_empty(state_dir))
                die("cannot restore into a nonempty directory without a run manifest");
            if ((!have_local || access(checkpoint, F_OK) != 0) && s3_uri &&
                !ic_s3_sync(s3_uri, state_dir)) die("cannot restore run artifacts from S3");
            if (!ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (access(checkpoint, F_OK) != 0 && g->order >= 64 &&
                !ca_group_is_identity(g, target))
                die("no walk checkpoint found for --resume");
        }
        if (!ic_atomic_file(state_dir, "result.json", "{\"status\":\"running\"}\n"))
            die("cannot persist run status");
        if (verbose) fprintf(stderr, "[%s] state directory: %s%s\n", alg, state_dir,
                             resume ? " (resume)" : "");
    }
    ic_sync_state sync = {0};
    pthread_t sync_thread;
    int syncing = 0;
    if (s3_uri) {
        sync.dir = state_dir; sync.uri = s3_uri; sync.label = alg;
        sync.interval = sync_interval; sync.verbose = verbose;
        atomic_init(&sync.stop, 0);
        if (pthread_create(&sync_thread, NULL, ic_sync_worker, &sync) != 0)
            die("cannot start S3 sync worker");
        syncing = 1;
    }
    uint64_t x = 0;
    ca_stats st = {0};
    ca_curve_info info = {0};
    ca_status rc = glv
        ? ca_curve_solve_checkpointed(g, base, target, params->seed, checkpoint,
                                      progress_interval, checkpoint_interval, verbose,
                                      params->max_ops, &x, &info, &st)
        : ca_rho_solve_checkpointed(g, base, target, params, checkpoint,
                                    progress_interval, checkpoint_interval,
                                    verbose, &x, &st);
    if (syncing) { atomic_store(&sync.stop, 1); pthread_join(sync_thread, NULL); }
    char result[1024];
    const char *ek = info.endo == CA_CURVE_ENDO_J0 ? "j0"
                     : info.endo == CA_CURVE_ENDO_J1728 ? "j1728" : "none";
    int nr;
    if (glv)
        nr = snprintf(result, sizeof(result),
            "{\"status\":\"%s\",\"alg\":\"glv\",\"x\":%" PRIu64
            ",\"endomorphism\":\"%s\",\"aut_order\":%u,\"lambda\":%" PRIu64
            ",\"rho_speedup\":%.4f,\"ops\":%" PRIu64 ",\"iterations\":%" PRIu64
            ",\"table_entries\":%" PRIu64 ",\"collisions\":%" PRIu64
            ",\"bytes_peak\":%" PRIu64 ",\"seconds\":%.6f,\"threads\":%u}\n",
            ca_status_string(rc), rc == CA_OK ? x : 0, ek, info.aut_order,
            info.lambda, info.rho_speedup, st.group_ops, st.iterations,
            st.table_entries, st.collisions, st.bytes_peak, st.seconds, st.threads);
    else
        nr = snprintf(result, sizeof(result),
            "{\"status\":\"%s\",\"alg\":\"rho\",\"x\":%" PRIu64
            ",\"ops\":%" PRIu64 ",\"iterations\":%" PRIu64
            ",\"table_entries\":%" PRIu64 ",\"collisions\":%" PRIu64
            ",\"bytes_peak\":%" PRIu64 ",\"seconds\":%.6f,\"threads\":%u}\n",
            ca_status_string(rc), rc == CA_OK ? x : 0, st.group_ops, st.iterations,
            st.table_entries, st.collisions, st.bytes_peak, st.seconds, st.threads);
    if (nr < 0 || (size_t)nr >= sizeof(result)) die("result is too long");
    if (state_dir && !ic_atomic_file(state_dir, "result.json", result))
        die("cannot persist walk result");
    int uploaded = !s3_uri || ic_s3_sync(state_dir, s3_uri);
    if (verbose && s3_uri) fprintf(stderr, "[%s] final S3 sync %s\n", alg,
                                   uploaded ? "complete" : "failed");
    if (uploaded) fputs(result, stdout);
    else printf("{\"status\":\"storage error\",\"compute_status\":\"%s\"}\n",
                ca_status_string(rc));
    if (rc != CA_OK) fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
    if (!uploaded) fprintf(stderr, "error: final S3 sync failed; local state is in %s\n", state_dir);
    if (lock_fd >= 0) close(lock_fd);
    free(checkpoint);
    return rc == CA_OK && uploaded ? 0 : 1;
}

static int cmd_gpu_rho_durable(const ca_group *g, const ca_elem *base,
                               const ca_elem *target, const ca_gpu_rho_params *params)
{
    int verbose = flag("--verbose") || flag("-v") || opt("--progress-every");
    const char *state_dir = opt("--state-dir"), *s3_uri = opt("--s3-uri");
    int resume = flag("--resume");
    uint32_t progress_interval = opt_u32("--progress-every", 5);
    uint32_t checkpoint_interval = opt_u32("--checkpoint-every", 60);
    uint32_t sync_interval = opt_u32("--sync-every", 60);
    if (!progress_interval || !checkpoint_interval || !sync_interval)
        die("progress, checkpoint and sync intervals must be positive");
    if ((resume || s3_uri || opt("--checkpoint-every") || opt("--sync-every")) && !state_dir)
        die("--resume, --s3-uri, --checkpoint-every and --sync-every require --state-dir");
    if (opt("--sync-every") && !s3_uri) die("--sync-every requires --s3-uri");
    if (s3_uri) {
        if (strncmp(s3_uri, "s3://", 5)) die("--s3-uri must be s3://BUCKET/PREFIX");
        const char *sep = strchr(s3_uri + 5, '/');
        if (!sep || sep == s3_uri + 5 || !sep[1])
            die("--s3-uri must be s3://BUCKET/PREFIX");
    }
    uint64_t gw[4], hw[4];
    ca_group_decode(g, gw, base);
    ca_group_decode(g, hw, target);
    char manifest[2048];
    int ml = snprintf(manifest, sizeof(manifest),
        "{\"schema\":1,\"command\":\"gpu-rho\",\"kind\":%u,\"p\":%" PRIu64
        ",\"a\":%" PRIu64 ",\"b\":%" PRIu64 ",\"order\":%" PRIu64
        ",\"cofactor\":%" PRIu64 ",\"g\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"h\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"backend\":%u,\"device\":%d,\"tpb\":%u,\"blocks\":%u,"
        "\"steps\":%u,\"r\":%u,\"dp_bits\":%d,\"negation\":%d,\"seed\":%" PRIu64 "}\n",
        (unsigned)g->kind, g->p, g->a, g->b, g->order, g->cofactor,
        gw[0], gw[1], gw[2], gw[3], hw[0], hw[1], hw[2], hw[3],
        (unsigned)params->backend, params->device, params->threads_per_block,
        params->blocks, params->steps_per_launch, params->r, params->dp_bits,
        params->negation_map, params->seed);
    if (ml < 0 || (size_t)ml >= sizeof(manifest)) die("manifest is too long");
    int lock_fd = -1;
    char *checkpoint = NULL;
    if (state_dir) {
        if (mkdir(state_dir, 0700) != 0 && errno != EEXIST) die("cannot create --state-dir");
        struct stat ds;
        if (stat(state_dir, &ds) != 0 || !S_ISDIR(ds.st_mode))
            die("--state-dir is not a directory");
        char *lock_path = ic_path(state_dir, ".run.lock");
        if (!lock_path) die("out of memory");
        lock_fd = open(lock_path, O_RDWR | O_CREAT, 0600);
        free(lock_path);
        if (lock_fd < 0 || flock(lock_fd, LOCK_EX | LOCK_NB) != 0)
            die("state directory is already in use");
        checkpoint = ic_path(state_dir, "gpu-rho.dp");
        if (!checkpoint) die("out of memory");
        if (!resume) {
            if (!ic_dir_empty(state_dir)) die("--state-dir is not empty; use --resume for this run");
            if (s3_uri && !ic_s3_sync(s3_uri, state_dir)) die("cannot inspect S3 prefix");
            if (!ic_dir_empty(state_dir)) die("S3 prefix is not empty; use a new prefix or --resume");
            if (!ic_atomic_file(state_dir, "manifest.json", manifest))
                die("cannot persist run manifest");
        } else {
            char *manifest_path = ic_path(state_dir, "manifest.json");
            if (!manifest_path) die("out of memory");
            int have_local = access(manifest_path, F_OK) == 0;
            free(manifest_path);
            if (have_local && !ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (!have_local && !ic_dir_empty(state_dir))
                die("cannot restore into a nonempty directory without a run manifest");
            if ((!have_local || access(checkpoint, F_OK) != 0) && s3_uri &&
                !ic_s3_sync(s3_uri, state_dir)) die("cannot restore run artifacts from S3");
            if (!ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (access(checkpoint, F_OK) != 0 && g->order >= 4096 &&
                !ca_group_is_identity(g, target))
                die("no GPU rho checkpoint found for --resume");
        }
        if (!ic_atomic_file(state_dir, "result.json", "{\"status\":\"running\"}\n"))
            die("cannot persist run status");
        if (verbose) fprintf(stderr, "[gpu-rho] state directory: %s%s\n", state_dir,
                             resume ? " (resume)" : "");
    }
    ic_sync_state sync = {0};
    pthread_t sync_thread;
    int syncing = 0;
    if (s3_uri) {
        sync.dir = state_dir; sync.uri = s3_uri; sync.label = "gpu-rho";
        sync.interval = sync_interval; sync.verbose = verbose;
        atomic_init(&sync.stop, 0);
        if (pthread_create(&sync_thread, NULL, ic_sync_worker, &sync) != 0)
            die("cannot start S3 sync worker");
        syncing = 1;
    }
    uint64_t x = 0;
    ca_stats st = {0};
    ca_gpu_backend selected_backend = params->backend;
    if (selected_backend == CA_GPU_BACKEND_AUTO)
        selected_backend = ca_gpu_cuda_compiled() && ca_gpu_device_count() > params->device
                               ? CA_GPU_BACKEND_CUDA : CA_GPU_BACKEND_EMULATE;
    ca_status rc = ca_gpu_rho_solve_checkpointed(g, base, target, params, checkpoint,
                                                  progress_interval, checkpoint_interval,
                                                  verbose, &x, &st);
    if (syncing) { atomic_store(&sync.stop, 1); pthread_join(sync_thread, NULL); }
    char result[1024];
    int nr = snprintf(result, sizeof(result),
        "{\"status\":\"%s\",\"alg\":\"gpu-rho\",\"x\":%" PRIu64
        ",\"backend\":\"%s\",\"launches\":%u,\"ops\":%" PRIu64
        ",\"distinguished_points\":%" PRIu64 ",\"restarts\":%" PRIu64
        ",\"table_entries\":%" PRIu64 ",\"bytes_peak\":%" PRIu64
        ",\"seconds\":%.6f,\"threads\":%u}\n",
        ca_status_string(rc), rc == CA_OK ? x : 0, ca_gpu_backend_name(selected_backend),
        st.reserved, st.group_ops, st.iterations, st.collisions, st.table_entries,
        st.bytes_peak, st.seconds, st.threads);
    if (nr < 0 || (size_t)nr >= sizeof(result)) die("result is too long");
    if (state_dir && !ic_atomic_file(state_dir, "result.json", result))
        die("cannot persist GPU rho result");
    int uploaded = !s3_uri || ic_s3_sync(state_dir, s3_uri);
    if (verbose && s3_uri) fprintf(stderr, "[gpu-rho] final S3 sync %s\n",
                                   uploaded ? "complete" : "failed");
    if (uploaded) fputs(result, stdout);
    else printf("{\"status\":\"storage error\",\"compute_status\":\"%s\"}\n",
                ca_status_string(rc));
    if (rc != CA_OK) fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
    if (!uploaded) fprintf(stderr, "error: final S3 sync failed; local state is in %s\n", state_dir);
    if (lock_fd >= 0) close(lock_fd);
    free(checkpoint);
    return rc == CA_OK && uploaded ? 0 : 1;
}

static int cmd_interval_durable(const char *alg, const ca_group *g,
                                 const ca_elem *base, const ca_elem *target,
                                 uint64_t lo, uint64_t hi, const ca_bsgs_params *bp,
                                 const ca_grumpy_params *gp)
{
    int verbose = flag("--verbose") || flag("-v") || opt("--progress-every");
    const char *state_dir = opt("--state-dir"), *s3_uri = opt("--s3-uri");
    int resume = flag("--resume");
    uint32_t progress_interval = opt_u32("--progress-every", 5);
    uint32_t checkpoint_interval = opt_u32("--checkpoint-every", 60);
    uint32_t sync_interval = opt_u32("--sync-every", 60);
    if (!progress_interval || !checkpoint_interval || !sync_interval)
        die("progress, checkpoint and sync intervals must be positive");
    if ((resume || s3_uri || opt("--checkpoint-every") || opt("--sync-every")) && !state_dir)
        die("--resume, --s3-uri, --checkpoint-every and --sync-every require --state-dir");
    if (opt("--sync-every") && !s3_uri) die("--sync-every requires --s3-uri");
    if (s3_uri) {
        if (strncmp(s3_uri, "s3://", 5)) die("--s3-uri must be s3://BUCKET/PREFIX");
        const char *sep = strchr(s3_uri + 5, '/');
        if (!sep || sep == s3_uri + 5 || !sep[1])
            die("--s3-uri must be s3://BUCKET/PREFIX");
    }
    uint64_t gw[4], hw[4];
    ca_group_decode(g, gw, base);
    ca_group_decode(g, hw, target);
    char manifest[2048];
    int ml = snprintf(manifest, sizeof(manifest),
        "{\"schema\":1,\"command\":\"%s\",\"kind\":%u,\"p\":%" PRIu64
        ",\"a\":%" PRIu64 ",\"b\":%" PRIu64 ",\"order\":%" PRIu64
        ",\"cofactor\":%" PRIu64 ",\"g\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"h\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"lo\":%" PRIu64 ",\"hi\":%" PRIu64 ",\"table\":%" PRIu64
        ",\"m\":%" PRIu64 ",\"alpha\":%.17g,\"endo_kind\":%u,"
        "\"aut_order\":%u,\"endo_lambda\":%" PRIu64
        ",\"endo_c\":%" PRIu64 "}\n",
        alg, (unsigned)g->kind, g->p, g->a, g->b, g->order, g->cofactor,
        gw[0], gw[1], gw[2], gw[3], hw[0], hw[1], hw[2], hw[3],
        lo, hi, !strcmp(alg, "bsgs") ? bp->table_size : 0,
        !strcmp(alg, "grumpy") ? gp->m : 0,
        !strcmp(alg, "grumpy") ? gp->alpha : 0.0, g->endo_kind,
        g->aut_order, g->endo_lambda, g->endo_c_mont);
    if (ml < 0 || (size_t)ml >= sizeof(manifest)) die("manifest is too long");
    int lock_fd = -1;
    char *checkpoint = NULL;
    if (state_dir) {
        if (mkdir(state_dir, 0700) != 0 && errno != EEXIST) die("cannot create --state-dir");
        struct stat ds;
        if (stat(state_dir, &ds) != 0 || !S_ISDIR(ds.st_mode)) die("--state-dir is not a directory");
        char *lock_path = ic_path(state_dir, ".run.lock");
        if (!lock_path) die("out of memory");
        lock_fd = open(lock_path, O_RDWR | O_CREAT, 0600);
        free(lock_path);
        if (lock_fd < 0 || flock(lock_fd, LOCK_EX | LOCK_NB) != 0)
            die("state directory is already in use");
        checkpoint = ic_path(state_dir, !strcmp(alg, "bsgs") ? "bsgs.ckpt" : "grumpy.ckpt");
        if (!checkpoint) die("out of memory");
        if (!resume) {
            if (!ic_dir_empty(state_dir)) die("--state-dir is not empty; use --resume for this run");
            if (s3_uri && !ic_s3_sync(s3_uri, state_dir)) die("cannot inspect S3 prefix");
            if (!ic_dir_empty(state_dir)) die("S3 prefix is not empty; use a new prefix or --resume");
            if (!ic_atomic_file(state_dir, "manifest.json", manifest)) die("cannot persist run manifest");
        } else {
            char *manifest_path = ic_path(state_dir, "manifest.json");
            if (!manifest_path) die("out of memory");
            int have_local = access(manifest_path, F_OK) == 0;
            free(manifest_path);
            if (have_local && !ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (!have_local && !ic_dir_empty(state_dir))
                die("cannot restore into a nonempty directory without a run manifest");
            if ((!have_local || access(checkpoint, F_OK) != 0) && s3_uri &&
                !ic_s3_sync(s3_uri, state_dir)) die("cannot restore run artifacts from S3");
            if (!ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (access(checkpoint, F_OK) != 0) die("no interval checkpoint found for --resume");
        }
        if (!ic_atomic_file(state_dir, "result.json", "{\"status\":\"running\"}\n"))
            die("cannot persist run status");
        if (verbose) fprintf(stderr, "[%s] state directory: %s%s\n", alg, state_dir,
                             resume ? " (resume)" : "");
    }
    ic_sync_state sync = {0};
    pthread_t sync_thread;
    int syncing = 0;
    if (s3_uri) {
        sync.dir = state_dir; sync.uri = s3_uri; sync.label = alg;
        sync.interval = sync_interval; sync.verbose = verbose;
        atomic_init(&sync.stop, 0);
        if (pthread_create(&sync_thread, NULL, ic_sync_worker, &sync) != 0)
            die("cannot start S3 sync worker");
        syncing = 1;
    }
    uint64_t x = 0;
    ca_stats st = {0};
    ca_status rc = !strcmp(alg, "bsgs") ?
        ca_bsgs_solve_checkpointed(g, base, target, lo, hi, bp, checkpoint,
                                   progress_interval, checkpoint_interval,
                                   verbose, &x, &st) :
        ca_grumpy_solve_checkpointed(g, base, target, lo, hi, gp, checkpoint,
                                     progress_interval, checkpoint_interval,
                                     verbose, &x, &st);
    if (syncing) { atomic_store(&sync.stop, 1); pthread_join(sync_thread, NULL); }
    char result[1024];
    int nr = snprintf(result, sizeof(result),
        "{\"status\":\"%s\",\"alg\":\"%s\",\"x\":%" PRIu64
        ",\"ops\":%" PRIu64 ",\"iterations\":%" PRIu64
        ",\"table_entries\":%" PRIu64 ",\"collisions\":%" PRIu64
        ",\"bytes_peak\":%" PRIu64 ",\"seconds\":%.6f,\"threads\":%u}\n",
        ca_status_string(rc), alg, rc == CA_OK ? x : 0, st.group_ops, st.iterations,
        st.table_entries, st.collisions, st.bytes_peak, st.seconds, st.threads);
    if (nr < 0 || (size_t)nr >= sizeof(result)) die("result is too long");
    if (state_dir && !ic_atomic_file(state_dir, "result.json", result))
        die("cannot persist interval result");
    int uploaded = !s3_uri || ic_s3_sync(state_dir, s3_uri);
    if (verbose && s3_uri) fprintf(stderr, "[%s] final S3 sync %s\n", alg,
                                   uploaded ? "complete" : "failed");
    if (uploaded) fputs(result, stdout);
    else printf("{\"status\":\"storage error\",\"compute_status\":\"%s\"}\n",
                ca_status_string(rc));
    if (rc != CA_OK) fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
    if (!uploaded) fprintf(stderr, "error: final S3 sync failed; local state is in %s\n", state_dir);
    if (lock_fd >= 0) close(lock_fd);
    free(checkpoint);
    return rc == CA_OK && uploaded ? 0 : 1;
}

static int cmd_precomp_durable(const ca_group *g, const ca_elem *base,
                               const ca_elem *target, const ca_precomp_params *params)
{
    int verbose = flag("--verbose") || flag("-v") || opt("--progress-every");
    const char *state_dir = opt("--state-dir"), *s3_uri = opt("--s3-uri");
    int resume = flag("--resume");
    uint32_t progress_interval = opt_u32("--progress-every", 5);
    uint32_t checkpoint_interval = opt_u32("--checkpoint-every", 60);
    uint32_t sync_interval = opt_u32("--sync-every", 60);
    if (!progress_interval || !checkpoint_interval || !sync_interval)
        die("progress, checkpoint and sync intervals must be positive");
    if ((resume || s3_uri || opt("--checkpoint-every") || opt("--sync-every")) && !state_dir)
        die("--resume, --s3-uri, --checkpoint-every and --sync-every require --state-dir");
    if (opt("--sync-every") && !s3_uri) die("--sync-every requires --s3-uri");
    if (s3_uri) {
        if (strncmp(s3_uri, "s3://", 5)) die("--s3-uri must be s3://BUCKET/PREFIX");
        const char *sep = strchr(s3_uri + 5, '/');
        if (!sep || sep == s3_uri + 5 || !sep[1])
            die("--s3-uri must be s3://BUCKET/PREFIX");
    }
    uint64_t gw[4], hw[4];
    ca_group_decode(g, gw, base); ca_group_decode(g, hw, target);
    char manifest[2048];
    int ml = snprintf(manifest, sizeof(manifest),
        "{\"schema\":1,\"command\":\"precomp\",\"kind\":%u,\"p\":%" PRIu64
        ",\"a\":%" PRIu64 ",\"b\":%" PRIu64 ",\"order\":%" PRIu64
        ",\"cofactor\":%" PRIu64 ",\"g\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"h\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"r\":%u,\"dp_bits\":%d,\"table\":%" PRIu64
        ",\"coverage\":%.17g,\"chain_limit\":%" PRIu64
        ",\"max_precomp_ops\":%" PRIu64 ",\"max_online_ops\":%" PRIu64
        ",\"threads\":%u,\"walks\":%u,\"early_abort\":%d,\"seed\":%" PRIu64
        ",\"endo_kind\":%u,\"endo_lambda\":%" PRIu64 ",\"endo_c\":%" PRIu64 "}\n",
        (unsigned)g->kind, g->p, g->a, g->b, g->order, g->cofactor,
        gw[0], gw[1], gw[2], gw[3], hw[0], hw[1], hw[2], hw[3],
        params->r, params->dp_bits, params->table_size, params->coverage,
        params->chain_limit, params->max_precomp_ops, params->max_online_ops,
        params->threads, params->walks, params->early_abort, params->seed,
        g->endo_kind, g->endo_lambda, g->endo_c_mont);
    if (ml < 0 || (size_t)ml >= sizeof(manifest)) die("manifest is too long");
    char *table_path = NULL, *online_path = NULL;
    int lock_fd = -1;
    if (state_dir) {
        if (mkdir(state_dir, 0700) != 0 && errno != EEXIST) die("cannot create --state-dir");
        struct stat ds;
        if (stat(state_dir, &ds) != 0 || !S_ISDIR(ds.st_mode)) die("--state-dir is not a directory");
        char *lock_path = ic_path(state_dir, ".run.lock");
        if (!lock_path) die("out of memory");
        lock_fd = open(lock_path, O_RDWR | O_CREAT, 0600);
        free(lock_path);
        if (lock_fd < 0 || flock(lock_fd, LOCK_EX | LOCK_NB) != 0)
            die("state directory is already in use");
        table_path = ic_path(state_dir, "precomp.table.ckpt");
        online_path = ic_path(state_dir, "precomp.online.ckpt");
        if (!table_path || !online_path) die("out of memory");
        if (!resume) {
            if (!ic_dir_empty(state_dir)) die("--state-dir is not empty; use --resume for this run");
            if (s3_uri && !ic_s3_sync(s3_uri, state_dir)) die("cannot inspect S3 prefix");
            if (!ic_dir_empty(state_dir)) die("S3 prefix is not empty; use a new prefix or --resume");
            if (!ic_atomic_file(state_dir, "manifest.json", manifest)) die("cannot persist run manifest");
        } else {
            char *manifest_path = ic_path(state_dir, "manifest.json");
            if (!manifest_path) die("out of memory");
            int have_local = access(manifest_path, F_OK) == 0;
            free(manifest_path);
            if (have_local && !ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (!have_local && !ic_dir_empty(state_dir))
                die("cannot restore into a nonempty directory without a run manifest");
            if ((!have_local || access(table_path, F_OK) != 0 ||
                 access(online_path, F_OK) != 0) && s3_uri &&
                !ic_s3_sync(s3_uri, state_dir)) die("cannot restore precomp artifacts from S3");
            if (!ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (access(table_path, F_OK) != 0) die("no precomp table checkpoint found for --resume");
        }
        if (!ic_atomic_file(state_dir, "result.json", "{\"status\":\"running\"}\n"))
            die("cannot persist run status");
        if (verbose) fprintf(stderr, "[precomp] state directory: %s%s\n", state_dir,
                             resume ? " (resume)" : "");
    }
    ic_sync_state sync = {0};
    pthread_t sync_thread;
    int syncing = 0;
    if (s3_uri) {
        sync.dir = state_dir; sync.uri = s3_uri; sync.label = "precomp";
        sync.interval = sync_interval; sync.verbose = verbose;
        atomic_init(&sync.stop, 0);
        if (pthread_create(&sync_thread, NULL, ic_sync_worker, &sync) != 0)
            die("cannot start S3 sync worker");
        syncing = 1;
    }
    ca_stats build = {0}, online = {0};
    ca_precomp_table *ptab = NULL;
    uint64_t x = 0, chains = 0, precomp_ops = 0;
    int32_t dp_bits = 0;
    uint32_t rr = 0;
    ca_status rc = ca_precomp_table_new_checkpointed(g, base, params, table_path,
                            progress_interval, checkpoint_interval, verbose, &ptab, &build);
    if (rc == CA_OK) {
        ca_precomp_table_info(ptab, &dp_bits, &chains, &rr, &precomp_ops);
        rc = ca_precomp_table_solve_checkpointed(ptab, target, online_path,
                         progress_interval, checkpoint_interval, verbose, &x, &online);
    }
    if (syncing) { atomic_store(&sync.stop, 1); pthread_join(sync_thread, NULL); }
    char result[1024];
    int nr = snprintf(result, sizeof(result),
        "{\"status\":\"%s\",\"alg\":\"precomp\",\"x\":%" PRIu64
        ",\"precomp_ops\":%" PRIu64 ",\"chains\":%" PRIu64
        ",\"dp_bits\":%" PRId32 ",\"r\":%u,\"ops\":%" PRIu64
        ",\"iterations\":%" PRIu64 ",\"table_entries\":%" PRIu64
        ",\"seconds\":%.6f}\n",
        ca_status_string(rc), rc == CA_OK ? x : 0, precomp_ops, chains,
        dp_bits, rr, online.group_ops, online.iterations,
        online.table_entries, build.seconds + online.seconds);
    if (nr < 0 || (size_t)nr >= sizeof(result)) die("result is too long");
    if (state_dir && !ic_atomic_file(state_dir, "result.json", result))
        die("cannot persist precomp result");
    int uploaded = !s3_uri || ic_s3_sync(state_dir, s3_uri);
    if (verbose && s3_uri) fprintf(stderr, "[precomp] final S3 sync %s\n",
                                   uploaded ? "complete" : "failed");
    if (uploaded) fputs(result, stdout);
    else printf("{\"status\":\"storage error\",\"compute_status\":\"%s\"}\n",
                ca_status_string(rc));
    if (rc != CA_OK) fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
    if (!uploaded) fprintf(stderr, "error: final S3 sync failed; local state is in %s\n", state_dir);
    ca_precomp_table_free(ptab);
    if (lock_fd >= 0) close(lock_fd);
    free(table_path); free(online_path);
    return rc == CA_OK && uploaded ? 0 : 1;
}

static int cmd_dlog_durable(const ca_group *g, const ca_elem *base,
                            const ca_elem *target, const ca_dlog_params *params)
{
    int verbose = flag("--verbose") || flag("-v") || opt("--progress-every");
    const char *state_dir = opt("--state-dir"), *s3_uri = opt("--s3-uri");
    int resume = flag("--resume");
    uint32_t progress_interval = opt_u32("--progress-every", 5);
    uint32_t checkpoint_interval = opt_u32("--checkpoint-every", 60);
    uint32_t sync_interval = opt_u32("--sync-every", 60);
    if (!progress_interval || !checkpoint_interval || !sync_interval)
        die("progress, checkpoint and sync intervals must be positive");
    if ((resume || s3_uri || opt("--checkpoint-every") || opt("--sync-every")) && !state_dir)
        die("--resume, --s3-uri, --checkpoint-every and --sync-every require --state-dir");
    if (opt("--sync-every") && !s3_uri) die("--sync-every requires --s3-uri");
    if (s3_uri) {
        if (strncmp(s3_uri, "s3://", 5)) die("--s3-uri must be s3://BUCKET/PREFIX");
        const char *sep = strchr(s3_uri + 5, '/');
        if (!sep || sep == s3_uri + 5 || !sep[1])
            die("--s3-uri must be s3://BUCKET/PREFIX");
    }
    uint64_t gw[4], hw[4];
    ca_group_decode(g, gw, base); ca_group_decode(g, hw, target);
    char manifest[2048];
    int ml = snprintf(manifest, sizeof(manifest),
        "{\"schema\":1,\"command\":\"dlog\",\"kind\":%u,\"p\":%" PRIu64
        ",\"a\":%" PRIu64 ",\"b\":%" PRIu64 ",\"order\":%" PRIu64
        ",\"cofactor\":%" PRIu64 ",\"g\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"h\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"solver\":%u,\"bsgs_max_prime\":%" PRIu64
        ",\"table\":%" PRIu64 ",\"rho_threads\":%u,\"rho_r\":%u,"
        "\"rho_dp_bits\":%d,\"rho_walks\":%u,\"negation\":%d,"
        "\"rho_seed\":%" PRIu64 ",\"rho_max_entries\":%" PRIu64
        ",\"herd\":%u,\"kangaroo_dp_bits\":%d,\"jumps\":%u,"
        "\"kangaroo_seed\":%" PRIu64 ",\"m\":%" PRIu64
        ",\"alpha\":%.17g,\"endo_kind\":%u,\"endo_lambda\":%" PRIu64
        ",\"endo_c\":%" PRIu64 "}\n",
        (unsigned)g->kind, g->p, g->a, g->b, g->order, g->cofactor,
        gw[0], gw[1], gw[2], gw[3], hw[0], hw[1], hw[2], hw[3],
        (unsigned)params->solver, params->bsgs_max_prime, params->bsgs.table_size,
        params->rho.threads, params->rho.r, params->rho.dp_bits,
        params->rho.walks_per_thread, params->rho.negation_map,
        params->rho.seed, params->rho.max_table_entries,
        params->kangaroo.herd_size, params->kangaroo.dp_bits,
        params->kangaroo.jumps, params->kangaroo.seed,
        params->grumpy.m, params->grumpy.alpha,
        g->endo_kind, g->endo_lambda, g->endo_c_mont);
    if (ml < 0 || (size_t)ml >= sizeof(manifest)) die("manifest is too long");
    char *prefix = NULL, *checkpoint = NULL;
    int lock_fd = -1;
    if (state_dir) {
        if (mkdir(state_dir, 0700) != 0 && errno != EEXIST) die("cannot create --state-dir");
        struct stat ds;
        if (stat(state_dir, &ds) != 0 || !S_ISDIR(ds.st_mode)) die("--state-dir is not a directory");
        char *lock_path = ic_path(state_dir, ".run.lock");
        if (!lock_path) die("out of memory");
        lock_fd = open(lock_path, O_RDWR | O_CREAT, 0600);
        free(lock_path);
        if (lock_fd < 0 || flock(lock_fd, LOCK_EX | LOCK_NB) != 0)
            die("state directory is already in use");
        prefix = ic_path(state_dir, "dlog");
        checkpoint = ic_path(state_dir, "dlog.ckpt");
        if (!prefix || !checkpoint) die("out of memory");
        if (!resume) {
            if (!ic_dir_empty(state_dir)) die("--state-dir is not empty; use --resume for this run");
            if (s3_uri && !ic_s3_sync(s3_uri, state_dir)) die("cannot inspect S3 prefix");
            if (!ic_dir_empty(state_dir)) die("S3 prefix is not empty; use a new prefix or --resume");
            if (!ic_atomic_file(state_dir, "manifest.json", manifest)) die("cannot persist run manifest");
        } else {
            char *manifest_path = ic_path(state_dir, "manifest.json");
            if (!manifest_path) die("out of memory");
            int have_local = access(manifest_path, F_OK) == 0;
            free(manifest_path);
            if (have_local && !ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (!have_local && !ic_dir_empty(state_dir))
                die("cannot restore into a nonempty directory without a run manifest");
            if ((!have_local || access(checkpoint, F_OK) != 0) && s3_uri &&
                !ic_s3_sync(s3_uri, state_dir)) die("cannot restore dlog artifacts from S3");
            if (!ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (access(checkpoint, F_OK) != 0) die("no dlog checkpoint found for --resume");
        }
        if (!ic_atomic_file(state_dir, "result.json", "{\"status\":\"running\"}\n"))
            die("cannot persist run status");
        if (verbose) fprintf(stderr, "[dlog] state directory: %s%s\n", state_dir,
                             resume ? " (resume)" : "");
    }
    ic_sync_state sync = {0};
    pthread_t sync_thread;
    int syncing = 0;
    if (s3_uri) {
        sync.dir = state_dir; sync.uri = s3_uri; sync.label = "dlog";
        sync.interval = sync_interval; sync.verbose = verbose;
        atomic_init(&sync.stop, 0);
        if (pthread_create(&sync_thread, NULL, ic_sync_worker, &sync) != 0)
            die("cannot start S3 sync worker");
        syncing = 1;
    }
    ca_stats st = {0};
    uint64_t x = 0;
    ca_status rc = ca_pohlig_hellman_checkpointed(g, base, target, params, prefix,
                            progress_interval, checkpoint_interval, verbose, &x, &st);
    if (syncing) { atomic_store(&sync.stop, 1); pthread_join(sync_thread, NULL); }
    char result[1024];
    int nr = snprintf(result, sizeof(result),
        "{\"status\":\"%s\",\"alg\":\"dlog\",\"x\":%" PRIu64
        ",\"ops\":%" PRIu64 ",\"iterations\":%" PRIu64
        ",\"table_entries\":%" PRIu64 ",\"collisions\":%" PRIu64
        ",\"bytes_peak\":%" PRIu64 ",\"seconds\":%.6f,\"threads\":%u}\n",
        ca_status_string(rc), rc == CA_OK ? x : 0, st.group_ops,
        st.iterations, st.table_entries, st.collisions, st.bytes_peak,
        st.seconds, st.threads);
    if (nr < 0 || (size_t)nr >= sizeof(result)) die("result is too long");
    if (state_dir && !ic_atomic_file(state_dir, "result.json", result))
        die("cannot persist dlog result");
    int uploaded = !s3_uri || ic_s3_sync(state_dir, s3_uri);
    if (verbose && s3_uri) fprintf(stderr, "[dlog] final S3 sync %s\n",
                                   uploaded ? "complete" : "failed");
    if (uploaded) fputs(result, stdout);
    else printf("{\"status\":\"storage error\",\"compute_status\":\"%s\"}\n",
                ca_status_string(rc));
    if (rc != CA_OK) fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
    if (!uploaded) fprintf(stderr, "error: final S3 sync failed; local state is in %s\n", state_dir);
    if (lock_fd >= 0) close(lock_fd);
    free(prefix); free(checkpoint);
    return rc == CA_OK && uploaded ? 0 : 1;
}

static int cmd_kangaroo_durable(const ca_group *g, const ca_elem *base, const ca_elem *target,
                                uint64_t lo, uint64_t hi, const ca_kangaroo_params *params)
{
    int verbose = flag("--verbose") || flag("-v") || opt("--progress-every");
    const char *state_dir = opt("--state-dir"), *s3_uri = opt("--s3-uri");
    int resume = flag("--resume");
    uint32_t progress_interval = opt_u32("--progress-every", 5);
    uint32_t checkpoint_interval = opt_u32("--checkpoint-every", 60);
    uint32_t sync_interval = opt_u32("--sync-every", 60);
    if (!progress_interval || !checkpoint_interval || !sync_interval)
        die("progress, checkpoint and sync intervals must be positive");
    if ((resume || s3_uri || opt("--checkpoint-every") || opt("--sync-every")) && !state_dir)
        die("--resume, --s3-uri, --checkpoint-every and --sync-every require --state-dir");
    if (opt("--sync-every") && !s3_uri) die("--sync-every requires --s3-uri");
    if (s3_uri) {
        if (strncmp(s3_uri, "s3://", 5)) die("--s3-uri must be s3://BUCKET/PREFIX");
        const char *sep = strchr(s3_uri + 5, '/');
        if (!sep || sep == s3_uri + 5 || !sep[1])
            die("--s3-uri must be s3://BUCKET/PREFIX");
    }
    uint64_t gw[4], hw[4];
    ca_group_decode(g, gw, base);
    ca_group_decode(g, hw, target);
    char manifest[2048];
    int ml = snprintf(manifest, sizeof(manifest),
        "{\"schema\":1,\"command\":\"kangaroo\",\"kind\":%u,\"p\":%" PRIu64
        ",\"a\":%" PRIu64 ",\"b\":%" PRIu64 ",\"order\":%" PRIu64
        ",\"cofactor\":%" PRIu64 ",\"g\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"h\":[%" PRIu64 ",%" PRIu64 ",%" PRIu64 ",%" PRIu64
        "],\"lo\":%" PRIu64 ",\"hi\":%" PRIu64 ",\"herd\":%u,"
        "\"jumps\":%u,\"dp_bits\":%d,\"seed\":%" PRIu64 "}\n",
        (unsigned)g->kind, g->p, g->a, g->b, g->order, g->cofactor,
        gw[0], gw[1], gw[2], gw[3], hw[0], hw[1], hw[2], hw[3],
        lo, hi, params->herd_size, params->jumps, params->dp_bits, params->seed);
    if (ml < 0 || (size_t)ml >= sizeof(manifest)) die("manifest is too long");
    int lock_fd = -1;
    char *checkpoint = NULL;
    if (state_dir) {
        if (mkdir(state_dir, 0700) != 0 && errno != EEXIST) die("cannot create --state-dir");
        struct stat ds;
        if (stat(state_dir, &ds) != 0 || !S_ISDIR(ds.st_mode)) die("--state-dir is not a directory");
        char *lock_path = ic_path(state_dir, ".run.lock");
        if (!lock_path) die("out of memory");
        lock_fd = open(lock_path, O_RDWR | O_CREAT, 0600);
        free(lock_path);
        if (lock_fd < 0 || flock(lock_fd, LOCK_EX | LOCK_NB) != 0)
            die("state directory is already in use");
        checkpoint = ic_path(state_dir, "kangaroo.ckpt");
        if (!checkpoint) die("out of memory");
        if (!resume) {
            if (!ic_dir_empty(state_dir)) die("--state-dir is not empty; use --resume for this run");
            if (s3_uri && !ic_s3_sync(s3_uri, state_dir)) die("cannot inspect S3 prefix");
            if (!ic_dir_empty(state_dir)) die("S3 prefix is not empty; use a new prefix or --resume");
            if (!ic_atomic_file(state_dir, "manifest.json", manifest)) die("cannot persist run manifest");
        } else {
            char *manifest_path = ic_path(state_dir, "manifest.json");
            if (!manifest_path) die("out of memory");
            int have_local = access(manifest_path, F_OK) == 0;
            free(manifest_path);
            if (have_local && !ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (!have_local && !ic_dir_empty(state_dir))
                die("cannot restore into a nonempty directory without a run manifest");
            if ((!have_local || access(checkpoint, F_OK) != 0) && s3_uri &&
                !ic_s3_sync(s3_uri, state_dir)) die("cannot restore run artifacts from S3");
            if (!ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            uint64_t effective_hi = hi ? hi : g->order ? g->order - 1 : 0;
            int trivial = effective_hi >= lo && effective_hi - lo < 256;
            if (access(checkpoint, F_OK) != 0 && !trivial &&
                !ca_group_is_identity(g, base))
                die("no kangaroo checkpoint found for --resume");
        }
        if (!ic_atomic_file(state_dir, "result.json", "{\"status\":\"running\"}\n"))
            die("cannot persist run status");
        if (verbose) fprintf(stderr, "[kangaroo] state directory: %s%s\n", state_dir,
                             resume ? " (resume)" : "");
    }
    ic_sync_state sync = {0};
    pthread_t sync_thread;
    int syncing = 0;
    if (s3_uri) {
        sync.dir = state_dir; sync.uri = s3_uri; sync.label = "kangaroo";
        sync.interval = sync_interval; sync.verbose = verbose;
        atomic_init(&sync.stop, 0);
        if (pthread_create(&sync_thread, NULL, ic_sync_worker, &sync) != 0)
            die("cannot start S3 sync worker");
        syncing = 1;
    }
    uint64_t x = 0;
    ca_stats st = {0};
    ca_status rc = ca_kangaroo_solve_checkpointed(g, base, target, lo, hi, params,
                                                   checkpoint, progress_interval,
                                                   checkpoint_interval, verbose, &x, &st);
    if (syncing) { atomic_store(&sync.stop, 1); pthread_join(sync_thread, NULL); }
    char result[1024];
    int nr = snprintf(result, sizeof(result),
        "{\"status\":\"%s\",\"alg\":\"kangaroo\",\"x\":%" PRIu64
        ",\"ops\":%" PRIu64 ",\"iterations\":%" PRIu64
        ",\"table_entries\":%" PRIu64 ",\"collisions\":%" PRIu64
        ",\"bytes_peak\":%" PRIu64 ",\"seconds\":%.6f,\"threads\":%u}\n",
        ca_status_string(rc), rc == CA_OK ? x : 0, st.group_ops, st.iterations,
        st.table_entries, st.collisions, st.bytes_peak, st.seconds, st.threads);
    if (nr < 0 || (size_t)nr >= sizeof(result)) die("result is too long");
    if (state_dir && !ic_atomic_file(state_dir, "result.json", result))
        die("cannot persist kangaroo result");
    int uploaded = !s3_uri || ic_s3_sync(state_dir, s3_uri);
    if (verbose && s3_uri) fprintf(stderr, "[kangaroo] final S3 sync %s\n",
                                   uploaded ? "complete" : "failed");
    if (uploaded) fputs(result, stdout);
    else printf("{\"status\":\"storage error\",\"compute_status\":\"%s\"}\n",
                ca_status_string(rc));
    if (rc != CA_OK) fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
    if (!uploaded) fprintf(stderr, "error: final S3 sync failed; local state is in %s\n", state_dir);
    if (lock_fd >= 0) close(lock_fd);
    free(checkpoint);
    return rc == CA_OK && uploaded ? 0 : 1;
}

static int cmd_ic(void)
{
    uint64_t p = opt_u64("--p", 0), gg = opt_u64("--g", 0), h = opt_u64("--h", 0);
    if (!p || !gg || !h) die("--p, --g and --h are required");
    ca_ic_params pr;
    ca_ic_params_default(&pr);
    const char *m = opt("--method");
    if (m && !strcmp(m, "rexp")) pr.method = CA_IC_RANDOM_EXPONENT;
    else if (m && strcmp(m, "lsieve")) die("--method must be lsieve or rexp");
    pr.factor_base_bound = opt_u32("--B", 0);
    pr.sieve_radius = opt_u32("--C", 0);
    pr.threads = opt_u32("--threads", 1);
    pr.seed = opt_u64("--seed", 0);
    pr.max_relation_tries = opt_u64("--max-relation-tries", 0);
    if (opt("--max-relation-tries") && pr.method != CA_IC_RANDOM_EXPONENT)
        die("--max-relation-tries requires --method rexp");
    pr.verbose = flag("--verbose") || flag("-v") || opt("--progress-every");
    uint32_t progress_interval = opt_u32("--progress-every", 5);
    if (progress_interval == 0) die("--progress-every must be positive");
    const char *state_dir = opt("--state-dir"), *s3_uri = opt("--s3-uri");
    int resume = flag("--resume");
    if ((resume || s3_uri || opt("--sync-every")) && !state_dir)
        die("--resume, --s3-uri and --sync-every require --state-dir");
    if (s3_uri) {
        if (strncmp(s3_uri, "s3://", 5)) die("--s3-uri must be s3://BUCKET/PREFIX");
        const char *sep = strchr(s3_uri + 5, '/');
        if (!sep || sep == s3_uri + 5 || !sep[1])
            die("--s3-uri must be s3://BUCKET/PREFIX");
    }
    uint32_t sync_interval = opt_u32("--sync-every", 60);
    if (sync_interval == 0) die("--sync-every must be positive");
    char *journal = NULL;
    int lock_fd = -1;
    char manifest[512];
    int ml = snprintf(manifest, sizeof(manifest),
                      "{\"schema\":1,\"command\":\"ic\",\"p\":%" PRIu64 ",\"g\":%" PRIu64
                      ",\"h\":%" PRIu64 ",\"method\":\"%s\",\"B\":%u,\"C\":%u,"
                      "\"threads\":%u,\"seed\":%" PRIu64 "}\n",
                      p, gg, h, pr.method == CA_IC_LINEAR_SIEVE ? "lsieve" : "rexp",
                      pr.factor_base_bound, pr.sieve_radius, pr.threads, pr.seed);
    if (ml < 0 || (size_t)ml >= sizeof(manifest)) die("manifest is too long");
    if (state_dir) {
        if (mkdir(state_dir, 0700) != 0 && errno != EEXIST) die("cannot create --state-dir");
        struct stat ds;
        if (stat(state_dir, &ds) != 0 || !S_ISDIR(ds.st_mode)) die("--state-dir is not a directory");
        char *lock_path = ic_path(state_dir, ".run.lock");
        if (!lock_path) die("out of memory");
        lock_fd = open(lock_path, O_RDWR | O_CREAT, 0600);
        free(lock_path);
        if (lock_fd < 0 || flock(lock_fd, LOCK_EX | LOCK_NB) != 0)
            die("state directory is already in use");
        if (!resume) {
            if (!ic_dir_empty(state_dir)) die("--state-dir is not empty; use --resume for this run");
            if (s3_uri && !ic_s3_sync(s3_uri, state_dir)) die("cannot inspect S3 prefix");
            if (!ic_dir_empty(state_dir)) die("S3 prefix is not empty; use a new prefix or --resume");
            if (!ic_atomic_file(state_dir, "manifest.json", manifest)) die("cannot persist run manifest");
        } else {
            char *manifest_path = ic_path(state_dir, "manifest.json");
            char *journal_path = ic_path(state_dir, "relations.ckpt");
            char *precomp_path = ic_path(state_dir, "relations.ckpt.precomp");
            if (!manifest_path || !journal_path || !precomp_path) die("out of memory");
            int have_local = access(manifest_path, F_OK) == 0;
            int have_state = access(journal_path, F_OK) == 0 || access(precomp_path, F_OK) == 0;
            free(manifest_path); free(journal_path); free(precomp_path);
            /* Validate local ownership before a download can overwrite its
             * manifest or state.  Only an empty directory may lack identity. */
            if (have_local && !ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            if (!have_local && !ic_dir_empty(state_dir))
                die("cannot restore into a nonempty directory without a run manifest");
            if ((!have_local || !have_state) && s3_uri && !ic_s3_sync(s3_uri, state_dir))
                die("cannot restore run artifacts from S3");
            if (!ic_manifest_matches(state_dir, manifest, sizeof(manifest)))
                die("run manifest does not match these arguments");
            journal_path = ic_path(state_dir, "relations.ckpt");
            precomp_path = ic_path(state_dir, "relations.ckpt.precomp");
            if (!journal_path || !precomp_path) die("out of memory");
            have_state = access(journal_path, F_OK) == 0 || access(precomp_path, F_OK) == 0;
            free(journal_path); free(precomp_path);
            if (!have_state) die("no checkpoint artifacts found for --resume");
        }
        journal = ic_path(state_dir, "relations.ckpt");
        if (!journal) die("out of memory");
        if (!ic_atomic_file(state_dir, "result.json", "{\"status\":\"running\"}\n"))
            die("cannot persist run status");
        if (pr.verbose) fprintf(stderr, "[ic] state directory: %s%s\n", state_dir, resume ? " (resume)" : "");
    }
    ic_sync_state sync = {0};
    pthread_t sync_thread;
    int syncing = 0;
    if (s3_uri) {
        sync.dir = state_dir; sync.uri = s3_uri; sync.label = "ic";
        sync.interval = sync_interval; sync.verbose = pr.verbose;
        atomic_init(&sync.stop, 0);
        if (pthread_create(&sync_thread, NULL, ic_sync_worker, &sync) != 0)
            die("cannot start S3 sync worker");
        syncing = 1;
    }
    uint64_t x = 0;
    ca_ic_stats st;
    ca_status rc = ca_ic_solve_checkpointed(p, gg, h, &pr, journal, progress_interval, &x, &st);
    if (syncing) { atomic_store(&sync.stop, 1); pthread_join(sync_thread, NULL); }
    char result[1024];
    if (rc == CA_OK) {
        snprintf(result, sizeof(result),
                 "{\"status\":\"ok\",\"x\":%" PRIu64 ",\"check\":%" PRIu64
                 ",\"factor_base\":%u,\"unknowns\":%u,"
                 "\"relations\":%u,\"verified_logs\":%u,\"sieve_seconds\":%.3f,\"linalg_seconds\":%.3f,"
                 "\"total_seconds\":%.3f,\"lanczos_iterations\":%u,\"threads\":%u}\n",
                 x, ca_powmod(gg, x, p), st.factor_base_size, st.unknowns, st.relations, st.verified_logs,
                 st.sieve_seconds, st.linalg_seconds, st.total_seconds, st.lanczos_iterations,
                 st.threads);
    } else {
        snprintf(result, sizeof(result), "{\"status\":\"%s\"}\n", ca_status_string(rc));
    }
    if (state_dir && !ic_atomic_file(state_dir, "result.json", result))
        die("cannot persist index-calculus result");
    int uploaded = !s3_uri || ic_s3_sync(state_dir, s3_uri);
    if (pr.verbose && s3_uri) fprintf(stderr, "[ic] final S3 sync %s\n", uploaded ? "complete" : "failed");
    if (uploaded)
        fputs(result, stdout);
    else
        printf("{\"status\":\"storage error\",\"compute_status\":\"%s\"}\n", ca_status_string(rc));
    if (rc != CA_OK) fprintf(stderr, "error: %s %s\n", ca_status_string(rc), ca_last_error());
    if (!uploaded) fprintf(stderr, "error: final S3 sync failed; local state is in %s\n", state_dir);
    if (lock_fd >= 0) close(lock_fd);
    free(journal);
    return rc == CA_OK && uploaded ? 0 : 1;
}

/* ---------------------------------------------------------------- num ----
 * The contents of ca_modarith.h, one subcommand each.  These are the
 * primitives every solver in the library is built from; having them on the
 * command line is what makes a failing solver debuggable by hand.
 */
static const char *sub(void) { return argc_g > 2 ? argv_g[2] : NULL; }

static int cmd_num(void)
{
    const char *op = sub();
    if (!op) die("num needs an operation");

    if (!strcmp(op, "powmod")) {
        uint64_t m = opt_u64("--mod", 0);
        if (m < 2) die("--mod must be at least 2");
        printf("{\"result\":\"%" PRIu64 "\"}\n",
               ca_powmod(opt_u64("--base", 0), opt_u64("--exp", 0), m));
        return 0;
    }
    if (!strcmp(op, "invmod")) {
        uint64_t m = opt_u64("--mod", 0);
        if (m < 2) die("--mod must be at least 2");
        uint64_t a = opt_u64("--a", 0);
        uint64_t inv = ca_invmod(a, m);
        /* ca_invmod returns 0 when a is not invertible; 0 is never a unit for
         * m >= 2, so the encoding is unambiguous. */
        if (inv == 0) {
            printf("{\"invertible\":false,\"gcd\":\"%" PRIu64 "\"}\n", ca_gcd(a % m, m));
            return 1;
        }
        printf("{\"invertible\":true,\"result\":\"%" PRIu64 "\"}\n", inv);
        return 0;
    }
    if (!strcmp(op, "gcd")) {
        printf("{\"result\":\"%" PRIu64 "\"}\n", ca_gcd(opt_u64("--a", 0), opt_u64("--b", 0)));
        return 0;
    }
    if (!strcmp(op, "isqrt")) {
        uint64_t n = opt_u64("--n", 0);
        uint64_t r = ca_isqrt(n);
        printf("{\"result\":\"%" PRIu64 "\",\"exact\":%s}\n", r, r * r == n ? "true" : "false");
        return 0;
    }
    if (!strcmp(op, "iroot")) {
        unsigned k = opt_u32("--k", 2);
        if (k == 0) die("--k must be positive");
        printf("{\"result\":\"%" PRIu64 "\"}\n", ca_iroot(opt_u64("--n", 0), k));
        return 0;
    }
    if (!strcmp(op, "sqrtmod")) {
        uint64_t p = opt_u64("--p", 0), a = opt_u64("--a", 0), root = 0;
        if (p < 2) die("--p must be a prime at least 2");
        if (!ca_sqrtmod_prime(a, p, &root)) {
            printf("{\"square\":false}\n");
            return 1;
        }
        printf("{\"square\":true,\"root\":\"%" PRIu64 "\"}\n", root);
        return 0;
    }
    if (!strcmp(op, "legendre")) {
        uint64_t p = opt_u64("--p", 0);
        if (p < 3 || !ca_is_prime(p)) die("--p must be an odd prime");
        printf("{\"result\":%d}\n", ca_legendre(opt_u64("--a", 0), p));
        return 0;
    }
    if (!strcmp(op, "crt")) {
        uint64_t m1 = opt_u64("--m1", 0), m2 = opt_u64("--m2", 0);
        if (m1 == 0 || m2 == 0) die("--m1 and --m2 are required");
        if (ca_gcd(m1, m2) != 1) die("moduli must be coprime");
        /* The combined modulus is what the result is reduced against, so a
         * product that wraps would print a modulus the answer is not taken
         * modulo.  Refuse rather than report a smaller one. */
        if (m1 > UINT64_MAX / m2) die("--m1 * --m2 overflows 64 bits");
        printf("{\"result\":\"%" PRIu64 "\",\"modulus\":\"%" PRIu64 "\"}\n",
               ca_crt2(opt_u64("--r1", 0), m1, opt_u64("--r2", 0), m2), m1 * m2);
        return 0;
    }
    if (!strcmp(op, "next-prime")) {
        uint64_t q = ca_next_prime(opt_u64("--n", 0));
        if (q == 0) {
            printf("{\"found\":false}\n");
            return 1;
        }
        printf("{\"found\":true,\"result\":\"%" PRIu64 "\"}\n", q);
        return 0;
    }
    if (!strcmp(op, "order")) {
        uint64_t p = opt_u64("--p", 0);
        /* ca_mult_order works in (Z/pZ)^* of order p - 1: prime p only. */
        if (p < 2 || !ca_is_prime(p)) die("--p must be a prime");
        uint64_t o = ca_mult_order(opt_u64("--a", 0), p);
        if (o == 0) {
            printf("{\"defined\":false}\n");
            return 1;
        }
        printf("{\"defined\":true,\"order\":\"%" PRIu64 "\"}\n", o);
        return 0;
    }
    if (!strcmp(op, "primitive-root")) {
        uint64_t p = opt_u64("--p", 0);
        if (p < 2) die("--p must be a prime at least 2");
        uint64_t g = ca_primitive_root(p);
        if (g == 0) {
            printf("{\"found\":false}\n");
            return 1;
        }
        printf("{\"found\":true,\"generator\":\"%" PRIu64 "\",\"order\":\"%" PRIu64 "\"}\n", g,
               p - 1);
        return 0;
    }
    if (!strcmp(op, "sieve")) {
        uint64_t bound = opt_u64("--bound", 100);
        /* The table is sized from the bound, so an absurd bound becomes an
         * absurd allocation.  Refusing with a message beats a failing calloc. */
        if (bound > (1ULL << 32)) die("--bound above 2^32 needs a segmented sieve");
        /* pi(x) < 1.3 x / ln x for x >= 17, and the +16 covers the small cases
         * where that bound has not kicked in yet. */
        size_t cap = (size_t)(bound / 2) + 16;
        uint32_t *primes = calloc(cap, sizeof *primes);
        if (!primes) die("out of memory");
        size_t n = ca_sieve_primes(bound, primes, cap);
        printf("{\"bound\":\"%" PRIu64 "\",\"count\":%zu", bound, n);
        if (n) printf(",\"first\":%" PRIu32 ",\"last\":%" PRIu32, primes[0], primes[n - 1]);
        printf("}\n");
        free(primes);
        return 0;
    }
    if (!strcmp(op, "mont")) {
        /* Check the modulus here rather than leaning on ca_mont_init's return.
         * It does reject p < 3 and even p, but that is in another translation
         * unit, so nothing at this call site proves p != 0 before the reductions
         * below -- and clang-analyzer is right to say so.  Every other command
         * in this file states its own modulus contract; this one now does too. */
        uint64_t p = opt_u64("--p", 0);
        if (p < 3 || p % 2 == 0) die("--p must be odd and at least 3");
        ca_mont m;
        if (!ca_mont_init(&m, p)) die("ca_mont_init rejected the modulus");
        uint64_t a = opt_u64("--a", 0) % p, b = opt_u64("--b", 0) % p;
        uint64_t am = ca_mont_to(&m, a), bm = ca_mont_to(&m, b);
        uint64_t prod = ca_mont_from(&m, ca_mont_mul(&m, am, bm));
        uint64_t sq = ca_mont_from(&m, ca_mont_sqr(&m, am));
        uint64_t pw = ca_mont_from(&m, ca_mont_pow(&m, am, b));
        uint64_t iv = a ? ca_mont_from(&m, ca_mont_inv(&m, am)) : 0;
        /* Print the schoolbook answers alongside, so the command doubles as a
         * self-check of the Montgomery domain rather than only a calculator. */
        printf("{\"product\":\"%" PRIu64 "\",\"product_ref\":\"%" PRIu64 "\","
               "\"square\":\"%" PRIu64 "\",\"square_ref\":\"%" PRIu64 "\","
               "\"power\":\"%" PRIu64 "\",\"power_ref\":\"%" PRIu64 "\","
               "\"inverse\":\"%" PRIu64 "\",\"agree\":%s}\n",
               prod, ca_mulmod(a, b, p), sq, ca_mulmod(a, a, p), pw, ca_powmod(a, b, p), iv,
               (prod == ca_mulmod(a, b, p) && sq == ca_mulmod(a, a, p) &&
                pw == ca_powmod(a, b, p) && (!a || ca_mulmod(a, iv, p) == 1 % p))
                   ? "true"
                   : "false");
        return 0;
    }
    die("unknown num operation");
}

/* -------------------------------------------------------------- group ----
 * The group abstraction itself: scalar multiples, division, element order,
 * generator search, and the EC-specific x-coordinate lift.  `gen` and `solve`
 * use these internally; exposing them lets a user check a group by hand
 * before trusting a discrete-log run on it.
 */
/* ---- wide (up to 2^256) ------------------------------------------------- */

/* Parse a required decimal or 0x-hex option into a ca_u256. */
static ca_u256 opt_u256(const char *name)
{
    const char *v = opt(name);
    if (!v) die("missing required option");
    ca_u256 r;
    if (ca_u256_parse(&r, v) != CA_OK) die("option value is not an integer below 2^256");
    return r;
}

/* Copy s[a..b) into buf, dropping spaces and parentheses, then parse it. */
static ca_status parse_coord(const char *s, size_t a, size_t b, ca_u256 *out)
{
    char buf[CA_U256_DEC_LEN + 4];
    size_t n = 0;
    for (size_t i = a; i < b && n + 1 < sizeof(buf); i++) {
        char c = s[i];
        if (c == ' ' || c == '(' || c == ')') continue;
        buf[n++] = c;
    }
    buf[n] = '\0';
    return ca_u256_parse(out, buf);
}

/* Parse a wide group element: "O" / "inf" for the identity, a single integer
 * for Z_p^*, or "x,y" (parentheses and spaces allowed) for a curve point. */
static void parse_welem(const ca_wgroup *g, const char *s, ca_welem *e)
{
    if (!s) die("missing element");
    if (g->kind == CA_GROUP_EC && (!strcmp(s, "O") || !strcmp(s, "inf") || !strcmp(s, "(O)"))) {
        ca_wgroup_identity(g, e);
        return;
    }
    const char *comma = strchr(s, ',');
    ca_u256 x, y;
    size_t len = strlen(s);
    if (comma) {
        if (parse_coord(s, 0, (size_t)(comma - s), &x) != CA_OK ||
            parse_coord(s, (size_t)(comma - s) + 1, len, &y) != CA_OK)
            die("bad point coordinates");
    } else {
        if (parse_coord(s, 0, len, &x) != CA_OK) die("bad element");
        ca_u256_from_u64(&y, 0);
    }
    uint64_t w[CA_WELEM_WORDS] = {x.w[0], x.w[1], x.w[2], x.w[3], y.w[0],
                                  y.w[1], y.w[2], y.w[3], 0};
    if (!ca_wgroup_encode(g, e, w)) die("element is not in the group");
}

static void print_u256_json(const char *key, const ca_u256 *v)
{
    char buf[CA_U256_DEC_LEN];
    ca_u256_format(v, buf, sizeof(buf));
    printf("\"%s\":\"%s\"", key, buf);
}

static void print_welem_json(const ca_wgroup *g, const ca_welem *e)
{
    char buf[2 * CA_U256_DEC_LEN + 8];
    ca_wgroup_format(g, e, buf, sizeof(buf));
    printf("\"%s\"", buf);
}

/* Build a wide group from --group/--p/--a/--b/--order[/--cofactor]. */
static void make_wgroup(ca_wgroup *g)
{
    const char *kind = opt("--group");
    if (!kind) die("--group zp|ec is required");
    ca_u256 p = opt_u256("--p");
    ca_u256 order;
    int have_order = opt("--order") != NULL;
    if (have_order) order = opt_u256("--order");
    ca_status rc;
    if (!strcmp(kind, "zp")) {
        rc = ca_wgroup_zp_init(g, &p, have_order ? &order : NULL);
    } else if (!strcmp(kind, "ec")) {
        ca_u256 a = opt_u256("--a"), b = opt_u256("--b");
        rc = ca_wgroup_ec_init(g, &p, &a, &b, have_order ? &order : NULL);
    } else {
        die("--group must be zp or ec");
        return;
    }
    if (rc != CA_OK) die_status(rc);
    if (opt("--cofactor")) g->cofactor = opt_u256("--cofactor");
}

static int cmd_wide(void)
{
    const char *op = sub();
    if (!op) die("usage: ca wide gen|bsgs|kangaroo|rho|dlog ...");
    ca_wgroup g;
    make_wgroup(&g);

    if (!strcmp(op, "gen")) {
        if (ca_u256_is_zero(&g.order)) die("gen needs --order");
        ca_welem gen, h;
        ca_status rc = ca_wgroup_find_generator(&g, &gen, opt_u64("--seed", 0), NULL);
        if (rc != CA_OK) die_status(rc);
        ca_u256 x;
        if (opt("--x")) {
            x = opt_u256("--x");
        } else {
            ca_rng rng;
            ca_rng_seed(&rng, ca_seed_or_random(opt_u64("--seed", 0)));
            for (int i = 0; i < 4; i++) x.w[i] = ca_rng_next(&rng);
            ca_u256_divmod(&x, &g.order, NULL, &x);
        }
        ca_wgroup_mul(&g, &h, &gen, &x);
        printf("{\"status\":\"ok\",\"group\":\"%s\",", opt("--group"));
        print_u256_json("p", &g.p);
        printf(",");
        print_u256_json("order", &g.order);
        printf(",\"g\":");
        print_welem_json(&g, &gen);
        printf(",\"h\":");
        print_welem_json(&g, &h);
        printf(",");
        print_u256_json("x", &x);
        printf("}\n");
        return 0;
    }

    ca_welem base, target;
    parse_welem(&g, opt("--g"), &base);
    parse_welem(&g, opt("--h"), &target);
    ca_u256 x;
    ca_stats st = {0};
    ca_status rc;
    if (!strcmp(op, "dlog")) {
        rc = ca_wpohlig_hellman(&g, &base, &target, NULL, NULL, NULL, &x, &st);
    } else if (!strcmp(op, "rho")) {
        ca_u256 q = opt_u256("--q");
        uint64_t q64;
        if (!ca_u256_to_u64(&q, &q64)) die("--q (prime subgroup order) must be below 2^64");
        ca_rho_params rp;
        ca_rho_params_default(&rp);
        rp.seed = opt_u64("--seed", 0);
        uint64_t d;
        rc = ca_wrho_solve(&g, &base, &target, q64, &rp, &d, &st);
        if (rc == CA_OK) ca_u256_from_u64(&x, d);
    } else if (!strcmp(op, "bsgs") || !strcmp(op, "kangaroo")) {
        ca_u256 lo;
        if (opt("--lo")) {
            lo = opt_u256("--lo");
        } else {
            ca_u256_from_u64(&lo, 0);
        }
        ca_u256 width = opt_u256("--width");
        uint64_t w64;
        if (!ca_u256_to_u64(&width, &w64)) die("--width must be below 2^64");
        if (!strcmp(op, "bsgs")) {
            rc = ca_wbsgs_solve(&g, &base, &target, &lo, w64, NULL, &x, &st);
        } else {
            ca_kangaroo_params kp;
            ca_kangaroo_params_default(&kp);
            kp.seed = opt_u64("--seed", 0);
            rc = ca_wkangaroo_solve(&g, &base, &target, &lo, w64, &kp, &x, &st);
        }
    } else {
        die("unknown wide subcommand (gen|bsgs|kangaroo|rho|dlog)");
        return 2;
    }
    if (rc != CA_OK) die_status(rc);
    printf("{\"status\":\"ok\",\"alg\":\"%s\",", op);
    print_u256_json("x", &x);
    printf(",\"ops\":%" PRIu64 ",\"iterations\":%" PRIu64 ",\"seconds\":%.6f}\n", st.group_ops,
           st.iterations, st.seconds);
    return 0;
}

static int cmd_group(void)
{
    const char *op = sub();
    if (!op) die("group needs an operation");
    ca_group g;
    make_group(&g);

    if (!strcmp(op, "exp")) {
        ca_elem x, r;
        parse_elem(&g, opt("--elem"), &x);
        ca_group_mul(&g, &r, &x, opt_u64("--k", 1), NULL);
        printf("{\"result\":");
        print_elem(&g, &r);
        printf("}\n");
        return 0;
    }
    if (!strcmp(op, "div")) {
        ca_elem a, b, r;
        parse_elem(&g, opt("--a"), &a);
        parse_elem(&g, opt("--b"), &b);
        ca_group_div(&g, &r, &a, &b);
        printf("{\"result\":");
        print_elem(&g, &r);
        printf("}\n");
        return 0;
    }
    if (!strcmp(op, "order")) {
        ca_elem x;
        parse_elem(&g, opt("--elem"), &x);
        uint64_t o = ca_group_elem_order(&g, &x);
        printf("{\"order\":\"%" PRIu64 "\",\"divides_group_order\":%s}\n", o,
               (o && g.order && g.order % o == 0) ? "true" : "false");
        return o ? 0 : 1;
    }
    if (!strcmp(op, "generator")) {
        ca_elem gen;
        ca_status rc = ca_group_find_generator(&g, &gen, opt_u64("--seed", 0));
        if (rc != CA_OK) die_status(rc);
        printf("{\"generator\":");
        print_elem(&g, &gen);
        printf(",\"order\":\"%" PRIu64 "\"}\n", ca_group_elem_order(&g, &gen));
        return 0;
    }
    if (!strcmp(op, "random")) {
        ca_elem gen, r;
        ca_status rc = ca_group_find_generator(&g, &gen, opt_u64("--seed", 0));
        if (rc != CA_OK) die_status(rc);
        uint64_t k = 0;
        ca_group_random_power(&g, &r, &gen, opt_u64("--seed", 0) ^ 0x9e3779b9u, &k);
        printf("{\"element\":");
        print_elem(&g, &r);
        printf(",\"exponent\":\"%" PRIu64 "\"}\n", k);
        return 0;
    }
    if (!strcmp(op, "lift-x")) {
        if (g.kind != CA_GROUP_EC) die("lift-x needs --group ec");
        ca_elem r;
        if (!ca_ec_lift_x(&g, &r, opt_u64("--x", 0))) {
            printf("{\"on_curve\":false}\n");
            return 1;
        }
        printf("{\"on_curve\":true,\"point\":");
        print_elem(&g, &r);
        printf("}\n");
        return 0;
    }
    die("unknown group operation");
}

/* ---- distributed rho ------------------------------------------------------
 *
 * Three processes and one URL: `coord-job` writes what everyone agrees
 * on, `coord` is the hub on the reachable host, `work` is an agent
 * anywhere.  The agent opens the connection and the hub answers on it,
 * so an agent behind NAT needs no address of its own.
 */

/* The token: --token, then --token-file, then the environment.  A
 * command line is world-readable on a shared box, so the file and the
 * environment are the ones a deployment should use. */
static const char *coord_token(void)
{
    const char *t = opt("--token");
    if (t) return t;
    const char *path = opt("--token-file");
    if (path) {
        static char buf[256];
        FILE *f = fopen(path, "r");
        if (!f) die("cannot read --token-file");
        const char *got = fgets(buf, sizeof(buf), f);
        fclose(f);
        if (!got) die("--token-file is empty");
        for (size_t i = 0; i < sizeof buf; i++) {
            if (buf[i] == '\r' || buf[i] == '\n' || buf[i] == '\0') {
                buf[i] = '\0';
                break;
            }
        }
        if (!buf[0]) die("--token-file is empty");
        return buf;
    }
    const char *env = getenv(CA_COORD_TOKEN_ENV);
    return env && *env ? env : NULL;
}

static const char *coord_url(void)
{
    const char *u = opt("--coordinator");
    if (u) return u;
    const char *env = getenv(CA_COORD_URL_ENV);
    return env && *env ? env : NULL;
}

/*
 * Split --coordinator on commas: one URL per shard, in shard order.
 *
 * Order is the interface, not a convenience.  The Nth URL is shard N, and
 * a fleet that disagrees about which hub is shard 2 splits the point space
 * two different ways -- every hub holding a fraction of a fraction, and
 * collisions parted between them.  So the count is checked against the job
 * document, which carries the number of shards inside its id.
 */
static size_t coord_url_split(const char *list, char **out, size_t max)
{
    if (!list) return 0;
    /* Coordinator URLs travel in bounded job documents. Reject an overlong
     * command-line list before using any input-derived offset or allocation. */
    size_t total = strnlen(list, CA_COORD_LINE_MAX);
    if (total == CA_COORD_LINE_MAX) return 0;
    size_t n = 0;
    size_t start = 0;
    while (start < total && n < max) {
        while (start < total && (list[start] == ' ' || list[start] == ',')) start++;
        if (start == total) break;
        size_t end = start;
        while (end < total && list[end] != ',') end++;
        size_t trim = end;
        while (trim > start && list[trim - 1] == ' ') trim--;
        size_t len = trim - start;
        /* list[start] is a non-space, non-comma byte because the leading
         * separator loop advanced past both; trimming cannot make len zero. */
        char *dup = malloc(len + 1);
        if (!dup) break;
        memcpy(dup, list + start, len);
        dup[len] = 0;
        out[n++] = dup;
        start = end + 1;
    }
    while (start < total && (list[start] == ' ' || list[start] == ',')) start++;
    if (start < total) {
        for (size_t i = 0; i < n; i++) free(out[i]);
        return 0;
    }
    return n;
}

static void coord_print_job(const ca_coord_job *job, const ca_coord_ctx *ctx, const char *out)
{
    printf("{\"status\":\"ok\",\"job_id\":\"%016" PRIx64 "\",\"order\":%" PRIu64
           ",\"dp_bits\":%d,\"r\":%u,\"negation\":%d,\"unit_size\":%" PRIu64
           ",\"expected_steps\":%.6e,\"expected_dps\":%.6e",
           job->id, job->order, (int)job->dp_bits, job->r, (int)job->negation_map, job->unit_size,
           ca_coord_expected_steps(ctx), ca_coord_expected_dps(ctx));
    if (out) printf(",\"written\":\"%s\"", out);
    printf("}\n");
}

static int cmd_coord_job(void)
{
    ca_group g;
    make_group(&g);
    ca_elem base, target;
    parse_elem(&g, opt("--g"), &base);
    parse_elem(&g, opt("--h"), &target);

    ca_coord_job job;
    ca_status rc =
        ca_coord_job_init(&job, &g, &base, &target, opt_i32_auto("--dp-bits"), opt_u32("--r", 0),
                          flag("--negation"), opt_u64("--unit-size", 0), opt_u64("--seed", 0));
    if (rc != CA_OK) die_status(rc);
    /* How many hubs the point space is split across.  It goes into the
     * document, so it goes into the id: a fleet cannot half-agree about
     * its own topology. */
    uint64_t shards = opt_u64("--shards", 1);
    if (shards != 1) {
        if (shards == 0 || shards > CA_COORD_SHARDS_MAX) die("--shards out of range");
        rc = ca_coord_job_set_shards(&job, (uint32_t)shards);
        if (rc != CA_OK) die_status(rc);
    }
    ca_coord_ctx *ctx = NULL;
    rc = ca_coord_ctx_open(&ctx, &job);
    if (rc != CA_OK) die_status(rc);

    char line[CA_COORD_LINE_MAX];
    if (!ca_coord_job_encode(&job, line, sizeof(line))) die("job does not encode");
    const char *out = opt("--out");
    if (out) {
        /* Created with an explicit mode rather than through fopen, whose
         * 0666-and-umask depends on the caller's environment.  The job
         * document is public -- it is what every participant is handed --
         * but a file this program creates should still say what it means. */
        int fd = open(out, O_WRONLY | O_CREAT | O_TRUNC, S_IRUSR | S_IWUSR | S_IRGRP | S_IROTH);
        if (fd < 0) die("cannot write --out");
        FILE *f = fdopen(fd, "w");
        if (!f) {
            close(fd);
            die("cannot write --out");
        }
        fprintf(f, "%s\n", line);
        fclose(f);
    } else {
        fprintf(stderr, "%s\n", line);
    }
    coord_print_job(&job, ctx, out);
    ca_coord_ctx_close(ctx);
    return 0;
}

/* Load the job: from --job, or from the hub named by --coordinator.  An
 * agent given a URL needs nothing on disk. */
static ca_coord_ctx *coord_load(int allow_remote)
{
    ca_coord_job job;
    const char *path = opt("--job");
    if (path) {
        FILE *f = fopen(path, "r");
        if (!f) die("cannot read --job");
        char line[CA_COORD_LINE_MAX];
        const char *got = fgets(line, sizeof(line), f);
        fclose(f);
        if (!got) die("--job is empty");
        for (size_t i = 0; i < sizeof line; i++) {
            if (line[i] == '\r' || line[i] == '\n' || line[i] == '\0') {
                line[i] = '\0';
                break;
            }
        }
        ca_status rc = ca_coord_job_decode(&job, line);
        if (rc != CA_OK) die_status(rc);
    } else if (allow_remote && coord_url()) {
        ca_status rc = ca_coord_fetch_job(coord_url(), coord_token(), &job);
        if (rc != CA_OK) die_status(rc);
    } else {
        die("pass --job FILE (or --coordinator URL to fetch it)");
    }
    ca_coord_ctx *ctx = NULL;
    ca_status rc = ca_coord_ctx_open(&ctx, &job);
    if (rc != CA_OK) die_status(rc);
    return ctx;
}

/* Interrupt handling, shared by `work` (the agent) and anything else
 * that runs until told to stop. */
static volatile sig_atomic_t coord_interrupted;
static void coord_on_signal(int sig)
{
    (void)sig;
    coord_interrupted = 1;
}

/* One worker lane in its own thread. */
/* The agents this process holds: one per shard, in shard order. */
typedef struct work_fleet {
    ca_coord_agent **agent;
    size_t count;
} work_fleet;

typedef struct work_lane {
    pthread_t thread;
    const ca_coord_ctx *ctx;
    ca_coord_state *st;
    work_fleet *fleet;
    char peer[CA_COORD_PEER_MAX];
    uint64_t max_walkers;
    uint64_t checkin_every;
    uint64_t lease_secs;
    ca_coord_lane_result res;
} work_lane;

static volatile sig_atomic_t work_stop;

/*
 * Send a check-in to the hub that owns it.
 *
 * The library has already split the work by shard and said so in the peer
 * name it built, "<lane>#<shard>", so the shard is read back from there
 * rather than recomputed: one definition of the routing, in the library,
 * and the transport only obeys it.  An unsharded run has no suffix and one
 * agent.
 */
static void work_publish(void *user, const ca_coord_checkin *ci)
{
    work_fleet *f = user;
    if (!f || !f->count) return;
    size_t which = 0;
    const char *hash = strrchr(ci->peer, '#');
    if (hash && hash[1]) {
        char *end = NULL;
        unsigned long v = strtoul(hash + 1, &end, 10);
        if (end && *end == 0 && v < f->count)
            which = (size_t)v;
        else
            return; /* a name we did not build: drop rather than misfile */
    }
    if (f->agent[which]) ca_coord_agent_publish(f->agent[which], ci);
}

static int work_should_stop(void *user)
{
    (void)user;
    return work_stop;
}

static void *work_lane_main(void *arg)
{
    work_lane *w = arg;
    ca_coord_lane_params p;
    ca_coord_lane_params_default(&p, w->peer);
    p.max_walkers = w->max_walkers;
    if (w->checkin_every) p.checkin_every = w->checkin_every;
    if (w->lease_secs) p.lease_secs = w->lease_secs;
    ca_coord_lane_run(w->ctx, w->st, &p, w->fleet && w->fleet->count ? work_publish : NULL,
                      w->fleet, work_should_stop, NULL, &w->res);
    return NULL;
}

/*
 * Compose a lane's peer id, "<node>.<lane>", so that the lane part
 * always survives.
 *
 * The chart passes $(POD_NAME) as --node, and Kubernetes pod names run
 * long: a plain snprintf into CA_COORD_PEER_MAX drops the suffix first,
 * which gives every lane on the host the same identity.  Their sequence
 * numbers then collide and the CRDT discards the later check-ins as
 * duplicates -- silently, and only on the machines with long names.
 *
 * When the node name does not fit, it is cut and a hash of the *whole*
 * name is appended, so two pods sharing a long prefix stay distinct.
 */
/* Identity across a call the optimiser will not inline: it hands the name
 * builders a pointer whose pointee length the compiler cannot bound, so a
 * fixed local buffer does not make -Wformat-truncation flag lane_peer and
 * the shard-identity builder, both of which bound their own output. */
static __attribute__((noinline)) const char *coord_opaque_str(const char *s) { return s; }

static void lane_peer(char *out, size_t cap, const char *node, uint64_t lane)
{
    char suffix[32];
    int sn = snprintf(suffix, sizeof(suffix), ".%" PRIu64, lane);
    if (sn < 0 || (size_t)sn + 2 >= cap) { /* nothing sensible fits */
        snprintf(out, cap, "%" PRIu64, lane);
        return;
    }
    size_t room = cap - 1 - (size_t)sn;
    size_t n = strlen(node);
    if (n <= room) {
        snprintf(out, cap, "%s%s", node, suffix);
        return;
    }
    uint64_t h = 1469598103934665603ULL;
    for (size_t i = 0; i < n; i++) {
        h ^= (unsigned char)node[i];
        h *= 1099511628211ULL;
    }
    char tag[18];
    int tn = snprintf(tag, sizeof(tag), "~%016" PRIx64, h);
    if (tn < 0 || (size_t)tn >= room) {
        snprintf(out, cap, "%016" PRIx64 "%s", h, suffix);
        return;
    }
    size_t keep = room - (size_t)tn;
    memcpy(out, node, keep);
    memcpy(out + keep, tag, (size_t)tn);
    memcpy(out + keep + (size_t)tn, suffix, (size_t)sn + 1);
}

static int cmd_work(void)
{
    ca_coord_ctx *ctx = coord_load(1);
    ca_coord_state *st = NULL;
    if (ca_coord_state_init(&st, ctx) != CA_OK) die("out of memory");

    const char *node_arg = opt("--node");
    if (!node_arg) node_arg = "node";
    /* Fold a random per-process instance tag into the node name, so two
     * agents started with the same --node (two pods from one Deployment,
     * two shells that both defaulted it) do not mint the same peer names
     * and drop each other's check-ins as (peer, seq) duplicates.  See
     * ca_coord_node_instanced and docs/COORDINATOR.md sec. 7. */
    char node_buf[CA_COORD_PEER_MAX];
    ca_coord_node_instanced(node_buf, sizeof(node_buf), node_arg, ca_coord_instance_id());
    /* Read through coord_opaque_str so the downstream name builders see an
     * unbounded char* (as they did when --node came straight from argv),
     * not a fixed array whose worst case trips -Wformat-truncation on code
     * that already bounds its own output at runtime. */
    const char *node = coord_opaque_str(node_buf);
    fprintf(stderr,
            "[agent] node identity: %s (per-process instance tag guards against "
            "same --node collisions)\n",
            node);
    uint64_t threads = opt_u64("--threads", 1);
    if (threads < 1) threads = 1;
    if (threads > 256) threads = 256;
    uint64_t max_seconds = opt_u64("--max-seconds", 0);
    uint64_t max_walkers = opt_u64("--max-walkers", 0);
    /* An agent normally exits once the instance is solved.  Under a
     * process supervisor that restarts it -- systemd, a Kubernetes
     * Deployment -- exiting is a restart loop: it comes back, is pushed
     * the answer it already had, and exits again.  With this flag it
     * stays up instead, holding its channel, until it is told to stop. */
    int idle_when_solved = flag("--idle-when-solved");
    /* Walkers between check-ins: how much work is at risk if this pod
     * dies, and how promptly the fleet sees what it found. */
    uint64_t checkin_every = opt_u64("--checkin-every", 0);
    /* How long this lane's claim stays live without a fresh check-in. */
    uint64_t lease_secs = opt_u64("--lease-secs", 0);

    /* The reverse channel.  Started before the lanes, so the first
     * check-in already has somewhere to go; it connects in the
     * background, so an unreachable hub delays no walking. */
    uint32_t shards = ca_coord_ctx_job(ctx)->shards;
    char *urls[CA_COORD_SHARDS_MAX];
    size_t nurl = 0;
    if (coord_url()) {
        nurl = coord_url_split(coord_url(), urls, CA_COORD_SHARDS_MAX);
        if (!nurl) die("--coordinator must contain a bounded, nonempty URL list");
    }
    if (nurl && nurl != (size_t)shards) {
        char msg[192];
        snprintf(msg, sizeof(msg),
                 "this job has %u shard(s), so --coordinator needs %u comma-separated URLs "
                 "in shard order (got %zu)",
                 shards, shards, nurl);
        die(msg);
    }

    work_fleet fleet;
    memset(&fleet, 0, sizeof(fleet));
    if (nurl) {
        fleet.agent = calloc(nurl, sizeof(ca_coord_agent *));
        if (!fleet.agent) die("out of memory");
        fleet.count = nurl;
        for (size_t i = 0; i < nurl; i++) {
            /* Each shard is dialled under its own identity, matching the
             * peer names the library builds, so a hub's view of who is
             * talking to it lines up with what it is being told. */
            char who[CA_COORD_PEER_MAX];
            if (shards > 1)
                snprintf(who, sizeof(who), "%s#%zu", node, i);
            else
                snprintf(who, sizeof(who), "%s", node);
            ca_status rc =
                ca_coord_agent_start(&fleet.agent[i], urls[i], coord_token(), who, ctx, st);
            if (rc != CA_OK) die_status(rc);
            fprintf(stderr, "[agent] shard %zu: dialling %s as %s%s\n", i, urls[i], who,
                    coord_token() ? "" : " (no token)");
        }
    } else {
        fprintf(stderr, "[agent] no --coordinator: walking alone\n");
    }

    signal(SIGINT, coord_on_signal);
    signal(SIGTERM, coord_on_signal);
    work_lane *lanes = calloc(threads, sizeof(*lanes));
    if (!lanes) die("out of memory");
    for (uint64_t i = 0; i < threads; i++) {
        lanes[i].ctx = ctx;
        lanes[i].st = st;
        lanes[i].fleet = &fleet;
        lanes[i].max_walkers = max_walkers;
        lanes[i].checkin_every = checkin_every;
        lanes[i].lease_secs = lease_secs;
        /* When the campaign is sharded the library appends "#<shard>" to
         * this name, so the budget here has to leave room for it: a name
         * truncated there would give two shards' streams one identity. */
        size_t room = sizeof(lanes[i].peer);
        if (shards > 1) {
            char tail[16];
            room -= (size_t)snprintf(tail, sizeof(tail), "#%u", shards - 1);
        }
        lane_peer(lanes[i].peer, room, node, i);
        if (pthread_create(&lanes[i].thread, NULL, work_lane_main, &lanes[i]) != 0)
            die("cannot start a lane");
    }

    double start = ca_now();
    for (;;) {
        struct timespec ts = {0, 200 * 1000000L};
        nanosleep(&ts, NULL);
        if (coord_interrupted) work_stop = 1;
        if (max_seconds && ca_now() - start >= (double)max_seconds) work_stop = 1;
        if (ca_coord_solution(st, NULL)) work_stop = 1;
        if (work_stop) break;
    }
    work_stop = 1;
    for (uint64_t i = 0; i < threads; i++) pthread_join(lanes[i].thread, NULL);
    if (idle_when_solved && !coord_interrupted && ca_coord_solution(st, NULL)) {
        fprintf(stderr, "[agent] solved; idling (--idle-when-solved) until stopped\n");
        while (!coord_interrupted) {
            struct timespec ts = {1, 0};
            nanosleep(&ts, NULL);
        }
    }

    /* Drain before exiting: the queue lives in this process, and the
     * last check-in is the one carrying the solution. */
    int flushed = 1;
    for (size_t i = 0; i < fleet.count; i++)
        if (!ca_coord_agent_flush(fleet.agent[i], 10000)) flushed = 0;

    uint64_t steps = 0, dps = 0, walkers = 0;
    for (uint64_t i = 0; i < threads; i++) {
        steps += lanes[i].res.steps;
        dps += lanes[i].res.dps;
        walkers += lanes[i].res.walkers;
    }
    uint64_t x = 0;
    int have = ca_coord_solution(st, &x);
    /* Summed across shards: one line for the process, whatever the
     * topology underneath it. */
    ca_coord_agent_stats as;
    memset(&as, 0, sizeof(as));
    for (size_t i = 0; i < fleet.count; i++) {
        ca_coord_agent_stats one;
        ca_coord_agent_stats_get(fleet.agent[i], &one);
        as.received += one.received;
        as.sent += one.sent;
        as.connects += one.connects;
        as.rejected += one.rejected;
        as.reconnects += one.reconnects;
    }
    printf("{\"status\":\"ok\",\"solved\":%s,\"x\":%" PRIu64 ",\"node\":\"%s\",\"lanes\":%" PRIu64
           ",\"walkers\":%" PRIu64 ",\"steps\":%" PRIu64 ",\"dps\":%" PRIu64
           ",\"seconds\":%.3f,\"received\":%" PRIu64 ",\"sent\":%" PRIu64 ",\"connects\":%" PRIu64
           ",\"flushed\":%s,\"shards\":%u}\n",
           have ? "true" : "false", x, node, threads, walkers, steps, dps, ca_now() - start,
           as.received, as.sent, as.connects, flushed ? "true" : "false", shards);
    for (size_t i = 0; i < fleet.count; i++) ca_coord_agent_stop(fleet.agent[i]);
    free(fleet.agent);
    for (size_t i = 0; i < nurl; i++) free(urls[i]);
    free(lanes);
    ca_coord_state_free(st);
    ca_coord_ctx_close(ctx);
    return have ? 0 : 3;
}

static int cmd_coord_status(void)
{
    if (!coord_url()) die("pass --coordinator URL (or set " CA_COORD_URL_ENV ")");
    ca_coord_ctx *ctx = coord_load(1);
    ca_coord_state *st = NULL;
    if (ca_coord_state_init(&st, ctx) != CA_OK) die("out of memory");
    uint64_t received = 0, rejected = 0;
    ca_status rc = ca_coord_sync_once(coord_url(), coord_token(), ctx, st, &received, &rejected);
    if (rc != CA_OK) die_status(rc);
    ca_coord_progress pr;
    ca_coord_progress_get(st, ctx, (uint64_t)time(NULL), opt_u64("--lease-secs", 120), &pr);
    printf("{\"status\":\"ok\",\"job_id\":\"%016" PRIx64 "\",\"steps\":%" PRIu64
           ",\"fraction\":%.6f,\"dps\":%" PRIu64 ",\"units_completed\":%" PRIu64
           ",\"units_active\":%" PRIu64 ",\"peers\":%" PRIu64 ",\"checkins\":%" PRIu64
           ",\"rejected_dps\":%" PRIu64 ",\"solved\":%s,\"x\":%" PRIu64 "}\n",
           ca_coord_ctx_job(ctx)->id, pr.steps, pr.fraction, pr.dps_stored, pr.units_completed,
           pr.units_active, pr.peers, pr.checkins, pr.rejected_dps,
           pr.have_solution ? "true" : "false", pr.solution);
    ca_coord_state_free(st);
    ca_coord_ctx_close(ctx);
    return 0;
}

/* ------------------------------------------------------------- curve ----
 * Curve-aware dispatch: report the endomorphism structure of a curve (given
 * by --name from the registry or by explicit parameters) and the solver the
 * library would pick for it.
 */
static int cmd_curve(void)
{
    if (flag("--list")) {
        const char *names[32];
        size_t n = ca_curve_list(names, 32);
        printf("{\"curves\":[");
        for (size_t i = 0; i < n && i < 32; i++) printf("%s\"%s\"", i ? "," : "", names[i]);
        printf("]}\n");
        return 0;
    }
    uint64_t p = 0, a = 0, b = 0, order = 0;
    const char *name = opt("--name");
    if (name) {
        ca_status rc = ca_curve_by_name(name, &p, &a, &b, &order);
        if (rc != CA_OK) die_status(rc);
    } else {
        p = opt_u64("--p", 0);
        a = opt_u64("--a", 0);
        b = opt_u64("--b", 0);
        order = opt_u64("--order", 0);
        if (!p) die("curve needs --name or --p [--a --b --order]");
    }
    ca_curve_info info;
    ca_status rc = ca_curve_detect(p, a, b, order, &info);
    if (rc != CA_OK) die_status(rc);
    const char *ek = info.endo == CA_CURVE_ENDO_J0      ? "j0"
                     : info.endo == CA_CURVE_ENDO_J1728 ? "j1728"
                                                        : "none";
    printf("{\"status\":\"ok\",\"p\":%" PRIu64 ",\"a\":%" PRIu64 ",\"b\":%" PRIu64
           ",\"order\":%" PRIu64 ",\"endomorphism\":\"%s\",\"aut_order\":%u,\"beta\":%" PRIu64
           ",\"lambda\":%" PRIu64 ",\"rho_speedup\":%.4f,\"solver\":\"%s\"}\n",
           p, a, b, order, ek, info.aut_order, info.beta, info.lambda, info.rho_speedup,
           info.endo != CA_CURVE_ENDO_NONE ? "glv-rho" : "rho");
    return 0;
}

/* ------------------------------------------------------------------------
 * m4gb: a Groebner basis of a polynomial system over a small finite field,
 * computed by the external M4GB solver (Makarim-Stevens, ISSAC 2017; GPL-3,
 * a separate binary built by scripts/m4gb_build.sh at a pinned commit with
 * third_party/m4gb-patches applied).  The CLI writes nothing of its own into
 * the solver: it picks a binary wide enough for the system, runs it as a
 * child process with a wall-clock limit, and reports the result as JSON.
 * Exit 0 is a decided answer (a basis, or the unit ideal: no solution);
 * exit 1 is undecided (timeout, solver failure); exit 2 is a usage error.
 * ---------------------------------------------------------------------- */

static void json_print_string(const char *s)
{
    putchar('"');
    for (; *s; s++) {
        unsigned char c = (unsigned char)*s;
        if (c == '"' || c == '\\') {
            putchar('\\');
            putchar(c);
        } else if (c < 0x20)
            printf("\\u%04x", c);
        else
            putchar(c);
    }
    putchar('"');
}

/* `$fieldsize Q`, `$vars N NAME` or `$vars a b c` (M4GB default format), or the
 * Fukuoka MQ-challenge header (`Galois Field : GF(2)`, `GF(2)[x] / x^8 + ...`,
 * `Number of variables (n) : 16`).  Returns the detected format: 0 default,
 * 1 mqchallenge. */
static int m4gb_detect(const char *path, uint64_t *field, uint64_t *vars)
{
    FILE *f = fopen(path, "r");
    if (!f) die("cannot open --input");
    char line[65536];
    int format = 0;
    while (fgets(line, sizeof line, f)) {
        char *s = line;
        while (*s == ' ' || *s == '\t') s++;
        if (!strncmp(s, "$fieldsize", 10)) {
            if (!*field) *field = strtoull(s + 10, NULL, 10);
        } else if (!strncmp(s, "$vars", 5)) {
            if (!*vars) {
                char *rest = s + 5, *end = NULL;
                unsigned long long n = strtoull(rest, &end, 10);
                if (end != rest && n > 0) {
                    *vars = n;
                } else {
                    uint64_t count = 0;
                    for (const char *tok = strtok(rest, " \t\r\n#"); tok;
                         tok = strtok(NULL, " \t\r\n#"))
                        count++;
                    *vars = count;
                }
            }
        } else if (strstr(s, "Galois Field") && strchr(s, ':')) {
            format = 1;
            if (!*field) {
                const char *gf = strstr(s, "GF(");
                if (gf) {
                    unsigned long long ch = strtoull(gf + 3, NULL, 10), q = ch;
                    if (strstr(gf, "[x]")) {
                        /* GF(2)[x] / x^e + ...: the first exponent is the extension degree */
                        const char *caret = strchr(gf, '^');
                        if (caret) {
                            unsigned long long e = strtoull(caret + 1, NULL, 10);
                            for (unsigned long long i = 1; i < e; i++) q *= ch;
                        }
                    }
                    *field = q;
                }
            }
        } else if (strstr(s, "Number of variables") && strchr(s, ':')) {
            format = 1;
            if (!*vars) *vars = strtoull(strchr(s, ':') + 1, NULL, 10);
        }
    }
    fclose(f);
    return format;
}

/* The narrowest solver_m4gb_n<N>_gf<Q> in `dir` with N >= vars; 0 if none. */
static int m4gb_pick(const char *dir, uint64_t field, uint64_t vars, char *out, size_t cap)
{
    DIR *d = opendir(dir);
    if (!d) return 0;
    uint64_t best = 0;
    const struct dirent *e;
    while ((e = readdir(d))) {
        unsigned long long n = 0, q = 0;
        char tail = 0;
        /* a file-name pattern match: the count test rejects every non-match */
        // NOLINTNEXTLINE(cert-err34-c)
        if (sscanf(e->d_name, "solver_m4gb_n%llu_gf%llu%c", &n, &q, &tail) != 2) continue;
        if (q != field || n < vars) continue;
        if (!best || n < best) {
            best = n;
            snprintf(out, cap, "%s/%s", dir, e->d_name);
        }
    }
    closedir(d);
    return best != 0;
}

static int m4gb_temp(char *buf, size_t cap, const char *suffix)
{
    const char *tmp = getenv("TMPDIR");
    snprintf(buf, cap, "%s/ca-m4gb-%ld-%sXXXXXX", tmp && *tmp ? tmp : "/tmp", (long)getpid(),
             suffix);
    int fd = mkstemp(buf);
    return fd;
}

static int cmd_m4gb(void)
{
    const char *input = opt("--input");
    if (!input) die("--input FILE required (M4GB default format or Fukuoka MQ-challenge format)");
    uint64_t field = opt_u64("--field", 0), vars = opt_u64("--vars", 0);
    int format = m4gb_detect(input, &field, &vars);
    const char *fmt_opt = opt("--format");
    if (fmt_opt) {
        if (!strcmp(fmt_opt, "default"))
            format = 0;
        else if (!strcmp(fmt_opt, "mqchallenge"))
            format = 1;
        else
            die("--format must be default or mqchallenge");
    }
    if (!field) die("field size not found in the input; pass --field Q");
    if (!vars) die("variable count not found in the input; pass --vars N");
    uint64_t threads = opt_u64("--threads", 1);
    if (!threads) die("--threads must be at least 1");
    double timeout = opt_f("--timeout", 0.0);
    if (timeout < 0) die("--timeout must be nonnegative");
    int verbose = flag("--verbose") || flag("-v");
    int keep = flag("--keep");
    const char *out_path = opt("--out");

    char binary[4096];
    const char *bin = opt("--bin");
    if (bin) {
        snprintf(binary, sizeof binary, "%s", bin);
    } else {
        const char *dir = opt("--bin-dir");
        if (!dir) dir = getenv("CA_M4GB_DIR");
        const char *env_bin = getenv("CA_M4GB_BIN");
        if (dir && *dir) {
            if (!m4gb_pick(dir, field, vars, binary, sizeof binary)) {
                fprintf(stderr,
                        "error: no solver_m4gb_n<N>_gf%" PRIu64 " with N >= %" PRIu64 " under %s\n",
                        field, vars, dir);
                exit(2);
            }
        } else if (env_bin && *env_bin) {
            snprintf(binary, sizeof binary, "%s", env_bin);
        } else {
            die("no M4GB solver: pass --bin PATH or --bin-dir DIR, or set CA_M4GB_BIN or "
                "CA_M4GB_DIR "
                "(build one with scripts/m4gb_build.sh n<MAXVARS>_gf<FIELDSIZE>)");
        }
    }
    if (access(binary, X_OK) != 0) {
        fprintf(stderr, "error: M4GB solver is not executable: %s\n", binary);
        exit(2);
    }

    char basis_path[4096], log_path[4096];
    int bfd = m4gb_temp(basis_path, sizeof basis_path, "basis-");
    if (bfd < 0) die("cannot create a temporary file");
    close(bfd);
    unlink(basis_path); /* M4GB creates it; an existing empty file is also fine */
    int lfd = m4gb_temp(log_path, sizeof log_path, "log-");
    if (lfd < 0) die("cannot create a temporary log file");
    close(lfd);

    char threads_s[32];
    snprintf(threads_s, sizeof threads_s, "%" PRIu64, threads);
    char *input_arg = strdup(input);
    char fmt_arg[16];
    snprintf(fmt_arg, sizeof fmt_arg, "%s", format == 1 ? "--mqchallenge" : "--default");
    if (!input_arg) die("out of memory");
    char *const args[] = {binary,       "--solve", "-i",          input_arg, "-o",    basis_path,
                          "--loglevel", "3",       "--nrthreads", threads_s, fmt_arg, NULL};
    extern char **environ;
    posix_spawn_file_actions_t fa;
    posix_spawn_file_actions_init(&fa);
    posix_spawn_file_actions_addopen(&fa, 1, log_path, O_WRONLY | O_TRUNC, 0600);
    posix_spawn_file_actions_adddup2(&fa, 1, 2);
    pid_t pid;
    double t0 = ca_now();
    int spawn_error = posix_spawn(&pid, binary, &fa, NULL, args, environ);
    posix_spawn_file_actions_destroy(&fa);
    free(input_arg);
    if (spawn_error != 0) {
        fprintf(stderr, "error: cannot start %s: %s\n", binary, strerror(spawn_error));
        exit(1);
    }
    int status = 0, timed_out = 0;
    for (;;) {
        pid_t r = waitpid(pid, &status, WNOHANG);
        if (r == pid) break;
        if (r < 0 && errno != EINTR) die("waitpid failed");
        if (timeout > 0 && ca_now() - t0 > timeout) {
            kill(pid, SIGKILL);
            while (waitpid(pid, &status, 0) < 0 && errno == EINTR) {}
            timed_out = 1;
            break;
        }
        struct timespec ts = {0, 20L * 1000 * 1000};
        nanosleep(&ts, NULL);
    }
    double wall = ca_now() - t0;

    /* The solver's log: unit ideal, degree reached, its own CPU and memory figures. */
    int unit_ideal = 0;
    long max_degree = -1;
    double cpu_seconds = -1, peak_mib = -1;
    FILE *lf = fopen(log_path, "r");
    char line[65536];
    if (lf) {
        while (fgets(line, sizeof line, lf)) {
            if (strstr(line, "contradiction:")) unit_ideal = 1;
            const char *d = strstr(line, "lcmdegree=");
            if (d) {
                long v = strtol(d + 10, NULL, 10);
                if (v > max_degree) max_degree = v;
            }
            const char *c = strstr(line, "Total CPU time");
            if (c && strchr(c, ':')) cpu_seconds = strtod(strchr(c, ':') + 1, NULL);
            const char *m = strstr(line, "Peak memory");
            if (m && strchr(m, ':')) peak_mib = strtod(strchr(m, ':') + 1, NULL);
        }
        fclose(lf);
    }
    int exited_ok = !timed_out && WIFEXITED(status) && WEXITSTATUS(status) == 0;
    if (verbose)
        fprintf(stderr, "[m4gb] %s: exit %d%s, %.3f s wall, log %s\n", binary,
                WIFEXITED(status) ? WEXITSTATUS(status) : -1, timed_out ? " (killed: timeout)" : "",
                wall, log_path);

    if (timed_out || (!exited_ok && !unit_ideal)) {
        printf("{\"status\":\"%s\",\"solver\":", timed_out ? "timeout" : "error");
        json_print_string(binary);
        printf(",\"wall_seconds\":%.6f", wall);
        if (keep) {
            printf(",\"log\":");
            json_print_string(log_path);
        }
        printf("}\n");
        if (!keep) {
            unlink(log_path);
            unlink(basis_path);
        }
        return 1;
    }

    /* The basis: one monic polynomial per line.  Lines for field equations of
     * variables the input never declared print as `^2 + ` in upstream M4GB
     * and are skipped.  A basis whose every line is `V` or `V + c` is a single
     * point, reported as a solution: `V + c = 0`, so V = -c mod q. */
    printf("{\"status\":\"ok\",\"solver\":");
    json_print_string(binary);
    printf(",\"field\":%" PRIu64 ",\"vars\":%" PRIu64 ",\"unit_ideal\":%s", field, vars,
           unit_ideal ? "true" : "false");
    if (!unit_ideal) {
        size_t basis_size = 0;
        int all_points = 1;
        FILE *bf = fopen(basis_path, "r");
        if (!bf) die("M4GB wrote no basis file");
        /* pass 1: size and shape */
        while (fgets(line, sizeof line, bf)) {
            char *s = line;
            size_t len = strlen(s);
            while (len && (s[len - 1] == '\n' || s[len - 1] == '\r' || s[len - 1] == ' '))
                s[--len] = 0;
            if (!len || s[0] == '^') continue;
            basis_size++;
            /* V or V + c: a name, then optionally " + " and digits only */
            char *q = s;
            while (*q && *q != ' ') {
                if (*q == '*' || *q == '^') {
                    all_points = 0;
                    break;
                }
                q++;
            }
            if (*q == ' ') {
                if (strncmp(q, " + ", 3))
                    all_points = 0;
                else {
                    for (q += 3; *q; q++)
                        if (*q < '0' || *q > '9') {
                            all_points = 0;
                            break;
                        }
                }
            }
        }
        if (!basis_size) all_points = 0;
        printf(",\"basis_size\":%zu", basis_size);
        /* rewind(bf), spelled as the standard defines it */
        (void)fseek(bf, 0L, SEEK_SET);
        clearerr(bf);
        /* pass 2: the lines (capped) and the solution */
        printf(",\"basis\":[");
        size_t shown = 0;
        const size_t cap = 256;
        while (fgets(line, sizeof line, bf)) {
            char *s = line;
            size_t len = strlen(s);
            while (len && (s[len - 1] == '\n' || s[len - 1] == '\r' || s[len - 1] == ' '))
                s[--len] = 0;
            if (!len || s[0] == '^') continue;
            if (shown < cap) {
                if (shown) putchar(',');
                json_print_string(s);
            }
            shown++;
        }
        printf("],\"basis_truncated\":%s", shown > cap ? "true" : "false");
        if (all_points) {
            (void)fseek(bf, 0L, SEEK_SET);
            clearerr(bf);
            printf(",\"solution\":{");
            size_t k = 0;
            while (fgets(line, sizeof line, bf)) {
                char *s = line;
                size_t len = strlen(s);
                while (len && (s[len - 1] == '\n' || s[len - 1] == '\r' || s[len - 1] == ' '))
                    s[--len] = 0;
                if (!len || s[0] == '^') continue;
                char *plus = strstr(s, " + ");
                uint64_t c = 0;
                if (plus) {
                    *plus = 0;
                    c = strtoull(plus + 3, NULL, 10) % field;
                }
                uint64_t value = c ? field - c : 0;
                if (k++) putchar(',');
                json_print_string(s);
                printf(":%" PRIu64, value);
            }
            printf("}");
        } else {
            printf(",\"solution\":null");
        }
        fclose(bf);
    } else {
        printf(",\"basis_size\":1,\"basis\":[\"1\"],\"basis_truncated\":false,\"solution\":null");
    }
    if (max_degree >= 0)
        printf(",\"max_degree\":%ld", max_degree);
    else
        printf(",\"max_degree\":null");
    if (cpu_seconds >= 0)
        printf(",\"cpu_seconds\":%.6f", cpu_seconds);
    else
        printf(",\"cpu_seconds\":null");
    if (peak_mib >= 0)
        printf(",\"peak_mib\":%.1f", peak_mib);
    else
        printf(",\"peak_mib\":null");
    printf(",\"wall_seconds\":%.6f,\"threads\":%" PRIu64, wall, threads);
    if (keep) {
        printf(",\"log\":");
        json_print_string(log_path);
        printf(",\"basis_file\":");
        json_print_string(basis_path);
    }
    printf("}\n");
    if (out_path && !unit_ideal) {
        if (rename(basis_path, out_path) != 0) {
            /* across filesystems: copy */
            FILE *src = fopen(basis_path, "r"), *dst = fopen(out_path, "w");
            if (!src || !dst) die("cannot write --out");
            /* Stop at the first short read (end of file or error): a further
             * fread would return 0 anyway, and this keeps it off a stream in
             * the EOF or error state (clang-analyzer unix.Stream). */
            for (;;) {
                const size_t n = fread(line, 1, sizeof line, src);
                if (n) fwrite(line, 1, n, dst);
                if (n < sizeof line) break;
            }
            fclose(src);
            fclose(dst);
            if (!keep) unlink(basis_path);
        }
    } else if (!keep) {
        unlink(basis_path);
    }
    if (!keep) unlink(log_path);
    return 0;
}

int main(int argc, char **argv)
{
    argc_g = argc;
    argv_g = argv;
    if (argc < 2) usage();
    const char *cmd = argv[1];
    /* The bundled companion needs the subcommand itself. The other
     * delegates only need the arguments following their tool name. */
    if (!strcmp(cmd, "summation-gb")) return delegate_cli("CA_ICX_BIN", "ca-icx", NULL, 1);
    if (!strcmp(cmd, "crypto")) return delegate_cli("CA_CRYPTO_BIN", "crypto", NULL, 2);
    if (!strcmp(cmd, "crax")) return delegate_cli("CA_CRAX_BIN", "crax", NULL, 2);
    if (!strcmp(cmd, "icx")) return delegate_cli("CA_ICX_BIN", "icx", "ca-icx", 2);
    if (!strcmp(cmd, "isogeny-walk"))
        return delegate_cli("CA_ISOGENY_WALK_BIN", "isogeny_walk", NULL, 2);
    if (!strcmp(cmd, "version")) {
        printf("{\"version\":\"%s\"}\n", ca_version());
        return 0;
    }
    if (!strcmp(cmd, "factor")) {
        if (argc < 3) usage();
        uint64_t n = strtoull(argv[2], NULL, 0);
        ca_factorization f;
        if (ca_factorize(n, &f) != CA_OK) die("cannot factor 0");
        printf("{\"n\":%" PRIu64 ",\"factors\":[", n);
        for (unsigned i = 0; i < f.count; i++)
            printf("%s[%" PRIu64 ",%u]", i ? "," : "", f.f[i].p, f.f[i].e);
        printf("]}\n");
        return 0;
    }
    if (!strcmp(cmd, "prime")) {
        if (argc < 3) usage();
        uint64_t n = strtoull(argv[2], NULL, 0);
        printf("{\"n\":%" PRIu64 ",\"is_prime\":%s,\"next_prime\":%" PRIu64 "}\n", n,
               ca_is_prime(n) ? "true" : "false", ca_next_prime(n));
        return 0;
    }
    if (!strcmp(cmd, "ec-order")) {
        uint64_t p = opt_u64("--p", 0), n;
        if (!p) die("--p required");
        ca_stats st = {0};
        ca_status rc = ca_ec_count_points(p, opt_u64("--a", 0), opt_u64("--b", 0), &n, &st);
        if (rc != CA_OK) die_status(rc);
        ca_factorization f;
        ca_factorize(n, &f);
        printf("{\"status\":\"ok\",\"p\":%" PRIu64 ",\"order\":%" PRIu64 ",\"factors\":[", p, n);
        for (unsigned i = 0; i < f.count; i++)
            printf("%s[%" PRIu64 ",%u]", i ? "," : "", f.f[i].p, f.f[i].e);
        printf("],\"ops\":%" PRIu64 ",\"seconds\":%.6f}\n", st.group_ops, st.seconds);
        return 0;
    }
    if (!strcmp(cmd, "gpu-info")) {
        int n = ca_gpu_device_count();
        printf("{\"cuda_compiled\":%s,\"devices\":%d,\"walks_per_thread\":%d,\"names\":[",
               ca_gpu_cuda_compiled() ? "true" : "false", n, CA_GPU_W);
        for (int i = 0; i < n; i++) {
            char name[256] = "";
            if (ca_gpu_device_name(i, name, sizeof(name)) != 0)
                snprintf(name, sizeof(name), "unknown");
            printf("%s\"%s\"", i ? "," : "", name);
        }
        printf("]}\n");
        return 0;
    }
    if (!strcmp(cmd, "gen")) return cmd_gen();
    if (!strcmp(cmd, "solve")) return cmd_solve(NULL);
    if (!strcmp(cmd, "bsgs")) return cmd_solve("bsgs");
    if (!strcmp(cmd, "kangaroo")) return cmd_solve("kangaroo");
    if (!strcmp(cmd, "grumpy")) return cmd_solve("grumpy");
    if (!strcmp(cmd, "rho")) {
        const char *curve = opt("--curve");
        if (flag("--curve")) {
            if (!curve || strcmp(curve, "ecc2k130")) die("--curve must be ecc2k130");
            return cmd_ecc2k130_rho();
        }
        if (flag("--check") || flag("--bench") || flag("--kat"))
            die("--check, --bench, and --kat require --curve ecc2k130");
        return cmd_solve("rho");
    }
    if (!strcmp(cmd, "cheon")) return cmd_cheon();
    if (!strcmp(cmd, "ic")) return cmd_ic();
    if (!strcmp(cmd, "m4gb")) return cmd_m4gb();
    if (!strcmp(cmd, "coord-job")) return cmd_coord_job();
    if (!strcmp(cmd, "work")) return cmd_work();
    if (!strcmp(cmd, "coord-status")) return cmd_coord_status();
    if (!strcmp(cmd, "num")) return cmd_num();
    if (!strcmp(cmd, "group")) return cmd_group();
    if (!strcmp(cmd, "curve")) return cmd_curve();
    if (!strcmp(cmd, "wide")) return cmd_wide();
    usage();
    return 2;
}
