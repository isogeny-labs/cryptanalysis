# The minimum is 37 or 38

On the thirteen split F13 summation fibers, the [export](scaled.json) uses **19 degree-nine and 38 degree-ten forms** among 57 scaled singleton forms. Together with the [lower bound](../multiset_deficit_20261214/README.md), this leaves two possible minima within this representation. The [previous construction](../multiset_completion_20261214/README.md) used 39 degree-ten forms. [pcc:unverified]

## How the extra low form fits

The eight large fibers indexed by 0, 1, 4, 5, 8, 10, 11 and 12 allow a total of 18 missed selections. A degree-nine form serving fewer than eight large fibers costs at least one miss. Reaching 19 such forms therefore requires at least one that serves all eight. In this [assignment](assignments.txt) row 1 does so with sites 211, 291, 45, 291, 45, 30, 45 and 171 in that order. The other 18 low rows miss one large fiber apiece. All 38 high rows serve all eight. [pcc:unverified]

The search fixed ten rows serving every fiber, then varied the remaining rows and their memberships together. It found an eleventh full row. The table lists where the high rows serve beyond the eight large fibers. [pcc:unverified]

| Extra fibers | Degree-ten forms |
|---|---:|
| 2, 3, 6, 7, 9 | 11 |
| 3, 6, 7 | 13 |
| 2, 7, 9 | 10 |
| 2, 9 | 1 |
| 2, 3, 7, 9 | 1 |
| 2, 6, 7, 9 | 1 |
| 3, 6, 7, 9 | 1 |

## Representation and cost

Use the [scaled dictionary format](../multiset_scaled_20261214/README.md). Each fiber gives the selected form indices, their nonzero heights and the sites in decoder order, with the omitted site first. The assignment uses zero-based indices into the sorted union of 295 sites and −1 for an unselected form. Its first line records omissions. [pcc:unverified]

On n sites the coordinate values are zero and the n−1 vectors hᵢ eᵢ. An affine decoder for a function f uses constant f(0) and coefficients (f(i)−f(0))/hᵢ. This gives every function uniquely, so n−1 is the minimum width for affine decoding of the entire function algebra. The equations Xᵢ² = hᵢXᵢ and XᵢXⱼ = 0 for distinct indices lead on every quadratic monomial. No affine relation survives. This gives exact regularity two and binomial(n,2) + n−1 equation terms per fiber. [pcc:unverified]

| Construction | Degree ten | Forward | Decoder | Equations | Total |
|---|---:|---:|---:|---:|---:|
| Previous selected export | 39 | 9,530 | 1,661 | 15,005 | 26,196 |
| First interpolation | 38 | 11,834 | 1,658 | 15,005 | 28,497 |
| Sparse export | 38 | 9,492 | 1,658 | 15,005 | 26,155 |

The [degree audit](degrees.csv) gives 2,447 forward terms in low rows and 7,045 in high rows. The new total saves 41 terms, including three in the [decoder](audit.csv). These are counts of nonzero coefficients. They exclude setup and make no claim of runtime or support optimality. The decoder discloses the sites. [pcc:unverified]

## Verification

Run `./replay.sh` here. It regenerates the quotient maps and the two interpolations and compares the sparse export byte for byte. The [test](test_thirty_eight.py) reconstructs the fibers using Sylvester determinants and checks the selected values, products, decoder and ranks. Each rank test rules out the next lower degree for the specified values on the union of selecting fibers. The controls delete a required membership and try to lower the first high row to degree nine. [pcc:unverified]

Run `lean ThirtyEight.lean` for the degree count, miss implication and support comparison. The Lean statements assume the corresponding finite counts. The [parent proof](../multiset_completion_20261214/Completion.lean) covers affine interpolation and multiplication. The finite certificate is checked separately. [pcc:unverified]
