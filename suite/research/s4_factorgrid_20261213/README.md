# S₄ tables from coprime factors of degree two and three

**The largest quartic elimination drops from 455 columns to 12.** On the 39 [matched inputs](costs.csv) this uses 13,756,969 products including formation, below the 42,012,667-product cached budget from [#2842](../s4_powergrid_20261213/cache.txt). It also beats each independent width-12 and width-13 emission of #2842. The [constructor](blocks.rs) receives a nonempty 13-bit node mask and a parameter $0\le t<13$. It computes the same compact 1,596 equations as [#2844](../s4_associators_20261213/README.md) over $\mathbb F_{13}$ without evaluating triples or using their zero set or quotient dimension as input. [pcc:unverified]

## Factor first, then take invariants

Partition the sorted nodes into adjacent pairs. At odd widths greater than one keep a final triple instead of a pair and a singleton. Widths one through three remain intact. Write $h_i(T)$ for the monic product of the linear factors in group $i$ and $h=\prod_i h_i$. The $h_i$ are pairwise coprime. The Chinese remainder theorem in each variable decomposes the ordinary tensor cube modulo $h$ into the product of [pcc:unverified]

$$R_{ijk}=\mathbb F_{13}[x,y,z]/(h_i(x),h_j(y),h_k(z))$$

over **ordered** labels. Permuting variables also permutes the factors of this product. Invariant families are determined by the components with $i\le j\le k$. Such a component must be fixed by the subgroup $H$ permuting positions of equal labels. Conversely, transport it to every ordering. Two transports differ by an element of $H$, so they give the same result. This constructs inverse algebra maps between the symmetric grid algebra and the product of $R_{ijk}^H$ over sorted labels. It also explains why averaging all six permutations inside a component with unequal labels would be wrong. [pcc:unverified]

Use monomials whose exponents are below the three corresponding factor degrees, sorted only within equal-label runs. Their $H$-averages are a basis since the ordered monomials form a permutation basis and $|H|$ is 1, 2 or 6, invertible in the field. If group $b$ has size $s_b$ and occurs $k_b$ times, the dimension is $\prod_b\binom{s_b+k_b-1}{k_b}$. The sum is $\binom{w+2}{3}$ by counting multisets. Three equal labels give at most 10. Two equal labels give at most $6\cdot2=12$ when the triple is repeated and $3\cdot3=9$ when a pair is repeated. Three distinct labels give at most $2\cdot2\cdot3=12$. [pcc:unverified]

## From local images to one canonical table

The [parent resultant](../s4_powergrid_20261213/quartic.rs) is symmetric. First reduce it modulo the three local monic polynomials, retaining its ordered tensor coefficients. Multiply this remainder by one monomial representative and reduce again. Collect terms by sorting exponents only inside equal-label runs. This gives the row in the averaged basis because multiplication by an invariant commutes with the subgroup average. The same argument applies to $u=x+y+z$, $v=xy+xz+yz$ and $r=xyz$. The univariate reductions strictly lower an exponent at each replacement. [pcc:unverified]

The principal image of the quartic $Q$ in a product is the product of its component images. Indeed, any family of local multiples lifts by taking the family of multipliers. Therefore the direct product of local quotients is exactly the ordinary grid quotient modulo $Q$. Apply the [#2845 elimination](../s4_powergrid_20261213/main.rs) to each local image. Project the three elementary actions onto its free columns, then propagate the class of 1 to all ordinary monomials through degree 16. Induction on degree proves that each vector represents its monomial. Empty local quotients contribute zero coordinates. Concatenation gives global coordinates without reconstructing any Chinese remainder idempotents. [pcc:unverified]

The [57 slots](../s4_homogeneous_20261213/block.txt) span every quotient by [#2842 restriction](../s4_allsets_20261213/README.md). The first independent slots in input order are unchanged by an invertible change of quotient coordinates. All slot products lie in the propagated range, and their coordinates in this retained basis are unique. Thus the global coordinate map and right sides agree with #2845 on every mask and parameter. The 12-column bound applies to the quartic images. Selecting a global basis still uses up to 57 slot coordinates. [pcc:unverified]

### Exceptional cases and closure

For dimension $n>0$, each dependent slot becomes its normal form plus an independent residual. When $57-n\ge2$ the residual squares cycle and distinct mixed products involving a residual are zero. The two reductions of $z_i^2z_{i+1}$ yield the residual $z_{i+2}$ and zero, covering every residual, including the singleton case. At $n=56$, use $z^2=z$ and add $(1-a)z$ to the first free variable's square, whose ordinary normal form has constant coefficient $a$. Its product with $z$ now gives $z$ from one reduction and zero from the other. At $n=57$ there are no residuals. [pcc:unverified]

At $n=0$ the map is the identity. Set distinct products to zero, $X_1^2=X_2$ and the remaining squares to 1. Reducing $X_1^2X_2$ both ways recovers 1. Choosing $i\ge2$ with $i\ne j$, the cubic $X_i^2X_j$ recovers $X_j$. The ideal is the unit ideal even though all supplied forms are quadratic. [pcc:unverified]

In every case the new rows hold in the original quotient, and these cubic differences recover all $57-n$ missing affine rows. Together they span $1596+57-n$ independent relations through degree two, the complete parent slice. Thus the ideals agree up to the invertible coordinate map. The supplied highest forms fill the quadratic layer, with nothing lower, giving degree of regularity two. The first degree of monomial multiples spanning the full relation slice through degree two is three for $n<57$ by rank, and two at $n=57$. These presentation statistics do not estimate solving degree of the original equations. [pcc:unverified]

## Matched costs

The [protocol](protocol.txt) fixes the low $w$ bits for each width and $t=0,1,7$. Totals count field products, signed additions and inverse lookups. The [cost rows](costs.csv) charge sparse nonzero contributions including units, scaling of nonzero pivot tails and the correction for $n=56$. Copies, sorting, comparisons, indexing, I/O and auditing are excluded. The new method and #2845 include formation of the node polynomials and symbolic resultant. The earlier two methods omit ordinary input formation and require separate shared setup of 1,038,002 products, 1,017,048 additions and 835 inverses once. [pcc:unverified]

| Method across 39 inputs | Products | Additions | Inverses |
|---|---:|---:|---:|
| #2844 independent, excluding setup | 4,137,928,737 | 4,126,723,888 | 63,838 |
| #2842 independent, excluding setup | 124,559,760 | 124,635,342 | 0 |
| #2842 cached, excluding setup | 42,012,667 | 42,036,951 | 0 |
| #2845 independent | 93,859,018 | 94,590,771 | 5,460 |
| #2845 shared inputs | 93,830,518 | 94,557,279 | 5,460 |
| Factor blocks, independent | 13,756,969 | 13,764,598 | 5,460 |
| Factor blocks, modeled reuse | 13,256,461 | 13,245,460 | 3,252 |

The independent product count is lower by factors of 6.82 versus #2845 and 3.05 versus the cached #2842 budget. The new constructor uses more inversions than #2842, even with that method's setup included. Each independent case pays exactly $N$ inversions, one per local image pivot and one per retained global slot. No equivalence between a product and an inverse is assumed. [pcc:unverified]

| Mask | Parameter | #2842 independent products | #2845 products | Factor block products |
|---:|---:|---:|---:|---:|
| 4095 | 0 | 7671236 | 8980309 | 1030683 |
| 4095 | 1 | 7789267 | 9684700 | 1149173 |
| 4095 | 7 | 7766864 | 8764744 | 558037 |
| 8191 | 0 | 8390089 | 13572456 | 3567738 |
| 8191 | 1 | 8576501 | 14513070 | 4051067 |
| 8191 | 7 | 8527805 | 11839631 | 1360696 |

### Where the work moved

| Stage | Products | Additions | Inverses |
|---|---:|---:|---:|
| Form factors | 354 | 354 | 0 |
| Form resultant | 30,095 | 35,503 | 0 |
| Reduce local resultants | 122,103 | 122,103 | 0 |
| Form local images | 79,997 | 125,840 | 0 |
| Eliminate and project | 85,656 | 72,666 | 4,831 |
| Elementary actions | 7,449 | 12,294 | 0 |
| Propagate powers | 874,912 | 874,912 | 0 |
| Select slots and form affine map | 778,246 | 762,762 | 629 |
| Output products and corrections | 11,778,157 | 11,758,164 | 0 |

Image elimination falls from 69,164,991 products in #2845 to 85,656. The last stage now uses 85.6% of all products and actually increased from 11,030,413 because the internal basis changed. These are formation counts on the matched inputs, not timings or an end-to-end speed claim. [pcc:unverified]

The [reuse calculation](panel.py) charges each node factor once per mask of that factor, each resultant once per parameter and each local computation once per ordered list of three factor masks and parameter. Global basis selection and emission stay per input. This reduces 759 local calls to 339 unique ones. The [verifier](verify.py) compares repeated power payloads as well as counts. Caching all local powers needs 307,173 coefficient bytes plus keys and dimensions. Node and resultant caches require 31 nonleading coefficients and at most 375 dense coefficients respectively. The [parent model](../s4_powergrid_20261213/README.md) for #2842 reuses 12,142 lifted rows across masks and parameters, or 20,070,726 bytes before the kernel when kept dense. [pcc:unverified]

One local image uses at most 144 coefficient bytes versus 207,025 for the widest #2845 image. The global power payload is at most $969\cdot57=55{,}233$ bytes. Each compact output uses 94,221 bytes as before, compared with 2,732,409 for #2842. These are payload sizes excluding working copies, indices, sparse maps, pivots, allocation overhead and certificates. [pcc:unverified]

## Reproduction and evidence

From this directory use Rust, Python with NumPy and the lab exp wrapper. Omit the destination for verification only, or give a fresh absolute path to retain receipts, tables and certificates. [pcc:unverified]

```sh
./replay.sh /tmp/T748-results
tmp=$(mktemp -d)
exp build -- rustc --edition 2021 -O -C overflow-checks=yes main.rs -o "$tmp/factor"
exp compute -- "$tmp/factor" 8191 1 "$tmp/table" "$tmp/cert"
python3 test_factorgrid.py
lean FactorGrid.lean
```

Read the table as 57 affine coordinate rows and then 1,596 right sides in lexicographic unordered pair order on variables 1 through 56, each row 57 bytes with constant first. The optional certificate starts with the nonleading coefficients of each monic factor in ascending degree. For each sorted triple of factor labels in lexicographic order it gives a dimension byte $b$, then the $d$-square multiplication image, $d$ by $b$ normal coordinates and three $b$-square actions, all row-major. Here $d$ is the dimension before the local quartic. The basis lists exponent representatives in descending lexicographic order. [pcc:unverified]

- [Full audit](coverage.rs) checks the partition for every mask, processes 101,569 distinct local inputs across 1,251,497 occurrences and verifies dimension against direct resultant zeros. It checks all 969 projected powers on each nonempty local zero set by explicit stabilizer averaging. Adding the dimensions reproduces the [#2842 digest](../s4_allsets_20261213/outputs.sha256) for all 106,483 cases. Evaluation is confined to the separate audit. [pcc:unverified]
- [Independent checks](verify.py) rebuild ordered remainders and images by dense tensor sweeps, change elimination order, compare against direct orbit evaluations, verify actions, recompute charges and check all products, maps and cubic recoveries. The 39 matched tables reproduce the [#2844 hashes](../s4_associators_20261213/costs.csv). Eight extra inputs exercise the remaining single-residual parameters and nonprefix masks. Only these 47 tables were materialized. The [summary](summary.txt) and [digest](outputs.sha256) are checked by the [replay](replay.sh). [pcc:unverified]
- [Lean](FactorGrid.lean) proves the product-image equivalence, uniqueness of compatible families, independence of transport under the displayed inverse and stabilizer hypotheses, and the distinct-label size bound. [Axiom output](lean-axioms.txt) uses classical choice and quotient soundness. Formalization is partial. The specific polynomial Chinese remainder isomorphism, stabilizer basis, repeated-label bounds, emission proof and finite checks are external. [pcc:unverified]

PCC-20261214-947a19 awaits independent verification. [pcc:unverified]
