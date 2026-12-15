#!/usr/bin/env bash
# Thin orchestration only: run one experiment group of the frozen protocol under its benchmark record.
# usage: run_group.sh <p1-rho|rho|staircase|holdout|bilinear> <cpu> <benchrec.py> <record.json>
set -euo pipefail
group="$1"; cpu="$2"; benchrec="$3"; rec="$4"
here="$(cd "$(dirname "$0")" && pwd)"; repo="$(git -C "$here" rev-parse --show-toplevel)"
bin="$here/native/qrs-tower/target/release/qrs-tower"; data="$here/data"
mkdir -p "$data"
run() { python3 "$benchrec" --root "$repo" run "$rec" -- sh -c "$*"; }
case "$group" in
  p1-rho)
    run "taskset -c $cpu $bin bijection --out $data > $data/bijection.log 2>&1"
    run "taskset -c $cpu $bin p256-probe --out $data > $data/p256-probe.log 2>&1" ;;
  rho)       run "taskset -c $cpu $bin rho --out $data > $data/rho.log 2>&1" ;;
  staircase) run "taskset -c $cpu $bin staircase --out $data --budget 14400 > $data/staircase.log 2>&1" ;;
  holdout)   run "taskset -c $cpu $bin holdout --out $data --budget 14400 > $data/holdout.log 2>&1" ;;
  bilinear)  run "taskset -c $cpu $bin bilinear --out $data --budget 7200 > $data/bilinear.log 2>&1" ;;
  *) echo "unknown group $group" >&2; exit 2 ;;
esac
