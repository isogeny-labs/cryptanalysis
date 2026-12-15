# Regularity two at minimum width

**One ordered family gives exact regularity two on all thirteen F13 summation fibers.** It retains u,v,r and all four draw7 forms. Each n-site fiber needs n−1 variables and maximum elementary degree six. The shared family attains both minima and maximizes the number of low-degree coordinates at every prefix and cutoff simultaneously. The price is 14,424 quadratic equations with 618,846 nonzero terms across the thirteen systems. [pcc:unverified]

| Parameters t | Sites n | Width | Rows | Individual rank through five | Shared slots through five |
|---|---:|---:|---:|---:|---:|
| 2, 9 | 26 | 25 | 325 | 24 | 24 |
| 3, 6 | 27 | 26 | 351 | 25 | 25 |
| 7 | 42 | 41 | 861 | 36 | 36 |
| 4, 8, 11 | 55 | 54 | 1,485 | 50 | 49 |
| 10 | 56 | 55 | 1,540 | 50 | 50 |
| 1, 5, 12 | 56 | 55 | 1,540 | 52 | 50 |
| 0 | 57 | 56 | 1,596 | 52 | 51 |

## Using the product tables

Run `./replay.sh /tmp/reg-two-export` with a fresh destination. Without an argument replay uses a temporary directory. The script regenerates tables.bin and checks its [digest](tables.sha256). Running `exp compute -- python3 -B test_reg_two.py` checks the committed flag and reconstructs that same digest independently. [pcc:unverified]

For a sorted triple a,b,c use elementary coordinates u = a+b+c, v = ab+ac+bc and r = abc. Take the first n slots of [flag.json](flag.json), starting with the constant one. Each slot gives coefficients in u,v,r in increasing degree starting at zero, then lexicographic order of sorted factor lists with indices 0,1,2. Missing trailing coefficients are zero. The next three slots are u,v,r. Slots 10 through 13 are the four draw7 forms from [#2868](../multiset_grid_degree_20261214/). Every other slot is a monomial. [pcc:unverified]

Read tables.bin in increasing t from 0 through 12, using n from [audit.csv](audit.csv). In each block take pairs 1 ≤ i ≤ j < n in lexicographic order. For each pair read n unsigned bytes, one field element per byte, forming coefficients c indexed from zero. The complete equations over F13 are [pcc:unverified]

```
X_i X_j = c[0] + sum(c[k] X_k for 1 <= k < n).
```

Here X_i is the variable for slot i+1. No additional graph, field or parameter equations are needed. [pcc:unverified]

## Width, row count and exact ideal

Use the first degree filled by the ideal of highest homogeneous parts. If degree two is full, every quadratic monomial agrees with an affine function on the points. Indeed take a homogeneous representation by the highest parts and subtract the corresponding multiples of the original equations. Multiplying reduces every higher degree as well. Interpolation on n distinct points requires n independent functions, so width w must satisfy w+1 ≥ n. [pcc:unverified]

At equality the affine functions form a basis. There are no nonzero affine equations, so every direction in homogeneous degree two needs a quadratic leading row. Its dimension is w(w+1)/2 = n(n−1)/2. The product tables give exactly one row for each monomial, with distinct unit heads. Degree one remains unfilled. All rows vanish on the fiber. Reducing a vanishing polynomial by them leaves an affine function vanishing on all n points, necessarily the zero polynomial. Thus the tables generate the full reduced vanishing ideal, with exact regularity two. [pcc:unverified]

## A sharp nested degree profile

Let H_t(d) be the evaluation rank through elementary degree d on fiber t. A single fiber permits H_t(d) independent slots through d by successively extending bases. In every case H_t(5) < n and H_t(6) = n, so even a separate choice needs degree six. The constant counts as one slot. [pcc:unverified]

For a shared list let L(j,d) count slots through degree d among the first j. For j ≤ n_t these slots must be independent on fiber t. Past that fiber, at most one further low slot is possible per step. Consequently [pcc:unverified]

```
L(j,d) ≤ min(j, min_t (H_t(d) + max(0,j−n_t))).
```

This obstructs simultaneous attainment of every individual rank. For example, the 42-site fiber has only nine independent slots through degree two. The first 26 slots must therefore give up one of the ten available on a 26-site fiber. Likewise at slot 55 the 42-site fiber allows at most 36+13 = 49 slots through degree five. The shared list attains all 399 bounds for j from 1 to 57 and d from 0 to 6. Its [profile](profile.csv) therefore minimizes the sorted degree sequence of every prefix component by component. [pcc:unverified]

## Construction and independent checks

As in [#2873](../multiset_cubic_width_20261214/), the 455-dimensional ambient algebra is a product of fields on sorted triples. The quotient by the symbolic quartic's multiplication image retains exactly its zero factors. [tables.py](tables.py) uses these projection maps and elementary monomials through degree twelve. Synthesis takes no target site lists. [pcc:unverified]

At each cutoff start with zero slots and update by the minimum of the preceding count plus one and the least rank on still active fibers. The increments are zero followed by one across cutoffs, specifying the degree for each new slot. Fill the slots in increasing degree then index, so a late low-degree slot is reserved before choosing earlier high-degree forms. Accept a column only when independent on every fiber using that position. The four reserved draw7 forms and first admissible monomials suffice. The quadratic in slot 43 is available immediately after the 42-site constraint ends. Project each elementary product and solve in the selected basis. [pcc:unverified]

[Direct verification](test_reg_two.py) recomputes Sylvester determinants on every sorted triple, checks elementary separation and ranks, inverts the evaluation matrices, reconstructs and evaluates every product, and compares all 752,973 bytes. It checks the explicit minimum formula independently of the recurrence. [RegTwo.lean](RegTwo.lean) checks conditional width and row bounds, prefix growth and the induction from affine membership and degree lowering. Finite ranks and polynomial arguments remain outside Lean. [pcc:unverified]

## Comparison with regularity three

[#2874](../multiset_quad_only_20261214/) used 335 equations with 13,761 terms at widths 8, 10 and 12. Here widths rise to 25–56. Support includes every quadratic head and all nonzero right-hand coefficients including constants. The new row count alone exceeds the previous term count. This is a degree optimum with a substantial storage cost. [pcc:unverified]

Both builds use the same seven 455-square actions and thirteen padded quotient maps, with 5,902 actions for ideal images and 371 for the elementary pool. These figures exclude projection and elimination. In place of 416 shuffled bases the table build projects all 455 elementary words for each fiber, expands 1,596 distinct shared products and solves 14,424 reductions. There is no runtime claim. The earlier widths revealed a size class. Here width gives the exact site count and the multiplication tables directly represent the coordinate algebra. Both systems determine the sites. [pcc:unverified]

PCC-20261214-0ab740 awaits independent verification. [pcc:unverified]
