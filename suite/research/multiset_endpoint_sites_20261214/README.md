# Which sites are compulsory at six or eleven full selections?

Assume a dictionary of 57 scaled singleton forms on the thirteen split F13 summation fibers has 37 degree-ten entries. Let F count forms serving all thirteen fibers. At either endpoint of the [range from six through eleven](../multiset_one_miss_20261214/README.md), the low forms serving all eight large fibers must occupy the same **17 sites and 28 large-fiber memberships**. The [38-entry construction](../multiset_thirty_eight_20261214/README.md) remains the best upper bound. [pcc:unverified]

## Intersection by full count

The [ledger](ledger.csv) retains 117 triples of common support pack, seven-large low count and F. The [test](test_endpoint_sites.py) groups these by occupied sites and both counts, giving 96 classes. Each site's mask determines its occupied large memberships. These intersections are exact for the retained candidates. A candidate may still be infeasible. [pcc:unverified]

| F | Triples | Classes | Shared sites | Shared large memberships |
|---:|---:|---:|---:|---:|
| 6 | 8 | 5 | 17 | 28 |
| 7 | 18 | 14 | 12 | 20 |
| 8 | 23 | 19 | 12 | 20 |
| 9 | 29 | 25 | 12 | 20 |
| 10 | 28 | 24 | 12 | 20 |
| 11 | 11 | 9 | 17 | 28 |

Using the [original numbering](../multiset_twenty_20261214/README.md), all six intersections contain sites 3, 30, 67, 86, 115, 196, 199, 211, 225, 268, 277 and 291. The endpoints add 51, 88, 212, 241 and 259. To see why, replace supports 7 and 14 together by 6 and 15 where they occur. Their site unions agree. Every endpoint pack then contains 9, 15 and 17, plus exactly one of 8 and 19. The last two alternatives share sites 67 and 291. [pcc:unverified]

## Six exclusions

Each listed pack has four common lows and fifteen other lows serving seven large fibers. Under the [last-miss split](../multiset_one_miss_20261214/README.md), either one degree-ten form misses a large fiber (H) or the remaining low serves five large fibers (E). The verifier requires both trees before removing a triple. The maxima are the largest integer excesses over all leaves. [pcc:unverified]

| Pack | F | H leaves | H maximum | E leaves | E maximum |
|---|---:|---:|---:|---:|---:|
| 8, 9, 14, 17 | 6 | 1 | −48,423 | 18 | −48,363 |
| 8, 15, 16, 17 | 6 | 1 | −53,382 | 13 | −48,367 |
| 8, 15, 16, 17 | 11 | 3 | −48,396 | 3 | −48,375 |
| 9, 14, 17, 19 | 11 | 5 | −37,708 | 2 | −48,411 |
| 15, 16, 17, 19 | 6 | 1 | −49,931 | 10 | −48,354 |
| 15, 16, 17, 19 | 11 | 10 | −6,345 | 3 | −48,421 |

Run `./replay.sh` to rebuild the parent data, verify 70 integer schedules and reconstruct every interval. Five controls test missing or repeated triples, incomplete branches, altered counts and inverted charge signs. Run `lean EndpointSites.lean` for the logical implications of the exchange, shared membership and endpoint exclusions. The finite enumeration and pricing checks run separately. [pcc:unverified]
