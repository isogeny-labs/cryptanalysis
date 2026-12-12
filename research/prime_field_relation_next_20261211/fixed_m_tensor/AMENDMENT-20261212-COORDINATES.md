# Pre-follow-up-outcome amendment — coordinates-only rho adapter

The first diagnostic build was terminated before the rho-only scientific run. Source review found that its internal `NativeGroup` used subgroup indices; although the walk treated them opaquely, the target index happened to equal the evaluator scalar and did not provide a clean coordinates-only interface.

The runner repair replaces that representation with a `Copy` enum containing only `Infinity` or affine `(x,y)` coordinates. Native group operations convert those coordinates to the native `Point` type on every call. The rho invocation now receives explicit generator `(0,1)` and target `(3,3)`; the evaluator scalar is used only in the final assertion. Fixture subgroup enumeration is removed. No algorithm, forced parameter, seed, limit, cost weight or acceptance criterion changes.

The interrupted build's log/exit are retained. `FREEZE-COORDINATES.sha256` pins the repaired runner before any rho-only or forced diagnostic outcome. This amendment does not claim that the original censored native run had a scalar leak in its native `Point` interface; that arm already used coordinates. It repairs the separate rho adapter's representation.
