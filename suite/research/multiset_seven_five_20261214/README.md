# Regularity five on all thirteen summation fibers

**The same seven variables and 127 common equations now give exact regularity five on every F13 fiber.** The price is 5, 10 or 12 parameter equations. These counts are minimal for recovering every relation through degree five in a single span of degree-bounded multiples. All degree patterns at these minima have explicit witnesses. The comparison is against the [degree-six lists of #2870](../multiset_seven_cuts_20261214/). [pcc:unverified]

| Parameter t | Sites | #2870 rows | Minimum rows here | Primary degrees | Other possible degrees |
|---|---:|---:|---:|---|---|
| 0, 1, 4, 5, 8, 10, 11, 12 | 55–57 | 4 | 12 | Twelve cubics | Eleven cubics and one quartic |
| 2, 3, 6, 9 | 26–27 | 2 | 5 | Five quadratics | Four quadratics and one cubic |
| 7 | 42 | 3 | 10 | One quadratic and nine cubics | None |

For fewer stored terms among the exported choices, take the [alternatives](alternatives.json) retaining the literal quartic in the first group and the [primary rows](equations.json) in the other two. This uses 11,327 terms across the thirteen parameters. The primary lists alone use 11,933. The old lists used 3,906. There is no support optimality or runtime claim. [pcc:unverified]

## The rank problem

The common algebra A consists of all F13-valued functions on the 455 sorted triples, in the draw7 presentation of [#2869](../multiset_grid_generators_20261214/). Write E(d) for the images through total degree d in the seven variables. Their dimensions through five are 1, 8, 36, 116, 280 and 455. The 127 common equations recover the full ambient kernel at every cutoff through six. At five the kernel has dimension 792−455 = 337. [pcc:unverified]

Given the symbolic resultant q, its principal ideal J is all functions vanishing on its zero fiber by pointwise division elsewhere. Write m for its dimension, 455 minus the fiber size. Complete single-span recovery at cutoff five is equivalent to spanning J by blocks a E(5−e), one for each added row with degree e and image a. Indeed the common span already gives the kernel of evaluation, and E(5) = A. Equality implies the exact fiber ideal as well, since the common quotient is the full function algebra. This count problem imposes a stronger requirement than generating the ideal alone or filling its highest layer. [pcc:unverified]

Construction uses the pinned symbolic and ambient stages of #2870. Descending elimination of q times the basis of A gives J intersect E(d) by retaining rows with pivots inside E(d). No site labels, zero sets or counts for the target are used in synthesis. The computed ideal reveals its dimension and determines its zero set. The verifier checks these spaces separately by restricting the evaluation columns to the zeros of the direct Sylvester determinants. There are no affine directions. The quadratic space Q has dimension b equal to 0, 9, 10 or 1, depending on the fiber. [pcc:unverified]

## Why four quadratics cannot suffice

A quadratic supplies at most 116 dimensions and a cubic at most 36. Four quadratic blocks have 464 slots before dependencies. On each fiber multiplication Q ⊗ E(1) → E(3) has rank 8b, namely 0, 72, 80 or 8. The independent audit evaluates all these products. This injectivity forces **eight independent relations per pair** of independent quadratic equations. [pcc:unverified]

Take r independent quadratic images a_i. For every alternating array of affine functions l_ij, put the sum of a_j l_ij over j into multiplier slot i. These entries belong to E(3). The resulting block combination vanishes because a_i a_j = a_j a_i and the off-diagonal terms cancel. If the multiplier tuple itself is zero, injectivity on Q ⊗ E(1) forces every entry in each row of the array to vanish. Thus the kernel contains a copy of a space of dimension 8 C(r,2). This argument holds for any independent choice in Q. [pcc:unverified]

A minimal list has no dependent quadratic images since their blocks would be redundant. It has no zero-image rows or equations above degree five either. For k rows, with r quadratics and all other degrees at least three, the necessary condition is [pcc:unverified]

    m + 8 C(r,2) ≤ 116 r + 36 (k−r),    r ≤ b.

For t in {2,3,6,9}, four quadratics can reach at most 464−48 = 416, below 428. Four rows with fewer quadratics give at most 384 even ignoring dependencies. Five rows need at least four quadratics because three and two cubics give at most 420. Four quadratics plus a quartic give at most 424, so the fifth must be quadratic or cubic. [pcc:unverified]

At t = 7, one quadratic and eight cubics give at most 404, below 413. Ten cubics without a quadratic give at most 360. Replacing even one of nine cubics by a quartic alongside the quadratic caps rank at 412. On the eight fibers with b = 0, eleven cubics give at most 396, below 398. Of twelve rows, two quartics leave at most 376 dimensions, and even a single quintic leaves at most 397. This exhausts all minimum degree multisets. [pcc:unverified]

## Witnesses and exact regularity

Every listed pattern reached m on the first trial. [Search](search.csv) records the number of sampled rows and their product span rank. In the exploratory quartic extension, the fixed quartic contributes an additional block of eight products, so the eleven sampled rows in [mixed](mixed.csv) have total equation count twelve. [Audit](audit.csv) counts the fixed equation and its elementary terms too. The mixed choices at t in {2,3,6,9} use five sampled rows. [pcc:unverified]

The independent audit forms the homogeneous multiples of the highest parts of the actual equations, including the common rows. It recomputes their ranks in the full degree-four and degree-five layers. All 25 systems fill all 462 monomials at five. Degree four has ranks 123, 130, 131, 159 or 176 out of 210. Since filling persists under multiplication, the first full degree is exactly five. Equivalently, recovery through five fills its top layer because the fiber already has full function rank in E(4). This latter fact is also implied by the full restricted cubic ranks in #2870. [pcc:unverified]

## Setup and comparison

The shared graph still uses 46,158 terms. Setup builds the direct table and seven 455-square action matrices. Symbolic translation and the 5,902 matrix actions forming the thirteen principal ideals are unchanged from #2870. The affine product checks add 273 actions. The 21 quadratic and 105 cubic rows in the primary lists take 6,090 more, and testing the other patterns takes 5,060, reusing the eight quartic products per eligible fiber. Thus 17,325 actions cover setup of the principal ideals and both searches including the affine checks, versus 36,317 in the prior search including its failed trials. These counts omit elimination and are specific to the recorded trials. [pcc:unverified]

Across the thirteen parameters the primary equation count increases from 43 to 126. The old cuts at cutoff five reach ranks 144, 224 and 186 respectively in the three groups above. At six the old cuts reach m, as checked again here. The one-degree gain applies to these seven-coordinate systems on the fixed finite grid. [pcc:unverified]

## Replay and proof map

Run `./replay.sh` with the lab wrappers or use the focused workflow. An optional new directory retains the outputs. The pinned parent source supplies shared multiplication and symbolic expansion. The common graph, low-degree flags, multipliers and symbolic inputs match the prior hashes. In common.json the basis lists zero-based coordinate words, and each common rule is a head and its expansion to subtract. The cuts arrays use this basis with trailing zeros omitted. Ignore the normal control in the primary file. In the alternatives append the nonempty elementary_quartic array as a polynomial in the first three variables, ordered by increasing degree then lexicographic nondecreasing factor lists through four. [pcc:unverified]

Python checks the graph, direct determinant values, ideal certificates, affine products, all draws, viable pattern enumeration, bounded spans and highest layers. [SevenFive.lean](SevenFive.lean) checks alternating-array injectivity given multiplication injectivity, the arithmetic minimum given the dimension inequalities, the four-quadratics obstruction with an extra quartic and the first-full-degree implication. The rank computations, cancellation and dimension arguments remain outside Lean. [pcc:unverified]

PCC-20261214-f412ed awaits independent verification. [pcc:unverified]
