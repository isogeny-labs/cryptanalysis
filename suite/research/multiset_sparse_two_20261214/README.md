# Sparse regularity two by a change of basis

**The thirteen product tables need only 15,005 terms in adapted coordinates.** This is sharp at minimum width. Keeping the elementary coordinates u,v,r and using indicators outside a four-point affine frame costs 19,037 terms after exhaustive optimization within that family. Both variants preserve exact regularity two and the 14,424 quadratic rows of [#2875](../multiset_reg_two_20261214/). [pcc:unverified]

| Representation | Width | Regularity | Equations | Terms | Forward map | Inverse map |
|---|---:|---:|---:|---:|---:|---:|
| [#2874](../multiset_quad_only_20261214/) | 8–12 | 3 | 335 | 13,761 | — | — |
| [#2875](../multiset_reg_two_20261214/) | 25–56 | 2 | 14,424 | 618,846 | — | — |
| Indicators | 25–56 | 2 | 14,424 | 15,005 | 25,411 | 22,559 |
| Elementary coordinates and indicators | 25–56 | 2 | 14,424 | 19,037 | 23,852 | 20,519 |

Terms count nonzero coefficients, including heads and constants. Equation support falls by 97.6% and 96.9% respectively relative to #2875. Including both explicit maps gives 62,975 and 63,408 coefficients, so the 95% saving applies to equations alone. The row count alone exceeds the degree-three term count. This comparison gives no runtime advantage. [pcc:unverified]

## Reading the export

Run `./replay.sh /tmp/sparse-two-export` with a fresh directory. This recreates the parent export and changes.json, checks its [digest](changes.sha256) and audits both systems. Without an argument the output directory is temporary. Entry t in changes.json contains pure and mixed. Use n from [sparse.csv](sparse.csv). All arithmetic is modulo 13. [pcc:unverified]

Let B be the first n entries of the [shared flag](../multiset_reg_two_20261214/flag.json) as a column, starting with one. In each variant take X = forward B and B = backward X. Both vectors start with one, so the remaining n−1 entries are the variables. The rhs list runs through pairs 1 ≤ i ≤ j < n in lexicographic order. Each entry is a list of index and coefficient pairs representing X_i X_j = sum(c X_k) over the listed [k,c]. An empty list means zero. The mixed vector begins with 1,u,v,r. The frame indices refer to the lexicographically sorted elementary triples, starting at zero. [pcc:unverified]

## Sharp support bound

For n distinct points regularity two implies that affine functions span all n functions, by reduction of monomials and interpolation. At minimum width w = n−1 the affine basis is independent. A complete product table needs H = w(w+1)/2 quadratic heads. Each variable is a nonzero function, hence so is its square. Each square requires at least one term on the right. This proves the lower bound H+w. [pcc:unverified]

The same bound holds for any quadratic presentation at this width with full highest degree-two layer. The coefficient matrix of quadratic parts has rank H. Its rows span every pair product, so the corresponding affine tails span the evaluations of those products. The w variable columns are independent. Choose w points giving an invertible minor. Linear combinations of variables can interpolate the w individual indicators on these points. Their squares still restrict to those indicators, so the product image has rank at least w. Nonzero coefficient counts dominate the two ranks separately. [pcc:unverified]

Omit one point and take the indicators of the other w points. The resulting affine basis has zero cross products and idempotent squares, giving equality. For product tables at these widths equality forces precisely this form up to nonzero scalings and permutation. Distinct variables must have disjoint supports, and a nonzero square must be a multiple of the same variable since a constant cannot vanish on another support. Thus each variable has one nonzero value. Separation forces each support to be a singleton. [pcc:unverified]

## Construction from multiplication alone

[adapt.py](adapt.py) reads only dimensions and the parent multiplication bytes as algebra inputs. Starting with the identity e = 1, refine every nonzero part e successively with X equal to u,v,r. For each a in F13 form [pcc:unverified]

```
e (1 − (X−a)^12).
```

Fermat's identity gives orthogonal projections onto each value. Since u,v,r determine the unordered triple as the roots of its monic cubic, all surviving parts after three steps are primitive. This recovers the points without input site lists. Pure omits the first indicator. Both variants use linear combinations of the old flag, hence elementary degree at most six. Degree five cannot suffice by the individual rank bounds of #2875. [pcc:unverified]

For mixed, choose four points F where 1,u,v,r restrict to a basis. Append all indicators outside F. Restricting to F and then its complement proves independence. The indicator squares each cost one tail term. Multiplication by u,v,r contributes one for each nonzero coordinate outside F. For each of the six elementary products q, interpolate the unique affine function L on F. Pay the support of L plus the number of sites where q differs from L. Those differences are exactly the remaining indicator coefficients. [pcc:unverified]

[frames.cpp](frames.cpp) solves by elimination and caches the cost of each interpolant. The [independent enumeration](independent.cpp) uses cross products and scalar triple products on the determinant sites in a different order and counts every residual directly. Both agree on the 2,754,183 valid frames out of 3,064,265 subsets, all minima, tie counts and lexicographically first winners. This proves optimality within this mixed family. Other bases retaining u,v,r remain open. [pcc:unverified]

## Exactness, setup and disclosure

The [verifier](test_sparse_two.py) reconstructs every fiber by direct Sylvester determinants, checks both transformations on the full-rank evaluation bases, and evaluates every product. Each head is a distinct quadratic monomial. The full second layer and empty first layer give exact regularity two. Reduction of a vanishing polynomial leaves an affine relation, zero by independence. Thus the equations generate the full reduced vanishing ideal without any extra graph equations. [SparseTwo.lean](SparseTwo.lean) checks conditional count implications, the savings arithmetic and induction from degree lowering. The ranks, algebraic arguments and enumerations remain outside Lean. [pcc:unverified]

Replay still builds the full #2875 tables. Splitting adds 8,772 applications of coordinate multiplication, plus linear combinations for projections, basis inversion and the frame searches. The action count excludes those latter costs. A single shared list is lost. The maps depend on the fiber and explicitly disclose its sites. In pure, reading u,v,r from backward at zero and the unit vectors already recovers every point. The small pure equations alone depend only on n. [pcc:unverified]

PCC-20261214-8b4dce awaits independent verification. [pcc:unverified]
