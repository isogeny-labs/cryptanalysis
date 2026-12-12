/* pqbias generator for libgcrypt (ML-KEM via gcry_kem_*, ML-DSA via the
 * S-expression public-key API).
 *
 * Subcommands (see ../README.md):
 *   info              one JSON object: {"source", "algs"}
 *   gen <ALG> <N>     N JSON lines {source, alg, pk, priv[, msg, sig]}
 *   probe <ALG>       JSON probe cases on stdin -> one result line each
 *
 * Key material:
 *   ML-KEM  gcry_kem_genkey(GCRY_KEM_MLKEM{512,768,1024}); pk = the public
 *           key buffer (raw ek), priv = the secret key buffer (raw expanded
 *           dk: 1632/2400/3168 bytes). libgcrypt has no PKCS#8 export.
 *   ML-DSA  gcry_pk_genkey("(genkey(dilithium{2,3,5}))") (the S-expression
 *           names libgcrypt 1.12 uses for ML-DSA-44/65/87, algo id
 *           GCRY_PK_MLDSA). The returned private-key S-expression carries
 *           p (public key), s (expanded secret key) and S (32-byte seed).
 *           pk = p, priv = s, which is the value gcry_pk_sign consumes.
 *           sig = gcry_pk_sign with "(data(raw)(value msg))" and no flags:
 *           pure ML-DSA with the empty context (the library prepends the
 *           FIPS 204 domain separator 0x00||0x00 unless flag no-prefix is
 *           given) and a fresh per-signature random (hedged) unless
 *           random-override is given.
 *
 * libgcrypt 1.12.4 limitations (checked at startup, see mldsa_usable):
 *   - "(genkey(dilithium3))" without a seed fails with GPG_ERR_NO_OBJ
 *     (fixed upstream in fe5e9b8d98, 2026-11-26). The driver first tries the
 *     unseeded call and, on that error, supplies a 32-byte seed drawn with
 *     gcry_randomize(GCRY_VERY_STRONG_RANDOM), which is exactly what the
 *     library's own unseeded branch does.
 *   - gcry_pk_sign / gcry_pk_verify reject an empty context (label), so
 *     pure ML-DSA with the empty context string is impossible in 1.12.4
 *     (fixed upstream in 57d00b4121, 2026-10-12). Only "no-prefix" (raw
 *     Dilithium, no FIPS 204 domain separator) or a non-empty context work,
 *     and neither is what the contract asks for. When the startup check
 *     fails, ML-DSA is left out of `info` and gen/probe on it exit non-zero.
 *
 * JSON and hex are hand-written; the only dependency is libgcrypt.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <gcrypt.h>

static char SOURCE[64] = "libgcrypt-unknown";

typedef struct {
    const char *name;
    int kem;            /* 1 = ML-KEM, 0 = ML-DSA */
    int kem_algo;       /* GCRY_KEM_* */
    const char *sname;  /* S-expression algorithm name (ML-DSA) */
    size_t pk_len, sk_len, ct_len, sig_len;
} param_t;

static const param_t PARAMS[] = {
    { "ML-KEM-512",  1, GCRY_KEM_MLKEM512,  NULL,
      GCRY_KEM_MLKEM512_PUBKEY_LEN,  GCRY_KEM_MLKEM512_SECKEY_LEN,  GCRY_KEM_MLKEM512_ENCAPS_LEN,  0 },
    { "ML-KEM-768",  1, GCRY_KEM_MLKEM768,  NULL,
      GCRY_KEM_MLKEM768_PUBKEY_LEN,  GCRY_KEM_MLKEM768_SECKEY_LEN,  GCRY_KEM_MLKEM768_ENCAPS_LEN,  0 },
    { "ML-KEM-1024", 1, GCRY_KEM_MLKEM1024, NULL,
      GCRY_KEM_MLKEM1024_PUBKEY_LEN, GCRY_KEM_MLKEM1024_SECKEY_LEN, GCRY_KEM_MLKEM1024_ENCAPS_LEN, 0 },
    { "ML-DSA-44",   0, 0, "dilithium2", 1312, 2560, 0, 2420 },
    { "ML-DSA-65",   0, 0, "dilithium3", 1952, 4032, 0, 3309 },
    { "ML-DSA-87",   0, 0, "dilithium5", 2592, 4896, 0, 4627 },
};
#define NPARAMS (sizeof(PARAMS) / sizeof(PARAMS[0]))
#define MLDSA_SEED_LEN 32

static const param_t *find_param(const char *name)
{
    size_t i;
    for (i = 0; i < NPARAMS; i++)
        if (strcmp(PARAMS[i].name, name) == 0)
            return &PARAMS[i];
    return NULL;
}

/* ---------- hex / JSON helpers ---------- */

static void put_hex(const unsigned char *b, size_t n)
{
    static const char d[] = "0123456789abcdef";
    size_t i;
    for (i = 0; i < n; i++) {
        putchar(d[b[i] >> 4]);
        putchar(d[b[i] & 15]);
    }
}

static int hexval(int c)
{
    if (c >= '0' && c <= '9') return c - '0';
    if (c >= 'a' && c <= 'f') return c - 'a' + 10;
    if (c >= 'A' && c <= 'F') return c - 'A' + 10;
    return -1;
}

static int hex_decode(const char *s, unsigned char **out, size_t *outlen)
{
    size_t n = strlen(s), i;
    unsigned char *b;
    if (n % 2) return -1;
    b = malloc(n / 2 + 1);
    if (!b) return -1;
    for (i = 0; i < n; i += 2) {
        int h = hexval(s[i]), l = hexval(s[i + 1]);
        if (h < 0 || l < 0) { free(b); return -1; }
        b[i / 2] = (unsigned char)((h << 4) | l);
    }
    *out = b;
    *outlen = n / 2;
    return 0;
}

static void put_json_str(const char *s)
{
    putchar('"');
    for (; *s; s++) {
        unsigned char c = (unsigned char)*s;
        if (c == '"' || c == '\\') { putchar('\\'); putchar(c); }
        else if (c < 0x20) printf("\\u%04x", c);
        else putchar(c);
    }
    putchar('"');
}

/* Minimal reader for one flat JSON object with string values. Returns a
 * malloc'd copy of the value for `key`, or NULL. */
static char *json_get(const char *line, const char *key)
{
    size_t klen = strlen(key);
    const char *p = line;
    while ((p = strchr(p, '"')) != NULL) {
        const char *kstart = p + 1;
        const char *kend = strchr(kstart, '"');
        const char *v, *vend;
        char *out;
        size_t vlen, i, j;
        if (!kend) return NULL;
        if ((size_t)(kend - kstart) != klen || memcmp(kstart, key, klen) != 0) {
            p = kend + 1;
            while (*p == ' ' || *p == '\t') p++;
            if (*p != ':') continue;
            p++;
            while (*p == ' ' || *p == '\t') p++;
            if (*p == '"') {
                p++;
                while (*p && *p != '"') { if (*p == '\\' && p[1]) p++; p++; }
                if (*p == '"') p++;
            }
            continue;
        }
        p = kend + 1;
        while (*p == ' ' || *p == '\t') p++;
        if (*p != ':') continue;
        p++;
        while (*p == ' ' || *p == '\t') p++;
        if (*p != '"') return NULL;
        v = p + 1;
        vend = v;
        while (*vend && *vend != '"') { if (*vend == '\\' && vend[1]) vend++; vend++; }
        vlen = (size_t)(vend - v);
        out = malloc(vlen + 1);
        if (!out) return NULL;
        for (i = 0, j = 0; i < vlen; i++) {
            if (v[i] == '\\' && i + 1 < vlen) i++;
            out[j++] = v[i];
        }
        out[j] = 0;
        return out;
    }
    return NULL;
}

/* ---------- S-expression helpers ---------- */

/* Copy the data of token `tok` (one level below `sexp`) into a malloc'd
 * buffer. Returns 0 on success. */
static int sexp_bytes(gcry_sexp_t sexp, const char *tok, unsigned char **out, size_t *outlen)
{
    gcry_sexp_t l = gcry_sexp_find_token(sexp, tok, 0);
    const char *d;
    size_t n;
    if (!l) return -1;
    d = gcry_sexp_nth_data(l, 1, &n);
    if (!d) { gcry_sexp_release(l); return -1; }
    *out = malloc(n ? n : 1);
    if (!*out) { gcry_sexp_release(l); return -1; }
    memcpy(*out, d, n);
    *outlen = n;
    gcry_sexp_release(l);
    return 0;
}

/* Generate an ML-DSA key with the library's default entry point. Tries the
 * unseeded genkey first; if the library refuses (1.12.4 bug), supplies a
 * seed from the library RNG at the level the library itself uses. */
static gcry_error_t mldsa_genkey(const param_t *P, gcry_sexp_t *r_key)
{
    gcry_sexp_t parms = NULL;
    gcry_error_t err;
    unsigned char seed[MLDSA_SEED_LEN];

    *r_key = NULL;
    err = gcry_sexp_build(&parms, NULL, "(genkey(%s))", P->sname);
    if (!err) err = gcry_pk_genkey(r_key, parms);
    gcry_sexp_release(parms);
    parms = NULL;
    if (gcry_err_code(err) != GPG_ERR_NO_OBJ)
        return err;

    gcry_randomize(seed, sizeof(seed), GCRY_VERY_STRONG_RANDOM);
    err = gcry_sexp_build(&parms, NULL, "(genkey(%s(S%b)))", P->sname, (int)sizeof(seed), seed);
    if (!err) err = gcry_pk_genkey(r_key, parms);
    gcry_sexp_release(parms);
    memset(seed, 0, sizeof(seed));
    return err;
}

/* Startup capability check: can this libgcrypt generate an ML-DSA key and
 * sign + verify pure ML-DSA with the empty context? Result cached. */
static int mldsa_usable_cached = -1;
static char mldsa_reason[160] = "";

static int mldsa_usable(void)
{
    const param_t *P = find_param("ML-DSA-44");
    gcry_sexp_t key = NULL, skey = NULL, pkey = NULL, data = NULL, sig = NULL;
    static const unsigned char m[4] = { 't', 'e', 's', 't' };
    gcry_error_t err;

    if (mldsa_usable_cached >= 0) return mldsa_usable_cached;
    mldsa_usable_cached = 0;

    err = mldsa_genkey(P, &key);
    if (err) { snprintf(mldsa_reason, sizeof(mldsa_reason), "ML-DSA genkey failed: %s", gcry_strerror(err)); goto out; }
    skey = gcry_sexp_find_token(key, "private-key", 0);
    pkey = gcry_sexp_find_token(key, "public-key", 0);
    if (!skey || !pkey) { snprintf(mldsa_reason, sizeof(mldsa_reason), "ML-DSA genkey returned no key pair"); goto out; }
    err = gcry_sexp_build(&data, NULL, "(data(raw)(value%b))", (int)sizeof(m), m);
    if (err) { snprintf(mldsa_reason, sizeof(mldsa_reason), "sexp_build: %s", gcry_strerror(err)); goto out; }
    err = gcry_pk_sign(&sig, data, skey);
    if (err) {
        snprintf(mldsa_reason, sizeof(mldsa_reason),
                 "pure ML-DSA signing with empty context not supported by this libgcrypt (gcry_pk_sign: %s)",
                 gcry_strerror(err));
        goto out;
    }
    err = gcry_pk_verify(sig, data, pkey);
    if (err) {
        snprintf(mldsa_reason, sizeof(mldsa_reason),
                 "pure ML-DSA verify with empty context not supported by this libgcrypt (gcry_pk_verify: %s)",
                 gcry_strerror(err));
        goto out;
    }
    mldsa_usable_cached = 1;
out:
    gcry_sexp_release(key); gcry_sexp_release(skey); gcry_sexp_release(pkey);
    gcry_sexp_release(data); gcry_sexp_release(sig);
    return mldsa_usable_cached;
}

static int param_supported(const param_t *P)
{
    return P->kem || mldsa_usable();
}

/* ---------- info ---------- */

static int cmd_info(void)
{
    size_t i;
    int first = 1;
    printf("{\"source\": ");
    put_json_str(SOURCE);
    printf(", \"algs\": [");
    for (i = 0; i < NPARAMS; i++) {
        if (!param_supported(&PARAMS[i])) continue;
        if (!first) printf(", ");
        first = 0;
        put_json_str(PARAMS[i].name);
    }
    printf("]}\n");
    if (!mldsa_usable())
        fprintf(stderr, "libgcrypt: ML-DSA omitted: %s\n", mldsa_reason);
    return 0;
}

/* ---------- gen ---------- */

static int gen_kem(const param_t *P)
{
    unsigned char *pk = malloc(P->pk_len), *sk = malloc(P->sk_len);
    gcry_error_t err;
    if (!pk || !sk) { free(pk); free(sk); return 1; }
    err = gcry_kem_genkey(P->kem_algo, pk, P->pk_len, sk, P->sk_len, NULL, 0);
    if (err) { fprintf(stderr, "gcry_kem_genkey: %s\n", gcry_strerror(err)); free(pk); free(sk); return 1; }
    printf("{\"source\": "); put_json_str(SOURCE);
    printf(", \"alg\": "); put_json_str(P->name);
    printf(", \"pk\": \""); put_hex(pk, P->pk_len);
    printf("\", \"priv\": \""); put_hex(sk, P->sk_len);
    printf("\"}\n");
    free(pk); free(sk);
    return 0;
}

static int gen_dsa(const param_t *P)
{
    gcry_sexp_t key = NULL, skey = NULL, data = NULL, sig = NULL;
    unsigned char *pk = NULL, *sk = NULL, *s = NULL;
    size_t pkLen = 0, skLen = 0, sLen = 0;
    unsigned char msg[32];
    gcry_error_t err;
    int rc = 1;

    err = mldsa_genkey(P, &key);
    if (err) { fprintf(stderr, "gcry_pk_genkey: %s\n", gcry_strerror(err)); goto out; }
    skey = gcry_sexp_find_token(key, "private-key", 0);
    if (!skey) { fprintf(stderr, "no private-key in genkey result\n"); goto out; }
    if (sexp_bytes(skey, "p", &pk, &pkLen) || pkLen != P->pk_len) { fprintf(stderr, "bad p (len %zu)\n", pkLen); goto out; }
    if (sexp_bytes(skey, "s", &sk, &skLen) || skLen != P->sk_len) { fprintf(stderr, "bad s (len %zu)\n", skLen); goto out; }

    gcry_randomize(msg, sizeof(msg), GCRY_STRONG_RANDOM);
    /* Default signing call: raw data, no flags -> pure ML-DSA, empty context,
     * fresh per-signature randomness from the library RNG. */
    err = gcry_sexp_build(&data, NULL, "(data(raw)(value%b))", (int)sizeof(msg), msg);
    if (err) { fprintf(stderr, "sexp_build data: %s\n", gcry_strerror(err)); goto out; }
    err = gcry_pk_sign(&sig, data, skey);
    if (err) { fprintf(stderr, "gcry_pk_sign: %s\n", gcry_strerror(err)); goto out; }
    if (sexp_bytes(sig, "s", &s, &sLen) || sLen != P->sig_len) { fprintf(stderr, "bad sig (len %zu)\n", sLen); goto out; }

    printf("{\"source\": "); put_json_str(SOURCE);
    printf(", \"alg\": "); put_json_str(P->name);
    printf(", \"pk\": \""); put_hex(pk, pkLen);
    printf("\", \"priv\": \""); put_hex(sk, skLen);
    printf("\", \"msg\": \""); put_hex(msg, sizeof(msg));
    printf("\", \"sig\": \""); put_hex(s, sLen);
    printf("\"}\n");
    rc = 0;
out:
    gcry_sexp_release(key); gcry_sexp_release(skey);
    gcry_sexp_release(data); gcry_sexp_release(sig);
    free(pk); free(sk); free(s);
    return rc;
}

static int cmd_gen(const char *alg, long n)
{
    const param_t *P = find_param(alg);
    long i;
    int rc = 0;
    if (!P) { fprintf(stderr, "unsupported parameter set: %s\n", alg); return 2; }
    if (!param_supported(P)) { fprintf(stderr, "%s unsupported: %s\n", alg, mldsa_reason); return 2; }
    for (i = 0; i < n && rc == 0; i++)
        rc = P->kem ? gen_kem(P) : gen_dsa(P);
    return rc;
}

/* ---------- probe ---------- */

enum { R_ACCEPT, R_REJECT, R_UNSUPPORTED };

static const char *rname(int r)
{
    return r == R_ACCEPT ? "accept" : r == R_REJECT ? "reject" : "unsupported";
}

/* ML-KEM: the gcry_kem_* API has no key import; a public key is only ever
 * consumed by gcry_kem_encap and a secret key by gcry_kem_decap, both of
 * which check the buffer lengths. So encap is supported; import_pub,
 * import_priv and verify are unsupported. */
static int probe_kem(const param_t *P, const char *op, const char *line)
{
    unsigned char *pk = NULL;
    size_t pkLen = 0;
    char *hex;
    int r = R_REJECT;

    if (strcmp(op, "encap") != 0) return R_UNSUPPORTED;

    hex = json_get(line, "pk");
    if (!hex || hex_decode(hex, &pk, &pkLen) != 0) { free(hex); goto done; }
    free(hex);
    if (pkLen != P->pk_len) goto done;   /* gcry_kem_encap also checks this */
    {
        unsigned char *ct = malloc(P->ct_len);
        unsigned char ss[32];
        gcry_error_t err;
        if (!ct) goto done;
        err = gcry_kem_encap(P->kem_algo, pk, pkLen, ct, P->ct_len, ss, sizeof(ss), NULL, 0);
        free(ct);
        if (err) goto done;
    }
    r = R_ACCEPT;
done:
    free(pk);
    return r;
}

/* ML-DSA through the S-expression API. A key "import" is building the
 * S-expression; libgcrypt validates the byte lengths only when the key is
 * used (verify checks p, sign checks s), so import_priv is validated by
 * signing a fixed dummy message and import_pub by a length check plus
 * gcry_pk_get_nbits on the built S-expression. */
static int probe_dsa(const param_t *P, const char *op, const char *line)
{
    unsigned char *pk = NULL, *priv = NULL, *msg = NULL, *sig = NULL;
    size_t pkLen = 0, privLen = 0, msgLen = 0, sigLen = 0;
    gcry_sexp_t s_key = NULL, s_data = NULL, s_sig = NULL, s_parms = NULL, s_gen = NULL;
    char *hex;
    int r = R_REJECT;
    gcry_error_t err;

    if (strcmp(op, "encap") == 0) return R_UNSUPPORTED;

    if (strcmp(op, "import_pub") == 0 || strcmp(op, "verify") == 0) {
        hex = json_get(line, "pk");
        if (!hex || hex_decode(hex, &pk, &pkLen) != 0) { free(hex); goto done; }
        free(hex);
        if (pkLen != P->pk_len) goto done;
        err = gcry_sexp_build(&s_key, NULL, "(public-key(%s(p%b)))", P->sname, (int)pkLen, pk);
        if (err) goto done;
        if (gcry_pk_get_nbits(s_key) == 0) goto done;
        if (strcmp(op, "verify") == 0) {
            hex = json_get(line, "msg");
            if (!hex || hex_decode(hex, &msg, &msgLen) != 0) { free(hex); goto done; }
            free(hex);
            hex = json_get(line, "sig");
            if (!hex || hex_decode(hex, &sig, &sigLen) != 0) { free(hex); goto done; }
            free(hex);
            if (sigLen != P->sig_len) goto done;
            err = gcry_sexp_build(&s_data, NULL, "(data(raw)(value%b))", (int)msgLen, msg);
            if (err) goto done;
            err = gcry_sexp_build(&s_sig, NULL, "(sig-val(%s(s%b)))", P->sname, (int)sigLen, sig);
            if (err) goto done;
            if (gcry_pk_verify(s_sig, s_data, s_key)) goto done;
        }
        r = R_ACCEPT;
    }
    else if (strcmp(op, "import_priv") == 0) {
        hex = json_get(line, "priv");
        if (!hex || hex_decode(hex, &priv, &privLen) != 0) { free(hex); goto done; }
        free(hex);
        if (privLen > 0 && priv[0] == 0x30) {
            r = R_UNSUPPORTED;      /* no PKCS#8 / DER import in libgcrypt */
            goto done;
        }
        if (privLen == MLDSA_SEED_LEN) {
            /* The seed enters through genkey's S parameter (seeded expansion);
             * the library checks the seed length itself. */
            err = gcry_sexp_build(&s_parms, NULL, "(genkey(%s(S%b)))", P->sname, (int)privLen, priv);
            if (err) goto done;
            if (gcry_pk_genkey(&s_gen, s_parms)) goto done;
            r = R_ACCEPT;
        }
        else if (privLen == P->sk_len) {
            static const unsigned char dummy[4] = { 'p', 'q', 'b', 's' };
            err = gcry_sexp_build(&s_key, NULL, "(private-key(%s(s%b)))", P->sname, (int)privLen, priv);
            if (err) goto done;
            err = gcry_sexp_build(&s_data, NULL, "(data(raw)(value%b))", (int)sizeof(dummy), dummy);
            if (err) goto done;
            if (gcry_pk_sign(&s_sig, s_data, s_key)) goto done;
            r = R_ACCEPT;
        }
        /* other lengths: nothing imports them -> reject */
    }
    else {
        r = R_UNSUPPORTED;
    }
done:
    gcry_sexp_release(s_key); gcry_sexp_release(s_data); gcry_sexp_release(s_sig);
    gcry_sexp_release(s_parms); gcry_sexp_release(s_gen);
    free(pk); free(priv); free(msg); free(sig);
    return r;
}

static int cmd_probe(const char *alg)
{
    const param_t *P = find_param(alg);
    char *line = NULL;
    size_t cap = 0;
    ssize_t len;

    if (!P) { fprintf(stderr, "unsupported parameter set: %s\n", alg); return 2; }
    if (!param_supported(P)) { fprintf(stderr, "%s unsupported: %s\n", alg, mldsa_reason); return 2; }

    while ((len = getline(&line, &cap, stdin)) > 0) {
        char *id, *op;
        int r;
        while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r')) line[--len] = 0;
        if (len == 0) continue;
        id = json_get(line, "id");
        op = json_get(line, "op");
        if (!op) r = R_REJECT;
        else r = P->kem ? probe_kem(P, op, line) : probe_dsa(P, op, line);
        printf("{\"source\": "); put_json_str(SOURCE);
        printf(", \"alg\": "); put_json_str(P->name);
        printf(", \"id\": "); put_json_str(id ? id : "");
        printf(", \"result\": \"%s\"}\n", rname(r));
        fflush(stdout);
        free(id); free(op);
    }
    free(line);
    return 0;
}

int main(int argc, char **argv)
{
    const char *ver;
    if (argc < 2) { fprintf(stderr, "usage: gen info | gen <ALG> <N> | probe <ALG>\n"); return 2; }
    ver = gcry_check_version("1.12.0");
    if (!ver) { fprintf(stderr, "libgcrypt < 1.12.0 (ML-KEM/ML-DSA need 1.12)\n"); return 1; }
    snprintf(SOURCE, sizeof(SOURCE), "libgcrypt-%s", ver);
    gcry_control(GCRYCTL_DISABLE_SECMEM, 0);
    gcry_control(GCRYCTL_INITIALIZATION_FINISHED, 0);
    if (strcmp(argv[1], "info") == 0) return cmd_info();
    if (strcmp(argv[1], "gen") == 0 && argc == 4) return cmd_gen(argv[2], atol(argv[3]));
    if (strcmp(argv[1], "probe") == 0 && argc == 3) return cmd_probe(argv[2]);
    fprintf(stderr, "usage: gen info | gen <ALG> <N> | probe <ALG>\n");
    return 2;
}
