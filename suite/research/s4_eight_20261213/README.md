# From S₄ regularity 9 to 8 with four to seven new relations

**Multiplier degree 9 is necessary and sufficient on all 891 inputs.** Retaining the [twelve rows from #2801](../s4_lift_20261213/README.md), four more relations suffice in 744 cases. The remaining 147 need five to seven. Every observed minimum matches a lower bound for arbitrary constant combinations in the tested space. [pcc:unverified]

![Minimum row counts by number of available low pivots](report.svg)

## Scope

Use the same $a=b=1$ quartic $Q$ over $\mathbb F_{13}$ and width-11 multiset grids as the [support study](../s4_support_20261213/README.md). Retain the grid equations, the space of grid remainders $N(Qp)$ for multipliers through degree 7, and the twelve selected degree-8 multiplier combinations. Call the retained affine row span below grid degree $B$. We count extra equations beyond these rows. Regularity is the first degree filled by the ideal of highest forms of a filtered echelon basis. The affine ideal is unchanged since the original equations remain and each new relation is a combination of their multiples.

For cap $k$ allow any constant combination of $N(Qp)$ for monomials of degree at most $k$, modulo $B$. This definition permits using remaining degree-8 multipliers together with degree-9 ones. It does not impose sparsity or count the work of finding the combinations. It fixes the previous twelve rows and the coordinate system. [pcc:unverified]

The starting degree-8 homogeneous block lacks 21 dimensions. Even after inserting **every** multiplier through degree 8, the same 21 dimensions are missing in the sense that the two nested degree-8 spans have equal rank. No smaller selection can fill degree 8. At cap 9 the full span fills it in every case. The reduced presentations below reach exactly 8. The full cap reaches 7 on 815 inputs and 8 on 76. [pcc:unverified]

## Exact row bound on the panel

Insert all degree-8 and degree-9 remainders into the retained echelon basis. The existing pivot rows remain fixed. Each new pivot has its leading position outside the old pivot set. Let $L$ count new degree-6 pivots. Every case has no new pivot below 6. These are measured hypotheses, not genericity assumptions. [pcc:unverified]

Any selection of $n$ extra relations can be reduced against the old pivot columns. Eliminating lower old pivots cannot change the leading term of a new pivot whose leading column is free. Every nonzero linear combination of these projected full-pool basis rows leads at the largest contributing pivot. Thus selected new pivot positions form a subset of the full new pivot positions. In particular at most $L$ of them have degree 6, and none have lower degree. This accounts for degree falls from arbitrary cancellations before counting products. [pcc:unverified]

Let $a,b,c$ count selected new pivots at degrees 6, 7 and 8. A degree-6 head supplies at most six products in degree 8, one for each quadratic monomial in three variables. The other two degrees supply at most three and one. Higher pivots cannot contribute at degree 8. Therefore

$$
21\le 6a+3b+c\le\min(6n,3n+3L),
\qquad n\ge\max(4,7-L).
$$

The [test](main.rs) also computes the bound by accumulating the largest product counts first. Products can be dependent, so rank checks are needed for sharpness. The following witnesses attained the bound on the fixed panel. [pcc:unverified]

| Available degree-6 rows | Added row degrees | Minimum | Cases |
|---:|---|---:|---:|
| 4–8 | 6, 6, 6, 6 | 4 | 711 |
| 3 | 6, 6, 6, 7 | 4 | 33 |
| 2 | 6, 6, 7, 7, 7 | 5 | 61 |
| 1 | 6, 7, 7, 7, 7, 7 | 6 | 6 |
| 0 | 7, 7, 7, 7, 7, 7, 7 | 7 | 80 |

For example, mask 2047 with fourth coordinate 0 needs four, while mask 7551 with the same coordinate needs seven. Bit $i$ of a mask marks inclusion of node $i$. Both have the same starting deficit. Width and initial deficit alone do not determine the minimum. [pcc:unverified]

## Construction and checks

The [protocol](protocol.txt) fixed the inputs and search strategy before measurement. Reproduce the selective lift, then expand the affine basis through the first sufficient cap. In ascending pivot order, try rows of lowest degree first. Add a row only when its head products increase rank modulo the degree-8 block. If necessary, retry with deterministic linear combinations within the same degree. The first pass attains the bound on 740 cases. The first, second and third mixture passes finish 84, 62 and 5 more. The [CSV](results.csv.gz) records the successful trial, pivot histogram by degree, selected degrees, full and selected deficit profiles, costs and final reference rank. Replaying the fixed elimination order and generator recovers the coefficients. [pcc:unverified]

The direct reference starts at the shared cap-7 span, omits the special twelve rows and uses the last dividing variable for each new grid step. The extension uses the first dividing variable. The test checks rank, inclusion of the expanded basis in the reference, and equality of the complete profiles. For each selected relation it checks reference membership. Finally it inserts only the witnesses into $B$ and verifies the full resulting profile. The paths share grid data, initial remainders and elimination primitives. [pcc:unverified]

## Costs

Totals over 891 inputs start after the common degree-7 cache and affine basis. The first three rows together describe the staged construction. [pcc:unverified]

| Stage | Multiplications | Subtractions | Inversions |
|---|---:|---:|---:|
| Construct and verify the initial twelve | 816,876,368 | 810,992,189 | 188,001 |
| Expand, mix and select additional rows | 2,385,794,839 | 2,375,259,293 | 120,497 |
| Insert selected rows and compute profile | 9,899,621 | 8,560,722 | 74,882 |
| Direct full cap 9 with final profile | 2,476,193,953 | 2,464,096,456 | 135,256 |

With the twelve rows already available, extension and replay use 2,395,694,460 multiplications. Counting their construction brings this to 3,212,570,828, higher than direct filtration in every case. The smaller final presentation costs more to discover from the common starting point. Retaining the full span also gives a lower cutoff on most inputs. [pcc:unverified]

The search charges grid steps, incremental echelon insertion, target block construction, mixtures and attempted homogeneous rank tests. Row normalization charges one inversion and one multiplication per nonzero entry. Cancellation and mixing charge one multiplication and subtraction per nonzero contributing entry. Costs exclude copying, index operations, modular reductions, verification-only membership checks, intermediate reference profiles and duplicate cross-checks. There is no timing claim.

## Reproduction and formal scope

Run `./verify.sh` after the lab checkpoint gate to check the [input hashes](inputs.sha256), Rust results and [axiom log](lean-axioms.txt). Run `python3 report.py` to cross-check prior costs, all row minima and profiles. Use `rsvg-convert -f pdf -o report.pdf report.svg` to regenerate the [PDF](report.pdf). PCC-20261214-349450 records the finite claim pending independent verification. [pcc:unverified]

The [Lean replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49201992884/job/151361477705) checked [three lemmas](Eight.lean). Eight.sumBound compares ordered capacities given an index bound. Eight.four and Eight.scarcity derive the numerical minimum from the counting and product inequalities. The audit records propext, Classical.choice and Quot.sound across the proofs. Formalization is partial. The filtered pivot argument, polynomial product ranks and finite witnesses remain outside Lean. No fresh external kernel replay was run. [pcc:unverified]

The next question is whether degree 7 can be reached with a small extension. The 76 cases that still lack degree-7 directions at cap 9 require a separate interpolation check.
