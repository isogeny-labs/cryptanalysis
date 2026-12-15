# Between 36 and 41 degree-ten entries

The [previous interval](../multiset_packing_20261214/README.md) of 35–42 narrows to **36–41** for 57 scaled singleton forms of elementary degree at most ten across all thirteen F13 fibers. The exact minimum is open. The lower bound permits arbitrary selections and omissions. The construction actually splits several sites across rows. [pcc:unverified]

## How the upper bound changed

A single proper coloring gives one color per site across the entire union. Instead, [assignments](assignments.txt) uses rows 1 through 57 for dictionary entries and columns 0 through 12 for fibers. A value of −1 means unselected. Other values are zero-based site indices in the sorted union of 295 elementary triples. Row zero lists each fiber's omitted site. Within one row a site must be used consistently on every selecting fiber containing it. Between rows a shared site may serve different entries if their respective selections permit it. [pcc:unverified]

For example, site 123 is indicated by entry 37 on fiber 6 and by entry 44 on fiber 3. Entry 37 skips fiber 3 and entry 44 skips fiber 6. Site 129 is omitted on fiber 2 and indicated on fiber 9. The other split sites are 140 and 293. Independent omissions and membership swaps let the [search](relax.cpp) repair an initial assignment with one failed degree-ten test. [pcc:unverified]

[Synthesis](synthesize.py) uses the parent quotient maps for incidence, fits heights for the first 16 entries through degree nine and the rest through ten, and interpolates [the dictionary](scaled.json). Use the [scaled decoder conventions](../multiset_scaled_20261214/README.md). The images remain zero and the scaled coordinate vectors. Every quadratic reduces to an affine function by the product rules, and affine evaluation is bijective. This retains minimum widths, exact regularity two and 15,005 equation terms. The [rank tests](degrees.csv) certify degrees for the chosen values. [pcc:unverified]

| Dictionary | Degree 9 | Degree 10 | Forward | Decoder | Total with equations |
|---|---:|---:|---:|---:|---:|
| #2881 | 15 | 42 | 12,011 | 1,635 | 28,651 |
| This work | 16 | 41 | 11,854 | 1,620 | 28,479 |

This saves 172 nonzero coefficients. Interpolation uses 19 domains versus 18. Of 581 heights listed in the export, 393 differ from one versus 365 before. Their values also appear in the square equations. Both dictionaries have 55 entries with more than one height. The decoder discloses the full sets of sites and setup requires the parent quotient. These support counts make no runtime prediction. [pcc:unverified]

## Why at least 36 are needed

The [integer certificate](prices.txt) uses the same units and indexing as #2881. Each entry pays a fee of −616,401, the miss price of every fiber outside its scope and the nonnegative price of every membership it indicates. Unlisted membership prices are zero. A fiber of size n misses exactly 58−n entries and no membership can be used twice. Even charging all omitted memberships yields an upper bound of 21,839,935 on the total. [pcc:unverified]

Let L be the eight large fibers 0,1,4,5,8,10,11,12. Let h count an entry's misses in L. An entry is low if its elementary degree is at most nine. As in the [fractional count](../multiset_ten_20261214/README.md), every entry must indicate a heavy site on a selecting fiber in each triple (1,5,12) and (4,8,11). A heavy site belongs to at least two fibers of the original triple, counting even those outside the scope. The 58 heavy sites per triple carry one unit each divided equally among their memberships. Omissions lose at most 1½ units, and each entry can serve at most one unit. Hence no entry can contribute zero. [pcc:unverified]

The change is to price every membership of both components, including the five smaller fibers, and to enforce both heavy-site conditions in the minimization. The two components are {0,1,3,5,6,7,12} and {2,4,8,9,10,11}. Their site unions are disjoint. The [checker](test_balance.py) computes the cheapest exact cover independently on each component for each scope. It branches on the first uncovered fiber, taking every site covering it without revisiting a covered fiber. It tracks whether a heavy membership is still owed and rejects unfinished obligations. These costs are lower bounds even when the minimizing support cannot be interpolated. [pcc:unverified]

* For h at least two, this gives at least 1,000,031 units per entry. The minimum occurs at h equal to two. For h equal to one it gives nonnegativity. For h zero it gives nonnegativity except possibly when fiber 7 and at least three other small fibers are selected. [pcc:unverified]
* For low entries with h at most one the [parent enumeration](../multiset_packing_20261214/README.md) rechecks all 113,891 possible supports including extensions. They cost at least 1,000,030 each. [pcc:unverified]
* For the exceptional h zero scopes, one of fibers 2 and 9 must be selected. The two degree-ten enumerations for those cases check 37,356 and 37,551 supports, with overlap. Every charge is at least 30. [pcc:unverified]

Thus every entry pays at least zero and every low entry pays at least one million. At most 21 entries are low, leaving at least 36 of degree ten. [pcc:unverified]

## Reproduction

Run `./replay.sh` here. It rebuilds the export, independently evaluates the Sylvester determinants and monomial ranks, verifies every product and decoder, regenerates the exceptional covers and checks all prices in integers. [Lean](Balance.lean) verifies the path-cost induction, summation and final bound conditional on the finite inequalities. Enumeration, ranks and algebra remain outside Lean. [pcc:unverified]

The optional [price search](balance.py) uses GLOP from OR-Tools 9.15.6755 with the parent search directory containing masks, low.txt and the two high tables. The integer verifier does not require a solver. To repeat the assignment search from the [initial coloring](start.txt), use a fresh output path with the following commands. The initial row labels encode the degree caps and each remaining number is a site index. Search may vary across toolchains, so replay uses pinned assignments. [pcc:unverified]

```sh
./replay.sh /tmp/balance-export
exp compute -- python3 -B ../multiset_packing_20261214/prepare.py /tmp/balance-export/parent ../multiset_scaled_20261214/colors.txt | cut -d' ' -f1-47 > /tmp/balance-ten
exp build -- g++ -O3 -std=c++17 -march=native relax.cpp -o /tmp/balance-relax
exp compute -- /tmp/balance-relax /tmp/balance-ten start.txt 10 30 5000000 /tmp/balance-result
cmp assignments.txt /tmp/balance-result
```

PCC-20261214-bbb02d awaits independent verification. [pcc:unverified]
