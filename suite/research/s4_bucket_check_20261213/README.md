# Four-variable bucket equations on small shared grids

**All six comparisons regressed.** In this panel the bucket regularity equals its supplied boundary degree, 15 at widths 5 and 7 and 18 at width 9. The original regularities are 5, 7 and 9. All quotient dimensions agree. At width 9 and fourth coordinate 0 the input grows from 56 to 494 rows and from 8,106 to 331,336 nonzero coefficients. These finite examples do not locate a crossover. The general bound for this choice of buckets already exceeds the baseline throughout this panel. [pcc:unverified]

[Results](results.csv) · [One-page report](report.pdf) · [Fixed protocol](protocol.txt) · [Generator](main.rs) · [Independent rank checks](verify.rs)

![Regularity, equation counts and dense sizes for each paired case](report.svg)

## Reproduce

Run `./verify.sh` here with Rust (tested on 1.100.1, edition 2021), Bash, the lab's exp wrapper and diff. For a checkout without exp, compile with `rustc --edition=2021 -O -C overflow-checks=yes main.rs -o /tmp/bucket-check` and compare its stdout to results.csv. On the shared research host use the wrapper and the repository checkpoint gate. The test build uses the same functions, with one test covering all pairs. To regenerate the figure run `python3 report.py` then `rsvg-convert -f pdf -o report.pdf report.svg`. The plot shows deterministic algebraic counts, with no timing or solver comparison.

## What was built

The six cases use the field of 13 elements, $a=b=1$, $t$ equal to zero or three and consecutive lists starting at zero of widths 5, 7 and 9. The [three-variable input](../s4_shared_grid_20261212/README.md) consists of all Hasse products and the resultant quartic. The [four-variable input](../s4_buckets_20261213/README.md) includes all four groups of equations, including every specified boundary monomial. The protocol was committed at 0d8f00209 before the generator. Both arms run in one process on the same tuples. There is no random sampling.

The generator uses exact inverse evaluation matrices to express symmetric polynomials in the cubic coefficients. For a local union of size $m$, the correction has individual degree at most $m+3$. Evaluation on the multisets of $m+4$ distinct nodes therefore determines the polynomial by tensor interpolation and symmetric conversion. The auxiliary nodes are the first four field elements outside the union. This implementation requires $m+4\le13$, an additional restriction of this finite check. It constructs the tensor remainder by interpolating the first two arguments after taking univariate remainders in the third. It adds the three corrections and reduces in the last cubic coefficient. No list of surviving triples enters the generator. [pcc:unverified]

## How to read the checks

The verifier gets the emitted coefficient rows. It enumerates the ordered grid separately with an expanded resultant and a triangular label formula. It shares the S₃ coefficient function and field operations with the builder. It deduplicates by coefficient triples with their deterministic labels and evaluates every emitted row at every expected solution. This gives a lower bound on dimension by interpolation. It does not alone exclude spurious solutions or multiplicities. [pcc:unverified]

Two separate linear closures use all monomials through the maximum input degree $L$. In both, the verifier inserts rows by elimination in descending total degree, then multiplies each new pivot of degree below $L$ by every variable and inserts the results. Each variable shift is injective on monomials. Only the affine check can terminate early.

* **Homogeneous.** Start with each row's highest homogeneous part. The rows remain homogeneous. Within a degree, echelon pivots span all inserted rows, so multiplying a pivot basis suffices to generate the next piece. At termination this gives exactly the top ideal through $L$. The first fully pivoted degree is the ordinary regularity. Full coverage by $L$ also implies that every higher affine monomial reduces in degree by lifting the corresponding homogeneous identity.
* **Affine.** Start with the complete equations and allow degree falls. Every pivot belongs to the actual ideal. If there are $C$ columns and $s$ expected solutions, finding $C-s$ independent rows suffices. The spanning result above bounds quotient dimension by $s$ and evaluation bounds it below by $s$. Thus evaluation is an isomorphism onto the product of fields. The check fails if rank does not suffice. It does not assume truncated affine closure always recovers the entire ideal. [pcc:unverified]

Rows count nonzero input equations before elimination, with duplicates. Terms count nonzero coefficients after combining like terms within each row. Dense slots count rows times $\binom{L+n}{n}$ for $n$ variables. Multiplying by four gives bytes for a hypothetical dense array of signed 32-bit coefficients. The actual Rust storage uses maps and sparse pivots, so these sizes are neither process memory nor elimination fill. [pcc:unverified]


## Evidence and next question

The exact test was run with overflow checks enabled on commit 9209c35fa. The CSV contains all twelve rows from the paired test. The report is producer evidence (PCC-20261213-17be8f), without a signed independent verdict. The next comparison should isolate how many high-degree heads are consequences of the supplied row basis by degree-ordered elimination before multiplication, applying the same treatment to both arms. Include the cost of any such change. [pcc:unverified]

## Sources checked

The linked shared-grid and bucket notes specify the two inputs. Two earlier catalog records provide background on genericity and quasi-subfields only.

- source:c033f44cf64a84845a5911cf527c9c6b — crypto-autoresearcher:ledger/proposals/IDEA-20260901-2fb77b.yaml
- source:6bb3c6480fd2f9069035edc8bc23b09e — crypto-autoresearcher:knowledge/leads/ecdlp/ic-binary/LEAD-ICB-quasi-subfield-polynomials.yaml
