# Research notes: Cheon tail screen (mod-prime early reject)

Date: 2026-12-14. Thread: `prime_field_relation_next_20261211` (lane 9a
successor), cryptanalysis repo, conductor T-855 (the attach path returned
internal 500 on all attempts, as it did for T-173 earlier; the task exists
on the conductor in `ready` state and no valid lease is claimed), branch
`research/prime-field-relation-cheon-lifting-20261211`, PR #2895 (merged).

## Lead and provenance

The merged selector study left one documented next step: "charge the
rational tail too (early-reject `(j,k)` cells that cannot yield
`|a|,|b|<=8` dependencies)" (`.resume/RESUME.md`, merged into main via
PR #2895). Measured context from the frozen selector panel
`[pcc:unverified]`: the rational tail dominates the selector's charged
total at dense yield — p=101: 106,507 rational additions over 256
accepted cells for one dependency (selector total 221,324 ops); p=43:
86,704 rational additions over 208 cells for 16 dependencies.

Knowledge-base prior art checked (research-kb, 2026-12-14): queries
"reduction mod prime elliptic curve relation sieve dependence detection"
and "meet in the middle point decomposition small field screen dependency
box" returned only generic internal notes (KATAN meet-in-the-middle
`KN-LIT-4866`, endomorphism hypotheses H-ENDO-001/H-ECDLP-60de36); no
direct predecessor for a mod-good-prime necessary-condition screen over
the small-coefficient relation box of lifted rational points. The
lead-atlas matcher is VLT1 ciphertext in this checkout and not runnable
(disclosed, as for the selector study).

## The screen (design derivation, verified by the fixtures at freeze time)

A candidate cell yields the lift curve `E: Y^2=X(X^2+AX+B)` and two
integer global points `P=(sigma*t^2, t*w)`, `Q=(tau*u^2, u*z)`. Reduction
modulo a good prime `ell` (odd, `ell` not dividing `disc(E)=B(A^2-4B)`)
is a group homomorphism on integer points, so a rational relation
`a*P+b*Q+T=O` over the protocol's box forces the same relation in
`E(F_ell)`. The screen searches the exact box in `E(F_ell)` by
meet-in-the-middle (cache `[a]P_bar`, `a=1..8`; cache `[b]Q_bar`,
`b=-8..8\{0}`; check `S=[a]P_bar+b*Q_bar` against `O` and against each
reduced rational 2-torsion point — 2-torsion satisfies `-T=T`, so the
`T!=O` case is the equality `S==T_bar`). A cell is rejected only when
every good screen prime in `{1009, 1013}` finds no witness.

Losslessness is the homomorphism argument: no certified relation cell is
ever rejected; modulo-`ell` coincidences only let more cells through.
Frozen screen primes: 1009 and 1013 (both prime; `|E(F_ell)|` near 1010
by Hasse, so a random cell passes one prime with probability roughly
(box size ~78 coprime `(a,b)` pairs x up to 3 `T` values)/ell ~ 0.23 —
the >=50% rejection prediction on the three dense cells is the frozen
bet).

Cost model: the screen's small-field work is a separate counter class
(`screen_mod_add_calls`, `screen_witness_checks`) and is never folded
into rational totals; the compared quantity is the rational tail
(`rational_add_calls + rational_scalar_mul_calls +
rational_on_curve_checks + xedni_replay_calls`). No cross-class total is
claimed; no timing.

## Scope decisions

- The screen sits after the cheap checks (build_lift, exact incidence,
  nonsingularity) and before non-torsion certification and the dependency
  search: rejected cells skip the whole tail; surviving cells run the
  unchanged pipeline.
- The screen composes with the selector (it filters the tail, not the
  cell enumeration); mixed-sign arms keep the box fallback exactly as in
  the selector study.
- Corpus and parameters carry over unchanged from the selector panel
  (comparability); the held-out reference arm is the frozen selector
  results file, byte-pinned in-tree.
- The 27 certified relations of the two frozen panels are fixture
  controls: the certified `(a,b,T)` must satisfy the mod-`ell` relation
  directly (not merely "a witness was found").

## Open questions

- Actual rejection rates on the dense cells (p=101/103/107) vs the ~77%
  per-prime estimate; the >=50% prediction is the frozen bet.
- Whether a second screen prime pays for itself (screen cost x2 vs
  survivor fraction x~0.23^2): the frozen set is {1009, 1013}; the
  outcome is reported either way.
- Tail cost after screening: survivors (~0.05-0.25 of cells) still pay
  the full rational tail; a deeper instrument (e.g. height-ratio
  screening before certification) is the named successor if this lands.

## Sources checked

- research-kb `search_knowledge` 2026-12-14: queries above; best hits
  `crypto-autoresearcher:knowledge/literature/KN-LIT-4866.md` (KATAN
  meet-in-the-middle; symmetric-cipher context, not a lift-relation
  screen), `crypto-autoresearcher:ledger/hypotheses/H-ENDO-001.yaml`,
  `H-ECDLP-60de36` (no supersession of this mechanism).
- Lead atlas (`crypto-autoresearcher` knowledge/leads/ecdlp): VLT1
  ciphertext in this checkout; matcher not runnable (disclosed).
- Frozen predecessor evidence (read-only): `cheon_lifting/results.json`,
  `cheon_silent_selector_20261214/results.json` (SHA-256
  `f59ef8d4...860a8`), both PROTOCOLs.