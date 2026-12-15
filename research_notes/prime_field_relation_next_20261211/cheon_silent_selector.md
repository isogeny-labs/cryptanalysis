# Research notes: Cheon silent selector (same-sign/squareclass congruence solver)

Date: 2026-12-14. Thread: `prime_field_relation_next_20261211` (lane 9a
successor), cryptanalysis repo, conductor T-811, branch
`research/prime-field-relation-cheon-lifting-20261211`, PR #2895.

## Lead and provenance

The frozen panel `CHEON-H-XEDN-4A5B50-FIXEDBASE-20261211`
(`research/prime_field_relation_next_20261211/cheon_lifting/`, REPORT verdict
"constructive positive, alias-only") left one documented next step: a
same-sign/squareclass silent selector that avoids full ordinate-box
enumeration on fresh coordinate-only targets and larger-prime held-out
cells, retaining the exact non-alias and direct-cost gates
(`.resume/RESUME.md` next step 2; H-XEDN-4a5b50 asks whether same-sign
squareclasses permit a small exact dependency outside the signed-square
independence lemma).

Knowledge-base prior art checked (research-kb, 2026-12-14):
`source:9d6c25a9fa87219860b0bd269ce18095` (RQ-XEDN-3bfe2e, "Can prescribed
rational two-torsion lifts escape the signed-square independence
obstruction?", crypto-autoresearcher:ledger/questions/RQ-XEDN-3bfe2e.yaml)
and `source:93777f878ea9578e31b951b83b110fb7` (LEAD-ICP-char0-lifting-xedni-
smoothness obstruction record). The lead-atlas matcher could not be run:
`tools/lead_atlas.py` and the atlas data are VLT1 ciphertext in this
checkout. No July-December 2026 prescribed-global-lift construction
superseding Cheon was found by the predecessor panel's literature review
(arXiv:2607.09814, ePrint 2026/137, ePrint 2026/3187).

## The collapse (design-time derivation, verified numerically pre-run)

For a same-sign arm (`tau = sigma`), representative pair `(t,u)` and
ordinates `w = w0 + p*j`, `z = z0 + p*k`, the frozen construction computes

```
U(j) = U0 + 2*w0*j + p*j^2,   V(k) = V0 + 2*z0*k + p*k^2,
det  = sigma*(t^2 - u^2),
a_num = sigma*(U - V),        b_num = t^2*V - u^2*U.
```

Since `t^2 = u^2 (mod t^2-u^2)`, `b_num = -u^2*a_num + det*(...)`, so the
box accepts a cell iff `det | a_num`. Writing `m = j+k`, `s = j-k`:

```
U - V = (U0-V0) + (w0-z0)*m + (w0+z0)*s + p*s*m,
```

so acceptance is the single linear-congruence family
`(B + p*s)*m = -(C + A*s) (mod t^2-u^2)` with `A=w0+z0`, `B=w0-z0`,
`C=U0-V0` -- one solve per `s` in `[-16,16]` instead of 289 box cells per
representative pair. The `sigma` factor cancels in divisibility; the
`(-,-)` arm is covered by the same formula.

Pre-outcome numeric checks (protocol design, not run results):

- all 18 frozen dependency cells' `(j,k)` offsets are solutions of the
  collapsed congruence (16 at p=43, two at p=59);
- solver output equals brute-force box enumeration on 6,956 same-sign
  representative pairs over p=31,43,59,83,101 (both signs; 33,657 accepted
  cells; zero mismatches);
- the frozen panel's eligible-arm structure supports the scope choice: on
  every frozen cell only the `(+,+)` arm was eligible (squareclass rule:
  arm `sigma` is eligible iff `sigma*x` is a quadratic residue; for
  nonzero `x` exactly one arm per point survives, so each base-point pair
  has exactly one eligible arm), and all 18 dependencies were `(+,+)`.

Frozen-panel cost context (from `results.json`): at p=43 the box scanned
15,606 cells and accepted 208 (98.7% of cells rejected at the divisibility
stage), with the rational dependency tail (86,704 rational additions) the
dominant charged cost and untouched by the selector.

## Scope decisions

- Same-sign arms only for the selector; mixed-sign arms use the unchanged
  box as a charged fallback (nothing silently dropped; the fallback is the
  box itself).
- The per-cell pipeline after acceptance is unchanged and fully charged:
  the selector is a cell-probe filter, not a cheaper certificate.
- Held-out primes extended from {59,83} to {59,83,101,103,107,109}: the
  two bridge cells preserve comparability with the frozen panel (and its
  two p=59 dependencies become regression fixtures), the four larger
  primes are the "larger-prime held-out cells" the thread asked for.
- All other parameters carry over unchanged (t_max=64, four
  representatives, shifts [-8,8], |a|,|b|<=8, base k=min(6,r-1)).

## Open questions

- Does the selector's charged dominance (P2) survive cells where the
  accepted set is dense (small |det|)? The box cost is ~4 charged ops per
  rejected cell plus the rational tail; the selector pays 33 probes per
  representative pair regardless of yield. Dense-yield cells are the
  falsification risk; they are retained, not pruned.
- Do dependencies exist at all at p=101..109, or is the frozen sparse-yield
  verdict (p=83: zero) the pattern? P5 bets a positive recovery on at least
  one larger prime; the outcome is retained either way.
- Non-alias rank: predicted zero everywhere (P4). A positive would be the
  first independent source row this family has produced and would reopen
  the promotion question at the larger primes.

## Sources checked

- research-kb `search_knowledge` 2026-12-14: queries "prescribed lift
  two-torsion Cheon relation ECDLP prime field" and "silent selector
  ordinate square class lifting dependence"; best hits RQ-XEDN-3bfe2e and
  LEAD-ICP-char0-lifting-xedni-smoothness (both internal notes,
  `claim_status: published`, no supersession).
- `crypto-autoresearcher` lead atlas: VLT1 ciphertext in this checkout;
  matcher not runnable (disclosed).
- Frozen predecessor evidence: `results.json`, `summary.json`,
  `PROTOCOL.md`, `PREDICTIONS.json` of `cheon_lifting/` (read-only;
  untouched by this study).