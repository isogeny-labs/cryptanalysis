# Auxiliary-Torus Summation-Polynomial Index Calculus for Prime-Field ECDLP

## A product-dimension obstruction and a P-256 cost audit

**Date:** 2026-12-11  
**Primary benchmark:** NIST P-256 / secp256r1, full prime-order group, uniform unknown scalar  
**Outcome:** rigorous negative results for two precisely scoped relation-solving models, plus exact toy-field evidence; no practical attack on P-256

## Abstract

The auxiliary-torus construction gives an explicit, algebraically structured factor base when a large smooth divisor of \(p+1\) is available. P-256 is a particularly attractive test case because \(2^{96}\mid p+1\). This note investigates whether the corresponding quadratic Chebyshev tower also makes Semaev relation finding cheap enough to beat Pollard rho.

The conclusion is negative for the natural coefficient-explicit and exact-enforcement routes.

1. **Grid-norm determinantal barrier.** For a separable membership polynomial of degree \(h\), the norm over an \(m\)-fold root grid is homogeneous of degree \(h^m\) in the coefficients of the relation polynomial. Consequently, any coefficient-linear determinantal formula for that norm, or for a nonzero polynomial multiple of it, has matrix dimension at least \(h^m\). This is a proof, not an extrapolation.
2. **Exact root-enumeration barrier.** A complete relation search using \(B^{m-1}\) assignments and modular Chebyshev gcd costs \(\widetilde O(B^{m-1})\) per target. Under the standard uniform-decomposition heuristic, collecting \(B\) relations and performing sparse linear algebra costs \(\widetilde O(n+B^2)\), hence \(\widetilde O(n)\) after optimization. Pollard rho costs \(\widetilde O(\sqrt n)\). Thus this exact algorithm has no crossover.
3. **Special-coefficient evidence.** For \(m=3\), the exact target-parametric Semaev norm attains degree \(4h^3\) at \(N=4,8,16\), with coefficient densities rising from 85.3% to 98.2%. Fresh-target checks and constructed-relation controls pass. These measurements rule out the hoped-for sparse explicit norm in the tested instances, but are not a general lower bound for specialized zero-tests.

At a hypothetical P-256 cube-root balance (\(m=5\), \(B=n^{1/6}\)), exact enumeration entails about \(2^{256}\) leaf searches before constants, versus about \(2^{128.33}\) expected Pollard group operations. The torus factor base exists at the required size; it is relation solving, not factor-base construction, that fails.

The obstruction does **not** rule out an undiscovered straight-line algorithm, an implicit algebraic identity, or a fundamentally different decomposition engine. A positive claim must bypass the stated models and satisfy the quantitative thresholds in Section 6.

## 1. Scope and computational model

Let \(E/\mathbb F_p:y^2=x^3+ax+b\), let \(P\) have prime order \(n\), and let \(Q=kP\) for a uniform \(k\in[0,n-1]\). The task is to recover \(k\) from public parameters. P-256 has cofactor one, so its full nonidentity group is the prime-order subgroup. For cofactor greater than one, the same statements apply after restricting the factor base and targets to the specified prime-order subgroup.

Excluded are weak or deliberately structured curve families, auxiliary inputs such as Cheon values, biased or partially known scalars, quantum algorithms, and complexity claims whose crossover requires astronomical parameter sizes. Toy curves are used only to validate algebra and scaling predictions.

The cost model is as follows.

- The base unit is an \(\mathbb F_p\) multiplication. An elliptic-curve group operation costs a constant \(c_G\) such units in a suitable coordinate system; implementation-dependent constants are kept explicit where units could be confused.
- \(\widetilde O_m\) suppresses constants depending on fixed \(m\) and polylogarithmic factors in \(p,n,B\). Exponents in \(n\) and \(B\) are never suppressed.
- Single-target accounting includes failed relation attempts, factor-base construction, precomputation, memory, and linear algebra. Multi-target amortization is not assumed.
- Parallelism changes wall-clock time, not total work. Memory is counted separately in field elements or point records.
- The relation probability uses the standard heuristic that decompositions behave uniformly up to constants depending on \(m\), signs, and permutations. This heuristic is identified wherever it is used; the algebraic correctness and per-attempt costs do not depend on it.

Pollard rho is costed in the same model. In an ideal random-walk model its expected work is
\[
W_\rho\approx \sqrt{\frac{\pi n}{2}}
\]
group operations. Distinguished-point parallelization gives near-linear speedup with the number of clients, subject to trail and server overheads; server storage is tunable through the distinguished-point rate [9]. An ideal negation-map improvement changes only the constant, to approximately \(\sqrt{\pi n/4}\), and does not affect any exponent comparison below.

## 2. The candidate construction

### 2.1 Torus coordinates and the factor base

Let \(T_0(u)=1\), \(T_1(u)=u\), and
\[
T_{k+1}(u)=2uT_k(u)-T_{k-1}(u).
\]
These Chebyshev/Dickson polynomials satisfy
\[
T_N\!\left(\frac{z+z^{-1}}2\right)=\frac{z^N+z^{-N}}2.
\]
For even \(N\), define
\[
X_N=\{u\in\mathbb F_p:T_N(u)=1\},\qquad
H_N(u)=\operatorname{radical}(T_N(u)-1),\qquad h=\deg H_N.
\]
The roots are \((\zeta+\zeta^{-1})/2\) with \(\zeta^N=1\), so
\[
h=\frac N2+1.
\]
For the non-split two-dimensional torus \(T_2(\mathbb F_p)\), of order \(p+1\), every required coordinate lies in \(\mathbb F_p\) when \(N\mid p+1\). The split case \(N\mid p-1\) has the same coordinate formula. Torus background and its connection with degenerate elliptic curves appear in Kohel [10].

For \(N=2^s\), membership has a quadratic tower
\[
u_0=u,\qquad u_{j+1}=2u_j^2-1,\qquad u_s=1.
\]
The candidate factor base uses one canonical sign per eligible curve \(x\)-coordinate:
\[
V_{E,N}=\{u\in X_N:u^3+au+b\text{ is a square in }\mathbb F_p\},\qquad B=|V_{E,N}|.
\]
Heuristically about half of the torus coordinates are curve \(x\)-coordinates, giving \(B\approx N/4\approx h/2\). This explicit factor base is a genuine use of curve and field structure beyond generic group operations, but by itself it says nothing about relation-search complexity.

### 2.2 Why P-256 motivates the test

Direct arithmetic from the public prime parameters gives:

| Curve | \(v_2(p+1)\) | Consequence for a power-of-two torus tower |
|---|---:|---|
| NIST P-224 | 1 | no nontrivial power-of-two tower |
| NIST P-256 | 96 | \(N=2^s\) available through \(s=96\) |
| NIST P-384 | 32 | tower through \(s=32\) |
| NIST P-521 | 521 | \(p+1=2^{521}\) |
| secp256k1 | 4 | short tower |
| Curve25519 | 1 | no nontrivial power-of-two tower |

The NIST/secp parameters are from SEC 2 [11], and Curve25519's prime is from RFC 7748 [12]. For P-256,
\[
p=\texttt{FFFFFFFF00000001000000000000000000000000FFFFFFFFFFFFFFFFFFFFFFFF},
\]
\[
n=\texttt{FFFFFFFF00000000FFFFFFFFFFFFFFFFBCE6FAADA7179E84F3B9CAC2FC632551}.
\]
The table measures only the power-of-two torus structure, not the smoothness of \(p+1\) in general.

### 2.3 The relation system

For a random point \(R=uP+vQ\), seek a decomposition into \(m\) factor-base points. Semaev's polynomial \(S_{m+1}\) reduces the \(x\)-coordinate search to
\[
S_{m+1}(x_1,\ldots,x_m,x_R)=0,\qquad H_N(x_i)=0\quad(1\le i\le m),
\]
followed by curve-membership and sign checks. The polynomial \(S_{m+1}\) has degree \(2^{m-1}\) in each variable [1].

The hopeful mechanism is that replacing the degree-\(h\) membership equations by the quadratic Chebyshev tower might permit a low-degree or implicit solver. The central question is not whether \(V_{E,N}\) can be constructed—it can—but whether the same tower solves this coupled system below the generic-group cost.

## 3. Closest prior art and the limited novelty claim

- **Semaev [1]** introduced summation polynomials and the prime-field bounded-coordinate index-calculus proposal, while leaving the bounded modular-system solver as the decisive open problem.
- **Petit, Kosters, and Messeng [2]** introduced factor bases defined by composed low-degree rational maps, including smooth-subgroup and auxiliary-curve constructions. Their composed-map framework is the closest direct precedent; the auxiliary-torus factor base is therefore not claimed as new.
- **Amadori, Pintore, and Sala [3]** developed a one-system prime-field variant and explicitly left the complexity of its polynomial system insufficiently understood. Kudo, Yokota, Takahashi, and Yasuda [4] studied acceleration and limitations of that line.
- **Petit's successive-resultant algorithm [5]** is relevant to composed systems, but a succession of resultants still has to control output degree, density, and the cost of unsuccessful targets.
- **Sparse-resultant theory**, especially Canny–Emiris [7] and the recent survey by Checa–Emiris–Konaxis [8], supplies the mixed-volume interpretation of the \(h^m\) degree. The proof below is elementary for split membership polynomials and does not depend on a new resultant theorem.
- **Recent general asymptotic algorithms use different machinery.** Kaarelson's repository states a \(p^{2/m+o(1)}\) algorithm and a best published crossover still far beyond deployed curves [13]. Akshima et al. state expected time \(2^{O(b/(\log b)^{1/4})}\) and explicitly place their estimated Pollard crossover far beyond P-256, P-521, and Ed25519 [14]. These results are outside this note's practical crossover requirement and are not addressed by the torus-specific obstruction.

A targeted literature search through 2026-12-11 covered summation-polynomial prime-field attacks, composed-map factor bases, torus/Chebyshev ECDLP constructions, sparse resultants, and recent subexponential ECDLP claims. I found no prior statement of the exact grid-norm determinantal obstruction applied to auxiliary-torus Semaev systems. **The limited new contribution claimed here is that application, together with the exact relation-cost accounting and reproducible special-Semaev measurements.** The underlying product formula and determinant-degree argument are elementary; no new general theory of resultants is claimed.

## 4. Result I: a rigorous grid-norm determinantal barrier

### Theorem 1

Let \(H(z)\) be monic and separable of degree \(h\), with roots \(\rho_1,\ldots,\rho_h\) in an algebraic closure. Let \(F(z_1,\ldots,z_m)\) have indeterminate coefficients, and define its grid norm by
\[
\mathcal N_{H,m}(F)=
\prod_{j_1=1}^h\cdots\prod_{j_m=1}^h
F(\rho_{j_1},\ldots,\rho_{j_m}).
\]
Then \(\mathcal N_{H,m}(F)\) is homogeneous of degree \(h^m\) in the coefficients of \(F\).

Furthermore, let \(M\) be a \(k\times k\) matrix whose entries are affine-linear forms in those coefficients. If
\[
\det M=\mathcal N_{H,m}(F)G
\]
for a polynomial \(G\) such that the right-hand side is nonzero and has degree at least \(h^m\), then \(k\ge h^m\). In particular, this holds when \(G\) is a nonzero extraneous factor.

### Proof

Each grid evaluation is linear in the coefficients of \(F\). The product contains exactly \(h^m\) such evaluations, proving homogeneity and degree. On the other hand, a \(k\times k\) determinant with affine-linear entries has degree at most \(k\) in those coefficients. The assumed determinant identity therefore forces \(k\ge h^m\). \(\square\)

For the split separable torus-membership equation, the grid norm is the product form of the corresponding resultant/norm, up to a nonzero constant. Sparse-resultant theory gives the same degree through the normalized mixed volume of the \(m\) axis segments \([0,h]e_i\), namely \(h^m\) [7,8].

### Consequence and exact scope

A coefficient-explicit Macaulay, toric-resultant, or other coefficient-linear determinantal construction for the full \(m\)-fold torus norm cannot be small: its matrix dimension is at least \(h^m\). Fast multiplication or evaluation can improve constants and polylogarithmic factors, but cannot change the dimension of such a formula.

This theorem does **not** prove that evaluating the norm at special Semaev coefficients requires \(h^m\) field operations. It does not cover a straight-line program, a black-box numeric determinant evaluation, a sparse factorization visible only after specialization, or a zero-test that avoids the norm. Section 5 therefore tests the specialized coefficients directly rather than overclaiming Theorem 1.

## 5. Result II: exact Chebyshev relation search and its total cost

### 5.1 A complete per-target algorithm

Precompute \(V=V_{E,N}\), with \(B=|V|\). For a target \(x_R\), enumerate
\[
(x_1,\ldots,x_{m-1})\in V^{m-1}.
\]
At each leaf, form
\[
f(u)=S_{m+1}(x_1,\ldots,x_{m-1},u,x_R),
\]
whose degree is at most the constant \(d_m=2^{m-1}\). Compute
\[
g(u)=\gcd(f(u),T_N(u)-1)
\]
without expanding \(T_N\). For \(N=2^s\), start with \(T_1(u)=u\) and perform \(s\) squarings \(T_{2k}=2T_k^2-1\) modulo \(f\). Each modular multiplication has constant cost for fixed \(m\). Every root of \(g\) is a candidate for \(x_m\); retain candidates in \(V\) and verify the point signs and the actual group relation.

Correctness is immediate: every decomposition has a prefix in \(V^{m-1}\), and its last coordinate is both a root of \(f\) and a root of \(T_N-1\). Conversely, every returned candidate is explicitly verified. The algorithm also terminates with a proof of no decomposition after examining every prefix.

The per-target cost is
\[
C_{\mathrm{target}}=\widetilde O_m(B^{m-1}),
\]
with \(O(1)\) additional working memory per worker, excluding the shared factor base. Naive precomputation of \(H_N\), its roots, and \(V\) fits in \(\widetilde O(B^2)\) field operations and \(O(B)\) storage; faster polynomial root finding improves only logarithmic factors here.

This is an exact algorithm, not a heuristic resultant-degree estimate. The experiments in Section 7 validate its \(m=3\) leaf root sets against direct membership tests.

### 5.2 Relation collection and linear algebra

Under the standard uniform-decomposition heuristic, a random target has a decomposition with probability
\[
\pi_{m,B}\asymp c_m\frac{B^m}{n},
\]
where \(c_m\) accounts for signs, permutations, and repeated-coordinate conventions. Collecting \(B\) usable relations requires
\[
A\asymp \frac{B}{\pi_{m,B}}
\asymp c_m^{-1}\frac{n}{B^{m-1}}
\]
targets. Relation collection therefore costs
\[
W_{\mathrm{rel}}
=A\,C_{\mathrm{target}}
=\widetilde O_m(n).
\]
Sparse linear algebra on approximately \(B\) rows with \(O(m)\) entries per row costs \(\widetilde O_m(B^2)\) and \(O(B)\) memory. Including target generation and precomputation does not change the total
\[
W_{\mathrm{torus-enum}}=\widetilde O_m(n+B^2).
\]
For \(B\le\sqrt n\), relation collection dominates and the total is \(\widetilde O_m(n)\); for larger \(B\), linear algebra is at least that large. Hence the optimized exact-enumeration route has no Pollard crossover.

### 5.3 The threshold any replacement solver must meet

Suppose instead that one relation attempt, including failure, costs \(\widetilde O(B^\gamma)\). Then
\[
W(B)=\widetilde O\!\left(nB^{\gamma-m+1}+B^2\right).
\]
When \(\gamma<m-1\), the formal balance is
\[
B=n^{1/(m+1-\gamma)},\qquad
W=n^{2/(m+1-\gamma)+o(1)}.
\]
Consequently:

- an asymptotic improvement over Pollard's \(n^{1/2}\) exponent requires **\(\gamma<m-3\)**;
- a cube-root \(n^{1/3}\) algorithm requires **\(\gamma\le m-5\)**;
- exact Chebyshev enumeration has **\(\gamma=m-1\)** and yields total work \(\widetilde O(n)\).

Thus, for example, a cube-root mechanism at \(m=5\) would need relation solving in polylogarithmic time in \(B\); at \(m=6\) it could afford at most linear-in-\(B\) solving. The quadratic tower alone does not supply either threshold.

## 6. What would count as a positive result

A credible continuation must exhibit a solver outside the two models above and include unsuccessful targets in its cost. In particular:

- for \(m=5\), anything short of \(\gamma<2\) cannot even improve Pollard's exponent, while cube root requires \(\gamma\le0\);
- for \(m=6\), Pollard improvement requires \(\gamma<3\), while cube root requires \(\gamma\le1\);
- target-independent precomputation must be charged to the single-target attack, and its output cannot hide a dense norm or a product-dimensional matrix;
- parallel leaf evaluation does not reduce total work or the memory required for linear algebra.

The most precise remaining positive possibility is a specialized algebraic identity or implicit zero-test for the known Semaev coefficients. The measurements below give no evidence for the simplest explicit-norm version of that hope, but they do not exclude it mathematically.

## 7. Exact toy-field experiments

### 7.1 Target-parametric norm

For \(m=3\), define
\[
R_{E,N}(t)=
\prod_{u_1,u_2,u_3\in X_N}S_4(u_1,u_2,u_3,t).
\]
Because \(H_N\) is monic and separable, this is exactly the product of the resultants eliminating \(u_3\), up to an irrelevant nonzero sign convention. Since \(S_4\) has degree four in \(t\),
\[
\deg R_{E,N}\le 4h^3.
\]
The program evaluates this product exactly at \(t=0,\ldots,4h^3\), interpolates in \(\mathbb F_p[t]\), and checks fresh targets outside the interpolation set. It also constructs \(R=P_1+P_2+P_3\) from torus-factor-base points and verifies both \(S_4(x_1,x_2,x_3,x_R)=0\) and \(R_{E,N}(x_R)=0\).

All cases use the toy curve \(y^2=x^3+x+1\) over the stated field.

| \(p\) | \(N\) | \(h\) | \(B\) | degree bound \(4h^3\) | measured degree | nonzero coefficients | density |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 139 | 4 | 3 | 1 | 108 | 108 | 93 / 109 | 85.32% |
| 503 | 8 | 5 | 3 | 500 | 500 | 472 / 501 | 94.21% |
| 2927 | 16 | 9 | 5 | 2916 | 2916 | 2865 / 2917 | 98.22% |

Every fresh-target interpolation check passed. The \(N=8,16\) constructed-relation controls passed; \(N=4\) has only one curve point in the toy factor base and therefore cannot supply a three-point control.

**Measured conclusion:** the specialized target-parametric norm shows no exceptional degree drop or sparse cancellation in these instances. The near-full support is evidence against materializing a compact explicit norm.

**Non-conclusion:** these three toy fields do not prove density for all curves and sizes, and density of \(R_{E,N}\) would not by itself imply an \(\Omega(h^3)\) lower bound for a zero-test at one numeric target.

### 7.2 Exact root-enumeration validation

For \(m=3\), the implementation enumerates \(B^2\) prefixes and compares the modular Chebyshev-gcd root set at every leaf with direct evaluation of \(S_4\) on \(X_N\).

| \(N\) | Leaves \(B^2\) | Chebyshev squarings per leaf | Leaf root sets identical | Constructed relation recovered |
|---:|---:|---:|---|---|
| 4 | 1 | 2 | yes | not applicable |
| 8 | 9 | 3 | yes | yes |
| 16 | 25 | 4 | yes | yes |

These checks validate the arithmetic and completeness of the exact baseline at small size. They are not timing evidence for P-256.

## 8. P-256 benchmark: concrete extrapolation

This section is an extrapolation from exact formulas and public parameters, not a P-256 experiment. Its purpose is to test the only regime in which a cube-root claim would be relevant.

Take \(m=5\) and \(B=n^{1/6}\), the factor-base size suggested by a cube-root balance. Then
\[
\log_2 B\approx42.67,\qquad
N\approx4B\quad\Rightarrow\quad \log_2N\approx44.67.
\]
Since \(44.67<96\), P-256's power-of-two torus is large enough for this factor base. This confirms that the negative conclusion is not caused by an unavailable tower.

For exact enumeration:

- expected target attempts: \(A\asymp n/B^4\), so \(\log_2 A\approx85.33\);
- leaves per attempt: \(B^4\), so \(\log_2(B^4)\approx170.67\);
- total leaf searches: \(\log_2(AB^4)\approx256.00\), up to the decomposition constants;
- Chebyshev work: about \(s\approx45\) constant-degree modular squarings per leaf, before gcd and evaluation constants, giving an idealized total near \(2^{261.5}\) such squaring units;
- sparse linear algebra: \(\widetilde O(B^2)\), with \(\log_2(B^2)\approx85.33\);
- factor-base storage: \(B\approx2^{42.67}\) entries. One 32-byte field element per entry already requires about \(2^{47.67}\) bytes, approximately **200 TiB**, before points, relation rows, indices, and algorithmic overhead.

For comparison, direct substitution of the public P-256 group order gives
\[
\log_2\sqrt{\pi n/2}\approx128.32575
\]
expected Pollard group operations, or \(127.82575\) with an idealized negation-map constant improvement. A group operation and a leaf search both reduce to constant numbers of field operations for fixed \(m\); those constants cannot close an approximately 128-bit gap in dominant work.

| Resource | Torus exact enumeration at \(m=5,B=n^{1/6}\) | Parallel distinguished-point Pollard rho |
|---|---|---|
| Dominant total work | about \(2^{256}\) leaf searches, before per-leaf costs | about \(2^{128.33}\) group operations |
| Precomputation | torus roots, curve filtering, summation polynomials; \(\widetilde O(B^2)\) naive | constant-size walk tables per target |
| Linear algebra | \(\widetilde O(B^2)\), \(\log_2(B^2)\approx85.33\) | collision recovery only |
| Memory | at least \(O(B)\) factor-base/relation storage; about 200 TiB per 32-byte coordinate at this \(B\) | tunable distinguished-point server storage; constant storage per client |
| Ideal parallel scaling | targets and leaves are parallelizable; linear algebra adds communication and shared-memory costs | near-linear client scaling until distinguished-point/trail overheads |
| Single-target crossover | none: optimized total is \(\widetilde O(n)\) | baseline \(\widetilde O(\sqrt n)\) |

If one instead insists on a coefficient-linear determinantal norm formula, Theorem 1 gives dimension at least \(h^m\). At the same P-256 balance, \(h\approx2B\), so \(\log_2(h^5)\approx218.3\). This is a matrix-dimension bound in the stated model, not a claim that every possible specialized evaluation needs that much time.

## 9. Generalization to comparable standard curves

The negative results separate cleanly from the availability of the torus.

- **Theorem 1 generalizes verbatim** to any split separable membership polynomial and any relation polynomial. Longer Chebyshev towers increase \(h\) but do not alter the \(h^m\) coefficient degree.
- **The exact-enumeration accounting generalizes** whenever the factor base has size \(B\) and the last-coordinate membership map can be evaluated modulo a constant-degree polynomial in \(O(\log N)\) operations. The total remains \(\widetilde O(n+B^2)\).
- **P-521** has the longest possible power-of-two tower, \(p+1=2^{521}\), but receives no relation-solving advantage from that fact alone.
- **P-384 and secp256k1** have shorter power-of-two towers, while **P-224 and Curve25519** lack a nontrivial one. Other smooth divisors can define analogous factor bases, but smoothness changes factor-base availability, not the product-grid obstruction.
- **Prime-order subgroups with uniform scalars** are handled by subgroup membership checks; no biased scalar or auxiliary-input assumption is needed. Birational coordinate changes on comparable Montgomery/Edwards curves do not change the asymptotic grid dimension.

Accordingly, the evidence does not identify a P-256-specific weakness. P-256 merely makes the candidate construction available at sizes that expose its failure clearly.

## 10. Final assessment

The auxiliary-torus idea succeeds at constructing a structured factor base and at filtering one restricted variable in polylogarithmic time. It fails at the coupled multivariate relation search:

1. full coefficient-linear determinantal norm formulas have dimension at least \(h^m\);
2. exact enumeration of the remaining \(m-1\) coordinates gives \(\gamma=m-1\), so relation collection costs \(\widetilde O(n)\);
3. the tested special Semaev norms are full-degree and increasingly dense, with no observed exceptional cancellation;
4. at the P-256 cube-root balance, total work and memory remain vastly above parallel Pollard rho.

This satisfies the requested negative research outcome with a precise obstruction and reproducible evidence. It is not an impossibility theorem for all non-generic ECDLP algorithms. A future positive result must identify structure outside these models and demonstrate, including failure costs and memory, that it meets \(\gamma<m-3\) for any asymptotic Pollard improvement or \(\gamma\le m-5\) for cube root.

## 11. Reproduction

The primary repository evidence is the dependency-free Rust example `suite/examples/aux_torus_product_dimension.rs` and its deterministic `rust-results.txt` output. It implements exact finite-field arithmetic, the quadratic-resultant construction of `S4`, norm interpolation, fresh-target checks, constructed-relation controls, modular Chebyshev-gcd root enumeration, public-prime `v2(p+1)` calculations, and P-256 cost arithmetic.

Run the focused checks from the repository root (a Rust toolchain with Clippy is required):

```bash
clippy-driver --edition=2021 --test -D warnings   suite/examples/aux_torus_product_dimension.rs -o /tmp/aux_torus_tests
/tmp/aux_torus_tests

clippy-driver --edition=2021 -D warnings   suite/examples/aux_torus_product_dimension.rs -O -o /tmp/aux_torus_reproduce
/tmp/aux_torus_reproduce > rust-results.txt

rustfmt --edition 2021 --check suite/examples/aux_torus_product_dimension.rs
```

Environment used: `rustc` and `clippy-driver` 1.100.1 (20ddd0171 2026-11-25). Six tests pass; test and release builds are warning-free under `-D warnings`; strict Clippy passes; `rustfmt --check` passes. Two complete executions produce identical output. No random input is used.

The frozen measurements are:

- `N=4`: degree 108, 93 nonzero coefficients, one root-enumeration leaf;
- `N=8`: degree 500, 472 nonzero coefficients, nine leaves, constructed target 400 recovered;
- `N=16`: degree 2916, 2865 nonzero coefficients, 25 leaves, constructed target 2849 recovered.

SHA-256 hashes of the primary evidence:

```text
bcf044ca056fb1fafddbf8023cf49f8845c91fbc9f17f32f1386e984e6d2579f  aux_torus_product_dimension.rs
30eb55839e25af0ca844b4d2cec119966973f95369d09dec395772993137c7c4  rust-results.txt
```

The original Python/SymPy prototype was used only as an exploratory cross-check and is not the repository's primary implementation. The Rust program independently reproduces every reported value.

### Formalization status

The grid-norm determinantal barrier has a complete written proof in Section 4. No Lean declaration or Lean build is claimed in this PR. The remaining formalization obligations are: define the split-membership grid norm, prove its homogeneity and coefficient degree, and bind the determinant-degree bound to that statement. The exact-enumeration correctness argument and the toy controls likewise remain paper/Rust evidence rather than kernel-checked theorems.

## References

[1] I. Semaev, “Summation polynomials and the discrete logarithm problem on elliptic curves,” 2004. [IACR ePrint 2004/031](https://eprint.iacr.org/2004/031.pdf).

[2] C. Petit, M. Kosters, and A. Messeng, “Algebraic Approaches for the Elliptic Curve Discrete Logarithm Problem over Prime Fields,” PKC 2016. [Author PDF](https://people.maths.ox.ac.uk/petit/files/16PKC_primeECDLP.pdf).

[3] A. Amadori, F. Pintore, and M. Sala, “On the discrete logarithm problem for prime-field elliptic curves,” *Finite Fields and Their Applications* 51 (2018), 168–182. [IACR ePrint 2017/609](https://eprint.iacr.org/2017/609.pdf).

[4] M. Kudo, Y. Yokota, Y. Takahashi, and M. Yasuda, “Acceleration of index calculus for solving ECDLP over prime fields and its limitation,” 2018. [DOI](https://doi.org/10.1007/978-3-030-00434-7_19).

[5] C. Petit, “Finding Roots in GF(\(p^n\)) with the Successive Resultant Algorithm,” *LMS Journal of Computation and Mathematics* 17A (2014), 203–217. [IACR ePrint 2014/506](https://eprint.iacr.org/2014/506).

[6] S. D. Galbraith and P. Gaudry, “Recent progress on the elliptic curve discrete logarithm problem,” *Designs, Codes and Cryptography* 78 (2016), 51–72. [HAL version](https://inria.hal.science/hal-01215623/document).

[7] J. Canny and I. Z. Emiris, “A subdivision-based algorithm for the sparse resultant,” *Journal of the ACM* 47 (2000), 417–451. [DOI](https://doi.org/10.1145/337244.337247).

[8] C. Checa, I. Z. Emiris, and C. Konaxis, “A sparse overview on sparse resultants,” 2026. [arXiv:2602.13039](https://arxiv.org/abs/2602.13039).

[9] P. C. van Oorschot and M. J. Wiener, “Parallel collision search with cryptanalytic applications,” *Journal of Cryptology* 12 (1999), 1–28; see also S. Galbraith, *Mathematics of Public Key Cryptography*, Chapter 14. [Chapter PDF](https://www.math.auckland.ac.nz/~sgal018/crypto-book/ch14.pdf).

[10] D. R. Kohel, “Constructive and destructive facets of torus-based cryptography,” 2004. [Author PDF](https://www.i2m.univ-amu.fr/perso/david.kohel/pub/torus.pdf).

[11] Certicom Research, “SEC 2: Recommended Elliptic Curve Domain Parameters,” Version 2.0, 2010. [SEC 2 PDF](https://www.secg.org/sec2-v2.pdf).

[12] A. Langley, M. Hamburg, and S. Turner, “Elliptic Curves for Security,” RFC 7748, 2016. [RFC text](https://www.rfc-editor.org/rfc/rfc7748.html).

[13] K. Kaarelson, “A Fast Algorithm for Elliptic-Curve Discrete Logarithms,” research repository and paper versions, 2026. [Repository](https://github.com/kaarelkaarelson/fast-ecdlp).

[14] Akshima, R. Bacho, Y.-H. Huang, E. Kiltz, A. Nishaburi, S. Nooripoor, N. Tittelbach, and E. Wiedijk, “A Subexponential Time Algorithm for Elliptic Curve Discrete Logarithm,” 2026. [IACR ePrint 2026/3187](https://eprint.iacr.org/2026/3187).
