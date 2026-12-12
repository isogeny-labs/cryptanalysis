#!/bin/sh
# pqbias generator driver for wolfSSL / wolfCrypt (see ../README.md).
#
# First use: downloads the pinned wolfSSL release tarball from the official
# GitHub releases, verifies its SHA-256, builds libwolfssl.a with ML-KEM and
# ML-DSA enabled into build/, then compiles gen.c against it. Nothing is
# installed outside this directory.
set -eu

WOLFSSL_VERSION="5.9.4"
WOLFSSL_TAG="v${WOLFSSL_VERSION}-stable"
WOLFSSL_URL="https://github.com/wolfSSL/wolfssl/archive/refs/tags/${WOLFSSL_TAG}.tar.gz"
# SHA-256 of the GitHub source tarball for v5.9.4-stable (2026-09-27 release).
WOLFSSL_SHA256="7256bfc89b183a75183806c7debfa203443873b0b4a562e1b80d68e01b45ac57"

HERE=$(cd "$(dirname "$0")" && pwd)
BUILD="$HERE/build"
SRC="$BUILD/wolfssl-${WOLFSSL_VERSION}-stable"
PREFIX="$BUILD/prefix"
BIN="$BUILD/gen"
TARBALL="$BUILD/wolfssl-${WOLFSSL_TAG}.tar.gz"
STAMP="$BUILD/.built-${WOLFSSL_VERSION}"

fail() { echo "wolfssl: $*" >&2; exit 1; }

need() {
    command -v "$1" >/dev/null 2>&1 || fail "missing tool: $1"
}

sha256_of() {
    if command -v shasum >/dev/null 2>&1; then
        shasum -a 256 "$1" | cut -d' ' -f1
    elif command -v sha256sum >/dev/null 2>&1; then
        sha256sum "$1" | cut -d' ' -f1
    else
        fail "no sha256 tool (shasum or sha256sum)"
    fi
}

fetch() {
    need curl
    mkdir -p "$BUILD"
    if [ ! -f "$TARBALL" ]; then
        curl -fsSL --retry 3 -o "$TARBALL.part" "$WOLFSSL_URL" \
            || fail "download of $WOLFSSL_URL failed"
        mv "$TARBALL.part" "$TARBALL"
    fi
    got=$(sha256_of "$TARBALL")
    if [ "$got" != "$WOLFSSL_SHA256" ]; then
        rm -f "$TARBALL"
        fail "SHA-256 mismatch for $WOLFSSL_TAG tarball: got $got, want $WOLFSSL_SHA256"
    fi
}

build_lib() {
    need cmake
    need tar
    if [ ! -f "$PREFIX/lib/libwolfssl.a" ]; then
        rm -rf "$SRC" "$BUILD/cmake" "$PREFIX"
        tar -xzf "$TARBALL" -C "$BUILD" || fail "tarball extraction failed"
        [ -d "$SRC" ] || fail "unexpected tarball layout (no $SRC)"
        # Static wolfCrypt with FIPS 203 ML-KEM and FIPS 204 ML-DSA.
        # WOLFSSL_KEYGEN enables key generation + DER key export (asn.c);
        # ASN.1 is on by default, which gives wc_MlDsaKey_PrivateKeyToDer /
        # wc_MlDsaKey_PrivateKeyDecode.
        cmake -S "$SRC" -B "$BUILD/cmake" \
            -DCMAKE_BUILD_TYPE=Release \
            -DBUILD_SHARED_LIBS=OFF \
            -DWOLFSSL_MLKEM=yes \
            -DWOLFSSL_MLDSA=yes \
            -DWOLFSSL_KEYGEN=yes \
            -DWOLFSSL_ASN=yes \
            -DWOLFSSL_EXAMPLES=no \
            -DWOLFSSL_CRYPT_TESTS=no \
            -DCMAKE_INSTALL_PREFIX="$PREFIX" \
            >"$BUILD/configure.log" 2>&1 \
            || fail "cmake configure failed (see $BUILD/configure.log)"
        cmake --build "$BUILD/cmake" -j"$(sysctl -n hw.ncpu 2>/dev/null || nproc 2>/dev/null || echo 4)" \
            >"$BUILD/build.log" 2>&1 \
            || fail "wolfssl build failed (see $BUILD/build.log)"
        cmake --install "$BUILD/cmake" >"$BUILD/install.log" 2>&1 \
            || fail "wolfssl install into prefix failed (see $BUILD/install.log)"
    fi
}

build_gen() {
    CC=${CC:-clang}
    command -v "$CC" >/dev/null 2>&1 || fail "missing C compiler: $CC"
    # libwolfssl.a references Apple CoreFoundation/Security symbols on macOS
    # (system CA loading); link the frameworks there.
    EXTRA=""
    if [ "$(uname -s)" = "Darwin" ]; then
        EXTRA="-framework CoreFoundation -framework Security"
    fi
    if [ ! -x "$BIN" ] || [ "$HERE/gen.c" -nt "$BIN" ] || [ ! -f "$STAMP" ]; then
        # shellcheck disable=SC2086
        "$CC" -std=c99 -O2 -Wall -Wextra \
            -DWOLFSSL_VERSION_STR="\"$WOLFSSL_VERSION\"" \
            -I"$PREFIX/include" \
            -o "$BIN" "$HERE/gen.c" "$PREFIX/lib/libwolfssl.a" -lm $EXTRA \
            >"$BUILD/gen.log" 2>&1 \
            || fail "compiling gen.c failed (see $BUILD/gen.log)"
        : >"$STAMP"
    fi
}

ensure() {
    if [ -x "$BIN" ] && [ -f "$STAMP" ] && [ ! "$HERE/gen.c" -nt "$BIN" ]; then
        return
    fi
    fetch
    build_lib
    build_gen
}

[ $# -ge 1 ] || fail "usage: run.sh info | gen <ALG> <N> | probe <ALG>"
ensure
exec "$BIN" "$@"
