# Share the coordinate change across S₄ product rows

**The same 39 tables now take 2,702,430 field products and 6,037,211 signed additions.** Both totals are below half of the [#2846 costs](../s4_factorgrid_20261213/costs.csv), including setup and input formation separately for every case. Inversions stay at 5,460. The change trades arithmetic for dictionaries and intermediate vectors. These are operation counts for building the presentation. [pcc:unverified]

## Why the output is canonical

Keep the [coprime blocks](../s4_factorgrid_20261213/README.md) over $\mathbb F_{13}$, the [57 slots](../s4_homogeneous_20261213/block.txt) including 1, their order, and the greedy selection of a quotient basis. For dimension $n>0$, write $p_e$ for the length-$n$ row representing $u^{e_1}v^{e_2}r^{e_3}$ in the concatenated local coordinates. Let $C$ be the same inverse matrix as in #2846, taking those coordinates to the retained slots. Rows for the nonconstant retained slots come from products of ordinary polynomials of degree at most eight. If the terms of two slots are $(e,x)$ and $(f,y)$, the entire product in retained coordinates is [pcc:unverified]

$$\left(\sum_{e,f}xy\,p_{e+f}\right) C = \sum_{e,f}xy\,(p_{e+f} C).$$

The [emitter](project.rs) uses the right side. Only distinct exponent sums actually requested by these pairs are projected. All fit among the 969 monomials through degree 16. Repeated contributions are still summed with their original multiplicities, including the two orders of different terms inside a square. No evaluation, survivor count or precomputed table enters the constructor. [pcc:unverified]

### Sharing projections

For every requested row $v=p_g$, associate to an interval $I$ of input coordinates the partial sum $\sum_{i\in I} v_i C_i$. Build a binary tree by splitting each half-open interval at the integer midpoint. At a leaf, the key is the field coefficient paired with zero. Intern each distinct key once within that interval, storing the scaled row. An internal key is the ordered pair of child identifiers, and its value is the sum of the two child vectors. [pcc:unverified]

Two identifiers in the same panel coincide exactly when the raw input restrictions coincide. This is immediate at a leaf and follows at a merge from equality in both children. Exact dictionary keys remove any dependence on a hash collision assumption. The stored value is the partial sum by induction on the tree. At the root it is $vC$. This argument allows arbitrary dependencies between the rows of $C$ and zero coefficients. Distinct restrictions may yield equal output vectors without affecting correctness. At most 969 identifiers occur in any one panel, so 16 bits suffice. [pcc:unverified]

For $n=0$ the old unit table is emitted directly. For $n=1$ the request list is empty. When $n=56$ the correction coefficient for the single residual still uses the identical constant entry. At $n=57$ all variable pairs are projected. All residual rows and the affine map are unchanged. Hence the byte equality holds for all 106,483 nonempty-mask and parameter inputs, independent of which ranks were materialized. [pcc:unverified]

The [parent proof](../s4_associators_20261213/README.md) applies verbatim to those identical equations. In brief, distinct mixed products with residuals vanish. Cycling the squares recovers the missing residuals by reducing $z_i^2z_{i+1}$ in two ways. With one residual, $z^2=z$ and the adjusted square of the first free variable recover $z$ by the same cubic argument. At dimension zero, $X_1^2=X_2$, all other squares are 1 and mixed products vanish, recovering 1 and all variables by cubics. The new rows hold in the old quotient, and the recovered affine rows complete the parent relation space. This gives the same ideal under the coordinate change. [pcc:unverified]

All 1,596 heads are individual quadratic monomials. The first degree filled by the ideal of the supplied top forms is two. Closure here means the least degree of row multiples spanning all relations through degree two. The missing affine rank is $57-n$, so closure is three unless $n=57$, when it is two. None of these statements is a bound on solving degree of the original system. [pcc:unverified]

## Accounting

The [protocol](protocol.txt) fixes 39 inputs, the first $w$ nodes for each width and $t=0,1,7$. Count products, signed additions and inverse lookups in $\mathbb F_{13}$. Each case constructs all factors, resultants, matrices, dictionaries and coordinate maps from scratch. In the new projection and assembly steps, multiplication by zero or one and addition of zero are branches returning zero or copying an operand. Every other field operation is charged, including coefficient products and the single-residual subtraction. Earlier stages use the unchanged #2846 charges. No coefficient normalization or inverse lookup is needed for the keys. [pcc:unverified]

| Schedule with common preparation included | Products | Signed additions | Inversions |
|---|---:|---:|---:|
| #2846 | 13,756,969 | 13,764,598 | 5,460 |
| Same row order, skipping zero and unit work | 11,715,561 | 12,290,031 | 5,460 |
| One dense projection per distinct monomial, same shortcuts | 8,865,174 | 9,296,716 | 5,460 |
| Shared partial projections | 2,702,430 | 6,037,211 | 5,460 |

The middle two rows are [counterfactual counts](comparison.py) from the exact vectors. Their [per-case file](comparison.csv) records just the changed portion. Each row above includes the common 1,978,812 products and 2,006,434 additions. The [measured shared schedule](costs.csv) spends 151,529 products and 3,612,093 additions building the projection, then 572,089 products and 418,684 additions on assembly. [pcc:unverified]

Both aggregate targets hold, by factors of 5.09 and 2.28 relative to #2846. Both counts decrease on 34 inputs and stay unchanged on the five empty or singleton examples. Only 11 cases individually halve products and only four halve additions. Inversions are unchanged case by case. The savings are concentrated at large dimensions. [pcc:unverified]

| Mask | Parameter | Dimension | Old products | New products | Old additions | New additions |
|---|---:|---:|---:|---:|---:|---:|
| 4095 | 0 | 41 | 1030683 | 197104 | 1029483 | 514369 |
| 4095 | 1 | 40 | 1149173 | 209422 | 1148238 | 532683 |
| 4095 | 7 | 33 | 558037 | 142548 | 558178 | 326161 |
| 8191 | 0 | 57 | 3567738 | 444368 | 3563988 | 1156002 |
| 8191 | 1 | 56 | 4051067 | 473485 | 4047378 | 1370776 |
| 8191 | 7 | 42 | 1360696 | 248581 | 1360344 | 744795 |

### Storage and indexing

Over the panel 19,994 term occurrences request 6,747 distinct monomials when counted separately per input. The root panels have 6,579 distinct input vectors in total. The tree makes 516,193 dictionary probes and inserts 117,582 entries. These counts exclude the exponent index, which receives one entry query per term during discovery and one lookup during assembly, plus one ordinary-power lookup per distinct exponent. Each internal tree probe also reads two child identifiers. Sorting, key comparisons, indexing, copies, memory allocation, output and audit work are outside the field counts. This comparison does not measure elapsed time. [pcc:unverified]

With $K$ requested monomials each of the $2n-1$ nonempty tree nodes processes $K$ identifiers. A panel with $s$ distinct restrictions holds $2K+ns$ bytes for the 16-bit identifiers and field rows. Its temporary dictionary has another $6s$ bytes of key and value payload. Left panels stay live while right panels are computed. A merge retains both panels until its parent has been formed, then discards both children and the parent dictionary. The largest observed panel has 907 rows. The maximum simultaneous **logical tree payload** is 293,562 bytes. [pcc:unverified]

On a 64-bit target the exponent index uses three machine words and an index word per monomial, and the input reference list uses one more word. Counting $40K$ additional bytes raises the peak logical projection payload to 332,162 bytes. The maximum retained root payload is 53,344 bytes. These are incremental data counts, excluding container metadata, spare capacity, allocator and stack overhead and common buffers. The output remains 94,221 bytes. No peak resident-memory bound is claimed. [pcc:unverified]

## Checks and reproduction

Run from this directory with Rust, Python, NumPy and the lab exp wrapper. The [replay](replay.sh) takes an optional fresh absolute destination. The single-case command accepts a mask, parameter, output file and optional certificate file. Decode as in [#2846](../s4_factorgrid_20261213/README.md). [pcc:unverified]


```sh
./replay.sh /tmp/T749-results
tmp=$(mktemp -d)
exp build -- rustc --edition 2021 -O -C overflow-checks=yes main.rs -o "$tmp/project"
exp compute -- "$tmp/project" 8191 1 "$tmp/table" "$tmp/cert"
python3 test_projection.py
lean Projection.lean
```

The replay reruns the parent audit of 101,569 local inputs and all 106,483 dimensions. It checks the original 39 [hashes](../s4_associators_20261213/costs.csv) and eight additional cases, including all single-residual parameters and nonprefix masks. The [independent verifier](verify_projection.py) compares all 47 byte streams, local certificates and unchanged stage charges. It reconstructs powers in a different variable order, recovers the inverse by a column sweep, groups raw restrictions directly and multiplies dense slices to recount every charged operation and logical panel size. It checks the retained coordinates against the output. The all-input equivalence follows from the proof above. Only 47 complete tables were materialized. [pcc:unverified]

The [first independent replay](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49243691033/job/151496157280) encountered a Python module name collision. The verifier now imports the parent by path. [Lean](Projection.lean) proves injectivity of child-pair codes, the concatenation identity under associativity and a left identity, and projection before assembly under linearity. The [axiom audit](lean-axioms.txt) reports only propositional extensionality on the third lemma. Formalization is partial. The concrete implementation, ring interpretation, cost reconstruction and finite checks remain external. [pcc:unverified]

PCC-20261214-118774 awaits independent verification. [pcc:unverified]
