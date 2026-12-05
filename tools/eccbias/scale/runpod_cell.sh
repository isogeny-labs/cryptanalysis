#!/usr/bin/env bash
# Runpod CPU-pod cell runner: bootstraps a stock distro image, installs eccbias from a pinned commit of
# the public cryptanalysis repository, runs the cells of one plan, then serves /out over HTTP so the
# controller can fetch results.tar.gz from the pod's proxy URL. Everything it needs is in arguments and
# environment variables; it carries no secrets.
#
#   runpod_cell.sh <commit> <plan json string or path>
#
# Plan: {"n": 100000, "python": "3.12", "pip": ["ecdsa==0.19.2"], "apt": ["openssl","gnupg","golang-go"],
#        "cells": [{"g": "openssl-genpkey", "c": ["P-256","secp256k1"], "tags": ["run1","run2"]}, ...],
#        "synthetic": true}
set -uo pipefail
COMMIT=${1:?commit}
PLAN=${2:?plan}
OUT=/out; mkdir -p $OUT; LOG=$OUT/cell.log
exec > >(tee -a "$LOG") 2>&1
echo "start $(date -u +%FT%TZ) host=$(hostname) nproc=$(nproc) commit=$COMMIT"
cat /etc/os-release | head -3

# --- package manager (EOL releases need archive mirrors) -------------------------------------
. /etc/os-release
# Debian 8 has no VERSION_CODENAME; take it from VERSION="8 (jessie)"
[ -z "${VERSION_CODENAME:-}" ] && VERSION_CODENAME=$(echo "${VERSION:-}" | sed -n 's/.*(\([a-z]*\)).*/\1/p')
if [ -f /etc/debian_version ]; then
  # EOL Debian releases live on archive.debian.org (the launcher pre-step applies the same rule)
  case "${VERSION_CODENAME:-}" in
    jessie|stretch|buster|bullseye)
      cn=${VERSION_CODENAME}; sec="$cn/updates"; [ "$cn" = bullseye ] && sec="bullseye-security"
      printf 'deb http://archive.debian.org/debian %s main\ndeb http://archive.debian.org/debian-security %s main\n' "$cn" "$sec" > /etc/apt/sources.list
      rm -f /etc/apt/sources.list.d/*
      # the archive's Release signatures are expired for the oldest releases: accept them (public, pinned images)
      printf 'Acquire::Check-Valid-Until "false";\nAcquire::AllowInsecureRepositories "true";\nAcquire::AllowDowngradeToInsecureRepositories "true";\nAPT::Get::AllowUnauthenticated "true";\n' > /etc/apt/apt.conf.d/99archive;;
    xenial|bionic)  sed -i 's/archive.ubuntu.com/old-releases.ubuntu.com/;s/security.ubuntu.com/old-releases.ubuntu.com/' /etc/apt/sources.list;;
  esac
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -qq
  FORCE=""; [ "${VERSION_CODENAME:-}" = jessie ] && FORCE="--force-yes"
  apt-get install -y -qq $FORCE --no-install-recommends ca-certificates curl git openssl gnupg golang-go build-essential libffi-dev pkg-config xz-utils >/dev/null || \
  apt-get install -y -qq $FORCE --no-install-recommends ca-certificates curl git openssl gnupg golang-go build-essential libffi-dev >/dev/null || \
  apt-get install -y -qq $FORCE --no-install-recommends ca-certificates curl openssl gnupg >/dev/null
elif [ -f /etc/alpine-release ]; then
  apk add --no-cache bash ca-certificates curl git openssl gnupg go build-base libffi-dev python3 >/dev/null
fi
# the Python version comes from the environment (the launcher copies it from the plan): minimal images
# have no python3 to parse the plan with before uv is installed
PY=${ECCBIAS_PYTHON:-3.12}

# --- plan extras: packages and a setup command (JDK, Bouncy Castle, library headers, entropy daemon) ---
APT_EXTRA=${ECCBIAS_APT_EXTRA:-}
if [ -n "$APT_EXTRA" ]; then
  if [ -f /etc/debian_version ]; then apt-get install -y -qq --no-install-recommends $APT_EXTRA >/dev/null || echo "apt extra failed: $APT_EXTRA"
  elif [ -f /etc/alpine-release ]; then apk add --no-cache $APT_EXTRA >/dev/null || echo "apk extra failed: $APT_EXTRA"; fi
fi
if [ -n "${ECCBIAS_PRE:-}" ]; then echo "pre: $ECCBIAS_PRE"; sh -c "$ECCBIAS_PRE" || echo "pre command failed"; fi

# --- python via uv (independent of the distro's python) ---------------------------------------
curl -LsSf https://astral.sh/uv/install.sh -o /tmp/uv-install.sh && sh /tmp/uv-install.sh >/dev/null 2>&1
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
uv venv --python "$PY" /venv >/dev/null 2>&1 || { echo "uv python $PY failed"; uv venv /venv; }
export PATH="/venv/bin:$PATH"

# --- eccbias from the pinned commit (sparse, blobless clone of the public repository) ----------
if git clone --filter=blob:none --no-checkout --quiet https://github.com/isogeny-labs/cryptanalysis /src 2>/dev/null \
   && git -C /src sparse-checkout set tools/eccbias && git -C /src checkout --quiet "$COMMIT"; then
  :
else
  # old git (Debian 8-10) has no partial clone, and the repository tip is 5 GB: download only the
  # tools/eccbias subtree (about 50 files, 3 MB) through the GitHub trees API plus raw file URLs
  # the file list comes from the launcher (ECCBIAS_FILES, from `git ls-tree` at the commit): the GitHub API
  # is rate-limited per IP and answers 403 from shared cloud egress, raw.githubusercontent.com is not
  rm -rf /src; mkdir -p /src/tools/eccbias
  printf '%s\n' ${ECCBIAS_FILES:?file list from the launcher} > /tmp/files.txt
  while read -r f; do mkdir -p "/src/tools/eccbias/$(dirname "$f")"; echo "$f"; done < /tmp/files.txt | \
    xargs -P 8 -I{} sh -c 'curl -fsSL "https://raw.githubusercontent.com/isogeny-labs/cryptanalysis/'"$COMMIT"'/tools/eccbias/{}" -o "/src/tools/eccbias/{}"'
  echo "subtree download: $(wc -l < /tmp/files.txt) files"
fi
PIPS=$(python3 - <<'PYEOF' "$PLAN"
import json,sys,os
p=sys.argv[1]; d=json.load(open(p)) if os.path.exists(p) else json.loads(p)
print(" ".join(d.get("pip", [])))
PYEOF
)
# core first (cryptography, numpy, scipy, matplotlib), then the plan's pinned library versions one by one
# (an old pin that fails to build must not take the others down), then whatever harness extras remain
uv pip install --quiet "/src/tools/eccbias"
for pin in $PIPS; do uv pip install --quiet "$pin" || echo "pin failed: $pin"; done
[ -z "$PIPS" ] && { uv pip install --quiet "/src/tools/eccbias[harness]" || true; }
python -c "import eccbias, sys; print('eccbias', eccbias.__version__, 'python', sys.version.split()[0])"
openssl version; gpg --version | head -1; go version 2>/dev/null || true
python - <<'PYEOF' "$PLAN" > $OUT/plan.json
import json,sys,os
p=sys.argv[1]; d=json.load(open(p)) if os.path.exists(p) else json.loads(p); print(json.dumps(d, indent=1))
PYEOF

# --- optional BoringSSL source build (no distro package): a pinned release tag, libcrypto only --------
BSSL_TAG=$(python -c "import json;print(json.load(open('$OUT/plan.json')).get('boringssl_source',''))")
if [ -n "$BSSL_TAG" ]; then
  echo "building BoringSSL $BSSL_TAG"
  apt-get install -y -qq --no-install-recommends cmake ninja-build g++ git >/dev/null || echo "BoringSSL build deps failed"
  (cd /tmp && git clone -q --depth 1 --branch "$BSSL_TAG" https://github.com/google/boringssl bssl && cd bssl \
    && echo "BoringSSL commit $(git rev-parse HEAD)" \
    && cmake -GNinja -B build -DCMAKE_BUILD_TYPE=Release -DBUILD_TESTING=OFF >/dev/null 2>&1 \
    && ninja -C build crypto >/dev/null 2>&1 \
    && mkdir -p /opt/boringssl/lib && cp -r include /opt/boringssl/ && cp build/libcrypto.a /opt/boringssl/lib/ \
    && echo "$BSSL_TAG" > /opt/boringssl/TAG) && echo "built /opt/boringssl ($BSSL_TAG)" || echo "BoringSSL source build FAILED"
  export ECCBIAS_BORINGSSL=/opt/boringssl
fi

# --- optional PuTTY source build: the release tarball (sha256 pinned in the plan), testcrypt only -----
PUTTY_VER=$(python -c "import json;print(json.load(open('$OUT/plan.json')).get('putty_source',''))")
if [ -n "$PUTTY_VER" ]; then
  PUTTY_SHA=$(python -c "import json;print(json.load(open('$OUT/plan.json')).get('putty_sha256',''))")
  echo "building PuTTY $PUTTY_VER testcrypt"
  apt-get install -y -qq --no-install-recommends cmake g++ >/dev/null || echo "PuTTY build deps failed"
  (cd /tmp && curl -fsSL "https://the.earth.li/~sgtatham/putty/$PUTTY_VER/putty-$PUTTY_VER.tar.gz" -o putty.tgz \
    && echo "$PUTTY_SHA  putty.tgz" | sha256sum -c - \
    && mkdir -p putty-src && tar xzf putty.tgz -C putty-src --strip-components=1 \
    && cmake -S putty-src -B putty-build -DCMAKE_BUILD_TYPE=Release >/dev/null 2>&1 \
    && cmake --build putty-build --target testcrypt -j"$(nproc)" >/dev/null 2>&1 \
    && mkdir -p /opt/putty/src/test && cp putty-build/testcrypt /opt/putty/ \
    && cp putty-src/test/testcrypt.py putty-src/test/testcrypt-func.h /opt/putty/src/test/ \
    && echo "$PUTTY_VER" > /opt/putty/VERSION) && echo "built /opt/putty ($PUTTY_VER)" || echo "PuTTY source build FAILED"
  export ECCBIAS_PUTTY=/opt/putty
fi

# --- optional OpenSSL source build (versions no distro image carries, e.g. 1.0.2u) ---------------
OSSL_SRC=$(python -c "import json;print(json.load(open('$OUT/plan.json')).get('openssl_source',''))")
if [ -n "$OSSL_SRC" ]; then
  major=$(echo "$OSSL_SRC" | cut -d. -f1-3 | sed 's/[a-z]$//')
  url="https://www.openssl.org/source/old/$major/openssl-$OSSL_SRC.tar.gz"
  [ "${OSSL_SRC%%.*}" -ge 3 ] 2>/dev/null && url="https://github.com/openssl/openssl/releases/download/openssl-$OSSL_SRC/openssl-$OSSL_SRC.tar.gz"
  echo "building OpenSSL $OSSL_SRC from $url"
  (cd /tmp && curl -fsSL "$url" -o ossl.tgz && sha256sum ossl.tgz && tar xzf ossl.tgz && cd "openssl-$OSSL_SRC" \
    && ./config --prefix=/opt/openssl-$OSSL_SRC --openssldir=/opt/openssl-$OSSL_SRC/ssl shared >/dev/null 2>&1 \
    && make -j"$(nproc)" >/dev/null 2>&1 && make install_sw >/dev/null 2>&1) && echo "built /opt/openssl-$OSSL_SRC" || echo "OpenSSL source build FAILED"
  export LD_LIBRARY_PATH=/opt/openssl-$OSSL_SRC/lib
  /opt/openssl-$OSSL_SRC/bin/openssl version
fi

# --- cells -------------------------------------------------------------------------------------
JOBS=$(nproc)
N=$(python -c "import json;print(json.load(open('$OUT/plan.json')).get('n',100000))")
COMMON=(--dist-only --jobs "$JOBS" --shard-size 5000 --sample 5000 --verify-every 20)
DEBUG=$(python -c "import json;print('1' if json.load(open('$OUT/plan.json')).get('debug') else '')")
CELL_TIMEOUT=$(python -c "import json;print(json.load(open('$OUT/plan.json')).get('cell_timeout', ${ECCBIAS_CELL_TIMEOUT:-5400}))")
python - <<'PYEOF' "$OUT/plan.json" | while read -r g c tag ngen opts; do
import json,sys
d=json.load(open(sys.argv[1])); n=d.get('n',100000)
for cell in d['cells']:
    for c in cell['c']:
        for tag in cell.get('tags',['run1','run2']):
            opts=' '.join('-O{}={}'.format(k, v) for k, v in cell.get('opts', {}).items())
            print(cell['g'], c, tag, cell.get('n', n // 10 if cell['g']=='gpg' else n), opts)
PYEOF
  echo "== $g $c $tag n=$ngen $opts $(date -u +%T)"
  extra=()
  [ "$g" = gpg ] && extra=(--shard-size 500 --sample 1000)
  # $opts is intentionally unquoted: zero or more -Okey=value words
  # a hung cell (e.g. gpg 2.1 blocking on /dev/random for key generation) must not hold back the plan's results
  if [ -n "$DEBUG" ]; then
    # debug plans: full output, every process of the cell dumps its Python stack on SIGABRT at the timeout,
    # and the process table shows what was left running
    PYTHONFAULTHANDLER=1 timeout -s ABRT "$CELL_TIMEOUT" eccbias gen -g "$g" -c "$c" -n "$ngen" -o "$OUT/ds" --tag "$tag" "${COMMON[@]}" ${extra[@]+"${extra[@]}"} $opts 2>&1
    echo "cell exit status $? after $(date -u +%T)"
    ps -eo pid,ppid,stat,etime,args 2>/dev/null | grep -v ' ps -eo' | head -60
  else
    timeout "$CELL_TIMEOUT" eccbias gen -g "$g" -c "$c" -n "$ngen" -o "$OUT/ds" --tag "$tag" "${COMMON[@]}" ${extra[@]+"${extra[@]}"} $opts 2>&1 | tail -1
    [ "${PIPESTATUS[0]}" = 124 ] && echo "cell timed out after $CELL_TIMEOUT s: $g $c $tag"
  fi
done
if python -c "import json,sys;sys.exit(0 if json.load(open('$OUT/plan.json')).get('synthetic') else 1)"; then
  for v in uniform+k_uniform:1 uniform+k_uniform:2 modred64+k_uniform:1 topbit+k_uniform:1 clamp+k_uniform:1 short+k_uniform:1 uniform+k_top8zero:1 uniform+k_rfc6979:1; do
    echo "== synthetic ${v%:*} seed${v#*:} $(date -u +%T)"
    eccbias gen -g synthetic -c P-256 -n "$N" -o "$OUT/ds" -O variant="${v%:*}" -O seed="${v#*:}" --tag "seed${v#*:}" "${COMMON[@]}" 2>&1 | tail -1
  done
fi
echo "end $(date -u +%FT%TZ)"
# --- results: strip shards (they are the per-shard copies of the merged distributions) --------
find $OUT/ds -type d -name shards -prune -exec rm -rf {} +
( cd $OUT && tar czf results.tar.gz ds plan.json cell.log && sha256sum results.tar.gz > results.sha256 && echo done > DONE )
echo "serving $OUT on :8000"
cd $OUT && exec python -m http.server 8000
