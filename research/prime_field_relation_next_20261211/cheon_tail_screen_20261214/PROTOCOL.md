# Frozen protocol: mod-prime screen for the rational dependency tail

Study id: `CHEON-TAIL-SCREEN-20261214`. Frozen 2026-12-14 before
implementation outcomes or relation rows. Toy/public mathematics only.
Every result is producer-side `[pcc:unverified]`; no PCC claim,
asymptotic rate, wall-time result or deployed-target experiment is
permitted.

This is the documented next step of the merged thread
(`CHEON-H-XEDN-4A5B50-FIXEDBASE-20261211` and its selector successor
`CHEON-SILENT-SELECTOR-20261214`, PR isogeny-labs/cryptanalysis#2895).
The selector removed the cell-probe cost; the remaining dominant cost is
the **rational tail**: on every accepted nonsingular cell the frozen
pipeline certifies both points non-torsion (Mazur orders) and then runs
the `|a|,|b|<=8` dependency search with replays. Measured context from
the frozen selector panel `[pcc:unverified]`: at p=101 the tail ran
106,507 rational additions over 256 accepted cells for one dependency;
at p=43, 86,704 rational additions over 208 cells for 16.

## 1. Question and corpus boundary

Can a **mod-prime screen** -- a lossless necessary-condition filter on
the exact relation box -- reject cells that cannot produce a
`|a|,|b|<=8` dependency, at lower expensive-class charged cost, with
every certified relation row preserved, on the selector panel's cells?

The source curve is unchanged:

```
E0: y^2 = x (x^2 - x + 16),   A0=-1, B0=16.
```

The corpus is the selector panel's: development primes 31, 43 (paired
double-run: screened pipeline vs unscreened in one process); held-out
primes 59, 83, 101, 103, 107, 109 (screened run, compared row-for-row
against the frozen selector results, which stay byte-pinned in-tree at
SHA-256 `f59ef8d4a0fc91635330c98c9272ddbcce3a76f7b291136cf6622d5cccf860a8`).
The original H-XEDN-4a5b50 32-pair corpus is VLT1 ciphertext remotely
and is not claimed to be replayed. All corpus parameters carry over
unchanged from the frozen panels: `t_max=64`, four representatives per
point, ordinate shifts `[-8,8]`, relation coefficients `|a|,|b|<=8` with
`b != 0` and `gcd(a,|b|)=1`, fixed base `[G,...,kG]`,
`k=min(6,r-1)`, targets every nonzero `d` in `1..r-1`.

## 2. The screen (exact, lossless by reduction)

A candidate cell produces the lift curve `E: Y^2=X(X^2+AX+B)` and two
integer global points `P=(sigma*t^2, t*w)`, `Q=(tau*u^2, u*z)`
(`build_lift` guarantees integrality). Reduction modulo a good prime
`ell` (`ell` odd, `ell` not dividing `disc(E)=B(A^2-4B)`) is a group
homomorphism on integer points, so a rational relation

```
a*P + b*Q + T = O   over E(Q)
```

with the protocol's box (`1<=a<=8`, `-8<=b<=8`, `b != 0`,
`gcd(a,|b|)=1`, `T` in `{O}` union the rational 2-torsion list) forces
the same relation in `E(F_ell)`. The screen therefore:

1. For each frozen screen prime `ell` in order:
   - if `ell | disc(E)`: skip this `ell` for this cell (the cell passes
     the screen unconditionally; counted as a screen skip);
   - reduce `P`, `Q` and each rational 2-torsion point `(x_T, 0)` of `E`
     modulo `ell` (non-negative residues); 2-torsion points satisfy
     `-T = T`, so the `T != O` case checks `S == T_bar`;
   - run the meet-in-the-middle search in `E(F_ell)` over the exact
     box: cache `[a]P_bar` for `a=1..8` and `[b]Q_bar` for
     `b=-8..8\{0}` by iterated addition, then for every `(a,b)` passing
     the gcd filter compute `S = [a]P_bar + b*Q_bar` (the vertical case
     gives `S = O`) and check `S == O` (the `T=O` case) or `S == T_bar`
     for each reduced rational 2-torsion point;
   - a hit passes the cell for this `ell` and records the witness
     `(a,b,T)`; no hit rejects the cell.
2. Frozen screen primes: `ell in {1009, 1013}`. A cell is rejected only
   when every good screen prime in the set finds no witness.

**Losslessness (proof obligation, REPORT).** Reduction mod a good prime
is a homomorphism; the screen searches exactly the protocol's
`(a,b,T)` domain with exactly the gcd filter; therefore every cell with
a certified dependency passes every good screen prime. Modulo-`ell`
coincidences only let more cells through, never fewer.

**Screen placement.** After `build_lift`, the exact incidence checks and
the nonsingularity check (unchanged, cheap), before non-torsion
certification and the dependency search. Rejected cells skip the whole
rational tail. The screen changes no arithmetic on surviving cells.

**Cost model.** Charged API operations only; not wall time. The screen's
small-field work is reported in its own counter class
(`screen_mod_add_calls`, `screen_witness_checks`) and is never folded
into the rational totals. The expensive-class quantity compared is the
**rational tail**: `rational_add_calls + rational_scalar_mul_calls +
rational_on_curve_checks + xedni_replay_calls` of the cell pipeline. No
single cross-class total is claimed. No benchrec benchmark, no timing
tier.

## 3. Phase structure

- **Phase E (development primes 31, 43).** Paired double-run in one
  process: the unscreened selector pipeline and the screened pipeline on
  identical inputs. The ordered relation rows, the source replays, the
  alias classification and the target recovery sets must be identical;
  the screened run's rational tail must be below the unscreened tail on
  every cell where the screen rejects at least one accepted cell.
- **Phase S (held-out primes 59, 83, 101, 103, 107, 109).** Screened
  pipeline only, with the unchanged alias classification (lines, conics,
  degree three via the existing `RelationSystem`), the unchanged
  direct line/conic cost control, and the coordinate-only target
  interface with the screen enabled. Rows are compared against the
  frozen selector results by the committed validation script; any
  mismatch marks the run invalid, never a mathematical result.

Promotion gates, the vacuous-cell rule (keyed off the box total, as in
the selector study) and the invalid-run rule (any crash, timeout,
incomplete enumeration or invalid control is inconclusive/failed
infrastructure, never a mathematical zero) carry over from the frozen
selector protocol.

## 4. Controls

- **Fixture regression.** The 27 certified relations of the two frozen
  panels (18 at p=43/59, 9 at p=101/103/107) are embedded as fixtures:
  for each, the certified `(a,b,T)` must satisfy the mod-`ell` relation
  in `E(F_ell)` for every good screen prime (a direct verification, not
  merely "a witness was found").
- **Dev double-run** (Phase E) is the panel-scale losslessness control:
  every screen-rejected dev cell must have zero dependencies in the
  unscreened run, and no certified row may differ.
- **Mutation controls** carry over: changing one source ordinate by `+1`
  must fail the on-curve test; changing `a` to `a+1` in a dependency
  must fail; perturbing a screen prime's witness arithmetic (e.g. a
  wrong gcd filter) must change the rejected set.
- **Byte replay.** Run the complete panel twice; `results.json` and
  `results-replay.json` must be byte-identical. Repeatability, not
  independent replication.

## 5. Predictions, resources and artifacts

`PREDICTIONS.json` is frozen before outcomes: P1 dev double-run
identity, P2 tail reduction on every cell with rejections, P3 rejection
rate >= 50% on p=101/103/107, P4 output invariance vs the frozen
selector panel (identical rows, zero non-alias rank, failed promotion,
identical recovery sets), P5 fixture relations hold mod every good
screen prime.

Use one local CPU process under `exp compute`, no GPU/cloud, at most 45
minutes per release build, 90 minutes per complete panel run and 2 GiB
memory. Retain `results.json`, `results-replay.json`, compact
`summary.json`, `environment.json`, source/binary hashes, `REPORT.md`,
`diagram.svg` and `REPORT.pdf`, the validation script, plus
`research_notes/prime_field_relation_next_20261211/cheon_tail_screen.md`.

Any protocol, corpus, parameter, prediction or cost-boundary change
requires a dated pre-outcome amendment and new hashes; post-outcome
changes cannot redefine the frozen gates.