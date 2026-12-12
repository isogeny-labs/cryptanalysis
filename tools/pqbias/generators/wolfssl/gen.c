/* pqbias generator for wolfSSL / wolfCrypt (ML-KEM, ML-DSA).
 *
 * Subcommands (see ../README.md):
 *   info              one JSON object: {"source", "algs"}
 *   gen <ALG> <N>     N JSON lines {source, alg, pk, priv[, msg, sig]}
 *   probe <ALG>       JSON probe cases on stdin -> one result line each
 *
 * Key material:
 *   ML-KEM  pk   = wc_MlKemKey_EncodePublicKey   (raw ek)
 *           priv = wc_MlKemKey_EncodePrivateKey  (raw expanded dk; this
 *                  release has no PKCS#8 export for ML-KEM)
 *   ML-DSA  pk   = wc_MlDsaKey_ExportPubRaw      (raw pk)
 *           priv = wc_MlDsaKey_PrivateKeyToDer   (PKCS#8 v1 DER: the
 *                  expanded private key as OCTET STRING inside the
 *                  privateKey OCTET STRING, no public key, no seed). This
 *                  is the library's PKCS#8 export of the private key alone,
 *                  so it is the default; wc_MlDsaKey_KeyToDer additionally
 *                  appends the public key as [1] (PKCS#8 v2) and is not used.
 *           sig  = wc_MlDsaKey_SignCtx(ctx=NULL, ctxLen=0, rng) (pure
 *                  ML-DSA, empty context, library RNG -> hedged signing)
 *
 * JSON and hex are hand-written; no dependencies beyond libwolfssl.a.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

#include <wolfssl/options.h>
#include <wolfssl/wolfcrypt/settings.h>
#include <wolfssl/wolfcrypt/random.h>
#include <wolfssl/wolfcrypt/error-crypt.h>
#include <wolfssl/wolfcrypt/wc_mlkem.h>
#include <wolfssl/wolfcrypt/wc_mldsa.h>
#include <wolfssl/version.h>

#ifndef WOLFSSL_VERSION_STR
#define WOLFSSL_VERSION_STR LIBWOLFSSL_VERSION_STRING
#endif

static const char *SOURCE = "wolfssl-" WOLFSSL_VERSION_STR;

/* ---------- parameter sets ---------- */

typedef struct {
    const char *name;
    int kem;          /* 1 = ML-KEM, 0 = ML-DSA */
    int type;         /* WC_ML_KEM_* or WC_ML_DSA_* */
    size_t pk_len;
    size_t sk_len;    /* raw expanded private key */
    size_t ct_len;    /* ML-KEM ciphertext */
    size_t sig_len;   /* ML-DSA signature */
} param_t;

static const param_t PARAMS[] = {
    { "ML-KEM-512",  1, WC_ML_KEM_512,  800, 1632,  768,    0 },
    { "ML-KEM-768",  1, WC_ML_KEM_768, 1184, 2400, 1088,    0 },
    { "ML-KEM-1024", 1, WC_ML_KEM_1024,1568, 3168, 1568,    0 },
    { "ML-DSA-44",   0, WC_ML_DSA_44,  1312, 2560,    0, 2420 },
    { "ML-DSA-65",   0, WC_ML_DSA_65,  1952, 4032,    0, 3309 },
    { "ML-DSA-87",   0, WC_ML_DSA_87,  2592, 4896,    0, 4627 },
};
#define NPARAMS (sizeof(PARAMS) / sizeof(PARAMS[0]))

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

/* Decode hex into a malloc'd buffer. Returns 0 on success, -1 on bad hex. */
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

/* Minimal reader for one flat JSON object with string values:
 * {"id": "k2", "op": "encap", "pk": "..."}. Returns a malloc'd copy of the
 * value for `key`, or NULL. Tolerates whitespace; does not handle nested
 * objects or escapes inside values other than \" and \\. */
static char *json_get(const char *line, const char *key)
{
    size_t klen = strlen(key);
    const char *p = line;
    while ((p = strchr(p, '"')) != NULL) {
        const char *kstart = p + 1;
        const char *kend = strchr(kstart, '"');
        const char *v, *vend;
        char *out;
        size_t vlen;
        if (!kend) return NULL;
        if ((size_t)(kend - kstart) != klen || memcmp(kstart, key, klen) != 0) {
            /* skip this key and its value */
            p = kend + 1;
            while (*p == ' ' || *p == '\t') p++;
            if (*p != ':') continue;        /* was a value, not a key */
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
        {
            size_t i = 0, j = 0;
            for (i = 0; i < vlen; i++) {
                if (v[i] == '\\' && i + 1 < vlen) { i++; }
                out[j++] = v[i];
            }
            out[j] = 0;
        }
        return out;
    }
    return NULL;
}

/* ---------- info ---------- */

static int cmd_info(void)
{
    size_t i;
    printf("{\"source\": ");
    put_json_str(SOURCE);
    printf(", \"algs\": [");
    for (i = 0; i < NPARAMS; i++) {
        if (i) printf(", ");
        put_json_str(PARAMS[i].name);
    }
    printf("]}\n");
    return 0;
}

/* ---------- gen ---------- */

static int gen_kem(const param_t *P, WC_RNG *rng)
{
    MlKemKey key;
    unsigned char pk[WC_ML_KEM_MAX_PUBLIC_KEY_SIZE];
    unsigned char sk[WC_ML_KEM_MAX_PRIVATE_KEY_SIZE];
    int ret;

    ret = wc_MlKemKey_Init(&key, P->type, NULL, INVALID_DEVID);
    if (ret != 0) { fprintf(stderr, "wc_MlKemKey_Init: %d\n", ret); return 1; }
    ret = wc_MlKemKey_MakeKey(&key, rng);
    if (ret != 0) { fprintf(stderr, "wc_MlKemKey_MakeKey: %d\n", ret); wc_MlKemKey_Free(&key); return 1; }
    ret = wc_MlKemKey_EncodePublicKey(&key, pk, (word32)P->pk_len);
    if (ret != 0) { fprintf(stderr, "wc_MlKemKey_EncodePublicKey: %d\n", ret); wc_MlKemKey_Free(&key); return 1; }
    ret = wc_MlKemKey_EncodePrivateKey(&key, sk, (word32)P->sk_len);
    if (ret != 0) { fprintf(stderr, "wc_MlKemKey_EncodePrivateKey: %d\n", ret); wc_MlKemKey_Free(&key); return 1; }
    wc_MlKemKey_Free(&key);

    printf("{\"source\": "); put_json_str(SOURCE);
    printf(", \"alg\": "); put_json_str(P->name);
    printf(", \"pk\": \""); put_hex(pk, P->pk_len);
    printf("\", \"priv\": \""); put_hex(sk, P->sk_len);
    printf("\"}\n");
    return 0;
}

static int gen_dsa(const param_t *P, WC_RNG *rng)
{
    wc_MlDsaKey key;
    unsigned char pk[WC_MLDSA_87_PUB_KEY_SIZE];
    unsigned char der[WC_MLDSA_87_KEY_SIZE + 64];
    unsigned char sig[WC_MLDSA_87_SIG_SIZE];
    unsigned char msg[32];
    word32 pkLen = sizeof(pk), sigLen = sizeof(sig);
    int ret, derLen;

    ret = wc_MlDsaKey_Init(&key, NULL, INVALID_DEVID);
    if (ret != 0) { fprintf(stderr, "wc_MlDsaKey_Init: %d\n", ret); return 1; }
    ret = wc_MlDsaKey_SetParams(&key, (byte)P->type);
    if (ret != 0) { fprintf(stderr, "wc_MlDsaKey_SetParams: %d\n", ret); wc_MlDsaKey_Free(&key); return 1; }
    ret = wc_MlDsaKey_MakeKey(&key, rng);
    if (ret != 0) { fprintf(stderr, "wc_MlDsaKey_MakeKey: %d\n", ret); wc_MlDsaKey_Free(&key); return 1; }
    ret = wc_MlDsaKey_ExportPubRaw(&key, pk, &pkLen);
    if (ret != 0 || pkLen != P->pk_len) { fprintf(stderr, "wc_MlDsaKey_ExportPubRaw: %d len %u\n", ret, (unsigned)pkLen); wc_MlDsaKey_Free(&key); return 1; }
    derLen = wc_MlDsaKey_PrivateKeyToDer(&key, der, (word32)sizeof(der));
    if (derLen <= 0) { fprintf(stderr, "wc_MlDsaKey_PrivateKeyToDer: %d\n", derLen); wc_MlDsaKey_Free(&key); return 1; }
    ret = wc_RNG_GenerateBlock(rng, msg, sizeof(msg));
    if (ret != 0) { fprintf(stderr, "wc_RNG_GenerateBlock: %d\n", ret); wc_MlDsaKey_Free(&key); return 1; }
    /* Default signing: pure ML-DSA, empty context, library RNG (hedged). */
    ret = wc_MlDsaKey_SignCtx(&key, NULL, 0, sig, &sigLen, msg, sizeof(msg), rng);
    if (ret != 0 || sigLen != P->sig_len) { fprintf(stderr, "wc_MlDsaKey_SignCtx: %d len %u\n", ret, (unsigned)sigLen); wc_MlDsaKey_Free(&key); return 1; }
    wc_MlDsaKey_Free(&key);

    printf("{\"source\": "); put_json_str(SOURCE);
    printf(", \"alg\": "); put_json_str(P->name);
    printf(", \"pk\": \""); put_hex(pk, pkLen);
    printf("\", \"priv\": \""); put_hex(der, (size_t)derLen);
    printf("\", \"msg\": \""); put_hex(msg, sizeof(msg));
    printf("\", \"sig\": \""); put_hex(sig, sigLen);
    printf("\"}\n");
    return 0;
}

static int cmd_gen(const char *alg, long n)
{
    const param_t *P = find_param(alg);
    WC_RNG rng;
    long i;
    int rc = 0;
    if (!P) { fprintf(stderr, "unsupported parameter set: %s\n", alg); return 2; }
    if (wc_InitRng(&rng) != 0) { fprintf(stderr, "wc_InitRng failed\n"); return 1; }
    for (i = 0; i < n && rc == 0; i++)
        rc = P->kem ? gen_kem(P, &rng) : gen_dsa(P, &rng);
    wc_FreeRng(&rng);
    return rc;
}

/* ---------- probe ---------- */

enum { R_ACCEPT, R_REJECT, R_UNSUPPORTED };

static const char *rname(int r)
{
    return r == R_ACCEPT ? "accept" : r == R_REJECT ? "reject" : "unsupported";
}

static int probe_kem(const param_t *P, const char *op, const char *line, WC_RNG *rng)
{
    unsigned char *pk = NULL, *priv = NULL;
    size_t pkLen = 0, privLen = 0;
    char *hex;
    int r = R_REJECT;
    MlKemKey key;

    if (strcmp(op, "verify") == 0) return R_UNSUPPORTED;

    if (wc_MlKemKey_Init(&key, P->type, NULL, INVALID_DEVID) != 0) return R_REJECT;

    if (strcmp(op, "import_pub") == 0 || strcmp(op, "encap") == 0) {
        hex = json_get(line, "pk");
        if (!hex || hex_decode(hex, &pk, &pkLen) != 0) { free(hex); goto done; }
        free(hex);
        /* DecodePublicKey assumes the fixed size for the type. */
        if (pkLen != P->pk_len) goto done;
        if (wc_MlKemKey_DecodePublicKey(&key, pk, (word32)pkLen) != 0) goto done;
        if (strcmp(op, "encap") == 0) {
            unsigned char ct[WC_ML_KEM_MAX_CIPHER_TEXT_SIZE];
            unsigned char ss[WC_ML_KEM_SS_SZ];
            if (wc_MlKemKey_Encapsulate(&key, ct, ss, rng) != 0) goto done;
        }
        r = R_ACCEPT;
    }
    else if (strcmp(op, "import_priv") == 0) {
        hex = json_get(line, "priv");
        if (!hex || hex_decode(hex, &priv, &privLen) != 0) { free(hex); goto done; }
        free(hex);
        if (privLen > 0 && priv[0] == 0x30) {
            /* DER SEQUENCE: this release has no PKCS#8 import for ML-KEM. */
            r = R_UNSUPPORTED;
            goto done;
        }
        /* Raw import only accepts the expanded dk; DecodePrivateKey assumes
         * the fixed size, so a wrong length is rejected here. */
        if (privLen != P->sk_len) goto done;
        if (wc_MlKemKey_DecodePrivateKey(&key, priv, (word32)privLen) != 0) goto done;
        r = R_ACCEPT;
    }
    else {
        r = R_UNSUPPORTED;
    }
done:
    wc_MlKemKey_Free(&key);
    free(pk);
    free(priv);
    return r;
}

static int probe_dsa(const param_t *P, const char *op, const char *line)
{
    unsigned char *pk = NULL, *priv = NULL, *msg = NULL, *sig = NULL;
    size_t pkLen = 0, privLen = 0, msgLen = 0, sigLen = 0;
    char *hex;
    int r = R_REJECT;
    wc_MlDsaKey key;

    if (strcmp(op, "encap") == 0) return R_UNSUPPORTED;

    if (wc_MlDsaKey_Init(&key, NULL, INVALID_DEVID) != 0) return R_REJECT;
    if (wc_MlDsaKey_SetParams(&key, (byte)P->type) != 0) { wc_MlDsaKey_Free(&key); return R_REJECT; }

    if (strcmp(op, "import_pub") == 0 || strcmp(op, "verify") == 0) {
        hex = json_get(line, "pk");
        if (!hex || hex_decode(hex, &pk, &pkLen) != 0) { free(hex); goto done; }
        free(hex);
        /* ImportPubRaw checks the length itself; pre-check anyway. */
        if (pkLen != P->pk_len) goto done;
        if (wc_MlDsaKey_ImportPubRaw(&key, pk, (word32)pkLen) != 0) goto done;
        if (strcmp(op, "verify") == 0) {
            int res = 0;
            hex = json_get(line, "msg");
            if (!hex || hex_decode(hex, &msg, &msgLen) != 0) { free(hex); goto done; }
            free(hex);
            hex = json_get(line, "sig");
            if (!hex || hex_decode(hex, &sig, &sigLen) != 0) { free(hex); goto done; }
            free(hex);
            if (sigLen != P->sig_len) goto done;
            if (wc_MlDsaKey_VerifyCtx(&key, sig, (word32)sigLen, NULL, 0,
                                      msg, (word32)msgLen, &res) != 0) goto done;
            if (res != 1) goto done;
        }
        r = R_ACCEPT;
    }
    else if (strcmp(op, "import_priv") == 0) {
        hex = json_get(line, "priv");
        if (!hex || hex_decode(hex, &priv, &privLen) != 0) { free(hex); goto done; }
        free(hex);
        if (privLen > 0 && priv[0] == 0x30) {
            /* PKCS#8 DER -> wc_MlDsaKey_PrivateKeyDecode (bounded by inSz). */
            word32 idx = 0;
            if (wc_MlDsaKey_PrivateKeyDecode(&key, priv, (word32)privLen, &idx) != 0) goto done;
            r = R_ACCEPT;
        }
        else if (privLen == P->sk_len) {
            /* Raw expanded private key -> ImportPrivRaw (checks eta ranges). */
            if (wc_MlDsaKey_ImportPrivRaw(&key, priv, (word32)privLen) != 0) goto done;
            r = R_ACCEPT;
        }
        else if (privLen == MLDSA_SEED_SZ) {
            /* Raw 32-byte seed: the only seed entry point is key expansion. */
            if (wc_MlDsaKey_MakeKeyFromSeed(&key, priv) != 0) goto done;
            r = R_ACCEPT;
        }
        /* any other length: reject (no import accepts it) */
    }
    else {
        r = R_UNSUPPORTED;
    }
done:
    wc_MlDsaKey_Free(&key);
    free(pk); free(priv); free(msg); free(sig);
    return r;
}

static int cmd_probe(const char *alg)
{
    const param_t *P = find_param(alg);
    WC_RNG rng;
    char *line = NULL;
    size_t cap = 0;
    ssize_t len;

    if (!P) { fprintf(stderr, "unsupported parameter set: %s\n", alg); return 2; }
    if (wc_InitRng(&rng) != 0) { fprintf(stderr, "wc_InitRng failed\n"); return 1; }

    while ((len = getline(&line, &cap, stdin)) > 0) {
        char *id, *op;
        int r;
        while (len > 0 && (line[len - 1] == '\n' || line[len - 1] == '\r')) line[--len] = 0;
        if (len == 0) continue;
        id = json_get(line, "id");
        op = json_get(line, "op");
        if (!op) r = R_REJECT;
        else r = P->kem ? probe_kem(P, op, line, &rng) : probe_dsa(P, op, line);
        printf("{\"source\": "); put_json_str(SOURCE);
        printf(", \"alg\": "); put_json_str(P->name);
        printf(", \"id\": "); put_json_str(id ? id : "");
        printf(", \"result\": \"%s\"}\n", rname(r));
        fflush(stdout);
        free(id); free(op);
    }
    free(line);
    wc_FreeRng(&rng);
    return 0;
}

int main(int argc, char **argv)
{
    int rc;
    if (argc < 2) { fprintf(stderr, "usage: gen info | gen <ALG> <N> | probe <ALG>\n"); return 2; }
    if (wolfCrypt_Init() != 0) { fprintf(stderr, "wolfCrypt_Init failed\n"); return 1; }
    if (strcmp(argv[1], "info") == 0) rc = cmd_info();
    else if (strcmp(argv[1], "gen") == 0 && argc == 4) rc = cmd_gen(argv[2], atol(argv[3]));
    else if (strcmp(argv[1], "probe") == 0 && argc == 3) rc = cmd_probe(argv[2]);
    else { fprintf(stderr, "usage: gen info | gen <ALG> <N> | probe <ALG>\n"); rc = 2; }
    wolfCrypt_Cleanup();
    return rc;
}
