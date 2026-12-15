# Two partial assignments need thirteen more forms where only eleven fit

A search for 38 degree-ten entries among 57 scaled singletons on the thirteen split F13 fibers gave two partial assignments. Each reserves 19 low forms of degree at most nine and 24 other forms of degree at most ten. **Neither admits a completion**, even allowing the remaining fourteen forms to choose their fibers freely at degree at most ten. The minimum stays **37–39**. The [39-entry construction](../multiset_completion_20261214/README.md) retains minimum widths, exact regularity two, 15,005 equation terms and 26,196 coefficients overall. [pcc:unverified]

## Why the remaining selections are forced

The [first](seed441.txt) and [second](seed500.txt) files list a fiber mask followed by site indices in the sorted elementary triples. Bit t selects fiber t. For each selected fiber exactly one listed site occurs on it. The [checker](test_residual.py) regenerates the incidences by Sylvester determinants and verifies each row directly by evaluation through its degree cap. For every indicated site its evaluation vector lies outside the span of the required zeros. The forms vanishing on those zeros thus have a proper hyperplane of bad choices for each indicated site. Fewer than thirteen such hyperplanes cannot cover this space over F13. [pcc:unverified]

Subtract each seed from the required widths, allowing one omitted site per fiber. All fourteen remaining forms must serve L = {0, 1, 4, 5, 8, 10, 11, 12}. Fibers 3, 6 and 7 each need thirteen more forms. Fibers 2 and 9 each need one. [pcc:unverified]

For each of the triples {1, 5, 12} and {4, 8, 11}, the [heavy site argument](../multiset_balance_20261214/README.md) applies. Exactly 58 sites meet two or three fibers of the triple. Give each such site six units divided equally across those memberships. Three omitted memberships lose at most nine units in total. Each form can use at most six units, so 56 forms cannot carry the remaining 339 or more. Every form must use a heavy membership in each triple. [pcc:unverified]

The [enumerator](residual.cpp) checks all sixteen masks containing L and fiber 2. It covers the least uncovered fiber, skips reserved or repeated memberships, and requires both heavy memberships. It tests the remaining degree-ten dependencies using the [restricted rank test](../multiset_packing_20261214/restricted.hpp). Only two masks survive. Both skip 3, 6 and 7. This uses up the one allowed miss on each of those fibers. The other thirteen entries therefore serve all three. [pcc:unverified]

| Additional fibers beyond L | Mask | First seed | Second seed |
|---|---:|---:|---:|
| 2 | 7479 | 3,414 | 3,721 |
| 2, 9 | 7991 | 1,621 | 1,757 |
| 3, 6, 7 | 7675 | 2,256 | 1,968 |

The other thirteen forms skip fiber 2, so they could serve mask 7675 or mask 8187, which adds fiber 9. The enumerator checks both. Neither seed allows any support of mask 8187. Thus the unique form serving fiber 2 must also serve 9, leaving exactly thirteen entries of mask 7675. [pcc:unverified]

## A matching local bound

Rows with mask 7675 cannot share a site, since they would share at least one selected membership. The [first weights](weights441.txt) assign a total of 45 units and charge every such row at least four. The [second weights](weights500.txt) assign 70 and charge at least six. Thus at most eleven rows fit in either case. The [first witness](pack441.txt) and [second witness](pack500.txt) attain eleven before adding the form serving fiber 2. Each line is a list of sites for a form of mask 7675. The checker verifies each witness by direct evaluation, independently of the restricted rank test. [pcc:unverified]

## Replay and scope

Run `./replay.sh` to verify the [input hashes](parent.sha256), compile the enumerator and replay both assignments. Negative controls drop all weights, double their total and repeat a witness row. Compare `lean ResidualCompletion.lean` with [lean-axioms.txt](lean-axioms.txt). Lean checks the weight arithmetic and the selection count implication. Finite data and ranks are checked outside Lean. [pcc:unverified]

The seeds came from exploratory rounding with fixed mixed rows and a relaxation covering two components separately. The exact obstruction concerns these 43-row choices. It leaves open changing earlier rows or using another distribution of low forms. [pcc:unverified]
