# Sharp quadratic tables for multisets of arbitrary arity

For a nonempty node set in a finite field, let $d\ge1$ be the multiset size. Impose any finite list of symmetric polynomial equations, possibly empty. Let $n$ count the surviving multisets and let $k$ be the rank of the constant and all $d$ elementary coordinates on them. The [constructor](main.rs) finds both numbers by coefficient operations. Its minimum number of affine slots, counting 1, is **$s=d+1+n-k$**. Put $H=\binom{s}{2}$. [pcc:unverified]

We minimize slots, then input rows, then closure degree. The following bounds are attained in every characteristic. The rows are all quadratic with highest parts spanning the homogeneous quadratic layer. The elementary variables must be retained up to an invertible affine change, with any auxiliaries representing polynomials in the original variables. These are graph presentations of the full quotient ideal. [pcc:unverified]

| Case | Minimum rows | Earliest closure at that size | Minimum rows for closure by degree 3 |
|---|---:|---:|---:|
| $d=1,n=0$ | 2 | 3 | 2 |
| $d=1,n=1$ | 2 | 2 | 2 |
| $d=2,n=0$ | 3 | 4 | 4 |
| All others with $k=d+1$ | $H$ | 2 | $H$ |
| All remaining cases | $H$ | 3 | $H$ |

Here **regularity is always two** in the sense of the first full homogeneous layer of the ideal of highest parts of the supplied rows. Closure asks for the least $D\ge2$ at which the linear span of row multiples of total degree at most $D$ contains every ideal relation of degree at most two. These statistics concern the constructed system only. Finding the quotient and emitting dense tables can already be expensive. [pcc:unverified]

## Why the coefficient construction works

Let $K$ be the field, $U$ the $w$ nodes, $e=(e_1,\ldots,e_d)$ the elementary polynomials in $x_1,\ldots,x_d$, and $G=e(U^d)$. The coefficients of $\prod_i(T-x_i)$ distinguish every multiset, including multiplicities. Each symmetric $Q_j$ has an expression $q_j(e)$. In each homogeneous part the lexicographic leading exponents are decreasing weakly by symmetry. For leading exponents $a$ subtract the leading coefficient times $\prod_i e_i^{a_i-a_{i+1}}$ with $a_{d+1}=0$. This cancels the term and terminates by finite descent in fixed degree. [pcc:unverified]

The grid algebra $K[e]/I(G)$ is all functions on $G$ by interpolation. The sum of the multiplication images of $q_j$ consists exactly of functions vanishing on their common zeros $Z$. Indeed, at each site outside $Z$ assign the desired value divided by the first nonzero generator to its multiplier and use zero for all other multipliers. At sites in $Z$ assign all zeros. This also proves the empty-list case. Thus the target $A=K[e]/(I(G)+(q_j)_j)$ is $K^Z$, of dimension $n$. [pcc:unverified]

For computation form $h(T)=\prod_{u\in U}(T-u)$. The ordered tensor algebra modulo $h(x_i)$ for each variable has the reduced monomial basis with every exponent below $w$. Evaluation identifies it with functions on $U^d$, so its permutation invariants are exactly the grid algebra. Invariance means coefficients agree on each orbit of exponent words. A basis is the sum of distinct monomials in each orbit, indexed by the $M=\binom{w+d-1}{d}$ sorted words. This works even when $d!$ is zero in $K$. We take invariants before imposing the simultaneous equations. [pcc:unverified]

For each basis word and each multiplier orbit, visit both sets of distinct permutations. Add exponents positionwise. Use precomputed coefficients of $T^a\bmod h$ for each resulting exponent. In the tensor expansion keep only terms with sorted output indices, since one representative coefficient determines the whole reduced orbit. A prefix that decreases can never extend to a sorted word. This discards no contribution to a representative. Summing over target permutations would introduce an unwanted orbit-size factor. No grid evaluations or surviving multisets enter this procedure. [pcc:unverified]

Stream all basis products by all $Q_j$ into one row space. Normalized independent rows, padded by zero rows to size $M$, give the same image. Eliminate to obtain the projection to free columns. Multiplying those free basis vectors by each $e_i$ and projecting gives quotient actions because the image is an ideal. Project the constant as well. This is a single symmetric tensor version of [#2848](../s4_orbitbase_20261214/README.md), using the [pinned](parent.sha256) field, span and projection routines from that implementation. [pcc:unverified]

## Why the bounds are sharp

Full quadratic heads reduce every monomial to affine slots by induction. With $a$ auxiliary variables, the rank of these slots in $A$ is at most $k+a$ even after an invertible affine change. Consequently $n\le k+a$, proving the slot bound. At least $H$ rows are necessary to span the quadratic heads. At exactly $H$ the heads are independent and no nonzero affine relation is available at degree two. In general the space of relations through degree two has dimension **$H+s-n$**, since the slots already span $A$. This is the minimum row count for closure at two. One can append a fixed quadratic row plus each missing independent affine relation to the $H$ product rows. Differences then recover those relations. [pcc:unverified]

For $n>0$ greedily keep independent entries of $1,e_1,\ldots,e_d$, then multiply retained monomials by every $e_j$, appending independent results to the queue. Exhaustion gives a span containing 1 stable under every generator, hence the whole algebra. This produces $n-k$ auxiliary monomials. Their predecessors allow products to be computed by successive quotient actions. In new coordinates use the constant, $n-1$ nonconstant basis variables, then $s-n$ residuals. Each discarded elementary coordinate equals its affine expansion plus a separate residual. Subtraction gives the inverse change. [pcc:unverified]

Give each unordered pair of nonconstant slots a monic product row. For pairs of basis variables use their affine product in $A$. Set distinct products involving a residual to zero. Complete the squares as follows. [pcc:unverified]

- For at least two residuals use $z_i^2=z_{i+1}$ cyclically. The two reductions of $z_i^2z_{i+1}$ give $z_{i+2}$ and zero. These recover all residuals even for a cycle of length two. In particular this handles the binary singleton. [pcc:unverified]
- For one residual and $n>1$ set $z^2=z$. Pick the first positive basis variable $y$ and add $(1-b)z$ to its square's right side, where $b$ was its constant coefficient. Reducing $y^2z$ gives $z$ and zero. [pcc:unverified]
- For one residual and $n=1$ the arity is one. Use $z^2=z$ and $z^2=0$. Subtraction gives $z$ immediately. A single genuine quadratic in one variable generates a quotient of dimension two, ruling out a single row for either exceptional unary case. [pcc:unverified]

For $n=0$ use the identity change and $d$ variables. In arity one use $x^2=1$ and $x^2=0$. Subtraction gives 1 and its first multiple gives $x$. Two rows cannot span the three required directions at degree two. In arity at least two use $x_1^2=x_2$, $x_i^2=1$ for $i\ge2$ and zero mixed products. Reducing $x_1^2x_2$ two ways recovers 1. Reducing $x_i^2x_j$ for $i\ge2$ distinct from $j$ recovers $x_j$. This covers every variable for $d\ge3$. [pcc:unverified]

In arity two the last argument gives only $x_1$. Multiplying the cubic certificate for 1 by $x_2$ recovers the missing variable at degree four. No three binary quadratics with spanning heads can close the unit ideal by degree three. If they did, their multiples would span all polynomials through degree three, since the linear multiples already span the top cubic layer modulo lower degrees. There are ten columns but only nine available rows. Adding $x_1^2=0$ as a fourth row recovers $x_2$ immediately and closes by degree three. Degree two requires six rows. [pcc:unverified]

All displayed reductions use differences of allowed multiples, with any final quadratic reductions using the original rows. Each equation holds in $A$. After these relations are recovered, the presented algebra has dimension at most $n$ and surjects onto $A$ by retention of the elementary variables. Thus the kernel equals the intended graph ideal, including the zero algebra case. The rank and row bounds prove optimality within the stated class. [pcc:unverified]

## Results and limits

The [protocol](protocol.txt) covers 1,002 cases. At arities one through five use every nonempty subset of the fields of sizes 2, 3 and 4 with eight lists. They are the empty list, zero, unit, $L=e_1-\alpha$, $P=e_d$, $(L,P)$, $(L,L)$ and $(\sum_i x_i^3-\alpha,P-1)$. Use $\alpha=1$ in prime fields and $T$ in extensions with respective moduli $T^2+T+1$ over the binary field and $T^2+1$ over the ternary field. The last two cases are $(L,P)$ on the full size-four field at arity six and the cube pair on codes 0 through 3 in the size-nine field at arity four. [pcc:unverified]

The [summary](summary.csv) counts 226 closures at degree two, 677 at three and 99 at four. All 99 are binary unit ideals. The largest frozen table has 56 slots and 1,540 rows. The [checker](test_arity.py) enumerates multisets independently, evaluates elementary functions and constraints using separate field arithmetic, checks ranks, invertibility, the coordinate map and all products. Up to seven slots it computes full truncated Macaulay ranks, including checks of the fourth binary row. Larger cases with residuals use the ranks of explicit cubic witnesses. Supplemental checks outside the cost panel exercise arity eight, malformed inputs and all nine fibers of the orbit of $(0,1,2,2)$ scaled by code 4 with $e_4=0$ on four nodes over the size-nine field. [pcc:unverified]

The 100 matched triples are the four one-equation lists on every nonempty subset of the three smaller fields. Both constructors start fresh per input and their results pass the same evaluation checks. [Counters](count.py) include node polynomials, projection and table construction. They exclude the identical field setup, parsing and indexing, audits, and output. They count field additions, products (including direct table access in scaled row additions), negations and inverse lookups separately. Counted and plain general outputs must match byte for byte. [pcc:unverified]

| Constructor | Coefficient bytes | Additions | Products | Negations | Inverse lookups |
|---|---:|---:|---:|---:|---:|
| General | 12,211 | 9,235 | 16,918 | 8,045 | 747 |
| #2848 | 12,211 | 22,984 | 22,134 | 9,772 | 476 |

The general method spends more inverse lookups. It inserts normalized image rows before a second elimination. The comparison covers widths at most four. It yields no timing or asymptotic speed claim. Bytes count the dense map and right sides only, $s(s+\text{rows})$ one-byte entries. Input labels, basis exponents, heap overhead and working space are excluded. [pcc:unverified]

The implementation uses byte fields of order at most 256 and machine-sized indices. The dense image basis alone needs quadratic space in $M$. The projected actions take $dn^2$ elements and dense output is cubic in $s$. Generating permutations can require $d!$ visits for one word, and two orbits are traversed per product term before tensor expansion. Large input exponents also enlarge the univariate power table. The mathematics permits arbitrary positive arity and finite fields. Resource limits restrict executable examples far earlier. [pcc:unverified]

## Reproduce

From this directory with Rust, Python 3, Lean and the local exp wrapper, choose a new directory for the two CSVs. The first input below requests the binary unit ideal. The second requests a simultaneous system on the full four-element field. [pcc:unverified]

~~~sh
./replay.sh /tmp/T751-results
tmp=$(mktemp -d)
exp build -- rustc --edition 2021 -O -C overflow-checks=yes main.rs -o "$tmp/arity"
printf '%s\n' '2 0 2 0,1 0,0,1' '2 1,1 3 0,1,2,3 0,0,1,1;0,0,0,2 1,1,1,1' | exp compute -- "$tmp/arity"
lean Arity.lean
~~~

Each input line contains prime, low coefficients of the monic modulus (omit the leading one and use 0 for a prime field), arity, distinct comma-separated nodes and zero or more space-separated equations. Encode a field element by its low-first base-prime polynomial digits interpreted as an integer. Each equation is 0 or a semicolon-separated list of comma-separated records of $d$ exponents followed by a nonzero coefficient. A record assigns that coefficient once to every distinct permutation. Duplicate orbits are rejected. [pcc:unverified]

The output is a JSON array per line containing dimension, affine rank, basis exponents in elementary variables, coordinate map and right sides. The first $k$ basis elements are original slots. The map expresses the constant, original variables and auxiliary monomials in the new slots ordered constant, nonconstant basis, residuals. Product pairs use lexicographic order $1\le i\le j<s$. The exceptional unary second row repeats the same quadratic head. The binary unit output starts with $[0,0]$ and its three right sides are $[0,0,1],[0,0,0],[1,0,0]$. [pcc:unverified]

## Proof coverage

[Arity.lean](Arity.lean) proves simultaneous image membership for function spaces given additive zero, left annihilation and solvability of multiplication by a nonzero value. Its binaryUnit and unarySingleton lemmas check the displayed identities, slots assumes the rank inequality, and obstruction checks the final three-row dimension inequality given the rank bounds. The [axiom audit](lean-axioms.txt) lists the standard foundations used. Formalization is partial. The tensor identification, polynomial ideal equality, rank hypotheses, Macaulay argument and implementation correctness remain written arguments and executable checks. [pcc:unverified]

PCC-20261214-6b89bc awaits independent verification. [pcc:unverified]
