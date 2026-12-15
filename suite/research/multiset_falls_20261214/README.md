# What regularity four buys on the thirteen graphs

For the exact equations in [#2862](../multiset_ambient_20261214/README.md), **degree four suffices if reduced rows can be multiplied again. A single span of multiples of the original equations needs degree six.** Both cutoffs are sharp on every parameter, even for recovering just the quadratic relations. The reduced Gröbner basis itself has maximum degree three for every degree-compatible monomial order. These are algebraic degree statements for this presentation. They do not predict time, memory or the degree reached by a particular implementation. [pcc:unverified]

## Two conventions

Work over $\mathbb F_{13}$ in the twelve variables of the parent. Write $P_i$ for polynomials through degree $i$, $I$ for the ideal of the supplied rows, and $n$ for the number of surviving multisets on the selected grid. The input consists of 1,365 common monic quartic rules with tails in $P_3$ and a single cubic $q$. The unfiltered ambient grid has size 455 and $P_3$ evaluates bijectively onto its functions. Denote the unique ambient representative by $N$. Reducing any polynomial of degree $i$ to $N$ uses only multiples of the common rules through degree $i$, since replacing a quartic factor strictly decreases degree. [pcc:unverified]

- $M_D$ is the linear span of monomial multiples of **input** rows of total degree at most $D$.
- $V_D$ is the least subspace of $P_D$ containing the input rows of degree at most $D$ and closed under multiplying any member by a variable when the result still fits the cap. Iterating this also permits arbitrary polynomial multipliers within the degree budget. [pcc:unverified]

For $D\ge3$ define $W_D=N(qP_{D-3})$. Put $W_D=0$ for smaller caps. For $i\le\min(D,3)$ one has
$$M_D\cap P_i=W_D\cap P_i.$$
Indeed the common rows vanish in the ambient algebra and $N$ is the identity on $P_i$. Conversely each reduced multiple is obtained by subtracting common multiples within the cap. The cases below three are empty. For $D\ge6$, $W_D$ is the entire space of ambient functions vanishing on the fiber. Divide by $q$ off its zeros and represent the multiplier by a cubic. Thus for **every** $D\ge6$, $M_D=I\cap P_D$, including higher degrees by the same normal reduction. [pcc:unverified]

## Measured ranks and their consequences

Each entry is a dimension of an intersection with the indicated filtered space. In the last line $26\le n\le57$. See [all coefficient profiles](profiles.csv). [pcc:unverified]

| Cap for the single span | Through 0 | Through 1 | Through 2 | Through 3 |
|---:|---:|---:|---:|---:|
| 3 | 0 | 0 | 0 | 1 |
| 4 | 0 | 0 | 0 | 13 |
| 5 | 0 | 0 | 0 | 91 |
| 6 and above | 0 | 0 | $91-n$ | $455-n$ |

The key check is that the 182 evaluation columns of $P_2$ and $qP_2$ together are independent on the ambient grid. This proves the first three rows at once. On the fiber, $P_1$ has rank 13 and $P_2$ has rank $n$. This gives the final row and exhibits nonzero quadratic relations missing even at cap five. For instance at parameter zero, $n=57$, so 34 independent quadratics first appear at cap six. [pcc:unverified]

With iterative closure, start at $q$. From any recovered representative $r\in P_3$, multiply by a variable and subtract common quartic rules to obtain $N(x_jr)$. This stays within cap four. After at most three successive variable steps along each multiplier word, all of $W_6$ has been obtained. Hence $V_D=I\cap P_D$ for every $D\ge4$, again using common reductions above degree three. At cap three the sole input is $q$ and no nonconstant multiplication fits, so the quadratic witness is missing. [pcc:unverified]

Define the last fall degree as the least $c$ such that every nonzero $f\in I$ belongs to $V_{\max(c,\deg f)}$. The preceding completeness and quadratic obstruction prove it is **four**. Under the same uniform definition with $M$ it is **six**. In the single span all relations through degrees zero and one are vacuous, and the exact nontrivial cutoffs for both quadratics and cubics are six. In iterative closure they are four. [pcc:unverified]

## Gröbner bases

Fix any degree-compatible monomial order. The full fiber rank of $P_2$ means each cubic monomial differs from a quadratic or lower polynomial by an element of $I$. Thus every cubic is in the initial ideal and all its minimal generators have degree at most three. There are $91-n$ minimal quadratic generators because there are no affine relations. For each of the twelve variables $x$, adjoining $x^2$ to $P_1$ raises fiber rank to 14. Take the smallest variable in the chosen order. Its square is the smallest quadratic, so it cannot be a leading term by this rank test. Its cube must therefore be a minimal generator. These 156 rank checks certify maximum reduced basis degree exactly three without enumerating orders. [pcc:unverified]

Consequently the least cap for the space to **contain a Gröbner basis** is four for $V$ and six for $M$. Sufficiency follows from the degree bound on the reduced basis. Necessity follows since a Gröbner basis must supply the minimal quadratic leading terms and degree compatibility requires quadratic polynomials to do so. This does not count how many rows an algorithm generates, its elimination strategy, or how many iterations it takes. [pcc:unverified]

## Homogenization and torsion

Adjoin $h$ and let $J$ be generated by the individually homogenized input rows, with $L=J:h^\infty$. In homogeneous degree $i$, dehomogenizing at $h=1$ identifies the ambient polynomial space with $P_i$ and $J_i$ with $M_i$. Every allowed multiple can be padded to degree $i$ with $h$. The saturation corresponds to $I\cap P_i$ since every affine ideal identity has some finite degree cap. This is also saturation by the irrelevant ideal. Indeed $L/J$ vanishes from degree six onward and $h$ belongs to the irrelevant ideal. [pcc:unverified]

For $k=\min(i,3)$ write $b_k=1,13,91,455$ at successive indices. Modulo common rules the degree-$i$ space identifies with $P_k$. Thus the input quotient has Hilbert function $b_k-\dim(W_i\cap P_k)$, and the saturated quotient replaces $W_i$ by $W_6$. Their difference is the Hilbert function of $T=L/J$. [pcc:unverified]

| Degree | 0 | 1 | 2 | 3 | 4 | 5 | At least 6 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Input quotient | 1 | 13 | 91 | 454 | 442 | 364 | $n$ |
| Saturated quotient | 1 | 13 | $n$ | $n$ | $n$ | $n$ | $n$ |
| Torsion | 0 | 0 | $91-n$ | $454-n$ | $442-n$ | $364-n$ | 0 |

For $j\ge i$, multiplication by $h^{j-i}$ from $T_i$ to $T_j$ preserves the underlying affine polynomial. Its rank is
$$\dim(W_6\cap P_k)-\dim(W_j\cap P_k).$$
In particular $h^3$ is injective from degree two to five and $h^4T=0$. Thus **four is the exact saturation exponent**. The [power ranks](hilbert.csv) give the following complete list of chains. [pcc:unverified]

| First degree | Last degree included | Length | Multiplicity |
|---:|---:|---:|---:|
| 2 | 5 | 4 | $91-n$ |
| 3 | 5 | 3 | 273 |
| 3 | 4 | 2 | 78 |
| 3 | 3 | 1 | 12 |

To see the decomposition, maps from degree three onward are surjective. In degree three take the image of a degree-two basis and extend its independent images in degree five to a basis there, lifting the added vectors back to degree three. Complete the degree-four images by a basis of the kernel to degree five and lift those vectors as well. Finally add a basis of the kernel from degree three to four. This constructs independent chains of exactly the displayed lengths. [pcc:unverified]

## Verification

Run `./replay.sh /tmp/T765-results` with a fresh destination. The parent builds and checks its equations first. [falls.rs](falls.rs) consumes only their coefficients and produces the 455 reduced multiples per parameter by prefix extension. Elimination uses the last nonzero coefficient as pivot to expose intersections with the nested degree prefixes. [test_falls.py](test_falls.py) independently constructs the evaluation matrix from the published forms and the constraint values from Sylvester determinants. [verify.cpp](verify.cpp) checks all 2,691,325 multiple evaluations, tests the 182-column ranks, and recovers the 5,321 canonical relations by leftmost elimination on fiber evaluations. Every coefficient must match. Both routes also check the square extensions. [pcc:unverified]

Both binary files use one byte per field element, 455 coefficients per row in the parent monomial order, grouped by parameter. The multiples follow that same order for the multiplier. The kernels have $455-n$ rows per fiber, ordered by increasing pivot index. For each degree prefix, retain the rows whose pivots are in that prefix. [Falls.lean](Falls.lean) proves iteration, sharp uniform caps from a witness and completeness, and the exponent implication from the support and a surviving class. The polynomial arguments and finite rank checks are outside Lean. [pcc:unverified]

PCC-20261214-f59900 awaits independent verification. [pcc:unverified]
