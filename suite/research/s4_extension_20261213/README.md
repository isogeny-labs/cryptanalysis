# How many rows reach regularity w−2?

Use the 35 S₄ inputs where [one extra row](../s4_direction_20261213/README.md) reached $w-1$. Start **before** that extra row. The candidate pool is the entire next multiplier layer $N(QR_{w-3})$ on the fixed grids over $\mathbb F_{13}$. We count added polynomials after arbitrary constant row operations, with all original rows retained. A row is either a linear combination of the pool modulo the old span or, in the restricted experiment, a single monomial remainder. Each row belongs to the original ideal and preserves its solutions. The regularity measure is the first degree filled by the ideal of the filtered heads. [pcc:unverified]

## Why a small combination can suffice

Set $d=w-2$. Let $B$ be the affine span of the old grid remainders through multiplier cap $w-4$ and let $H$ be the degree-$d$ span of multiples of all its filtered heads. Write $D=\dim R_d-\dim H$. Eliminate **every** old pivot from each candidate, even those below its leading term. This is a linear projection, with kernel $B$, that cannot increase degree. Its outputs have zeros in the old pivot columns, so echelonizing a subset gives exactly the new filtered pivots alongside the old ones. In particular the old and new parts of a degree-bounded sum are each degree-bounded. This follows by comparing their distinct leading positions. [pcc:unverified]

On every tested input, the projected full pool has pivots only in degrees $d+1,d,d-1$. This is checked directly. No subspace can have a pivot below $d-1$, since a nonzero combination of echelon rows has the largest pivot of its contributing rows. Write $L$ for the full count in degree $d-1$ and $G$ for the rank gained modulo $H$ by multiplying those heads by the three variables. [pcc:unverified]

For $n$ selected rows let $h,m,l$ count new pivots in descending degree order. Then $h+m+l\le n$ and $l\le L$. The high pivots contribute nothing in degree $d$. Middle pivots contribute at most one each, and low pivots at most three each. The low contribution is also bounded by $G$, since every selected low head belongs to the full low span. Filling the degree requires

$$
D\le m+\min(3l,G)\le n-h+\min(2l,\lfloor 2G/3\rfloor).
$$

The second inequality uses $\min(2l,G-l)\le\lfloor 2G/3\rfloor$. For arbitrary combinations take $h\ge0$ and $l\le\min(n,L)$. This lower bound concerns the specified layer and base. Larger multiplier budgets or different coordinates could change it. [pcc:unverified]

## Exact minima for combinations

![Rows for the 35 tests](report.svg)

| Width | Cases | Pool | High | Middle | Low | D | G | Minimum combinations | Monomial interval using the common prefix |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 11 | 12 | 45 | 6 | 30 | 9 | 30 | 27 | 12 | 25–36 |
| 12 | 11 | 55 | 5 | 30 | 20 | 30 | 30 | 10 | 20–35 |
| 13 | 12 | 66 | 4 | 29 | 33 | 29 | 29 | 10 | 16–33 |

The capacity bound is attained in **every case**. At width 11, at most nine low pivots exist. Even together they recover only 27 dimensions. Three middle pivots finish the job. This gives a counterexample to always reaching $\lceil D/3\rceil$. At widths 12 and 13, ten rows suffice. Individual monomial rows cannot match any of these minima. [pcc:unverified]

The [Rust test](main.rs) uses the ordered full echelon basis. Try low pivots in increasing index, then middle pivots, retaining rows that increase target rank. On a miss, replace each low candidate by a deterministic mixture of itself and other low rows and try again. The generator starts at 1 for each case and continues across attempts. The first successful trial number is recorded, with zero for the original order. Width 11 needs no mixing. Widths 12 and 13 attain the bound in one or two mixing attempts. Membership is checked by reduction against the entire projected basis. Each reported selection is inserted back into the original span and the full homogeneous profile recomputed through its first zero. The original profile must match [#2781](../s4_collision_20261213/results.csv). The complete pool and all three selected presentations must have their first zero at $d$. [pcc:unverified]

## Why monomial rows cost more

After projection away from the old span, truncate each row first to degree $d+1$ and separately to degrees $d,d+1$. On any subset of $n$ monomials the respective ranks equal $h$ and $h+m$. Lower bounds $a(n),b(n)$ on those ranks therefore give

$$
D\le n-a(n)+\min(2(n-b(n)),\lfloor 2G/3\rfloor).
$$

For each truncation separately, partition the nonzero rows greedily into independent classes of sizes $s_i$. With $z$ zero rows, a rank-$r$ subset has at most $z+\sum_i\min(s_i,r)$ entries. Inverting this inequality gives the first pair of bounds. The [initial replay](initial.csv) gave lower bounds of 15 or 16 monomials. [pcc:unverified]

The stronger test was added **after** that replay. Repeatedly take independent sets, prioritizing the least frequently covered rows with ties by original index. After $k$ sets, sort their incidence counts over all pool rows from smallest to largest. The sum of the smallest $n$ counts is a lower bound on incidences of any $n$-subset. Each set contributes at most $r$ incidences, so divide the sum by $k$ and round up. Maximize over $k$ through the pool size and include the partition bound. Checking all $n$ in the capacity inequality yields the cover bounds in the table. Neither method assumes generic rank. [pcc:unverified]

For upper bounds order monomials by decreasing exponent of $u$, then decreasing exponent of $v$. Prefix success is monotone by inclusion of filtered spans. Binary search finds the first successful prefix. Reverse deletion then tries discarding each index once. When deletion fails it will also fail on any smaller subset containing that index. This proves inclusion minimality, which leaves the global minimum open. At width 11, $t=2,12$ both admit 34 rows after deletion. All other runs retain the whole prefix. The [CSV](results.csv) gives zero-based indices and includes every trial outcome at the case level. [pcc:unverified]

## Choosing a representation

Across the 35 cases, the following counts start with the cap $w-4$ echelon basis and cached lower remainders. The unit is one field multiplication. [pcc:unverified]

| Computation | Products |
|---|---:|
| Full next layer with profile | 65,699,279 |
| Construct the minimum combinations | 68,088,762 |
| Insert already constructed combinations and compute profile | 1,175,399 |
| Search monomials with partition bound and reverse deletion | 187,741,161 |
| Additional coverage audit | 46,615,098 |
| Use the width-specific prefix directly with profile | 30,642,039 |
| Use recorded monomial indices directly with profile | 30,538,456 |

For a single pass on this fixed panel the common prefix per width is a useful choice. Its lengths were fitted on these same inputs. There is no held-out evidence for using those lengths elsewhere. Construction of the shortest presentation already costs more than the full layer in aggregate. Reusing precomputed combinations gives a much smaller insertion cost. The figures exclude modular reductions, inversions, index manipulation, copying, membership assertions and shared setup. They give no wall-clock speedup. [pcc:unverified]

Search charges the target block, all next-layer grid steps, projection, and the rank tests used for the respective selection. Combination search also charges full projected echelonization, measuring the low gain and forming mixtures. Monomial search uses the known capacity parameters from the common study. Its coverage audit is reported separately. Direct prefix and index replay charge only their required grid steps, insertions and profile. The combination replay assumes the actual polynomial rows are available. Rerunning the deterministic construction is necessary to reproduce those rows from the CSV. [pcc:unverified]

## Verification

After the lab checkpoint gate run `./verify.sh`. The scoped workflow also compares the first 21 columns against the first replay. Run `python3 report.py` to check the full costs against [#2793](../s4_direction_20261213/results.csv) and rebuild the figure, then `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf). The [protocol](protocol.txt) and [input hashes](inputs.sha256) pin the comparison. PCC-20261214-8ccaf8 awaits independent verification. [pcc:unverified]

Formalization is partial. The [Lean replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49198469626/job/151350057015) checked [Extension.capacity and Extension.packing](Extension.lean). The first derives the numerical capacity inequality from pivot counts, rank floors and the contribution bound. The second sums the individual independent-class inequalities. Both use propext and Quot.sound according to the [audit](lean-axioms.txt). The projection and rank arguments, incidence sorting and finite calculations remain outside Lean. No fresh external kernel check was run. [pcc:unverified]

The next question is whether the short combinations can be constructed without first reducing the full candidate pool. A useful test would measure how many monomial rows must be examined to produce a presentation of the same minimum size.
