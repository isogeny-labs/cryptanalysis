# Minimum definition degrees at optimal regularity

**On the 455-site F13 multiset grid, a single nested list can keep maximum elementary degree six from width 5 through 83 while attaining the minimum regularity at every width.** Keep the first 29 coordinates of [#2867](../multiset_grid_width_20261214/), then append elementary monomials in increasing degree whenever they enlarge the affine span. This delays the need for degree twelve from width 30 to width 364. The construction uses the entire grid without any summation parameter. [pcc:unverified]

## Results

Width counts the retained elementary symmetric u,v,r. Degree means the maximum total degree needed to represent the coordinates in u,v,r, counting the retained variables as degree one. Regularity is the first full homogeneous layer in the ideal of highest parts of the supplied graph equations. Each row uses the optimal regularity from #2867. Free allows redundant coordinates at a single width. Independent requires the constant and all coordinates to be linearly independent as functions. Nested requires one unchanged prefix at every width through 454, even when independence is not requested explicitly. [pcc:unverified]

| Width | Regularity | Free | Independent | Nested | #2867 |
|---|---:|---:|---:|---:|---:|
| 3 | 13 | 1 | 1 | 1 | 1 |
| 4 | 9 | 5 | 5 | 5 | 5 |
| 5 | 7 | 6 | 6 | 6 | 6 |
| 6 | 6 | 5 | 5 | 6 | 6 |
| 7 | 6 | 3 | 3 | 6 | 6 |
| 8–9 | 5 | 4 | 4 | 6 | 6 |
| 10–11 | 5 | 3 | 3 | 6 | 6 |
| 12–13 | 4 | 5 | 5 | 6 | 6 |
| 14–28 | 4 | 4 | 4 | 6 | 6 |
| 29 | 3 | 6 | 6 | 6 | 6 |
| 30–83 | 3 | 6 | 6 | 6 | 12 |
| 84–119 | 3 | 6 | 7 | 7 | 12 |
| 120–164 | 3 | 6 | 8 | 8 | 12 |
| 165–219 | 3 | 6 | 9 | 9 | 12 |
| 220–285 | 3 | 6 | 10 | 10 | 12 |
| 286–363 | 3 | 6 | 11 | 11 | 12 |
| 364–453 | 3 | 6 | 12 | 12 | 12 |
| 454 | 2 | 12 | 12 | 12 | 12 |

Compared with independent choices at each width, nesting costs extra degree exactly at widths 6 through 28. The largest gap is three at 7, 10 and 11. The old degree-twelve jump came from the first individual indicator. Its necessity for that function follows from [#2866](../multiset_affine_grid_20261214/). This comparison concerns degrees only. The monomial completion may change table support and construction costs. [pcc:unverified]

## Reduction to a rank problem

Let d be regularity minus one. A full highest layer at d+1 allows cancellation of any top monomial at that degree or higher, so evaluation through d must span all functions. Conversely select independent columns through d and rewrite every other monomial through d+1 in that basis. The degree d+1 equations lower degree and evaluation proves the resulting quotient has dimension exactly 455. This is the graph construction of #2867. Elementary definitions describe the coordinate functions and need not themselves occur in the equations. [pcc:unverified]

Write H(t) = C(t+3,3). Elementary polynomials through degree twelve evaluate injectively. After substituting the three roots, individual degrees are at most twelve, so a symmetric polynomial vanishing at every sorted triple vanishes by interpolation on the full cube. The elementary monomials have distinct lexicographic leaders in the roots. Since H(12) = 455, the elementary filtration has dimension H(t) for 0 ≤ t ≤ 12. Thus maximum definition degree t requires dt ≥ 12. For independent coordinates it also requires H(t) ≥ w+1 at width w. [pcc:unverified]

## Extra lower bounds for the free column

* **Width 4.** If the auxiliary has degree at most four, its graph relation times all monomials through four gives 70 independent kernel elements through degree eight by injectivity of multiplication in the polynomial ring. Rank is at most 495−70 = 425. [pcc:unverified]
* **Widths 5 and 6.** Here d is six and five respectively. Suppose all definitions have degree at most d−1. Any two graph relations Y−f and Z−g are coprime by substitution. When one definition is nonlinear, choose it in this pair. Their affine multiples are independent since a syzygy would force the coefficient opposite the nonlinear factor to be divisible by it. There are 462 monomials through d, leaving rank at most 462−2(w+1), or 450 and 448. If all definitions are affine the rank is at most H(d). [pcc:unverified]
* **Widths 8–9 and 12–13.** Take respectively (d,t) = (4,3) and (3,4). Except for products of exactly d auxiliaries every monomial has elementary degree at most (d−1)t+1. Thus rank is at most H((d−1)t+1) + C(w−3+d−1,d). At the larger width of each pair this is 286+126 = 412 and 220+220 = 440. This rules out t throughout both intervals. [pcc:unverified]

Together with dt ≥ 12 these bounds give the free column. If m(w) denotes that minimum and a(w) the least t with H(t) ≥ w+1, the independent minimum is max(m(w),a(w)). The nested minimum is the running maximum of this quantity because later prefixes retain the earlier functions. Attainment of both bounds follows below. [pcc:unverified]

## Explicit upper bounds and nesting

The [witnesses](witnesses.json) use graded lexicographic order on nondecreasing factor lists in u,v,r starting at degree two, omitting affine coefficients. The [rank profiles](ranks.csv) include the seven initial breakpoints from #2867 and the original #2865 order at widths six and twelve. New witnesses at widths 7, 8, 10 and 14 have degrees 3, 4, 3 and 4. All four succeeded at the first frozen seed, 770. Each has full evaluation rank at the specified cutoff and affine rank w+1. [pcc:unverified]

For each row the extension array records zero-based indices of accepted elementary monomials from degrees two through twelve. Append a monomial exactly when independent of the constant and current coordinates. Starting with degree bound t, after scanning through any degree k ≥ t the span equals the elementary filtration through k. Hence the extended list reaches every width up to H(k)−1 within degree k. Full evaluation rank persists when adjoining coordinates at the same cutoff. Use the witnesses at 3, 4, 5, 6, 7, 8, 10, 12, 14 and 29, extending each up to the next listed width, exclusive. Use the original order at 6 and 12. Zero padding also suffices for the free version. At width 454 the completed affine basis itself gives rank 455 through one. [pcc:unverified]

For the single nested list, use the moved prefixes through 29 and only the extension of that width thereafter. The mandatory sextic at width five forces the running lower bound. The terminal width has exactly 455 affine slots and requires full rank, so every prefix must be independent. The [full table](frontier.csv) also gives **nested_stop** for a different question where each list may stop at the stated width. It is the running maximum of the free column. Use the moved list through 29, then zero padding for stops through 453. For a stop at 454 use the independent completion. A redundant prefix cannot reach that endpoint. [pcc:unverified]

## Verification and proof map

Run `./replay.sh` with the local wrappers or use the focused workflow. An optional fresh directory retains the outputs. Python uses reverse pivots on packed bytes. C++ reconstructs all sites in a different order, enumerates exponent triples and checks every rank and extension choice with forward pivots. The Python test compares the five profiles with the bounds at all 452 widths. [pcc:unverified]

[GridDegree.lean](GridDegree.lean) checks the lower profile from the product, kernel and filtered rank inequalities, monotonicity of H, the independent capacity implication and propagation of the width-five obstruction. The ring arguments, rank computations and constructions remain outside Lean. These results concern ambient presentations over this grid. No conclusion about target restrictions or solver speed is implied. [pcc:unverified]

PCC-20261214-70c123 awaits independent verification. [pcc:unverified]
