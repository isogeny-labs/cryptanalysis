# Forced native-source overlay

All outcomes are `[pcc:unverified]`. This overlay is research-only and is never enabled by `Counter::default()`.

## Reconstruct

```sh
ROOT=/home/adamburan/work/wt-prime-field-fixed-m-tensor-20261211/research/prime_field_relation_next_20261211/fixed_m_tensor
git -C /home/adamburan/work/crypto worktree add --detach /tmp/opencode/fixed-m-tensor-crypto 81782b7101bd5e79f97138726c0363d397487310
git -C /tmp/opencode/fixed-m-tensor-crypto apply --recount "$ROOT/native/forced-recursion.patch"
cp "$ROOT/native/forced_native_source_cell.rs" /tmp/opencode/fixed-m-tensor-crypto/src/bin/
```

The patch uses `--recount` because the diagnostic amendment added logging lines to an existing hunk; `git apply --recount --check` passed before application. The patch changes only the forced opt-in path and per-label meter. Source admission remains false.

## Frozen invocations

```sh
# Complete pair (the original attempt was censored; no output is implied).
forced_native_source_cell native-cell.json

# Coordinates-only reference-only follow-up.
forced_native_source_cell --rho-only rho-only.json

# Five fixed diagnostic seeds, all rows retained.
forced_native_source_cell --rho-panel rho-panel.json
```

The forced path uses `u=1,a=2,length=4,radix=2,array=16`, one active packet/mode root and exact direct children. It disables functional shortcuts. It does not execute native-width or validate the source asymptotic algorithm. `native-meter/v1` is an abstract count of weighted `Meter::charge` calls, not bit operations, calibrated GAE or wall time.
