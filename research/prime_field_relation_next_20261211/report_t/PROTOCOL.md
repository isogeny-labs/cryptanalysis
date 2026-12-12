# Frozen lane 3 successor protocol: cross-cell resultant/product-tree `Report_T`

Frozen before successor candidate source or experiment execution on 2026-12-11.
Base: integrated commit `4243f4d4080ea2eba3ee2d27eeb45791501ba3df`.
Branch: `lane3-report-t-product-tree-20261211`. All scientific statements and
checks are `[pcc:unverified]`; no PCC claim is requested or created.

## 1. Exact discriminator and unchanged acceptance boundary

Implement the next action in the integrated lane 3 report, not another explicit
supply census and not another SAT/pointwise scan. The candidate is a
**row-wise Dickson–Semaev resultant/product-tree certificate (RPT)** on the
actual signed-pair rectangle and both actual translated rectangles. It must:

1. certify an empty row or rectangle without enumerating Dickson roots;
2. recover every zero child selector `(i,j)` and every actual indexed signed
   pair, including duplicate abscissae and exceptional leaves;
3. match exact explicit truth on a frozen growing prefix panel and on exact
   empty and planted `2 x 2` controls;
4. support exact eight-label replay for both translated coordinate targets;
5. charge resultant construction, the product tree, every root/child gcd,
   exceptional/leaf verification, output, translation, intersection and replay.

The requested cost remains fully charged `o(n^2)` for an `n x n` rectangle,
with output-sensitive reporting the longer-term goal. A correctness pass with
quadratic or larger work is a negative cost result. This experiment has no
wall-time, ECDLP-speedup, matched-rho, supply-estimate or performance-tier
claim. `[pcc:unverified]`

The APB(w) theorem is prior context only. It excludes this cross-cell
resultant/gcd mechanism and is not a lower bound for it, for SAT/FFT, for
distinct-only lists, or for restricted `E2` rectangles.

## 2. Frozen inputs, panel and randomness

- `inputs.json`, SHA-256
  `8f61a5e2f005064f4a702951c1cfce32e1ca0423f4933dde73a49691da5828ea`.
- `seed_manifest.json`, SHA-256
  `8cb1f8518e9ac155264fb59241c5c0e69cea77d766aa1d807d2f405510c78993`.
- Public toy curve `E40/F8191`, `D_512`, the 18 public base coordinates and
  the two coordinate targets are copied unchanged from integrated lane 3.
  No scalar logarithm is used.
- Signed-pair prefixes use `n = 2,3,4,6,8,12,16,24`; translated prefixes use
  `n = 2,3,4,6,8,12,16` for each target. Every prefix retains original order.
- The full signed-pair output is frozen at 50 hits from 576 cells. Full
  translated outputs are frozen at 18 residual hits and 17 held-target hits
  from 256 cells each. The prior unique-row counts and first row IDs are in
  `inputs.json`; these are replay expectations, not a new census.
- For each full arm, use its already required explicit truth table to select
  the lexicographically first `2 x 2` all-miss block and the lexicographically
  first `2 x 2` block containing a hit. The selection algorithm and shape are
  frozen now. If either shape is absent, mark that control inconclusive and do
  not substitute another shape. No additional points or relation census are
  generated.
- There is no PRNG, random target, resampling, worker-dependent stream or
  performance replicate. One bitwise replay is a repeatability check only.

## 3. Cross-cell resultant and recoverable product-tree selectors

All candidate arithmetic is Rust. Python is permitted only for non-arithmetic
report rendering. For fixed finite `A=(a,u)` and variable `B=(X,v)` on
`E: y^2=x^3+A_E*x+b_E`, define

```text
q_a(X,Z) = S_3(a,X,Z)
         = (a-X)^2 Z^2
           - 2 ((a+X)(aX+A_E)+2b_E) Z
           + (aX-A_E)^2 - 4b_E(a+X).
R_a(X) = Res_Z(D_512(Z), q_a(X,Z)).
```

For `a != X`, the cleared addition identity makes the roots of `q_a(X,Z)` the
abscissae of `A+B` and `A-B`. Thus an actual `D_512(x(A+B))=0` hit forces
`R_a(X)=0`. The resultant may also vanish at `a=X` or on the difference/sign
branch; those are candidate selectors, not emitted hits. Every selected leaf
is checked by complete affine arithmetic and the actual `A+B` Dickson
predicate, so false candidates are rejected and no true hit may be dropped.

### Resultant construction without root enumeration

Write `q_a=q2 Z^2+q1 Z+q0`. In the quadratic quotient over `F_p(X)`, represent
`D_k(Z) mod q_a` as `(a_k Z+b_k)/d_k`. Start with `a_0=1`, `b_0=0`, `d_0=1`.
For nine iterations of `z -> z^2-2`, compute

```text
d_k = q2*d_(k-1)^2
a_k = 2*q2*a_(k-1)*b_(k-1) - q1*a_(k-1)^2
b_k = q2*b_(k-1)^2 - q0*a_(k-1)^2 - 2*d_k.
```

Then `d_9=q2^511` and the quadratic-resultant identity gives the exact
polynomial quotient

```text
R_a = (q0*a_9^2 - q1*a_9*b_9 + q2*b_9^2) / d_9.
```

The implementation must assert exact division and a nonzero resulting
polynomial. It may not construct or enumerate the 512 Dickson roots. Scalar
common-root checks and direct point truth are controls, not the reporting
mechanism.

### Product-tree miss certificate and child descent

For every rectangle, build the charged monic product tree with leaves
`M_j=X-x(B_j)` and node products `M_S=prod_(j in S) M_j`. For each row `i`,
compute `g_S=gcd(R_a,M_S)`, beginning at the root. A constant root gcd is an
exact row-miss certificate. For a nonconstant node, compute both child gcds
and recurse into every nonconstant child. A nonconstant leaf recovers `j`.
Verify that leaf directly, emit it only on the actual sum predicate, and merge
its full signed labels. Repeated abscissae remain separate leaves and separate
indexed outputs. Identity inputs, if any occur, make the affected arm
inconclusive rather than silently dropping a row.

The explicit row-major reporter remains an independent truth control. Compare
ordered occurrence tuples `(i,j,point,row)` exactly for every prefix and
empty/planted block. On every cell of the full arms, record the resultant-zero
and direct-truth relation; any direct hit with a nonzero resultant is a
correctness failure. Zero-resultant nonhits are retained as charged leaf work.

## 4. Translation and exact eight-label replay

Reconstruct the four frozen signed-pair lists of sizes `(24,24,16,16)`. Run RPT
on the first `24 x 24` rectangle. For each target `Q`, form `C_i=Q-C2_i` and
`D_j=-D2_j`, charge all 16 additions and 16 negations, and run the same RPT on
the actual `16 x 16` translated rectangle. Intersect its hits with the first
hits by full elliptic point. For each intersection reconstruct `S=Q-g.point`,
check `g.row=S`, check `f.point+S=Q`, reject overlapping supports, and replay
all eight signed public base-coordinate terms to `Q`.

Compare the complete occurrence and canonical row sets against direct
`first-hit x second-four-sum` truth (50 times 256 cells per target). The
residual and held row sets must equal the frozen lane 3 outputs. Mutation
controls must reject false empty on a planted block, a dropped zero child, a
changed sign or index, overlapping support, and a false final empty row set.

## 5. Fully charged work and cost decision

Maintain machine-readable counters for field additions, multiplications and
inversions; polynomial coefficient storage; product-tree nodes; resultant rows;
root and child gcds; visited and pruned nodes; recovered zero leaves; direct
leaf checks; emitted occurrences; translations; intersections; and eight-label
replay additions. Separate candidate work from explicit-truth control work.
Do not substitute wall time or an uncharged fast-arithmetic estimate for these
counts.

For each prefix report actual total candidate field work, work divided by
`n^2`, and the exact node/leaf counts. Also state the fast-arithmetic model for
this same row-wise architecture: `n` independent row resultants and root gcds
against a degree-`n` shared product give `O~(n^2)` coefficient work for fixed
`D_512`, not `o(n^2)`. The actual naive polynomial arithmetic may be worse;
all of it remains charged. A positive asymptotic claim would require a new
cross-row or structured-list construction, not an appeal to APB(w).

Success requires both exact outputs and strict fully charged `o(n^2)` work.
Exact outputs with the frozen row-wise cost are `NEGATIVE_COST_RPT`, not a
general impossibility theorem. Any mismatch is a negative implementation
result; missing dependencies or an absent predeclared control shape are
inconclusive. Do not enlarge the panel, rerun an unchanged failure, or replace
the experiment with a supply census.

## 6. Lean proof map obligation

Create a self-contained Lean 4 module in this directory. `[pcc:unverified]` Formalize at least:
common-root vanishing of the polynomial resultant; zero/nonzero product
certificates over a field; left/right child-selector recovery; and the
resultant/product miss implication used by RPT. Preserve the hypotheses about
nonzero polynomials and direct leaf verification. The concrete bivariate
quotient recurrence, complete elliptic-curve instantiation, Rust equivalence
and asymptotic cost are separate obligations; if not proved, label the
formalization partial and name them exactly.

Build with the pinned `crypto-lean` toolchain and dependencies without
modifying that checkout. Run `#print axioms` on every exported theorem and
reject holes, custom research axioms and native-decide bypasses. Record the
command, revision, output and proof map. No separate Lean theorem is needed
for the arithmetic identity `n*n=n^2`.

## 7. Artifacts and publication boundary

Planned artifacts: frozen inputs/protocol/predictions/seed manifest, Rust source
and lockfile, compact evidence and bitwise replay, Lean source/build receipt,
`REPORT.md`, editable `REPORT.svg`, combined `REPORT.pdf`, validation receipt,
and `research_notes/prime_field_relation_next_20261211/report_t.md`.

This is deterministic operation-count correctness work, not a timing benchmark;
therefore no benchmark launcher or `bench.record/v1` is planned. If any timing
benchmark is added, it must be frozen separately and run through `benchrec`.
No `docs/ACTIVE.md` edit, PR, research-branch push, paid cloud job or new supply
census is authorized. The required checkpoint transport is separate from
research-branch publication. Commit locally and return the SHA, outcome and
next action. `[pcc:unverified]`
