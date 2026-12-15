# Walk-free algebra controls

This dependency-free Rust crate provides checked integer polynomial evaluation, modular Hasse tables, signed and packed CRT reconstruction, exhaustive signed-shell statistics in abstract cyclic groups, and product circuits over modular coefficient rings.

```rust
use walk_free_algebra::polynomial::{MixedRadix, Polynomial, TaylorTable};

let polynomial = Polynomial::new(1, vec![(vec![0], -3), (vec![2], 2)])?;
let horner = polynomial.compile_horner();
let table = TaylorTable::new_factored(&polynomial, &[8], &[2, 3, 5], 10, 128)?;
assert_eq!(horner.evaluate(&[-4])?, 29);
assert_eq!(table.evaluate(&[-4])?, 29);

let layout = MixedRadix::new(&[(0, 40), (0, 0)])?;
assert_eq!(layout.unpack(layout.pack(&[29, 0])?)?, vec![29, 0]);
# Ok::<(), walk_free_algebra::Error>(())
```

For an optional precomputation choice, `Polynomial::suggest_method(&radii, query_count)` returns `EvaluationMethod::Horner` or `EvaluationMethod::Taylor` before building a plan. The [held-out study](../../experiments/walk-free-algebra/selector/REPORT.md) documents the small-coefficient workload and failure cases. The caller still enforces budgets and handles arithmetic errors.

The [matched spacing study](../../experiments/walk-free-algebra/gaps/REPORT.md) compares `suggest_long_batch_method` with `LongBatchPolicy::CheckGaps` or `LongBatchPolicy::LowerThreshold` against the original selector. Both policies are opt-in.

The table accepts integer points in the declared box. Its construction checks the number of residue-class centers against the supplied budget. The exact evaluator and crate return an error when a required intermediate exceeds the checked integer range.

The scalar Taylor constructor accepts sparse layouts without a dense coefficient tensor. Product circuits can compile a reusable last-use schedule via `ProductCircuit::schedule`.

From the repository root, run `bash experiments/walk-free-algebra/verify.sh` with Rust 1.87.0, Rustfmt, Clippy, and CPython 3.12 available. The verifier checks both historical corpora and all extensions with pinned SHA-256 hashes. The [experiment results](../../experiments/walk-free-algebra/FOLLOWUP.md) describe the comparisons.
