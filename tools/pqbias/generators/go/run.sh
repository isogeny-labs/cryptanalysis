#!/bin/sh
set -eu
cd "$(dirname "$0")"
command -v go >/dev/null || { echo "go toolchain not found" >&2; exit 1; }
[ -x build/gen ] && [ build/gen -nt main.go ] || go build -o build/gen . >&2
exec build/gen "$@"
