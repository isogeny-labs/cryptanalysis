# Frozen predictions — lane 8

Written before any Lean build, Rust build, test or native measurement in this lane.

## P1 — fixed-m proof boundary

The upstream Lean rebuilds are expected to check the fixed-m decomposition search/counting and relation-algebra declarations with only `propext`, `Classical.choice` and `Quot.sound`. They are **not** expected to prove the complete ECDLP statement without external mathematical inputs. In particular, model-averaged coverage still needs Semaev nondegeneracy/Weil-style variance inputs; group order/factorization and sparse-linear-algebra cost remain named inputs or paper-only steps. Schoof point counting is not expected to be formalized. `[pcc:unverified]`

Falsifier: a built theorem whose exact statement supplies the complete every-curve ECDLP reduction, including coverage, point counting/factorization and priced sparse LA, with no such hypotheses. A successful build alone is not that falsifier; the statement must be inspected.

## P2 — literal recursive admission

The native `tensor-active-call-audit` is expected to confirm `lambda <= usize::BITS = 64`, hence `root_u = lambda / 131072 = 0` for every publicly representable graph. Therefore no unmodified public `Counter::count` call can enter the recursive branch on this host.

Falsifier: a public, unmodified native-source or native-width execution with independently logged `root_u > 0` and `Backend::Recursive` on a real input. Forced private parameters do not falsify P2.

## P3 — actual recursive kernel control

The existing forced packet/mode/nested controls are expected to pass exact equality against direct contraction. This would exercise recursive packet transformation code, but with small alternative parameters and direct leaves; it would not satisfy literal `root_u > 0` admission or complete native-source/native-width cells.

Falsifier: any exact mismatch, precision failure or mode/packing discrepancy. A pass must not be promoted to a runtime or asymptotic claim.

## P4 — native-source/native-width cells

No fallback-only cells will be run. Unless a genuine public `root_u > 0` route is found during source inspection, complete recursive native-source/native-width cells remain **blocked/not executed**. The expected obstruction is implementation representation/admission, not a proved mathematical impossibility and not evidence that the external contraction theorem is false. `[pcc:unverified]`

Falsifier: an existing authorized native override that both preserves the source algorithm and produces a complete, verified `root_u > 0` cell with exact binary custody and matched same-target rho-neg-v2. `[pcc:unverified]`

## P5 — concrete fixed-m engine cost

Source inspection is expected to confirm that the literal fixed-m machine handles 256-bit ordinary inputs through a short-input lookup branch with an enormous fixed-`m` decision tree. This does not contradict the asymptotic theorem, but it prevents quoting the per-query bound as a usable full-setup 256-bit decomposition cost.

Falsifier: an explicit compact constructor and full-setup cost bound for that literal machine at 256 bits, or a different executable decomposer with its own verified accounting. `[pcc:unverified]`
