#!/bin/sh
# pqbias generator: @noble/post-quantum (pure JavaScript). Installs the pinned
# package from package-lock.json into node_modules on first use.
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
NODE="${NODE:-$(command -v node || true)}"
NPM="${NPM:-$(command -v npm || true)}"
if [ -z "$NODE" ]; then
  echo "node not found on PATH" >&2
  exit 1
fi
if [ ! -d "$DIR/node_modules/@noble/post-quantum" ]; then
  if [ -z "$NPM" ]; then
    echo "npm not found on PATH; cannot install @noble/post-quantum" >&2
    exit 1
  fi
  (cd "$DIR" && "$NPM" ci --ignore-scripts --no-audit --no-fund --silent >/dev/null 2>&1) || {
    echo "npm ci failed for @noble/post-quantum" >&2
    exit 1
  }
fi
exec "$NODE" "$DIR/driver.mjs" "$@"
