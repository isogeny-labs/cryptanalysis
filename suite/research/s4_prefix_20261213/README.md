# When can we stop reading the next S₄ layer?

The minimum-size presentations from [#2797](../s4_extension_20261213/README.md) can be built from a proper prefix in 23 of 35 cases. All twelve width-11 cases need the entire layer in the prescribed order. On a separate set of 1,157 previously untested inputs, the predicted ordinary prefixes suffice for all 1,000 cases with the same one-dimensional starting gap. [pcc:unverified]

![Ordinary prefixes and minimum combination counts on the original and new grids](report.svg)

## Two different stopping questions

Keep the original grid equations and the filtered remainder span $B$ through multiplier degree $w-4$. Put $d=w-2$. Stream the rows $N(Qp)$ for monomials $p$ of degree $w-3$ by decreasing exponent of $u$ and then of $v$. An ordinary prefix retains all the rows read. A compressed presentation retains only $n$ combinations modulo $B$, with $n$ the minimum established for the entire pool in the earlier study. We ask for the first prefix that can yield regularity at most $d$ in each model. All minima here are relative to this order, base, coordinate system and multiplier layer. [pcc:unverified]

**Ordinary prefix.** Eliminate every old pivot from each row and insert the result into an echelon basis ordered by total degree. At each new pivot of degree $e\le d$, append all products of its highest form with monomials of degree $d-e$ to the target block, initially the degree-$d$ products from the old basis. Stop at full rank. Old and new leading positions are disjoint, so a combination of basis rows has the largest contributing leading position. Thus every obtainable head at each degree is spanned by basis heads at that degree. The block is exact and grows monotonically. Full rank at $k$ and a deficit at $k-1$ certify the first sufficient prefix. Full rank at zero needs no predecessor. [pcc:unverified]

**Minimum combinations.** Let $D$ be the initial deficit at $d$, $L_k$ the number of new pivots of degree $d-1$, and $G_k$ the rank gained by multiplying their heads by the three variables modulo the initial block. The original 35 cases have no deeper new pivot, checked at every insertion. The [capacity inequality](../s4_extension_20261213/README.md) gives a necessary condition for $n$ combinations from prefix $k$,

$$
D\le n+\min(2\min(n,L_k),\lfloor 2G_k/3\rfloor).
$$

Indeed if $l$ selected pivots are low they supply at most $\min(3l,G_k)$ directions, and at most $n-l$ others can contribute. Also the ordinary prefix must already suffice. The first prefix passing both tests gives a lower bound. Starting there, take low then middle pivots in insertion order, retaining a row when its products increase the rank. On a miss, try deterministic mixtures of low rows. A failed search alone gives no impossibility proof. In all 35 cases a witness exists at the lower bound. The code checks membership by reduction and inserts the selected polynomials into the old basis from scratch to verify their regularity. [pcc:unverified]

| Width | Inputs | Full pool | First ordinary prefix | First prefix for minimum size | Rows kept |
|---:|---:|---:|---:|---:|---:|
| 11 | 12 | 45 | 36 | 45 | 12 |
| 12 | 10 | 55 | 35 | 45 | 10 |
| 12 | 1 | 55 | 35 | 46 | 10 |
| 13 | 12 | 66 | 33 | 43 | 10 |

The outlier at width 12 is $t=9$. It used the first mixture at prefix 46. Every other case used the unmixed pivots. The successful presentations all reached exactly $d$. These are counts of rows processed before construction, distinct from the number ultimately kept. [pcc:unverified]

## Prospective test of the ordinary prefixes

The [protocol](protocol.txt) was committed in 8239437f5 before measuring new grids. Use the same $a=b=1$ quartic over $\mathbb F_{13}$ and every fourth coordinate. Excluding the original subset $\{0,\ldots,w-1\}$ leaves 77 new width-11 and 12 new width-12 subsets. There is no new width-13 subset. Each grid contains every multiset of three entries from the chosen subset. Bit $i$ of the CSV mask indicates inclusion of field value $i$. The generalized generator replaces the node index with the sorted node value in the [grid construction](../s4_shared_grid_20261212/README.md). On the original subsets it must reproduce the exact old generators. [pcc:unverified]

The primary group uses the initial deficit of one in degree $w-1$. The predicted prefixes 36 and 35 work in all 879 and 121 primary cases respectively. In 997 they are shortest. Three need one row less, namely $(w,\mathrm{mask},t)=(11,3839,6),(11,7677,10),(12,7679,0)$. This refutes exact prediction from width and gap alone. [pcc:unverified]

Of the remaining 157 cases, 13 need a longer prefix, all at $t=7$. At width 11, mask 4079 requires 38 rows. At width 12, mask 8063 requires 39 rows, while the other eleven new subsets at $t=7$ require 36. In particular, removing 7 from the field gives mask 8063. There the fixed prefix reaches regularity 11 and the full layer reaches 10. All 1,157 full layers reach exactly $w-2$. The separation by $t$ is a post hoc observation. These are exhaustive results for the specified new subsets of this one field and polynomial family. [pcc:unverified]

## Costs and verification

Incremental field multiplications start after building the old echelon basis and caching its normal forms. The columns are alternative computations. [pcc:unverified]

| Inputs | Fixed prefix with profile | Stop at full target rank | Full layer with profile |
|---|---:|---:|---:|
| Original 35 | 30,642,039 | 31,908,436 | 65,699,279 |
| New primary 1,000 | 749,871,861 | 772,126,692 | 1,110,772,764 |

Building the minimum combinations on the original 35 cases costs 47,345,331 products plus 1,027,202 to reinsert them and check the profile. At width 11 alone, construction costs 12,583,776 against 12,154,734 for the full method. The savings are concentrated at widths 12 and 13. The earlier full-pool combination search used 68,088,762 before profile verification. Ordering and mixture trials also differ, so this comparison does not isolate the effect of early stopping. [pcc:unverified]

Fixed and full costs include grid steps, inserting raw remainders, and all homogeneous blocks through the first zero. Stopping charges steps, projection, elimination and just the target block through the first success. Compression adds a separate low-product block and the attempted mixtures and rank tests. The run continues after recording each cost to check all methods. Costs exclude assertions, index shifts, modular reductions, copying and inversions. They measure field multiplications only. The fixed prefix is cheap here but can miss outside the primary group. Continuing until the rank certificate holds handles all observed exceptions. [pcc:unverified]

The [Rust test](main.rs) compares both sides of each ordinary stopping boundary with fresh filtration of the raw rows and checks fixed and full profiles. These checks share the grid steps and rank primitives. Original costs and ordinary prefix lengths must match [the previous data](../s4_extension_20261213/results.csv). The [compressed CSV](results.csv.gz) records initial gap at $w-1$, gap at $w-2$, fixed and first lengths, regularities and costs. Lower and compact are the minimum-size search lower bound and successful prefix length. Low and gain record $L_k,G_k$ there. Compact fields are zero on new inputs where the minimum-size search was outside the protocol. The finite claim PCC-20261214-546272 awaits independent verification. [pcc:unverified]

Recover the original CSV with `gzip -dc results.csv.gz`. Its digest matches the attestation at commit 0a585c2c6. After the lab checkpoint gate, run `./verify.sh` to verify the [input pins](inputs.sha256), results and axiom log. Run `python3 report.py` to check panel membership and regenerate the summaries and figure, followed by `rsvg-convert -f pdf -o report.pdf report.svg` for the [PDF](report.pdf).

Formalization is partial. The [Lean job](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49199280917/job/151352731873) checked [Prefix.first and Prefix.compact](Prefix.lean). The first assumes monotone membership, a full prefix and a missing predecessor vector or a zero prefix. The second assumes monotone feasibility, a necessary capacity bound violated before the witness, and feasibility at the witness. For the latter take capacity zero whenever the ordinary block is deficient since $D>0$ on the 35 inputs. Both use propext and Quot.sound in the [audit](lean-axioms.txt). Establishing the polynomial hypotheses, computing ranks and verifying the finite witnesses remain outside Lean. No external kernel replay was run. [pcc:unverified]

A next question is whether changing the monomial order can expose low pivots sooner. The width-11 cases offer a strict test because the present order consumes every candidate there.
