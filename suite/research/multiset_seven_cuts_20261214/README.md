# Two to four equations per summation parameter

**Keep the same 127 seven-variable graph equations for all thirteen F13 fibers.** The [replacement equations](equations.json) attain the exact minimum count for complete recovery in one degree-six span on this graph. The original quartic defines the right fiber by itself, but its allowed multiples supply only 36 of the required 398–429 directions. Rewriting the same function as a cubic raises that rank to 116. [pcc:unverified]

| Parameter t | Fiber size | Quadratic dimension | Minimum replacement | Extras with quartic fixed | Extras with cubic fixed |
|---|---:|---:|---|---:|---:|
| 0, 1, 4, 5, 8, 10, 11, 12 | 55–57 | 0 | 4 cubics | 4 | 3 |
| 2, 9 | 26 | 10 | 2 quadratics | 2 | 2 |
| 3, 6 | 27 | 9 | 2 quadratics | 2 | 2 |
| 7 | 42 | 1 | 1 quadratic and 2 cubics | 3 | 2 |

Here a span takes all monomial multiples of the supplied rows whose product degree is at most six, followed by linear combinations. Full recovery means every polynomial of degree at most six vanishing on the fiber. Minimum counts concern this requirement with the common graph fixed. A single defining equation suffices for unrestricted ideal generation relative to the graph. The displayed replacement lists still have highest-part regularity six. No solver speedup is inferred. [pcc:unverified]

## Construction without a target site list

Use the four cubics of draw7 in [#2868](../multiset_grid_degree_20261214/) after the elementary coordinates u,v,r on sorted triples of F13. Let A be the whole 455-dimensional function algebra. Let E(d) denote the images of words through degree d. Their dimensions for d from zero to five are 1, 8, 36, 116, 280 and 455. The graded monomial basis B uses the first independent evaluation columns. The selected common rows from [#2869](../multiset_grid_generators_20261214/) span the 1,261 ambient relations through six under the same multiplier rule. This lets us work entirely in A for the missing directions. [pcc:unverified]

Before introducing parameters, build the shared table through degree six. Convert the 35 symmetric orbit sums with individual exponents through four to elementary words of degree at most four by subtracting lexicographic leaders. The leaders of u^a v^b r^c have exponents (a+b+c,b+c,c) and coefficient one. The Rust stage checks symmetry and exponent bounds of the fixed symbolic resultant from s4_powergrid and applies this map. In the lifted algebra the entire 35-dimensional elementary space fits in E(3), verified by rank. Each of the thirteen inputs lies outside E(2). [pcc:unverified]

For a parameter let q be the resulting function. Read only the common reduction table and symbolic coefficients. Obtain the seven variable multiplication matrices by looking up each variable times a basis word. Multiply q along basis prefixes to form the 455 products qB. Descending column pivots give a basis of J = qA. The pivot rows with last nonzero index below dim E(d) span J intersect E(d), since coefficients on all higher pivots must disappear in descending order. Track the same operations on the multipliers to certify each row through degree three as q times an explicit element of A. [pcc:unverified]

Draw linear combinations from the quadratic and cubic spaces under the [protocol](protocol.txt). Test each proposed block by multiplication in A, starting at the count lower bound. The [trace](search.csv) includes all 56 trials, of which 43 failed to reach the required rank. The four quadratic pairs succeeded on trials 9, 25, 10 and 3 for t = 2, 3, 6 and 9 respectively. All other parameters succeeded on trial one. [pcc:unverified]

## Why the counts are sharp

In the full function algebra, J consists exactly of functions vanishing where q vanishes. Divide by q off its zero set and extend arbitrarily on the zeros. Thus m = dim J is 455 minus the fiber size. Since E(5) is all of A, every missing direction has a representative through six. Modulo the common span, an equation with image a and degree e contributes precisely a E(6−e) for e at most six. Extra equations of higher degree contribute nothing. All selected products lie in J. Reaching rank m therefore proves full recovery and equality of the generated fiber ideal, including the absence of extraneous components. [pcc:unverified]

There are no nonzero affine functions in J. Write b for the dimension of J intersect E(2). For any k fiber-vanishing equations, at most min(k,b) independent quadratic directions can contribute blocks of dimension at most 280. Dependent quadratics add no directions beyond those independent blocks, and degrees three or higher contribute at most 116 each. Thus rank is bounded by 116 k + 164 min(k,b). This upper bound is 348 for three rows when b = 0, 396 for two when b = 1, and 280 for one otherwise. All fall strictly short in the relevant groups. The [results](results.csv) meet the resulting lower counts. [pcc:unverified]

The [audit](audit.csv) also fixes either the quartic or its cubic rewrite and tries the selected list without its last row. If the shortened list fails, the full list suffices. Adding 36 or 116 to the bound for extras rules out all smaller counts except one quartic case. At t = 7 the unique quadratic direction a, scaled as in the first selected row, satisfies q = 4 a². The 36 quartic directions already lie inside a E(4). With two extras, using that quadratic gives at most 280+116 = 396 directions and omitting it gives at most 36+232 = 268. Both miss 413. Keeping the cubic instead permits two extras there. [pcc:unverified]

The common degree-five highest-part quotient has dimension 455−280 = 175 by the ambient cutoff property. Each quadratic adds at most 116−36 = 80 directions to that layer, and each cubic at most 36−8 = 28. The replacement lists add at most 160, 136 or 112. They cannot fill degree five, while the common equations fill six. [pcc:unverified]

## Cost and information exposed

The shared setup uses the full grid, 1,716 monomials through six, and 1,261 direct reductions. The selected common graph has 46,158 terms. The implementation uses the larger table for arithmetic and allocates seven 455-square action matrices (1,449,175 field entries). For all thirteen parameters symbolic expansion counts 12,219 multiplications and 14,210 additions, plus 14,455 of each for orbit translation. These counts exclude all linear algebra. [pcc:unverified]

The thirteen ideal constructions require 5,902 matrix actions and thirteen eliminations on 455-square product tables with multiplier tracking. The search uses 95 quadratic and 34 cubic blocks, hence 95 × 279 + 34 × 115 = 30,415 further actions and 56 rank tests. The 43 final equations have 3,906 terms in B. The raw quartics use 420 elementary terms and the normalized cubics 664 basis terms. The quartic deficits range from 362 to 393. [pcc:unverified]

Construction does not enumerate the target zeros or build a target quotient. It does compute the full principal ideal and thus exposes the fiber size and enough information to recover all zeros by evaluation. The certificates expose explicit multipliers. This is substantial target-dependent preprocessing on a small split algebra. [pcc:unverified]

## Replay and proof map

Run `./replay.sh` with the lab wrappers or use the focused workflow. Give a fresh output directory to retain all files. In common.json, basis entries are nondecreasing zero-based coordinate lists and each rule is a head and an expansion to subtract. In [equations.json](equations.json), cuts are the replacement rows and normal is the cubic baseline. Both use B order with trailing zeros omitted. Use the first extra or extra_cubic rows from the audit when retaining the corresponding baseline. The binary cuts and normal rows have 455 bytes each. In flag.bin each of the 914 low rows is followed by its 455-byte multiplier. [pcc:unverified]

The verifier independently computes Sylvester determinants on all 455 sites, checks the graph identities and selected ambient span, recomputes the restricted dimensions, checks all ideal identities, replays every candidate and tests ranks with forward site pivots. [SevenCuts.lean](SevenCuts.lean) proves pointwise ideal membership under field laws, the block bound given the rank inequalities and the arithmetic lower counts. The graph reduction, finite certificates and highest-part argument remain outside Lean. The normalized and mandatory baseline controls were added after the initial lower-degree observation. [pcc:unverified]

PCC-20261214-fda717 awaits independent verification. [pcc:unverified]
