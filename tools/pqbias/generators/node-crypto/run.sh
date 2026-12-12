#!/bin/sh
# pqbias generator: Node's built-in node:crypto (OpenSSL backend). No dependencies.
set -e
DIR="$(cd "$(dirname "$0")" && pwd)"
NODE="${NODE:-$(command -v node || true)}"
if [ -z "$NODE" ]; then
  echo "node not found on PATH" >&2
  exit 1
fi
exec "$NODE" "$DIR/driver.mjs" "$@"
