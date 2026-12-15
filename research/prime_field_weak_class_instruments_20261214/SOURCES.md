# SOURCES — `PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214`

Where every definition and every reading of this study comes from, with the source lines quoted
verbatim. Paths under `<briefs>` are `/home/adamburan/work/prime-field-ic-resumption-20261213/briefs/`;
paths under `<corpus>` are `/home/adamburan/work/crypto-ecdlp-baselines-rust/research/lead_sweep_20261110/LEAD-EXO-weak-class-instrument-calibration/`
(commit `1e85fdf181`, 2026-11-16, of that repository). Hashes are sha256 prefixes. Nothing in this
file is a verified claim; every quoted measurement is the source's own unverified assertion [pcc:unverified].

## 1. The lead brief

`<briefs>/LEAD_W_WEAKCLASS.md` (`cebc4baa733dcfff`). Lines adopted as the definitions of this study:

- Atlas record, as quoted by the brief:
  > "No instrument detects anomalous or small-k curves at 36 per class, p <= 2^14 (min detectable ~0.13 in u at 50% power). … Next: Repeat with 200 per class at p ~2^16..2^18 on local CPU."
- Fallback class definitions, used because the record the brief names is not in this repository (§2):
  > "if the record is unreadable, define: class ANOMALOUS `t = 1` (#E = p); SMALL-TRACE `|t| <= p^{1/4}`; SUPERSINGULAR `t = 0`; PRIME-ORDER; RANDOM (control); and say that you defined them."

  This study defined its classes itself (`PROTOCOL.md` §3: `A` `t = 1`; `K1` `t = 2`; `S` `t = 0`;
  `B` `3 ≤ |t| ≤ ⌈p^{1/4}⌉`; `O`, `O2` `|t| > ⌈p^{1/4}⌉`). PRIME-ORDER was not run as a class.
- Predictions read in `REPORT.md` §4 to §6:
  > "P1 no instrument reaches AUC >= 0.60 at `T <= 2^14` for any class at any prime; P2 the detectable effect scales as `1/sqrt(T)` (fit); P3 the full count (`T = p`) separates ANOMALOUS perfectly (it is the trace) — the control that the pipeline works. Falsifier of P1 (a lead): some instrument with AUC >= 0.60 at `T <= 2^14` replicating on two primes — report it as an open lead and stop."
- Lean obligation, scoped (both quotations are the brief's words) [pcc:unverified]:
  > "for a statistic that is an average of a `[−1,1]`-valued function over T independent uniform samples of two distributions with mean gap `delta`, the one-sided detection power at level `alpha` is at most `Phi(delta * sqrt(T) / 2 − z_{1−alpha})` (Hoeffding/Chebyshev form; prove the variance/second-moment step exactly and state the normal approximation as the unproved part)"
  > "record it as the known Weil bound `|sum_x chi(f(x)) + t − 1| <= …`, cite, do not prove"

  Quoted from the brief; what this study did with the obligation is its own unverified work
  [pcc:unverified].

  The identity this study uses and checks numerically is `#E(F_p) = p + 1 + Σ_x χ(x³ + ax + b)`, i.e.
  `Σ_x χ(f(x)) = −t` (the brief's `+ t − 1` does not match this convention); the Weil bound is
  `|Σ_x χ(f(x))| ≤ (deg f − 1)√p = 2√p` for a squarefree cubic, which with the identity is Hasse's
  `|t| ≤ 2√p`.

## 2. The original record

The brief's path `research/lead_sweep_20261110/LEAD-EXO-weak-class-instrument-calibration/RESULT.md`
does not exist on `origin/main` of `isogeny-labs/cryptanalysis` (`git ls-tree -r origin/main` has no
`research/lead_sweep_20261110/`). The record was read from the corpus at `<corpus>/RESULT.md`
(`05824d4b4214c6d6`) and `<corpus>/PROTOCOL.md` (`cf9813da55b613b4`); `<corpus>/RESULT.json`
(`a2efec41a6c34d24`) carries the numbers. Lines adopted:

- The standardized effect `u` (the per-curve statistic whose class means are compared):
  > "The small-x discrete-log character-sum instrument (u = max_{1<=k<=K} |sum_{P in S} e(2 pi i k DL(P)/N)| / sqrt(|S|), S = points with x < p/8) cannot separate anomalous curves (#E(F_p) = p) from random prime-order curves at the same p"
- The classes of the original run:
  > "Anomalous class: #E = p. Random class: #E prime, != p, > 50. Rejection sampling, max 60000 tries per class."
- The reading of `u` as a shift between class means, and the sensitivity figure:
  > "Mean u: p=3001 anomalous 2.385 vs random 2.352; p=6007 anomalous 2.238 vs random 2.427."
  > "no instrument detects anomalous or small-embedding-degree curves (36 curves/class, p<=2^14, min detectable shift ~0.13 in u at 50% power)"
- The original falsifier, for comparison with the brief's 0.60:
  > "Falsified if any cell has |AUC-0.5| >= 0.3 and p < 0.01 with valid controls."
- Standing of the original: "[pcc:unverified], single local toy run, no independent replay."

The weak-curve criteria studies named by the brief (`weak_curve_criteria_20261114`,
`weak_curve_properties_*` in the corpus) contain no definition of the instrument classes in their
Markdown reports (grep for `anomalous|small.?trace|supersingular|prime.order` in
`weak_curve_criteria_20261114/*.md` returns nothing), so no line was adopted from them.

## 3. This study's frozen documents

| file | sha256 prefix | role |
| --- | --- | --- |
| `PROTOCOL.md` | `87241c5703662d6e` | frozen before any measurement (commit `96b39bf6c`) |
| `PREDICTIONS.md` | `453e274018de75b6` | P1–P7, frozen with the protocol |
| `AMENDMENT-20261214.md` | `8baa9db7837f6351` | prime admissibility, written before any instrument reading (commit `b87794993c`) |
| `SEEDS.json` | `e6a23b62fc575b02` | root `037fdf140894c0a88710f3d3d30d19542cd74fc8420080cfe4c271613c6b904a` and the seven streams |
| `PRIMES.json` | `76d3cf7bfe4c609a` | the 24 admissible primes |
| `INSTANCES.json` | `05569dcff135bed7` | the 3600 frozen curves, `panel_digest_sha256 = 514ac280a6213b76482823d2387be15313433a847f86d09172e4a45ca812658f` |
| `per-curve-readings.jsonl` | `12b7329900d5ead1` | raw rows, 5,896,185 bytes, in the `isogeny-labs/artifacts` store (`.artifacts.json`) |

Post-hoc streams not in `SEEDS.json`: `analysis_bootstrap` (AUC bootstrap) and `analysis_perm`
(`r`-matched permutation tests), both `SHA256(name ‖ root ‖ "|" ‖ label)` under the same committed
root, designed after the measurement existed.

## 4. Literature cited (not re-derived here)

- A. Weil, *Courbes algébriques et variétés abéliennes*, Hermann, Paris (1971); also Lecture Notes
  in Mathematics 229, Springer (1971) — the Weil bound for character sums on curves.
- K. Ireland, M. Rosen, *A Classical Introduction to Modern Number Theory*, 2nd ed., Springer GTM 84
  (1990), Chapter 19 — character sums, the Hasse–Weil bound `|Σ_x χ(f(x))| ≤ (n − 1)√p` for `f` with
  `n` distinct roots.
- J. H. Silverman, *The Arithmetic of Elliptic Curves*, 2nd ed., Springer GTM 106 (2009), Theorem
  V.1.1 (Hasse) and the point-count identity `#E(F_p) = p + 1 + Σ_x χ(f(x))` of V.§1. Verified
  numerically on all 3600 frozen curves by `weakclass analyse` (`fullcount-control.csv`, 0
  mismatches); not formalized [pcc:unverified].
- P. L. Chebyshev's inequality (one-sided form as used in `Prob.chebyshev_one_sided`): elementary.
- W. H. Press, S. A. Teukolsky, W. T. Vetterling, B. P. Flannery, *Numerical Recipes in C*, 2nd ed.
  (1992), §6.2 — the complementary error function approximation used for `Φ` in
  `native/weakclass/src/analysis.rs` (measured absolute error below 2e-7).
- P. J. Acklam, "An algorithm for computing the inverse normal cumulative distribution function"
  (private communication, 2003; relative error 1.15e-9) — `normal_ppf` in the same file.

## 5. Tooling

- Lean: `leanprover/lean4:v4.35.0`, core only (`lean/lean-toolchain`, `lean/lakefile.toml`,
  `lean/lake-manifest.json` with no packages). Core Lean 4.35.0 has no `Real`, `Finset`, `Fintype`
  or the `ring`/`linarith` tactics; the solver is `grind` (`Init/Grind`), `Rat` is `Init/Data/Rat`.
  The earlier WIP used `ring`, which does not exist in core, hence its `sorryAx`.
- Rust: zero external dependencies (`native/weakclass/Cargo.toml`), `opt-level = 3`,
  `overflow-checks = true`; `cargo clippy --release --all-targets -- -D warnings` clean; 36 unit
  tests.
