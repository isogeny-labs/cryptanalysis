#!/bin/sh
# pqbias generator driver for libgcrypt (see ../README.md).
#
# Uses an installed libgcrypt (>= 1.12, which has ML-KEM via gcry_kem_* and
# ML-DSA via the S-expression public-key API). Looks for the Homebrew keg
# first, then libgcrypt-config on PATH. Compiles gen.c into build/ on first
# use; nothing is installed system-wide.
set -eu

HERE=$(cd "$(dirname "$0")" && pwd)
BUILD="$HERE/build"
BIN="$BUILD/gen"

fail() { echo "libgcrypt: $*" >&2; exit 1; }

find_cfg() {
    for c in "${LIBGCRYPT_CONFIG:-}" \
             /opt/homebrew/opt/libgcrypt/bin/libgcrypt-config \
             /usr/local/opt/libgcrypt/bin/libgcrypt-config \
             "$(command -v libgcrypt-config 2>/dev/null || true)"; do
        if [ -n "$c" ] && [ -x "$c" ]; then echo "$c"; return 0; fi
    done
    return 1
}

build_gen() {
    CC=${CC:-clang}
    command -v "$CC" >/dev/null 2>&1 || fail "missing C compiler: $CC"
    CFG=$(find_cfg) || fail "libgcrypt-config not found (install libgcrypt >= 1.12)"
    VER=$("$CFG" --version)
    case "$VER" in
        1.1[2-9].*|1.[2-9]*|[2-9].*) ;;
        *) fail "libgcrypt $VER is too old (need >= 1.12 for ML-KEM/ML-DSA)" ;;
    esac
    CFLAGS_GC=$("$CFG" --cflags)
    LIBS_GC=$("$CFG" --libs)
    # gpg-error header lives in its own keg under Homebrew.
    GPGERR_INC=""
    for d in /opt/homebrew/opt/libgpg-error/include /usr/local/opt/libgpg-error/include; do
        [ -f "$d/gpg-error.h" ] && GPGERR_INC="-I$d"
    done
    mkdir -p "$BUILD"
    # shellcheck disable=SC2086
    "$CC" -std=c99 -O2 -Wall -Wextra \
        -DLIBGCRYPT_VERSION_STR="\"$VER\"" \
        $CFLAGS_GC $GPGERR_INC \
        -o "$BIN" "$HERE/gen.c" $LIBS_GC \
        >"$BUILD/gen.log" 2>&1 \
        || fail "compiling gen.c failed (see $BUILD/gen.log)"
}

[ $# -ge 1 ] || fail "usage: run.sh info | gen <ALG> <N> | probe <ALG>"
if [ ! -x "$BIN" ] || [ "$HERE/gen.c" -nt "$BIN" ] || [ "$0" -nt "$BIN" ]; then
    build_gen
fi
exec "$BIN" "$@"
