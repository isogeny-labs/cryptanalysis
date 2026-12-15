# Between 37 and 39 degree-ten entries

Two assignments on all thirteen F13 summation fibers use **18 degree-nine and 39 degree-ten** scaled singleton forms. This improves the [previous upper bound](../multiset_exchange_20261214/README.md) by one. The [37-entry lower bound](../multiset_deficit_20261214/README.md) and [restrictions at 37](../multiset_twenty_20261214/README.md) still apply. The exact minimum is open. [pcc:unverified]

## What changed

The [rejected seed](partial.txt) passes 56 of the 57 support checks. Its row 42 must indicate site 35. On the union of its selecting fibers every polynomial through degree eleven vanishing on the required zeros also vanishes at site 35. The [diagnostic](diagnose.py) checks this in the original evaluation matrix. [pcc:unverified]

The new [assignment](assignments.txt) uses five low entries on fiber 7, up from four in that seed. This allows a second degree-ten entry to cover fibers 2 and 9 while skipping 7, 3 and 6. Row 56 now takes site 35 on both 2 and 9. Site 157 is omitted on both. Row 41 uses site 281 on fiber 7, and that site is omitted on fibers 3 and 6. Freeing these memberships required changing low and high rows together. [pcc:unverified]

All 18 low entries skip exactly one of the eight large fibers L = {0,1,4,5,8,10,11,12}. This uses the entire budget of 18 misses on L. The 39 remaining entries each serve L and the additional fibers shown below. The two exports have the same counts. [pcc:unverified]

| Additional fibers | Entries |
|---|---:|
| 2, 3, 6, 7, 9 | 11 |
| 2, 7, 9 | 11 |
| 3, 6, 7, 9 | 1 |
| 3, 6, 7 | 13 |
| 2, 9 | 2 |
| 3, 6 | 1 |

## Cost and representation

Use the [scaled singleton conventions](../multiset_scaled_20261214/README.md). Each export lists all 57 coefficient vectors, the selected indices and nonzero heights per fiber and the decoder in site order, starting with the omitted site. The tables count nonzero coefficients, including the 15,005 terms of the quadratic equations. [pcc:unverified]

| Assignment | Forward | Decoder | Total |
|---|---:|---:|---:|
| #2886 | 9,685 | 1,608 | 26,298 |
| First interpolation | 11,877 | 1,661 | 28,543 |
| [Selected export](scaled.json) | 9,530 | 1,661 | 26,196 |
| [Alternate export](alternate/scaled.json) | 9,684 | 1,620 | 26,309 |

The selected export saves 155 forward terms and adds 53 decoder coefficients relative to #2886, saving 102 overall. Its [degree audit](degrees.csv) counts 2,386 forward terms through degree nine in the low entries and 7,144 terms in the degree-ten entries. The alternate saves 41 decoder coefficients relative to the selected export. No runtime or support optimality claim follows. Setup uses the parent quotient maps, and each decoder discloses the sites. [pcc:unverified]

For a fiber of size n, label the omitted site by zero and the others by their n−1 selected coordinates. The image consists of the origin and the scaled unit vectors with heights hᵢ. A function f on the sites has unique affine interpolant with constant f(0) and coefficients (f(i)−f(0))/hᵢ. Hence width n−1 is sufficient and minimal for affine decoding of the whole function algebra. Products satisfy Xᵢ² = hᵢ Xᵢ and Xᵢ Xⱼ = 0 for distinct coordinates. Every quadratic monomial occurs as a leading term and no affine relation exists. This proves exact regularity two under the parent convention. The equations cost binomial(n,2) + n−1 terms on this fiber. [pcc:unverified]

## Reproduction and proof coverage

Run `./replay.sh` in this directory. It regenerates the quotient maps and both interpolations. The [test](test_completion.py) independently checks the assignments, decoder order, heights, products, exact degrees at the exported values and [fiber counts](audit.csv) using Sylvester determinants and linear algebra. It checks the sparse interpolation against the first one entry by entry. The [protocol](protocol.txt) also describes the optional search. [pcc:unverified]

[Completion.lean](Completion.lean) models the omitted site by none. Completion.interpolate and Completion.unique give existence and uniqueness conditional on inverse laws for the height-dependent affine maps. Completion.products proves the pointwise product rules assuming multiplication by zero on either side gives zero. Completion.split and Completion.upper derive the count of 39 given the verified length, degree alternatives and low count. The finite arithmetic, rank checks and identification of the sites remain outside Lean. The [axiom audit](lean-axioms.txt) records propext and Quot.sound. [pcc:unverified]
