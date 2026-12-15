# Forty degree-ten entries suffice

The minimum number of degree-ten entries in the capped dictionary is now **between 36 and 40**. The [previous lower bound](../multiset_balance_20261214/README.md) applies unchanged. The [export](scaled.json) uses 17 entries of degree nine and 40 of degree ten. The exact minimum remains open. [pcc:unverified]

## Result on the thirteen F13 fibers

Use the [scaled singleton conventions](../multiset_scaled_20261214/README.md). For a fiber with n sites the image consists of zero and the n−1 scaled unit vectors. Each selected coordinate X_i of height a_i satisfies X_i² = a_i X_i and distinct coordinates multiply to zero. Affine interpolation is bijective, and all quadratic monomials reduce to affine functions. This preserves exact regularity two, minimum width n−1 and the sharp 15,005 equation terms. [pcc:unverified]

| Representation | Degree 9 | Degree 10 | Forward terms | Decoder terms | Total with equations |
|---|---:|---:|---:|---:|---:|
| #2882 | 16 | 41 | 11,854 | 1,620 | 28,479 |
| Joint exchanges, first interpolation | 17 | 40 | 11,910 | 1,608 | 28,523 |
| Same assignments and heights, sparse interpolation | 17 | 40 | 9,685 | 1,608 | 26,298 |

The exchange on its own increases support by 44 terms. Reducing the forward support removes 2,225 coefficients from that interpolation, saving 2,181 overall versus #2882. The [degree audit](degrees.csv) counts 2,296 forward terms at degree cap nine and 7,389 at cap ten. It certifies the necessary degrees for the fixed values. Support optimality is open. [pcc:unverified]

The export lists 581 heights recoverable from the square equations. Of those, 383 differ from one, compared with 393 before. Both constructions use 19 distinct interpolation domains and 55 entries with multiple heights. The decoder still discloses all sites, and construction uses the parent quotient maps. These are coefficient counts. They do not establish a timing improvement. [pcc:unverified]

## Moving the degree-nine entries

In [assignments.txt](assignments.txt), each row has 13 columns for t = 0 through 12. Row zero supplies the omitted sites. Rows 1 through 17 have cap nine and the remaining rows have cap ten. A nonnegative value indexes the sorted union of elementary triples from zero. A value of −1 means an unselected entry. [pcc:unverified]

The [starting assignment](start.txt) was an unsuccessful candidate with one failed degree-ten test. The [search](joint.cpp) exchanges memberships in pairs of rows. A move may include a single fiber or several linked by sites in the two rows. Each fiber retains its multiset of memberships. Row zero must stay complete. For every selected row, a site indicated on one fiber must be indicated on every other selecting fiber that contains that site. [pcc:unverified]

The search applies the restricted dual checks of [#2881](../multiset_packing_20261214/README.md) at both degree caps. It rejects moves breaking feasibility of the first 17 rows and scores degree-ten failures by forced zero heights and the size of the restricted system. Moving the low entries allows high entries to take different sites. The final assignment splits six sites across rows. For example, site 129 is indicated on fiber 9 by entry 37 and on fiber 2 by entry 43. [pcc:unverified]

| Large fibers omitted by a form | Degree 9 | Degree 10 |
|---|---:|---:|
| 0 | 2 | 39 |
| 1 | 13 | 1 |
| 2 | 2 | 0 |

The large fibers are 0,1,4,5,8,10,11,12. The two low entries missing two large fibers each also serve fiber 7. This is a feasible profile, without a claim that all solutions need this distribution. [pcc:unverified]

## Reducing support without changing any selected value

Let M be the monomial evaluation matrix on one entry's union of selecting fibers. It has 220 columns through degree nine or 286 through degree ten. Once Mc equals the desired heights and zeros, any vector v in the kernel gives M(c + av) = Mc for every a in F13. Values outside that union are unconstrained. [pcc:unverified]

[Sparse interpolation](sparse.py) obtains a basis of relations by carrying coefficient tags through elimination. It tries every nonzero multiplier of a sampled direction and keeps the best coefficient vector seen. Pivoting a direction on a current zero and eliminating that position from the other directions changes the basis while preserving the kernel. Small temporary increases in support are allowed. The [selector](choose.py) takes the sparsest result separately for each entry across ten runs, checking that all fiber records agree. Replay needs only the [winning seeds](seeds.txt). [pcc:unverified]

## Verification and search

Run `./replay.sh` here. It replays #2882 including its lower certificate, regenerates both interpolations from quotient data and compares the final export byte for byte. The [test](test_exchange.py) evaluates both maps on the original determinant fibers and checks ranks, heights, every quadratic product and the [decoder](audit.csv). It verifies identical fiber records and no support increase for any entry. [Lean](Exchange.lean) checks the conditional kernel and degree arguments. The finite computations and algebraic hypotheses remain outside Lean. [pcc:unverified]

To repeat the optional membership search, run these commands here using fresh output paths. The pinned assignment avoids dependence on the C++ search trajectory. [pcc:unverified]

```sh
./replay.sh /tmp/exchange-export
exp compute -- python3 -B ../multiset_packing_20261214/prepare.py /tmp/exchange-export/parent/parent ../multiset_scaled_20261214/colors.txt > /tmp/exchange-input
cut -d' ' -f1-47 /tmp/exchange-input > /tmp/exchange-export/ten
cut -d' ' -f48- /tmp/exchange-input > /tmp/exchange-export/nine
exp build -- g++ -std=c++17 -O3 -march=native joint.cpp -o /tmp/exchange-search
exp compute -- /tmp/exchange-search /tmp/exchange-export start.txt 12 17 6000000 /tmp/exchange-result
cmp assignments.txt /tmp/exchange-result
```

PCC-20261214-fe8dda awaits independent verification. [pcc:unverified]
