# Budgeted presentations from quotient actions

**All 78 full-grid summation controls reach the minimum auxiliary count without enumerating surviving tuples.** On the largest quotient at budget three, seven auxiliaries suffice. The [coefficient exporter](export.rs) and [search](actions.py) finish before the [evaluation verifier](test_actions.py) starts. The construction still computes the full finite quotient. Its size results give no speed or solving-degree bound for the initial polynomial system. [pcc:unverified]

## Setup and representation

Let $K=\mathbb F_q$. Work with the split algebra $A$ from [#2849](../multiset_arity_20261214/README.md), retaining the $d$ elementary variables $x_i$. The tests use $d=3$ and write the variables as $u,v,r$. The algebra is isomorphic to functions on the set $P$ of surviving multisets in elementary coordinates. The proofs use this identification, while the search receives only a monomial basis and multiplication matrices. [pcc:unverified]

For each of the 13 parameters, the Rust exporter uses the [symbolic expansion](../s4_orbitbase_20261214/control.rs) of the fixed symmetric resultant. It groups field nodes in pairs with a final triple, takes one tensor per sorted triple of factor labels and uses the [coefficient operations](../s4_orbitbase_20261214/algebra.rs) of #2848. Within each tensor sum distinct ordered monomials over the stabilizer orbits. Multiply by the input and reduce by the factor polynomials. Reading one coefficient per target orbit gives its multiplication image. Quotient by that image and project the constant and elementary multiplication actions. Chinese remaindering identifies the direct product of the resulting components with $A$. No dimension hint, tuple list, solution labels or baseline measurements enter the exporter. It can see dimensions of local factors. [pcc:unverified]

Starting from 1, retain independent monomials in increasing degree and lexicographic order of sorted index lists. Extend each retained monomial by indices no smaller than its last. This yields a filtered basis $b_0,\ldots,b_{n-1}$, where $n=\dim A$. Indeed, multiplying a dependence on earlier monomials by the same factor preserves the order. Every skipped prefix therefore has all its extensions reducible to earlier terms. By induction the retained terms through each degree span the corresponding filtered space. The elementary variables generate $A$, so the scan reaches rank $n$. The empty algebra uses an empty basis. [pcc:unverified]

Export $M_i$ with row $j$ equal to the basis coefficients of $b_j x_i$. For any candidate polynomial $y$ expressed by its coefficient row $c$, its multiplication matrix $N$ is determined by
$$
 N_{0,*}=c,\qquad N_{j,*}=N_{p,*}M_i\quad\text{when } b_j=b_p x_i.
$$
The prefix $b_p$ occurs earlier. Induction gives $N_{j,*}=[b_j y]$ by associativity and commutativity. This costs $n-1$ matrix applications per candidate variable for a nonempty algebra. Arbitrary products in the lift now use only the old and new actions. [pcc:unverified]

## Lower bounds from the same data

For budget $D\ge2$, set $L=D-1$. Regularity refers to the first full homogeneous layer of the ideal of highest parts of the supplied rows. A full layer at or below $D$ permits reduction of any degree at least $D$ to smaller degree by canceling its highest part. Repetition forces full span through $L$. Let $h_j$ be the number of retained original basis words through degree $j$. An auxiliary count $a$ must satisfy
$$
 n\le \sum_{\substack{\beta\in\{0,\ldots,q-1\}^a\\|\beta|\le L}} h_{L-|\beta|}.
$$
Indeed, reducing powers by $Y_i^q=Y_i$ does not increase degree. Each resulting auxiliary monomial times old words contributes at most the indicated rank. Repeated convolution by $1+\cdots+z^{q-1}$ computes the capacity. These filtered ranks are invariant under invertible affine changes. [pcc:unverified]

The same inequality holds on any quotient $A/gA$. There the new dimension is $n-\operatorname{rank}M_g$, and the new filtered rank is
$$
 h_j^{(g)}=\operatorname{rank}\begin{bmatrix}M_g\\E_j\end{bmatrix}
                 -\operatorname{rank}M_g,
$$
where $E_j$ stacks the unit rows for original basis words through $j$. The image $gA$ is exactly the kernel of restriction to $g=0$ because one can divide functions by $g$ off its zeros. Thus even a strict subset obstruction from [#2851](../multiset_budget_20261214/README.md) can be certified by linear algebra without listing that subset. The API accepts zero restrictions on individual original coordinates. It does not search all ideals. [pcc:unverified]

Use the maximum lower bound from the whole algebra and the requested quotients. If a candidate at this count reaches full filtered rank, that count is optimal. If the search needs more, it reports a gap. A finite set of failed trials cannot prove a stronger lower bound. [pcc:unverified]

### A strict obstruction

The separate $\mathbb F_7$ control uses $Q=r^2+(v((u-2)^2+(v-1)^2))^2$. Since $-1$ is a nonsquare, the zeros require $r=0$ and either $v=0$ or $(u,v)=(2,1)$. These are the seven multisets $(0,0,i)$ and the multiset $(0,1,1)$ in the ordered input variables, taken up to permutation. Their elementary tuples have ranks $(1,3,4)$ through degree two. At budget three the whole bound allows one auxiliary, since $4+3+1=8$. In $A/vA$ the ranks are $(1,2,3)$ and the dimension is seven, so $3+2+1=6$ rules out one. Two work. [pcc:unverified]

With that restriction the first candidate succeeds. Without it, all 17 one-variable attempts fail, and trial 18 finds two variables with an unresolved gap of one. The verifier separately checks this diagnostic, including all rejected ranks. [pcc:unverified]

## Search and exact presentation

Let $k=h_1$. Subtracting affine combinations of original variables from auxiliary variables is an invertible affine substitution. It suffices to search among combinations of $b_k,\ldots,b_{n-1}$. For each count from the lower bound up, first take the corresponding prefix of these monomials. If it fails and the prefix is nonempty, try up to 16 coefficient arrays obtained by SHAKE256 from the field order, dimension, budget, count and trial index, reducing bytes modulo the field order. This is deterministic and makes no uniform sampling claim. The full prefix of size $n-k$ spans with the affine terms, so the search terminates. [pcc:unverified]

For each trial, scan monomials in all variables by degree and then lexicographic order. Compute coefficient vectors by acting on 1. Retain independent columns and write a monic reduction to earlier retained terms for dependent candidates. Visit every quadratic, then visit a higher word only if all its immediate divisors were retained. Any omitted word has a dependent factor of degree at least two. Replacing that factor strictly decreases the word in the same order. Hence the rank through $D-1$ is exact despite pruning. Reject if that rank is below $n$. Otherwise finish the first empty layer of new basis words. [pcc:unverified]

For every dependent affine term, duplicate one quadratic row with the right side shifted by its affine relation. Subtraction recovers that relation. A quadratic row exists when needed because multiplying a dependent variable's affine expansion by a variable gives a quadratic dependence. For $n=0$ every term is dependent. There are no input rows of degree below two. [pcc:unverified]

All rows vanish under substitution of the chosen auxiliary polynomials into $A$. Reduction leaves only $n$ retained terms, so the presented algebra surjects onto $A$ and has dimension at most $n$. This proves equality with the graph ideal, including the original constraints. If $b$ is the least degree of full rank on the lift, using $b=0$ for the empty algebra, the first full homogeneous layer is exactly $\max(2,b+1)$. The same descending reductions on top parts fill this layer. An earlier layer would force saturation before $b$, or degree below two. [pcc:unverified]

## Matched results

The [frozen protocol](protocol.txt) covers every full $\mathbb F_{13}$ grid and every integer budget from two to seven. The whole-algebra bound is tight for every case. The [matched costs](costs.csv) compare with the explicit-tuple [#2851 sweep](../multiset_budget_20261214/sweep.csv). Each line below sums thirteen instances. [pcc:unverified]

| Budget | Actual degree | Auxiliaries | Trials | Rows | Prior rows | RHS bytes | Prior RHS bytes | Definition bytes |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| 2 | 2 | 542 | 13 | 14,424 | 14,424 | 752,973 | 752,973 | 24,898 |
| 3 | 3 | 70 | 26 | 1,546 | 1,547 | 79,073 | 79,115 | 3,205 |
| 4 | 4 | 23 | 27 | 667 | 670 | 34,136 | 34,093 | 1,047 |
| 5 | 4–5 | 13 | 26 | 397 | 393 | 19,264 | 19,405 | 542 |
| 6 | 4–5 | 13 | 26 | 400 | 310 | 19,401 | 15,083 | 542 |
| 7 | 7 | 0 | 13 | 238 | 238 | 11,619 | 11,619 | 0 |

There were 131 trials. The only three-trial case was $t=9$ at budget four. Seventeen presentations finish below budget, including all thirteen at budget six. For $t=0$ at budget three, seven auxiliaries give 156 rows and 8,892 right-side bytes. Choosing a lift by first successful rank can increase output size, especially at budget six. The minimum count has no implication of minimum rows or payload. [pcc:unverified]

Both layouts count the full dense right side on the affine slots and retained higher monomials. Monic heads are implicit. The new definition arrays use another $a(n-k)$ byte entries per instance, listed separately since the rows already define the graph. Totals are 916,466 right-side bytes and 30,234 definition bytes against 912,288 prior right-side bytes. These counts exclude monomial indices, serialization, verification data and workspace. [pcc:unverified]

The [setup table](setup.csv) counts 56 local blocks and 455 invariant columns per full size-13 field. Exporting the bases and actions took 2,625 applications of the block actions across all parameters, once before sweeping the budgets. The three dense matrices cost $3n^2$ coefficient bytes per parameter, 88,326 in total. Setup also requires expanding the input, factor arithmetic, local elimination, basis tests and conversion. The application counts omit that work. [pcc:unverified]

Across all successful and rejected size-13 trials, 37,935 matrix applications built the auxiliary operators and 23,771 evaluated monomials. The search submitted 23,902 vectors for independence tests and another 1,950 for lower bounds. These are counts of operations on whole vectors and matrices with varying dimensions. They are neither arithmetic totals nor timings. In particular a single dense application can take quadratic field work. [pcc:unverified]

### Limits and independent verification

The coefficient method removes the tuple-list dependency and still needs the finite quotient. Computing a filtered basis can already be expensive, each auxiliary uses another dense $n$ by $n$ matrix, and the number of candidate monomials can grow combinatorially. The reference search uses byte fields of order at most 256. The fixed Rust exporter covers the stated controls. Neither arbitrary minimum counts nor discovery of every obstructing restriction are guaranteed by the trial schedule. [pcc:unverified]

After both output files are written, the verifier independently enumerates the summation tuples using direct resultant evaluation and uses separate arithmetic from #2849. It checks basis invertibility and every multiplication row, filtered ranks, lifted values of each trial including rejections, lower bounds, and the [#2851 audit](../multiset_budget_20261214/test_budget.py) of every accepted system. That audit checks row evaluation, both boundary homogeneous ranks and the degree-truncated relation space. Extra tests cover the strict control, empty and singleton algebras, and multiplication in $\mathbb F_4[X]/(X^4-X)$. [pcc:unverified]

[Actions.lean](Actions.lean) proves the operator recurrence given the parent equations and multiplication laws, identifies the restriction kernel given zero absorption and solvability of nonzero multiplication, and proves the tightness implication for a monotone necessary capacity. The [axiom receipt](lean-axioms.txt) records standard foundations. The formalization is partial. The tensor and rank identifications, graph proof and implementation still rely on the written arguments and executable checks. [pcc:unverified]

## Reproduce

From this directory use Rust, Python 3, Lean and the local exp wrapper. The optional fresh destination receives the two JSONL files and both CSVs. [pcc:unverified]

~~~sh
./replay.sh /tmp/T754-results
lean Actions.lean
~~~

To run only the coefficient path, with no evaluation audit, use

~~~sh
tmp=$(mktemp -d)
exp build -- rustc --edition 2021 -O -C overflow-checks=yes export.rs -o "$tmp/export"
exp compute -- "$tmp/export" >"$tmp/actions.jsonl"
exp compute -- python3 -B actions.py <"$tmp/actions.jsonl" >"$tmp/tables.jsonl"
~~~

The first 13 records follow parameter order, then the strict control. Each input to the search specifies p, optional low coefficients h of a monic field modulus (default [0]), basis words and actions in row convention. It assumes a valid commutative split quotient, a filtered prefix-closed basis starting with 1 unless empty, and consistent field codes in the low-first polynomial basis. The optional budgets and restrictions select integer budgets and zero-based coordinate indices to set to zero separately. [pcc:unverified]

Each output record contains a list of results. Read definitions against the ordered basis words of length at least two. Original indices start at zero and auxiliary indices follow them. Each row pairs a head word with its coefficients in tails order. The empty word denotes 1. Certificates include ranks and lower bounds. Trials include the auxiliary count, zero-based attempt number, action and rank work, and achieved rank. The [hashes](outputs.sha256) bind the complete coefficient outputs. [pcc:unverified]

PCC-20261214-7bd2a1 awaits independent verification. [pcc:unverified]
