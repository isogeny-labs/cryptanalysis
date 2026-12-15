# Regularity four with 22 shared equations

**Four common cubics and eighteen common quartics suffice alongside the parameter rows on every fiber.** All 20 exported systems in seven variables have exact regularity four. The 105 common quintics of [#2871](../multiset_seven_five_20261214/) can be removed. The new lists have 32 to 51 equations per fiber including the common rows. [pcc:unverified]

| Parameters t | Sites | Minimum parameter rows | All minimum degree patterns |
|---|---:|---:|---|
| 0, 1, 5, 10, 12 | 56 or 57 | 28 | 28 cubics |
| 2, 3, 6, 9 | 26 or 27 | 10 | 8 quadratics and 2 cubics, or 7 quadratics and 3 cubics |
| 4, 8, 11 | 55 | 29 | 29 cubics, or 28 cubics and the original quartic |
| 7 | 42 | 27 | 1 quadratic and 26 cubics |

Minimum here requires the entire relation space through degree four in a single linear span of monomial multiples with product degree at most four. It is a minimum for parameter rows relative to the specified shared graph, without a claim that 22 is minimal for the common part. Highest-part regularity alone is a weaker requirement. [pcc:unverified]

## Using the equations

Take [common4.json](common4.json) with either the [primary rows](equations.json) for t or its [alternative](alternatives.json) where present. Each basis entry is a sorted list of zero-based variable indices denoting their product, with the empty list denoting one. The variables are elementary u,v,r followed by the four draw7 coordinates of [#2868](../multiset_grid_degree_20261214/). Each common rule is its head word minus a coefficient vector on the basis. Each cuts vector is set to zero. Missing trailing coefficients are zero. The normal field is a control and is excluded. If elementary_quartic is nonempty, append it as one equation in u,v,r in increasing degree through four and lexicographic order on nondecreasing factor lists within each degree. Work modulo 13. [pcc:unverified]

## The degree-four rank problem

Let A be the algebra of functions on all 455 sorted triples over F13. Let E(d) be the images of polynomials of degree at most d in the seven coordinates. The dimensions through four are 1, 8, 36, 116 and 280. The 22 selected common rows span the degree-four ambient kernel of dimension 330−280 = 50 under the stated multiplier rule. This follows from [#2869](../multiset_grid_generators_20261214/) and is checked again directly. [pcc:unverified]

For the symbolic summation input q, let J = qA. By pointwise division off the zeros, J consists exactly of functions vanishing on its fiber. We use the [#2870](../multiset_seven_cuts_20261214/) coefficient elimination on the ambient multiplication table. Pivots in the first dim E(d) columns give a basis of J intersect E(d) when eliminating from the last column down. No target sites or fiber sizes are supplied to synthesis. Full coefficient multiplication and rank elimination still reveal the fiber size and enough information to recover the zero set. [pcc:unverified]

The target now is J intersect E(4). For a fiber of size n this has dimension m = 280−n, since even E(3) restricts surjectively by the checked ranks. Each equation of degree e with image a contributes a E(4−e) modulo the common kernel. These blocks must span the target, and spanning it suffices for full recovery. [pcc:unverified]

## Why the small fibers need ten rows

There are no affine directions in J. Let Q = J intersect E(2), b = dim Q and s = dim span(Q E(2)). A minimal list has independent quadratic images since dependent ones give redundant blocks. For r quadratics, c cubics and d quartics, a necessary inequality is [pcc:unverified]

    m ≤ min(s, 36 r − C(r,2)) + 8 c + d,     r ≤ b.

Each pair of quadratic images gives a dependency by using one as the multiplier of the other with opposite signs. These dependencies are independent, since a linear combination vanishing in each multiplier slot is a scalar relation among the independent quadratic images. The second restriction, s, applies simultaneously to **all** choices of quadratic rows. Both ranks and the attainable patterns are in the [audit](audit.csv). [pcc:unverified]

For n = 26 or 27, b is 10 or 9 and m is 254 or 253 respectively. Eight quadratics have a pair bound of 260, but the entire quadratic product space has rank just 242 or 241. All 256 original trials failed, and the measured rank of that whole space proves why. The missing twelve directions require at least two nonquadratics. With at most ten rows, six or fewer quadratics supply at most 36 × 6 + 8 × 4 = 248 even ignoring pairs. Seven quadratics give at most 231 by the pair bound, so three cubics are necessary. Eight quadratics require two cubics since a cubic and a quartic together add at most nine. Both ten-row patterns succeed. [pcc:unverified]

At t = 7 the one available quadratic direction gives 36. Without the quadratic even 27 cubics give at most 216. With it, 25 cubics only reach 236. The target of 238 forces 27 rows including the quadratic and 26 cubics, since 36 + 25 × 8 + 1 = 237. For the other fibers b = 0, so at least ceil(m/8) rows are needed. At m = 223 or 224 every one of the 28 rows must be cubic. At m = 225 a single quartic can replace one of 29 cubics. The verifier enumerates every pattern satisfying the bound at the first feasible count and matches the exported witnesses. [pcc:unverified]

## Exact ideals after dropping the quintics

The independent check expands each truncated system in all 330 monomials through four. The resulting span has rank 330−n, all rows vanish on the fiber, and direct Sylvester determinants give the same n sites with evaluation rank n. Hence every relation through four is in the generated ideal. Each quartic monomial agrees on the fiber with a polynomial through degree three, so its difference is one of these relations. Multiplication permits reduction of an arbitrary higher monomial to smaller degree. A polynomial vanishing on the fiber therefore reduces to a vanishing polynomial through three, already in the ideal. This proves equality with the full fiber ideal, including reducedness and absence of extraneous components. The proof does not assume that the truncated common equations alone present the entire grid. [pcc:unverified]

Direct homogeneous elimination gives rank 210 of 210 at degree four and only 32 to 62 of 84 at degree three. A full layer stays full in every higher degree. Thus the first full degree is exactly four in each case. [pcc:unverified]

## Costs and verification

Across the thirteen primary systems, counting shared rows once, [#2871](../multiset_seven_five_20261214/audit.csv) used 127 + 126 = 253 rows and 46,158 + 11,933 = 58,091 terms. Here the counts are 22 + 294 = 316 rows and 2,004 + 29,016 = 31,020 terms. Retaining the original quartic on t = 4, 8, 11 reduces the latter total to 30,793. At cutoff four the old primary blocks gave only 96, 108 or 170 directions. The new blocks give 223 to 254. These counts concern this finite representation and imply no runtime comparison. [pcc:unverified]

Synthesis still builds the full common table and seven 455-square action matrices. Computing J uses 5,902 matrix actions and checking Q E(2) adds 1,365. The [search](search.csv) used 76,874 further actions across 278 trials, including 71,680 for the initial eight-quadratic failures. The full total is 84,141 versus 17,325 in #2871. Skipping only those provably impossible trials leaves 12,461. These are action counts excluding elimination. Two of the 22 subsequent trials failed. In mixed.csv the count and terms columns omit the fixed quartic where present. The audit includes it. [pcc:unverified]

Run `./replay.sh` locally with the lab wrappers or use the focused workflow. Pass a fresh directory to retain all generated files. Parent hashes bind the sources and certificates. The independent verifier checks ambient identities, direct site determinants, all candidate ranks, full relation matrices, highest layers and the comparison with degree five. [SevenFour.lean](SevenFour.lean) proves the minimum pattern implications from rank bounds and the induction from cutoff membership and degree lowering to full ideal membership. The finite ranks and polynomial arguments remain outside Lean. [pcc:unverified]

PCC-20261214-2309bb awaits independent verification. [pcc:unverified]
