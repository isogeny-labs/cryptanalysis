# Constructing twelve complete S₄ rows from three degree layers

[The support bound](../s4_support_20261213/README.md) forces all 45 degree-8 monomials to occur across the minimum 12 added relations at width 11. We can use all 45 while constructing only **12 complete projected polynomials**. In 891 fixed cases the lifted rows agree coefficient by coefficient with full projection. Both presentations reach regularity 9. [pcc:unverified]

![Incremental multiplication counts](report.svg)

If the goal is simply reaching degree 9 on this panel, the [36-row prefix](../s4_prefix_20261213/README.md) uses the fewest field multiplications of the four methods. For a minimum-size presentation, selective lifting reduces multiplications by 11.7% against full projection. [pcc:unverified]

## Construction

Use the [same 891 cases](../s4_support_20261213/results.csv) over $\mathbb F_{13}$ with $a=b=1$. Each bit of the grid mask marks a node included in the width-11 subset. The original presentation keeps the grid generators and the echelon span $B$ of $N(Qp)$ for multipliers through degree 7. These normal forms are cached. Regularity means the first degree filled by the ideal of filtered heads after constant row operations. [pcc:unverified]

For each monomial $p$ of degree 8 in $u,v,r$, choose its first dividing variable $X_j$. The shifted parent $s_p=X_jN(Qp/X_j)$ has degree at most 11. Let $E$ first reduce by the monic grid pivots of degree 11, then remove all pivots of $B$ in descending order. Its output is the projected remainder for $p$. The new row is in the original ideal. The implementation constructs the following representation.

1. Shift only terms of degree at least 7 from the cached parent. In the shifted row and the reducing pivots keep degrees 8 to 11. Reduce this suffix through degree 8.
2. Discard the degree-11 zeros and all old pivot columns. The 166 columns of degrees 8 to 10 leave 66 free columns on every input. Prepend 45 coefficient columns initialized as an identity matrix. Eliminate in descending column order. The new rows have full projected rank 45 in the retained polynomial columns, so the coefficient columns never furnish a pivot.
3. Build the degree-9 block from the old heads. In ascending pivot order append products of each degree-8 head by the three variables, then degree-9 heads themselves. Select a row when its contribution increases the rank. The selected nine low rows and three middle rows fill degree 9. Their coefficient vectors together use all 45 positions.
4. For each selected coefficient vector $c$ accumulate one polynomial $\sum_p c_p s_p$ directly from the cached parents, now using all their degrees. Reduce it once by $E$. Insert the resulting 12 full rows into the old basis. [pcc:unverified]

## Why the lift recovers the full polynomial

Write $T$ for truncation that keeps degrees at least 8. A pivot update on a row $v$ at position $i$ with normalized pivot row $b_i$ sends $v$ to $v-v_i b_i$. At a retained position, the update on $Tv$ with $Tb_i$ agrees with truncating the full update. At lower positions the pivot row has no retained coefficients because its leading position is below the cut. Induction through the fixed sequence gives $TE=E_{\rm top}T$. [pcc:unverified]

The same argument applies during elimination of the candidate rows. Because all 45 pivots occur above the cut, the full and truncated versions use identical pivot positions, normalization factors and row operations. Removing old pivot columns preserves their order and loses only zeros. The identity columns therefore record the full combination coefficients. Each fixed pivot update is linear, so

$$
E\left(\sum_p c_p s_p\right)=\sum_p c_p E(s_p).
$$

The right side is the complete row produced by full elimination, including its entire affine tail. This justifies lifting after selection. If rank falls at truncation, extra rows below the cut can matter. The code asserts full retained rank and makes no claim for that case. [pcc:unverified]

## Costs on all 891 cases

| Method | Added rows used | Multiplications | Subtractions | Inversions |
|---|---:|---:|---:|---:|
| Selective lift | 12 | 816,876,368 | 810,992,189 | 188,001 |
| Full projection and selection | 12 | 924,769,996 | 916,039,478 | 188,001 |
| Direct filtration | 45 | 903,037,519 | 894,809,638 | 128,304 |
| Fixed prefix | 36 | 645,796,432 | 638,878,368 | 112,325 |

Selection uses 473,586,228 multiplications, lifting 329,663,801, and insertion and profiling 13,626,339. In every case selective lifting beats both full methods in multiplication count and loses to the fixed prefix. In aggregate it uses 9.5% fewer multiplications than direct filtration and 26.5% more than the prefix. It also uses more inversions than either direct method. No timing or general speedup follows. [pcc:unverified]

Counts begin with the base and cached parents available. Full projection uses the entire grid remainders, removes old pivots, echelonizes the projected rows, selects heads, reinserts the chosen rows and computes the profile. The two direct methods insert unprojected remainders and compute the profile. Selective lifting includes its coefficient columns, accumulation by subtraction of negative multiples, full reduction of selected combinations and final profile. Normalization charges one inversion and one multiplication per nonzero coefficient. Pivot updates charge one subtraction and multiplication per nonzero pivot coefficient. Index shifts, copying, modular reductions, shared setup and verification assertions are excluded.

### Logical coefficient storage

| Data retained | Field entries per input |
|---|---:|
| Truncated basis including combination coefficients | 4,001–4,005 |
| Truncated basis plus selection block | 5,541–5,545 |
| Full projected basis plus selection block | 9,772–9,781 |
| Twelve reconstructed rows | 1,875–1,885 |
| Added affine basis from 45 direct rows | 8,232–8,241 |
| Added affine basis from 36 direct rows | 6,849–6,860 |

These are sums of logical row lengths through the pivot, counting internal zeros. The first two rows overlap. The selection block is released before lifting. For the direct methods and final output we subtract the old basis lengths. These are specific stored matrices, excluding shared caches, temporary vectors, allocation capacity, profile blocks and verifier copies. They do not measure peak memory. [pcc:unverified]

## Evidence and limitations

The [Rust test](main.rs) completes selective lifting before building the full reference. It compares all retained pivot suffixes, selected indices, full selected vectors and the entire resulting affine basis and profile. The direct and prefix paths are checked for their cutoff. Their counts are also compared with the previous replay in [report.py](report.py). The methods share grid generation, field arithmetic and echelon primitives. This is a fixed-panel comparison. The minimum row count is relative to the base and layer in #2800. [pcc:unverified]

After the lab checkpoint gate run `./verify.sh` to check [pins](inputs.sha256), [all rows](results.csv.gz) and [axioms](lean-axioms.txt). Run `python3 report.py` and `rsvg-convert -f pdf -o report.pdf report.svg` to regenerate the [PDF](report.pdf). The [protocol](protocol.txt) predates the measurements. PCC-20261214-d75a1c awaits independent verification. [pcc:unverified]

The [Lean replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49201041316/job/151358441039) checked [Lift.suffix and Lift.combine](Lift.lean). The first proves suffix agreement for a list of retained pivots given agreement of the input and pivot suffixes. The second proves commutation with finite linear combinations given zero preservation and the scaled-addition identity. Both use propext. Formalization is partial. The field linearity of the concrete reduction, omitted low pivots, adaptive pivot agreement and empirical claims remain outside Lean. No fresh external kernel replay was run. [pcc:unverified]

The next question is whether the work of reducing the high layers twice can be removed. The fixed 36-row prefix supplies a lower multiplication count to aim for while retaining just twelve output rows.
