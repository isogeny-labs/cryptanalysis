# Direct quadratic tables in the symmetric grid quotient

**The direct constructor uses 93,859,018 field products across the 39 matched examples.** [#2844](../s4_associators_20261213/README.md) used 4,137,928,737 before shared setup, a ratio of 44.09. All 39 output tables are byte-identical. The constructor receives only a nonempty node mask and a parameter in $\mathbb F_{13}$. It forms the inputs itself. It never builds the 1,653-square relation matrix. Its largest elimination has 455 columns. [pcc:unverified]

## Why one ordered monomial suffices

Let $U$ be the nodes, $w=|U|$, and $h(T)=\prod_{a\in U}(T-a)$. Use the tensor cube $R=\mathbb F_{13}[x,y,z]/(h(x),h(y),h(z))$. Since the nodes are distinct, evaluation identifies $R$ with all functions on $U^3$. The symmetric subalgebra $B$ therefore consists of functions on unordered triples with repetitions. Elementary symmetric functions $u=x+y+z$, $v=xy+xz+yz$, $r=xyz$ distinguish these multisets by their cubic. By the [grid proof](../s4_allsets_20261213/README.md) substitution identifies the original ordinary grid quotient with $B$, including at widths one through three. [pcc:unverified]

Let $P$ average the six variable permutations. Six is invertible with inverse 11. The monomials with all exponents below $w$ form a permutation basis of $R$. For $0\le a\le b\le c<w$ the averages $P(x^ay^bz^c)$ form a basis of $B$ with $N=\binom{w+2}{3}$ elements. They have disjoint supports and coefficients equal to the reciprocal orbit size, including when exponents repeat. [pcc:unverified]

For any invariant $F$ we have $F P(m)=P(Fm)$. The [constructor](main.rs) multiplies just one representative $m$ by $F$. It reduces powers using the monic relation for $h$ in each coordinate. Each replacement decreases the exponent triple lexicographically, so the descending sparse sweep terminates. Every surviving monomial maps under $P$ to its sorted basis entry. **Add its coefficient once, even for repeated exponents.** Averaging the representatives again or multiplying by their orbit sizes would give incorrect rows. [pcc:unverified]

## Quotient and canonical output

The [coefficient check](quartic.rs) expands the original quartic in $u,v,r$ for all 13 parameters and compares it before grid reduction to the symbolic resultant $Q$ formed directly in $x,y,z$. This also checks invariance. The $N$ orbit rows for $F=Q$ span exactly $QB$. Echelon reduction and back substitution yield normal coordinates for every orbit in $B/QB$. Its dimension $n$ is inferred from the nonpivots. In function coordinates the ideal is precisely the functions vanishing on the quartic zeros, by division away from those zeros. This identification is used in the proof and audit only. [pcc:unverified]

Compute multiplication by $u,v,r$ on just the $n$ free orbits using the same reduction followed by projection. Start with the class of 1. Each ordinary monomial of positive degree is obtained from a predecessor by one action, which proves by induction that all 969 monomials through degree 16 have their true quotient coordinates. This covers every product of the [57 slots](../s4_homogeneous_20261213/block.txt). [pcc:unverified]

By [#2842](../s4_allsets_20261213/README.md) the slots span the quotient on the full set for each parameter, and surjectivity restricts by extension by zero. Retain the first independent slots in increasing order. This agrees with #2844 because a reverse affine pivot at slot $i$ exists exactly when that slot is a combination of earlier ones. Indeed the parent rows contain every such relation and all quadratic columns pivot first. The two internal bases can differ, but the coefficients of each slot and product in the retained basis are unique. The two algorithms thus produce the same coordinate map and quadratic table on **all 106,483 inputs**. [pcc:unverified]

For clarity, the table writes each dependent slot as its normal form plus a residual. All distinct products involving a residual are zero. With at least two residuals, their squares cycle, so $z_i^2z_{i+1}$ reduces both to $z_{i+2}$ and to zero. With one residual ($n=56$), set $z^2=z$ and add $(1-a)z$ to the first free variable's square, where $a$ is the constant coefficient. Its square times $z$ then reduces both to $z$ and to zero. The table at $n=57$ needs no correction. For the unit ideal ($n=0$), retain the original coordinates, set distinct products to zero, $X_1^2=X_2$ and all other squares to 1. Then $X_1^2 X_2$ recovers 1 and $X_i^2 X_j$ recovers each variable by choosing $i\ge2$ different from $j$. [pcc:unverified]

These cubic differences recover all $57-n$ missing affine directions, including all 56 residuals at $n=1$. Together with 1,596 monic quadratic rows this spans every parent relation through degree two. Conversely each new row is zero in the parent quotient. Thus the ideals agree up to the displayed invertible affine change. The supplied highest forms fill every quadratic and no lower layer, giving regularity two. The least degree of monomial multiples needed to span the complete degree-at-most-two relation slice is three unless $n=57$, when two suffices. This is a presentation result with no claim about solving degree of the original system. [pcc:unverified]

## Matched arithmetic

The [frozen protocol](protocol.txt) uses the low $w$ bits set at each width and $t=0,1,7$. These are operation counts, with one product and one signed addition per sparse multiply-accumulate, including units, and one inverse lookup per normalized pivot. Comparisons, copies, indexing, constructing fixed exponent lists, file I/O and verification are excluded. Input preparation is included for the direct method. The previous methods start at ordinary input coefficients and omit their formation. Keeping this advantage for the baselines makes the product comparison conservative. [pcc:unverified]

| Method, 39 independent emissions | Products | Signed additions | Inverses |
|---|---:|---:|---:|
| Shared setup for #2842 and #2844, once separately | 1,038,002 | 1,017,048 | 835 |
| #2842 emission | 124,559,760 | 124,635,342 | 0 |
| #2844 emission and compression | 4,137,928,737 | 4,126,723,888 | 63,838 |
| Direct, no separate arithmetic setup | 93,859,018 | 94,590,771 | 5,460 |

The direct [stage receipts](costs.csv) break down as follows. Each case uses exactly $N$ inverses, one per image pivot and one per retained slot. With $n=0$ the algorithm returns the fixed unit table after image elimination. [pcc:unverified]

| Stage | Products | Signed additions | Inverses |
|---|---:|---:|---:|
| Node polynomial | 1,080 | 1,080 | 0 |
| Resultant formation | 30,095 | 35,503 | 0 |
| Quartic image | 3,509,168 | 4,682,325 | 0 |
| Image elimination and back substitution | 69,164,991 | 68,745,810 | 4,831 |
| Elementary actions | 63,170 | 68,275 | 0 |
| Monomial propagation | 9,470,357 | 9,470,357 | 0 |
| Slots and coordinate change | 589,744 | 577,001 | 629 |
| Products and output corrections | 11,030,413 | 11,010,420 | 0 |

The tenfold product target holds individually on all 39 examples, with a minimum ratio of 14.83 after rounding down. Against the larger output of #2842 the direct method uses 24.65% fewer products overall. It uses **more** on all six cases at widths 12 and 13. Totals by width below combine three parameters. These comparisons do not price an inverse as a fixed number of products or estimate elapsed time. [pcc:unverified]

| Width | #2842 products | #2844 products | Direct products |
|---:|---:|---:|---:|
| 1 | 139551 | 2022038 | 2319 |
| 2 | 505749 | 24397489 | 14260 |
| 3 | 1178722 | 69491366 | 26388 |
| 4 | 2189741 | 123300870 | 47162 |
| 5 | 3478210 | 181430362 | 113627 |
| 6 | 5164707 | 245748550 | 317666 |
| 7 | 7079262 | 315203120 | 629633 |
| 8 | 9477443 | 397667152 | 1516776 |
| 9 | 12123506 | 468382963 | 3358273 |
| 10 | 15475093 | 528214812 | 6651984 |
| 11 | 19026014 | 572233789 | 13826020 |
| 12 | 23227367 | 605153322 | 27429753 |
| 13 | 25494395 | 604682904 | 39925157 |

### Reuse across the same 39 inputs

The [cache model](cache.py) counts the original grid lifts once per mask. Each parameter's width-13 quartic shifts contain all smaller prefixes, so count them only once too. This leaves 12,142 ordinary lifted rows. Keep the kernel separately. The [cached counts](cache.txt) are arithmetic projections from the measured supports. For #2844 reuse the same parent rows before each independent compression. For the direct method share the 13 node polynomials and three resultants. Further possible reuse is outside this model. [pcc:unverified]

| With this reuse, setup separate | Products | Signed additions | Inverses |
|---|---:|---:|---:|
| #2842 | 42,012,667 | 42,036,951 | 0 |
| #2844 | 4,055,381,644 | 4,044,125,497 | 63,838 |
| Direct | 93,830,518 | 94,557,279 | 5,460 |

The cached #2842 presentation has the smallest arithmetic counts here. A dense cache of all 12,142 lifts occupies 20,070,726 bytes before the kernel. Streaming by mask can reduce residency. The direct reusable inputs need at most 91 nonleading node coefficients and three tensors of at most 125 coefficients each, excluding sparse indices. These are payload sizes. [pcc:unverified]

A #2842 output is 2,732,409 bytes, which #2844 also reads as an intermediate. The direct image matrix needs at most 207,025 coefficient bytes. Both compact methods output 94,221 bytes, including a 57-square coordinate map and the 1,596 by 57 right sides, with the identity heads implicit. These sizes exclude work arrays such as pivots, normal forms and maps, allocator overhead and optional certificates. They are not peak memory measurements. [pcc:unverified]

## Audit and reproduction

From this directory, use Rust, Python with NumPy, xz and the lab exp wrapper. Give the replay a fresh absolute directory to retain tables and certificates, or omit that argument for verification only. For a single input, the optional final argument writes the certificate. [pcc:unverified]

```sh
./replay.sh /tmp/T747-results
tmp=$(mktemp -d)
exp build -- rustc --edition 2021 -O -C overflow-checks=yes main.rs -o "$tmp/direct"
exp compute -- "$tmp/direct" 8191 1 "$tmp/table" "$tmp/cert"
python3 test_powergrid.py
lean PowerGrid.lean
```

The [checker](check.py) compares [pinned #2844 hashes](../s4_associators_20261213/costs.csv), recomputes cubic differences and evaluates every product. It explicitly averages all six permutations, tests the complete orbit basis, checks the full multiplication image by evaluation and verifies the projected actions on the zeros. The certificate stores the $w$ nonleading coefficients of $h$ in ascending order followed by the $N$-square image matrix, the $N$ by $n$ normal form matrix and three $n$-square actions. Entries are row-major bytes in reverse lexicographic listing of sorted exponent triples. [pcc:unverified]

The [recount](recount.py) independently builds dense tensor slices and uses a column sweep for elimination. It checks each stage's products, additions and inversions. The [replay](replay.sh) also reruns #2842's full restriction audit and checks cached arithmetic. Only the 39 fixed examples are materialized with the new constructor. The full result follows from the uniform proof and the parent certificates. The [initial verification failure](https://github.com/isogeny-labs/cryptanalysis/actions/runs/49235022993/job/151467711284) was a Python module name collision, fixed by loading the sibling audit by path. [pcc:unverified]

[Lean](PowerGrid.lean) checks that multiplication by a fixed invariant commutes with a scaled orbit sum under the displayed distributivity, endomorphism and scalar hypotheses. It also checks the induction step given intertwining actions and uniqueness of coordinates under an injective decoder. [Axiom output](lean-axioms.txt) uses only propositional extensionality in the first lemma. Formalization is partial. The concrete ring, basis and rank arguments, algorithms and finite certificates remain external. [pcc:unverified]

PCC-20261214-459f32 awaits independent verification. [pcc:unverified]
