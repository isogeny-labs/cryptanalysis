# Exactly 1,596 quadratic equations via cubic associators

**One equation per quadratic monomial suffices on all 106,483 inputs of [#2842](../s4_allsets_20261213/README.md).** Keep 57 slots including 1. Change affine coordinates and replace the 1,653 rows by 1,596 monic quadratics. They generate the same ideal under the coordinate identification. Their leading forms are the individual quadratic monomials. Constructing them requires computing a quotient multiplication table first, which makes this an expensive way to save 57 rows. [pcc:unverified]

The inputs are all nonzero 13-bit node masks and parameters $0\le t<13$ over $\mathbb F_{13}$ with the same symmetric quartic and multiset grid as #2842. The argument also applies to other ideals having the two rank properties below. [pcc:unverified]

## What is sharp

Regularity here means the least homogeneous degree filled by the ideal of the supplied highest-degree forms. We require every equation to have degree exactly two. For 56 variables, spanning the quadratic layer needs at least $\binom{57}{2}=1596$ equations. These heads reduce every polynomial to an affine one by induction. Since the full grid with $t=0$ has quotient dimension 57, fewer variables cannot work uniformly. These are presentation bounds. They imply no reduction in the solving degree of the original system. [pcc:unverified]

For closure, take the span $M_d$ of monomial multiples of the supplied rows with product degree at most $d$. Report the first $d\ge2$ such that $M_d$ contains all ideal elements of degree at most two. For quotient dimension $n$, the two constructions compare as follows. [pcc:unverified]

| Quantity | #2842 | Cyclic construction |
|---|---:|---:|
| Rows | 1,653 | 1,596 |
| Quadratic head rank | 1,596 | 1,596 |
| Regularity | 2 | 2 |
| Rank through degree two at $d=2$ | $1653-n$ | 1,596 |
| Rank through degree two at $d=3$ | $1653-n$ | $1653-n$ |
| Closure | 2 | 2 if $n=57$, otherwise 3 |

Only mask 8191 with $t=0$ closes at two for the smaller system. The other 106,482 cases need degree three because their complete relation space has dimension strictly larger than 1,596. Thus the full-span condition in the previous row bound matters. [pcc:unverified]

## Extract the affine coordinates

Let $I$ be the input ideal. The [parent certificate](../s4_allsets_20261213/check.py) gives two properties. The quadratic projection of the rows has rank 1,596 and the rows span $I$ through degree two. The [compressor](compress.rs) receives only these row bytes. It sweeps the quadratic columns first, then the variables in reverse order and finally the constant. All quadratics pivot. When $I$ is proper the constant is free, since a pivot in the last column would give 1 in the ideal. The free columns are a basis of the quotient by reduction and completeness. Their count gives $n$ without evaluation or a dimension input. [pcc:unverified]

Write the basis as $1,y_1,\ldots,y_{n-1}$. For each dependent variable $X_i$ use a new variable $z_j=X_i-L_i(y)$ where $L_i$ is its affine normal form from back substitution. This is invertible by substitution, and the $r=57-n$ residuals $z_j$ form a basis of the affine relations. Back substitution also gives the unique affine representative $B_{ij}(y)$ for every product $y_i y_j$. [pcc:unverified]

## Recover missing rows by two reductions of a cubic

Start with $y_i y_j=B_{ij}(y)$ for every unordered pair. Use zero for every mixed product involving a residual and a different variable. The following rules specify all remaining squares and one possible correction. [pcc:unverified]

- **At least two residuals and a proper ideal.** Cycle the residuals and set $z_i^2=z_{i+1}$ with indices modulo $r$. Reducing $z_i^2 z_{i+1}$ via the square twice gives $z_{i+2}$. Reducing via the mixed product gives zero. Every residual occurs this way, including when $r=2$ and $r=56$ (a singleton). [pcc:unverified]
- **One residual.** This occurs for the full mask at $t=1,5,10,12$. Set $z^2=z$. Write $a$ for the constant term of $B_{11}$ and change $y_1^2$ to $B_{11}+(1-a)z$. Now $(y_1^2)z$ reduces to $az+(1-a)z=z$, whereas $y_1(y_1z)$ reduces to zero. This works for every $a$, including 1. [pcc:unverified]
- **No residuals.** Use the quotient table directly. [pcc:unverified]
- **Unit ideal.** There is no free constant. Keep the original variables, set distinct products to zero, $X_1^2=X_2$ and all other squares to 1. The cubic $X_1^2X_2$ reduces both to 1 and to zero. Each $X_j$ is also recovered directly from $X_i^2X_j$ with $i\ne j$ and $i\ge2$. This covers all 8,881 empty instances, independently of the proper-ideal argument. [pcc:unverified]

Each difference of reductions is in $M_3$. The first step subtracts a variable times a row, and subsequent steps subtract unshifted rows. In the proper case all new rows vanish in the old quotient. The reverse inclusion follows because the new ideal contains every residual, hence also the uncorrected table, and reduction by that table leaves a linear combination of the independent quotient basis. Equivalently the new ideal is contained in $I$ and its slice in $M_3$ has at least $1596+(57-n)=1653-n$ independent relations, the entire old slice. The old rows generate $I$. This proves ideal equality, including multiplicities, and the closure counts. [pcc:unverified]

## Arithmetic and storage

The [39 matched examples](costs.csv) use the low $w$ bits set for each width and $t=0,1,7$. The counts below sum these examples. The three columns count field products, signed additions and inversions. Setup is shared and excluded from the per-input totals. [pcc:unverified]

| Stage | Products | Additions | Inversions |
|---|---:|---:|---:|
| Shared setup once | 1,038,002 | 1,017,048 | 835 |
| Parent emission | 124,559,760 | 124,635,342 | 0 |
| Pivot scaling | 11,280,432 | 0 | 63,838 |
| Forward elimination | 3,822,557,632 | 3,822,557,632 | 0 |
| Back substitution | 179,530,913 | 179,530,913 | 0 |
| Single-residual correction | 0 | 1 | 0 |
| Emission plus compression | 4,137,928,737 | 4,126,723,888 | 63,838 |

Charge one inverse lookup per pivot and one product per nonzero tail entry for scaling. In forward elimination charge a product and subtraction per nonzero pivot-tail entry on each elimination. For substitution charge the same per nonzero contribution. Known pivot entries are implicit. The cost conventions exclude input formation as in #2842, indexing, comparisons, copies, storage and verification. Combined products are **33.22 times** parent emission across this sample (14.49 to 59.41 times individually). These are operation counts for this implementation. The smaller row count alone is a poor reason to use it for speed. [pcc:unverified]

Dense equation bytes decrease from 2,732,409 to 2,638,188, plus 3,249 for the coordinate map. The actual output stores the identity quadratic block implicitly. It uses 94,221 bytes including the map. This format advantage relies on normalization. The constructor still reads the full parent stream. [pcc:unverified]

## Reproduce and decode

From this directory, use Rust, Python with NumPy and the lab exp wrapper. The [replay](replay.sh) accepts an optional fresh absolute directory for the tables, costs and complete ranks CSV. A single case can also be produced separately. [pcc:unverified]

```sh
./replay.sh /tmp/T746-results
tmp=$(mktemp -d)
../s4_allsets_20261213/build.sh "$tmp"
exp build -- rustc --edition 2021 -O -C overflow-checks=yes compress.rs -o "$tmp/compress"
exp compute -- "$tmp/emit" 8191 1 "$tmp/input"
exp compute -- "$tmp/compress" "$tmp/input" "$tmp/table"
python3 test_associators.py
lean Associators.lean
```

Read the table as 1,653 rows of 57 bytes in row-major order modulo 13. The first 57 rows express the old slots in the new ones, constant first. The rest give the affine right sides of products of new variables $1le ile jle56$ in lexicographic order. The compressor prints dimension, scaling products, forward contributions, back contributions, inverse count and correction additions. It assumes a certified input with both rank properties. [pcc:unverified]

The [audit](audit.py) reuses the pinned parent replay, checks the complete dimension digest, and derives ranks and closure for every input by the theorem. It does not materialize 106,483 tables. It tests actual cubic reductions on synthetic complete relation slices for all 58 dimensions, including a square-zero free-variable algebra in the proper cases. For each matched example it verifies the parent hash, checks the affine change and all products on independent resultant zeros, verifies basis rank and recovers every missing affine vector by explicit cubic differences. A separate [column sweep](charges.py) reconstructs the operation counts using the first remaining input row per pivot. [pcc:unverified]

The [Lean module](Associators.lean) proves the associative recovery implication and, assuming a relation containing every difference of two cubic reductions, the cycle, unit and single-residual implications. The latter assumes the adjusted product evaluates to the residual, as calculated above. All four [axiom reports](lean-axioms.txt) are empty of dependencies. Formalization is partial. The polynomial interpretation of those differences, elimination and dimension arguments and finite audit remain external. [pcc:unverified]

PCC-20261214-880982 awaits independent verification. [pcc:unverified]
