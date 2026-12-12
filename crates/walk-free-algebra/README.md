# Walk-free algebra controls

This dependency-free Rust crate provides checked integer polynomial evaluation, modular Hasse tables, signed and packed CRT reconstruction, exhaustive signed-shell statistics in abstract cyclic groups, and product circuits over modular coefficient rings.

```rust
use walk_free_algebra::polynomial::{Polynomial, TaylorTable};

let polynomial = Polynomial::new(1, vec![(vec![0], -3), (vec![2], 2)])?;
let table = TaylorTable::new(&polynomial, &[8], &[2, 3, 5], 10)?;
assert_eq!(table.evaluate(&[-4])?, 29);
# Ok::<(), walk_free_algebra::Error>(())
```

The table accepts integer points in the declared box. Its construction checks the number of residue-class centers against the supplied budget. The exact evaluator and crate return an error when a required intermediate exceeds the checked integer range.

Use `cargo test --manifest-path crates/walk-free-algebra/Cargo.toml` from the repository root. The [experimental report](../../experiments/walk-free-algebra/REPORT.md) links the fixtures and exact replay commands.
