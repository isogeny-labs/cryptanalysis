# The Hasse grid cap is the field prime, not 13

**Over F₁₃ the Hasse multiset grid caps at width 13 (#2812). This suite shows
the cap is a field-size effect: over F₁₇ the grid spans R_w for every width up
to 17 — widths 14 and 15 become reachable — and past the cap each duplicate
node adds exactly one direction, so the deficiency follows
deficit(p+r) = Σ_{j=1..r} (p+j).** [pcc:unverified]

[Ranks](results.csv) · [Protocol](protocol.txt) · [Rust](main.rs) ·
[Figure](report.pdf) · [F₁₃ cap record](../../../problems/s4-hasse-grid-width-cap.md)

## What is measured

A self-contained field-generic re-implementation of the Hasse-product grid
(the pinned F₁₃ core cannot be modified: every s₄ suite pins it by SHA-256).
For p = 13 (control) and p = 17 (target), every width w = 9..p+3: all
(w+1)(w+2)/2 generators are built and their degree-w parts reduced to echelon
rank over F_p, compared with dim R_w = C(w+2,2).

## Results

| p | widths with full span | deficiency at w = p+1, p+2, p+3 |
|---:|---|---|
| 13 | 9..13 (control, reproduces #2812) | 14, 29, 45 |
| 17 | **9..17** | 18, 37, 57 |

The F₁₃ rows reproduce the published #2812 numbers (106/120 and 107/136) by
a second, independent implementation, and extend the growth formula to r = 3
(45). Over F₁₇ the span holds at the widths F₁₃ could not reach, and the
measured deficiencies are exactly Σ_{j=1..r}(p+j): 18, 37, 57. The rank past
the cap is dim R_p + r — width 18 ranks 172 = 171 + 1, width 19 ranks
173 = 171 + 2, width 20 ranks 174 = 171 + 3 — one new direction per duplicate
node, no matter how many higher-degree monomials are counted.

## The r=1 decomposition (asserted exactly)

At width p+1 the factor coincidences are asserted coefficientwise:
F_p = F_0 = −r and F_{p+1} = F_1. Exactly one generator escapes the factor r
— the pair modifying both colliding nodes, G_{0,p} = v²·∏_{d=1}^{p−1}F_d.
The C(p+2,2) generators carrying the degenerate node-p factor unmodified,
divided by r, are the negations of the width-p grid (F_p = −r exactly), which
span all of R_p; the escaped generator adds one direction. For p = 17: 171
carrying generators, rank 172. For r ≥ 2 the clean split fails — generators
carry several degenerate factors at once — so those widths are recorded, not
decomposed, and the growth formula is the claim under test.

## Consequence

The #2812 obstruction was the field, not the framework: the direction panel
can be rebuilt over F₁₇ at widths 14-15 and beyond. The next stage is the
panel itself — the normal-form algebra, quartic interpolation, solution sets
and evaluation directions over F₁₇ — where the restriction analysis must be
redone (the exceptional value is a root of z³+z+1: 7 in F₁₃, 11 in F₁₇).

## Verification and scope

Run `./verify.sh` from this directory after the lab checkpoint gate: it
rebuilds the test with overflow checks under the lab gate and compares the
full output against [results.csv](results.csv) byte for byte. The test
asserts spanning up to the field prime for both fields, the F₁₃ control
values, the factor coincidences, the r=1 decomposition at both widths and the
growth formula at r = 1, 2, 3. No randomness, no timing claims, no ECDLP
claim: finite linear algebra over two small fields, recorded as
PCC-20261214-6eff07 awaits independent verification.

## Sources checked

The construction and its distinctness precondition come from the linked local
studies; the knowledge base was queried for field-generic grid caps and found
nothing on this question (the nearest hit, the Gröbner solving-degree growth
for prime-field summation systems, concerns the summand count, not the field
size). The internal records below concern genericity and quasi-subfields and
supply background only.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml