# Which labels must stay distinct in a one-witness rank proof?

[Read the consolidated report](consolidated.pdf) · [Comparison proof](notes/cycle12.tex) · [Finite rank certificate](notes/cycle03.tex) · [Original study](https://github.com/isogeny-labs/cryptanalysis/pull/2934)

This retrospective follow-up studies the number of fresh uniform group targets needed for full rank when every nonempty fiber returns one valid signed row. The row has exactly $m$ distinct columns. The solver can break ties adaptively. The relaxation below applies only inside a second-moment calculation. [pcc:unverified]

## What changes in the proof

Two rows in the calculation share a list of labels. Each also has a private list. Allowing every position to repeat introduces a contribution from blocks whose two signed coefficients vanish together. The normalized expected correction grows as $B^2$ at four summands and $B^3$ at six under the field assumptions on page 1. [pcc:unverified]

```mermaid
flowchart TD
    A[Distinct positions in the top-degree term] --> B[Allow all repetitions]
    A --> C[Keep each private list internally distinct]
    B --> D[Count blocks where both coefficients vanish]
    C --> E[Compare the two vectors in mean square]
    E --> F[Evaluate the parallel frequencies]
    E --> G[Open problem: bound the other frequencies together]
```

The alternative permits repetitions in the shared list and overlap between the lists. Pages 2–6 derive the mean-square comparison and evaluate the parallel frequencies. For the proposed six-summand family with the least prime above $r^{17}\log r$, the sufficient upper bound of 0.15 for the other frequencies remains **open**. The existing growing-family results use large cofactors. The whole-curve asymptotic case and the cost of answering queries remain open. [pcc:unverified]

## Public M31 certificate

The curve is $y^2=x^3+2x+14$ over the field with $2^{31}-1$ elements. Columns use the first liftable abscissae. The [finite calculations](finite/result.txt) give the following sufficient query counts for 99% success under the report's assumptions. These are bounds from archived forward counts, with no claim about elapsed solver time. [pcc:unverified]

| Summands | Columns | Sufficient queries |
| ---: | ---: | ---: |
| 4 | 128 | 5,091 |
| 4 | 215 | 1,852 |
| 4 | 220 | 1,839 |
| 6 | 36 | 1,352 |

At 220 columns the minimum fraction of isolated rows falls below one half. The later certificate still gives a finite bound there. See [Cycle 3](notes/cycle03.tex) for the deficiency recursion and [the second calculation](finite/audit.txt) for rounded failure bounds. [pcc:unverified]

## Reproduce from this directory

Use Bash, Python 3.12 with assertions enabled, Node.js 24 and standard Linux utilities. The check runs offline in a temporary directory.

```sh
bash check.sh
```

- [counts.py](counts.py) compares the direct nonparallel sums on two fixed sign-class unions with [the earlier coefficients](inputs/coeff.csv) minus [the parallel terms](inputs/orbits.csv). It also checks the repeated versions by a joint residue count and the block polynomial by two recurrences. See [the plan](PROTOCOL.md), [results](proof.csv), [ratio breakdown](ratios.csv) and [polynomial](polynomial.csv). The inputs use the first 14 labels modulo 31 and the first 19 modulo 43. These are coefficient checks only. [pcc:unverified]
- In proof.csv divide the integer sums from distinct through private_energy by normal to recover the coefficient scale on page 7. The unrestricted remainder subtracts the distinct sum and the all-zero term. The private correction subtracts the distinct sum from the version with internally distinct private lists. [pcc:unverified]
- [certify.mjs](finite/certify.mjs) and [audit.mjs](finite/audit.mjs) recompute the finite certificate from archived per-column counts using two rounding conventions. The check compares their outputs with the committed files. It does not repeat the original curve enumeration or independently certify those inputs. [pcc:unverified]

To check the report, install pdfLaTeX with Latin Modern and Poppler, then run `bash build.sh`. It rebuilds the eleven notes in reverse order and compares extracted text. The appendix preserves prior research checkpoints, including references to their original local bundles. This directory includes the inputs for the two checks above. [SHA256SUMS](SHA256SUMS) covers the distributed files.

This review adds no benchmark, solver, ledger claim or validated graph result. The next mathematical question is whether the particular private-list vector permits a stronger estimate than a bound uniform over all vectors. [pcc:unverified]
