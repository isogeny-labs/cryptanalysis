# The F₁₃ Hasse multiset grid caps at width 13

**The S₄ direction panel cannot be extended to widths 14-15 over F₁₃: the Hasse
multiset grid stops spanning R_w once the node set repeats a residue mod 13. At
width 14 its 120 generators have echelon rank 106; at width 15 their 136 have
rank 107.** [pcc:unverified]

[Ranks](results.csv) · [Protocol](protocol.txt) · [Rust](main.rs) ·
[Obstruction record](../../../problems/s4-hasse-grid-width-cap.md)

## Why the panel needs the grid

Every suite in this chain — bucket check #2772, row span #2775, one round
#2778, threshold #2779, collision #2781, direction #2793 — starts from the
spanning assertion in `Grid::new` (`../s4_threshold_20261213/main.rs`): the
C(w+2,2) Hasse generators fill degree w. That assertion is what makes normal
forms below degree w well defined, the split grid algebra, and the rank
identities (span rank + survivors = normal-form count) behind every published
gap, drop and direction. The [shared grid study](../s4_shared_grid_20261212/README.md)
states the precondition itself: three unknowns in a set D of w ≥ 5 **distinct**
field elements.

## What fails at widths 14-15

The grid uses nodes x_d = d for d = 0..w−1 with coefficients reduced mod 13.
Over F₁₃ the nodes are distinct exactly for w ≤ 13. At w = 14 the node 13
duplicates node 0: its factor x³ − x²u + xv − r reduces to −r, the same factor
as node 0. At w = 15 the node 14 duplicates node 1: the factor reduces to
1 − u + v − r. Both coincidences are asserted coefficientwise by the test.

The intended widths-14/15 panel failed in `Grid::new` before any case ran:
the spanning assertion reported rank 106 against dimension 120 at width 14
and rank 107 against 136 at width 15. This suite then measured the cap for
every width 5..15 and asserted the width-14 decomposition exactly.

## The width-14 decomposition

At width 14 exactly one generator escapes the factor r: G₀,₁₃ = G₁₃,₀ =
v²·∏_{d=1}^{12}F_d, the unique generator whose two modified factors sit at the
two colliding nodes (both reduce to v). Every other generator carries the
degenerate node-13 factor −r unmodified and is divisible by r. The 105
generators avoiding node 13 as a modification site, divided by r, are the
negations of the 105 width-13 grid generators — the map G ↦ G/(−r) is exactly
the width-13 construction — and those span all of R₁₃. The escaped generator
adds exactly one direction mod r. Rank = 105 + 1 = 106, deficiency 14. The
width-15 rank 107 reflects both duplicate pairs (13 ≡ 0 and 14 ≡ 1).

## Consequence

The split grid algebra is defined only for w ≤ 13 over F₁₃, so the persistence
questions of #2793 — the one-row drop and evaluation at a projective direction —
have no answer at widths 14-15 inside this framework. The obstruction does not
say those patterns fail at larger widths; it says the current construction
cannot ask. The obstruction record names the two routes: a panel over a field
with at least 16 elements (the restriction analysis must be redone: the
exceptional value is a root of z³ + z + 1, which is 7 in F₁₃ and 11 in F₁₇),
or a repeated-node generalization of the Hasse grid with spanning at widths
14-15, or a cap proof.

## Verification and scope

Run `./verify.sh` from this directory after the lab checkpoint gate: it checks
the [file pins](inputs.sha256), builds the test with overflow checks and
compares the full output against [results.csv](results.csv) byte for byte. The
test asserts spanning for every width 5..13, records the deficiencies, asserts
the two factor coincidences, the unique escaped generator with its closed form,
the negated width-13 identification and the 105 + 1 rank split. No randomness,
no timing claims, no ECDLP claim: these are finite linear-algebra facts about
the construction, recorded as PCC-20261214-d44d0c awaits independent verification.

## Sources checked

The construction and its distinctness precondition come from the linked local
studies; the knowledge base was queried for prior art on grid width caps,
apolarity and degree-of-regularity obstructions and returned nothing on this
question. The internal records below concern genericity and quasi-subfields and
supply background only.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml