# A five-fiber projection forces half a row

The [25 prescribed entries](fixed.txt) pass their individual interpolation checks on the thirteen split F13 summation fibers. **They cannot extend to a dictionary of 57 scaled singleton forms.** Even after dropping all degree constraints on the other 32 entries, the memberships on fibers 0, 1, 5, 7 and 12 force an integer count X to satisfy 2X = 1. The fractional allocation below attains X = 1/2. [pcc:unverified]

The prefix comes from the search for 37 degree-ten entries. It uses common supports 9, 14, 17 and 19, fifteen further lows serving seven large fibers and six rows serving all thirteen. These counts occur in the [ledger](../multiset_support14_20261214/ledger.csv). Other choices of sites with those counts remain open. The global minimum stays **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, regularity two and 15,005 equation terms. [pcc:unverified]

## The count

The first field on each line is a fiber mask with bit i for fiber i. The other fields are site indices in the sorted determinant table. The [checker](test_half.py) regenerates the sites and tests every required nonzero height against the span of the required zeros using the [direct evaluation routine](../multiset_residual_completion_20261214/test_residual.py). It uses degree at most nine for the first 19 entries and ten for the last six. Fewer than thirteen indicated sites per row suffice for simultaneous nonvanishing over F13. [pcc:unverified]

Restrict membership masks to G = {0, 1, 5, 7, 12}. Each site has original mask t within G and a free subset after the prefix. In a remaining row with selection mask s, an indicated site supplies the whole nonempty block a = s ∩ t. The blocks partition s. At each site the blocks used in different remaining rows are disjoint and partition its free memberships except for omissions. Exactly one free membership per fiber must be omitted. The remaining skip counts in the displayed order of G are 0, 0, 1, 2 and 1. [pcc:unverified]

Let X count remaining blocks with t = a = {1, 5}, encoded by mask 34. Each such block supplies both fibers in a single row. A row contains at most one. [pcc:unverified]

## Two budgets

On the triple {1, 5, 12}, each of 58 sites meeting at least two fibers has weight six divided equally over its memberships there. At most nine units are omitted. A row carries at most six units, since two subsets of size at least two intersect inside a triple, and a row selecting two or fewer fibers gets at most three units from each. Thus each row carries at least 348 − 9 − 56·6 = 3. In particular each row selects a fiber of the triple, and a site meeting the whole triple cannot supply just one of those fibers in a row. That would give only two units. See the [omission argument](../multiset_omissions_20261214/README.md). [pcc:unverified]

For each [schedule](prices.json), assign price p(t,a) to a block and a miss price to each skipped fiber. Unlisted prices vanish. Enumerate partitions of every possible s meeting the triple and minimize each block price over t with s ∩ t = a. Every row costs at least one including skips. Independently maximize at each site over subsets of its free mask and partitions of those subsets, excluding the forbidden single hit on the triple. Include a drop price for each omitted membership and subtract the adjustment x per counted block. [pcc:unverified]

Sum these site maxima, add the known skip charges and subtract one drop price per fiber to obtain B. Restoring the adjustments gives 32 ≤ B + xX. [pcc:unverified]

| B | x | Necessary inequality |
|---:|---:|---|
| 31 | 2 | 1 ≤ 2X |
| 33 | −2 | 2X ≤ 1 |

## Why integrality matters

The [doubled witness](twice.txt) uses integer multiplicities in half units. After the multiplicity, R records a row mask and a partition, S an original site mask, its nonempty free subset and a partition of the used part, and L a row mask, site mask and block. The checker verifies both block totals against the links, all row and site counts, skips and omissions. Dividing by two gives a fractional solution to precisely these projected allocation constraints. It does not provide polynomial forms. [pcc:unverified]

Run `./replay.sh` here for a solver-free replay with five corruption controls. Run `lean HalfCount.lean` and compare the output with [lean-axioms.txt](lean-axioms.txt). Lean checks the weight bound, budget arithmetic and integer contradiction. The finite partitions, determinant calculations and witness checks run in Python.
