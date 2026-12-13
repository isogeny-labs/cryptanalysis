# Hyperelliptic cover infrastructure

This directory records the bounded library mirror from
[`isogeny-labs/crypto`](https://github.com/isogeny-labs/crypto/tree/13a26504db9a45f1e8763ceddbdbd619d70e0d01).
Binary transfer arithmetic is pinned to producer commit
`5829623030e4b1a71b870b4cff25f99e846e2a37`; odd-characteristic balanced,
quadratic-extension, direct-transfer, one-infinity, and polynomial arithmetic
are pinned to `13a26504db9a45f1e8763ceddbdbd619d70e0d01`. Unchanged model adapters,
rational-cover code, `Fp2`, and primality proof-status code retain their older
per-file revisions in the machine-readable manifest. The manifest separately
binds the reviewed cryptanalysis-only binary HCDLP successor, the private
operation-pricing no-op shim, and the fixed-base probable-prime forwarder.
The upstream
[audit and evidence](https://github.com/aburan28/crypto/tree/d167ce0af49c22947b6d40f373b35df75e13e82e/research/hyperelliptic_cover_infrastructure_20261006)
separate curve construction, Jacobian arithmetic, transfer, subgroup
preservation, and measured advantage. The upstream standalone
[`hyperelliptic-cover`](https://github.com/isogeny-labs/crypto/blob/13a26504db9a45f1e8763ceddbdbd619d70e0d01/src/bin/hyperelliptic_cover.rs)
command exposes the certificate replay, structured arithmetic, and binary
certificate-catalog interface. This mirror intentionally adds no solver, CLI,
sweeper, or generated catalog. It mirrors the reusable library API and bounded
public controls only. Catalog export remains owned by crypto because it binds
crypto's EC1/ICV1 registry, cover graph, schema, and packaging contract; this
repository mirrors and tests the underlying library arithmetic and generic
model isomorphism instead. [pcc:unverified]

## Bounded companion-quotient sweep custody

The additive [custody receipt](companion-quotient-sweep-receipt.json) pins the
exact smoke surface from crypto PR
[#6121](https://github.com/isogeny-labs/crypto/pull/6121), final head
`c32e60fff1cc4187af75676f16051d8a60b6d479`, merged as
`b72d0a74527aec978ffea7c8d6119dc5dc1402d7`. The seven retained files in
[`companion-quotient-fixtures`](companion-quotient-fixtures/) contain the
capability response and the exact prime and declared-quadratic-extension
request, result, and producer-verification bytes. The independent root-level
checker binds every byte and then rechecks the formulas, source and target
squarefreeness/nonsingularity, map metadata, projective boundary, counters,
verification digests, catalog disposition, and claim boundary without calling
the producer. This is custody and an implementation-separated fixture check;
the producer arithmetic and sweeper remain crypto-owned and are not copied.
Those sweeper fixtures are not source-parity records; the later reusable
library mirror below is tracked separately. [pcc:unverified]

For the prime smoke target
`E: y^2=x^3+a*x+b` over `F_5` and each retained shift `c`, put
`G(T)=(T+c)^3+a(T+c)+b=g0+g1*T+g2*T^2+T^3`. The primary source and map are

`C: v^2=G(u^2)`, `pi1(u,v)=(u^2+c,v)`.

The nested companion target and map retained by the same primary candidate are

`E2: w^2=z^3+g1*z^2+g2*g0*z+g0^2`,
`pi2(u,v)=(g0/u^2,g0*v/u^3)`.

Both maps have degree two and are separable in the admitted odd
characteristic. Clearing `u^6` verifies the companion equation coefficient by
coefficient. The two source infinity branches map to `(0,+/-g0)`, while the
fiber over the companion target's infinity is the pair of geometric points
above `u=0`. The bounded prime fixture attempts four primary shifts and keeps
four verified primary candidates, four exact nested companions, and four
nested maps. Nested maps do not increment the primary-candidate counter. Its
legacy runtime replay remains explicitly unavailable for these four sources
because the quintic conversion requires a rational Weierstrass point.
[pcc:unverified]

The two natural cross-factor compositions are both zero:
`pi2_* pi1^*=0` and `pi1_* pi2^*=0`. Thus this particular correspondence does
not inject a nontrivial subgroup from the primary elliptic target into the
companion target. The focused producer tests cited by the fixture report the
same-factor degree-two identities and the full source decomposition, but the
sweep does not replay those Jacobian operations. Existence of the second
quotient is not evidence of useful subgroup transport or lower discrete-log
cost. [pcc:unverified]

The declared `GF(5^2)` smoke retains one verified primary quadratic cover and
one structured `unsupported_non_prime_field_companion_backend` outcome. Its
companion target and map are null, and its exact recorded power basis remains
visible. That outcome is not a failed construction theorem and does not show
that no companion cover or other correspondence exists. Neither smoke fixture
promotes its internal target or map to EC1, ICV1, CV1, or another catalog
schema; evaluates solver behavior or advantage; establishes a named-subgroup
certificate; or supplies the separate full Jacobian index-calculus solver.
The existing `quartic-ic` work remains a genus-three non-hyperelliptic plane
quartic diagnostic with elliptic norm projection, not this hyperelliptic
construction and not a full quartic Jacobian solver. [pcc:unverified]

## Crypto-owned corpus and oracle evidence

The normalized-cover library components are the typed projective Edwards
adapter and its composed quadratic-cover runtime from clean crypto producer
`0ef48efe0ae9593e2420f3b3795e6b5530684606`. The same files retain the
Montgomery adapter and composition; their current direct-cover and balanced
dependencies are byte-exact to `13a26504db9a45f1e8763ceddbdbd619d70e0d01`.
The current binary catalog successor was cleanly regenerated from producer
`e0ae0fe5d09c0492a8b50600e88d0b9da68afef1` and is carried by final package
head `22f195741f2f68f37e56ffe134fe2b48fe172245`. The exact
`docs/curves/binary-subgroup-transfer-certificates.json` bytes are 500,924
bytes with SHA-256
`671425585e8f67e0596186fc574f2265938cd6465057d85ca1ae9844e47619cc`
and producer-source SHA-256
`73afe2092d1c065c048c5c9aa566d0c0ab606f3291230392a70697898267b870`.
The predecessor `f402ccd4...` / `74752a1e...` / `8c61e842...` corpus remains
historical in its preserved package receipt. The still earlier
`bb87d501aa763e7243f845d4f07c8a31b88435f1` receipt is superseded:
exact-head release replay proved that it had relabeled intermediate producer
output instead of regenerating every record from its named source. The clean
producer now binds the binary module routing and deterministic primality
implementation used by exact-order evidence.
The successor retains all 174 declared binary maps and 150 named bindings with zero
failed records. Exact generated order is locally proved for 102 bindings; the
other 48 remain explicitly unknown rather than being promoted from
probable-prime metadata. This repository cites those crypto-owned bytes and
does not copy them. [pcc:unverified]

Clean crypto producer `0ef48efe0ae9593e2420f3b3795e6b5530684606`
generated the current 25,939,897-byte odd-characteristic corpus at SHA-256
`fc6c144a1dffde21c0a25186d6cfcd607c2028660ada7afbaba33bb4fb928728`.
Its framed source digest is
`ce15e6cdcf45735cb0368ddd75d6538a0b22a69b6393d6f08b0ad8c5c2a89752`.
It retains all 33,697 odd maps—32,262 direct prime, 30 normalized prime, and
1,405 extension-field maps—and 1,084 named bindings: 816 supported, 258
unsupported without an accepted primality certificate, 9 unsupported
extension-field transfer backends, and 1 invalid target generator, with no
normalized-backend or transfer-arithmetic failures. All 22 live normalized
bindings, including seven Montgomery and fifteen Edwards bindings, remain in
the proof-range bucket; none was promoted to support. Canonical replay is
same-implementation evidence, while source replay binds the recorded Git tree
and does not independently prove the maps. Their additive receipts have
SHA-256
`918582b22034df8ea29b82534defefd8cbde9eaf6cb05b77f5c6911c5a3f7dd8`
and `cff706d65f730f8d0dd883446eb9f177cfc4cc078f05a4384dcf63c6b20b98c4`,
respectively. This repository cites those crypto-owned bytes and does not copy
the exporter, corpus, registry, graph, or schema. [pcc:unverified]

The immutable pre-composition corpus remains historical evidence: producer
`e0ae0fe5d09c0492a8b50600e88d0b9da68afef1`, 17,879,352 bytes, SHA-256
`7c60fc122c73abbe7b0df1413d24abbb064a9842bb35c2da8248d30c87f65670`,
and partition `675/233/22/9/1`. The successor is an additive disposition
correction, not a rewrite of that receipt or new subgroup support.
[pcc:unverified]

Crypto revision `153ac585d3b1ece0ebb0d49312b13267f651c94b` retains a
separately implemented exhaustive Picard-class oracle for the one exact
fixture `y^2=x^6+1` over `F_5`. It checks all 36 classes, all 1,296 ordered
sums, exceptional support, target arithmetic, and both transfer compositions
before comparing with production arithmetic. It is producer-side
code-path-independent evidence for that fixture, not an independent review or
general genus-two certificate. The generic F5 and shifted F7 source-law
oracles remain open. [pcc:unverified]

The mirrored
[`prime_extension_balanced_transfer_oracle.rs`](../../suite/tests/prime_extension_balanced_transfer_oracle.rs)
is implementation-separated evidence for exactly two split-sextic fixtures,
over `GF(5^2)` and `GF(7^2)`. It independently enumerates 441 and 1,443
balanced classes, exhaustively checks a fixture-specific bijection with the
product of two elliptic quotients, and compares production arithmetic and both
transfer maps.
The default `GF(49)` test checks every class, map, and certificate plus a
deterministic 96-column addition slice; the full 2,082,249-pair production
comparison remains ignored/manual. This is not a family theorem, a benchmark,
or catalog-wide evidence. [pcc:unverified]

That producer revision also adds a separate exact `F_2` control for
`E: y^2+xy=x^3+1`, `H: v^2+u^2v=u^7+u`, and
`phi(u,v)=(u^3,uv+1)`. It constructs 20 source classes from principal
divisors without production Jacobian addition, checks all 400 ordered sums
and all 8,000 associativity triples, independently implements both maps, and
checks both composition identities before comparison with production. This is
partial independent source-law evidence for one tiny general-path fixture.
Crypto producer `e0ae0fe5d09c0492a8b50600e88d0b9da68afef1` separately freezes a
non-production fixed-`GF(8)` oracle that constructs all 486 source classes,
checks all 114,791,256 associativity triples and 236,196 ordered transfer
pairs, and records the fixture-specific `L(9*infinity)` completeness argument.
That oracle is now mirrored as
[`binary_cover_transfer_oracle.rs`](../../suite/tests/binary_cover_transfer_oracle.rs)
with only the crate import changed. Its source law and transfer implementation
remain fixture-specific evidence, not signed review, catalog-wide support, a
solver, or a performance result. The separate `F_2` control remains
crypto-owned and is not copied here. [pcc:unverified]

The earlier exact-head package replay is preserved as historical evidence in
[the 2026-11-18 receipt](package-replay-receipt.json). It covers crypto head
`74752a1e644b1c9cc8f4efeb2e2befac6e24f7bb`, the superseded binary corpus
produced at `f402ccd4...`, and three CLI startup checks; it does not attest the
later odd-corpus, source-binding, fixed-`GF(8)`, or sweeper package surface.
[pcc:unverified]

[The additive 2026-11-19 receipt](package-replay-receipt-2026-11-19.json)
binds release run `44486941745`, Linux Rust job `135433215419`, artifact
`14511771570`, and exact crypto head
`22f195741f2f68f37e56ffe134fe2b48fe172245`. The required package job
succeeded even though unrelated jobs left the aggregate workflow cancelled.
The downloaded 104,395,359-byte ZIP has SHA-256
`da77a91bf90511f264ff6ba89995aa2440cc9b57d5a28f7dfe83cfaf7cca2fb8`,
matching GitHub's API digest and size; its safely inspected 105,176,141-byte
inner archive has SHA-256
`6b0bf03c6b09f090e3e3e5ee6390e0b8510520790c2b080da5d7f46413d7f0d7`.
All four CLI startup checks passed. Installed-layout replay regenerated the
500,924-byte successor binary corpus exactly, matched its retained replay,
and returned `verified_complete` for all 174 maps and 150/150 named bindings.
The odd replay returned its required semantic exit 1 with
`verified_named_subgroup_incomplete`, exact raw and canonical pins, and
675/940 supported named bindings; Git-tree source replay passed all five
checks. The fixed-`GF(8)` order replay returned 486, and sweeper capabilities
reported two integrated constructive families among six explicitly scoped
shapes. The retention-bound artifact expires on 2027-02-17. This is
same-implementation package-integrity evidence, not signed standing,
independent mathematics, a stable public release, a packaged run of the full
fixed-`GF(8)` integration-test oracle, a Jacobian solver, or speed evidence.
It predates both the `8c948314...` successor and the current `0ef48efe...`
odd corpus and does not replay either from an installed current-head package.
[pcc:unverified]

The current inventory contains 32,262 direct-prime maps and retains exactly
two live 73-bit pilot rows over `p=5902977611310272157103` under the strict
Sorenson--Webster `psi_13` bound. Its named-record partition leaves 258
proof-range gaps, 9 extension-backend gaps, and one invalid generator. The
projective Montgomery and Edwards runtimes remove the normalized-backend
implementation gap, but all 22 live normalized bindings remain proof-gated;
the runtime does not widen the accepted primality-proof boundary. The two-row
pilot is not general wide-prime support. [pcc:unverified]

## Exact-head mirror replay

Cryptanalysis repair head
`69b803d2a31f39737674e2a33da623197a304157` preserves the frozen G3 driver,
manifest, six-job snapshot, and 2,576-byte arithmetic/proof replay body. Its
27,552-byte workflow has SHA-256
`084795e244e5854fbc18c0a8023c8ef548a6687d968644e096fb8e4e848a809e`;
the unchanged 7,803-byte successor driver has SHA-256
`7ac0e9892f1e08c399ab5431716cd13628c2f74f8330db41ea1766ecb5618d9a`;
the 29,406-byte G3 verifier has SHA-256
`e21b1b79e46717965772e16d854165ae07a50d5e992f35d006918fe386fe064c`;
the 4,489-byte G3 transition has SHA-256
`2e121138eec70ab8dfca51cc811351a9d987a223d20afc2ab369df91e0c574b0`;
and the 6,307-byte FP transition, whose full-workflow pin changed, has SHA-256
`d8bfa5aff2bf039878bec961b90482deadd0e74fc4745ba0f4b3d5398ed8dd7a`.
[pcc:unverified]

Manual exact-head run `44570090434` ran from 2026-11-19 16:47:38Z through
17:12:12Z and passed all seven jobs. G3 reached the arithmetic/proof stage:
producer and consumer tests passed; Lean `Descent` (12 theorems),
`ModelTransport` (2), and `CanonicalNorm` (13) passed with zero trusted
declarations; and the final receipt records
`predecessor437+successor431plus6/allinputguards`. The uploaded artifacts are:

| Job (job ID) | Artifact ID | Bytes | SHA-256 |
|---|---:|---:|---|
| `reference` (`135722447910`) | `14555861884` | 21,298 | `a6d1f9c90d0156bca4e614ea4ebdeb86d1e8104b586831e5b71e245e2bfe982d` |
| `partial-frobenius` (`135722447458`) | `14553517955` | 127,508 | `0dd68634e82ee19fe57bcd9451fada42bff46ea587faae0279abaf0e1c19e69a` |
| `prime-norms` (`135722447830`) | `14553913254` | 176,171 | `f9af655384bffc1a98f6e517b1808a7b66161068408ffc30800698110e16e629` |
| `fp-chain` (`135722448090`) | `14553658295` | 186,869 | `3d70544d2fcee5640a7168dc5b9957c2bbda9369946b0990d77a241fc9524ddd` |
| `proper-t20` (`135722448095`) | `14552979740` | 159,095 | `221c06fc27aa179fa61fb13585c2df877171e66944fd97e79c3c95bb27710c6b` |
| `independent` (`135722448065`) | `14554482915` | 109,264 | `6f5ccb68322bee688072c1ca10bd36c6ba15ef6ebdaa5726b91b29e54edf70db` |
| `g3-canonical-norm` (`135722448213`) | `14553252727` | 68,150 | `8baf6047ef49bb8ab130a46cd512fe42d2af8cae91b81bdb2cfc8e1a3cf8f4ce` |

This closes the specific blobless-checkout fixture defect and supplies a
remote replay receipt for this exact head. It does not provide signed PCC
standing, required review, stable current-head package publication,
catalog-wide independent divisor-map evidence, support for proof-gated or
unsupported rows, a Jacobian index-calculus solver, or computational advantage.
[pcc:unverified]

## Supported boundary

- `binary_cubic_pullback_v1` constructs and checks the same-field separable
  degree-three map from its genus-three, one-infinity binary source to an
  ordinary binary elliptic curve. The library supports checked Mumford
  arithmetic, rational source-point pushforward, pullback of rational
  elliptic point classes, arbitrary valid reduced degree-at-most-three class
  pushforward through closed-point residue fields, typed witnesses for
  `phi_* phi^*([P]-[O]) = [3]([P]-[O])`, and a named-generator certificate.
  For a checked nonidentity `G` and a checked annihilator `r` with
  `gcd(r,3)=1`, that certificate verifies `[r]G=O`,
  `[r]phi^*(G)=0`, and degree-inverse recovery. Those checks prove
  injectivity on `<G>` without claiming that `r` is prime or the exact order
  of `G`. The generic subgroup classifier retains its exact-order premise;
  when three divides the supplied integer, the kernel intersection remains
  unresolved.
  Image-endomorphism and normalized torsion-projector certificates check their
  stated identities for the supplied class; they do not establish the supplied
  order. The exhaustive 486-class `GF(8)` table remains a separate control for
  its one fixed model. Degree-four and degree-five effective-support and norm
  fixtures exercise only the production path. Other models and support degrees
  use the general residue-field path and do not thereby gain an independent map
  oracle. [pcc:unverified]
- Odd-characteristic arithmetic keeps one-infinity odd-degree curves and
  split-sextic two-infinity curves in separate representations. The balanced
  `(u,v,n_plus)` implementation supports monic squarefree genus-two sextics
  over prime fields proved either by the complete deterministic `u64` test or
  by the strict Sorenson--Webster `psi_13` gate. The strict constructor rejects
  proof-uncovered values; the separately named `ProbableStrongMR` admission
  accepts a fixed-base Miller--Rabin pass conditionally and records that
  condition on the curve and cover. A compositeness witness still makes the
  input invalid. The one-infinity backend uses the deterministic word path at
  `p <= u64`, the same fixed-base screen above one word, and caches that result;
  a pass is proved only below `psi_13` and is probable above it. For the direct
  short-Weierstrass `prime_quadratic_pullback_v1` family, the implementation
  supplies arbitrary-class pushforward, rational-point pullback, the deck
  action, and checked identities `pi_*pi^*=[2]` and
  `pi^*pi_*=1+deck_*`. Its named-generator certificate uses a checked odd
  annihilator and does not assert exact order or primality. Separate typed
  compositions support Montgomery and twisted or scaled Edwards targets under
  the strict deterministic admission/proof gate. The Edwards boundary is the
  four-coordinate `P^3` graph completion, including both exceptional affine
  points and both `Z=0` boundary charts.

  The distinct quadratic-extension implementation supports an explicitly
  recorded basis `GF(p)[t]/(t^2+c1*t+c0)` for proved word-sized odd `p`, a
  monic irreducible quadratic modulus, split genus-two sextics with labelled
  infinity branches, and the degree-two short-Weierstrass cover. It checks
  both transfer identities and never infers or changes the basis. Exhaustive
  balanced enumeration remains toy-only at `GF(5^2)` and `GF(7^2)`; higher
  extension degree, nonsplit infinity, and unsupported enumeration are not
  nonexistence results. The separate one-infinity `F_{p²}` point counter keeps
  its explicit `p <= 4096` enumeration bound.
  [pcc:unverified]
- The mirrored `PrimeMontgomeryAdapterP` implements the checked degree-one
  isomorphism between a nonsingular Montgomery model
  `B*y^2=x^3+A*x^2+x` and its short-Weierstrass model. It validates canonical
  affine/projective points, preserves infinity, and exposes both directions.
  Exhaustive small-field tests and one implementation-separated small
  group-law control exercise this generic model conversion. The mirrored
  `PrimeMontgomeryQuadraticCoverP` composes that degree-one isomorphism with
  the degree-two split-sextic cover, retains original Montgomery coordinates
  at its public target boundary, and supplies target arithmetic, pullback,
  arbitrary-class pushforward, deck action, and certificates for
  `pi_*pi^*=[2]` and `pi^*pi_*=1+deck_*`. Its public controls exhaust one
  `F_7` fixture with 12 target points and 72 balanced classes and separately
  exercise `B=2,c=1` on a 120-class source. Those are bounded production-path
  controls, not an independent combined-map oracle, catalog-wide subgroup
  certificate, solver, or speedup. [pcc:unverified]
- The mirrored `PrimeEdwardsAdapterP` implements a branch-complete checked
  degree-one isomorphism from deterministically admitted twisted or scaled
  Edwards models to the associated Montgomery and short-Weierstrass models.
  Projective equality is supplied by `projectively_equal` and canonicalization;
  raw structural equality is not geometric equality for noncanonical
  representatives. `PrimeEdwardsQuadraticCoverP` composes that isomorphism
  with the degree-two split-sextic cover while retaining original Edwards
  coordinates at its public target boundary. The copied bounded tests exercise
  both transfer compositions, target and transfer homomorphisms, scaled-model
  reconstruction, malformed inputs, and subgroup-condition typing. They are
  same-implementation controls, not a formal global isomorphism proof, an
  independent family-wide divisor-map oracle, live subgroup promotion, a
  solver, or a speed result. [pcc:unverified]
- The byte-exact `PrimeGenus3QuadraticCoverP` source constructs the family
  `H_gamma: v^2 = u*((u^2+gamma)^3 + a*u^2*(u^2+gamma) + b*u^3)` and checks
  the rational point map
  `phi(u,v)=((u^2+gamma)/u,v/u^2)` to
  `E: y^2=x^3+a*x+b`. It validates a nonsingular target, nonzero `gamma`, a
  monic squarefree degree-seven genus-three source, the defining-equation
  identity, and theorem-derived degree, separability, and infinity witnesses.
  This constructor retains its own strict deterministic gate: proved `u64` or
  proved `psi_13`, with a structured
  `UnsupportedPrimalityProofRange` result outside that range. It does not use
  the one-infinity backend's broader probable admission. The module maps
  checked rational source points only. It supplies no arbitrary divisor-class
  pullback or pushforward, composition identity, subgroup certificate,
  search/sweeper completeness, solver, or advantage evidence.
  [pcc:unverified]

Generic pullback/pushforward across other cover families, full-Jacobian
relation collection or target decomposition, production key recovery,
calibrated costs, matched rho, and any end-to-end speedup are unsupported or
not established. A bounded unsupported result is not a nonexistence result.
[pcc:unverified]

## Quartic PR #290 is a separate norm projection

Cryptanalysis [PR #290](https://github.com/aburan28/cryptanalysis/pull/290),
paired with crypto [PR #1389](https://github.com/aburan28/crypto/pull/1389),
studies the genus-three **nonhyperelliptic plane quartic**
`C: v^4 = x^3 + ax + b` and `pi(x,v) = (x,v^2)` over tiny prime fields.
It certifies complete line sections, but forms its linear system only after
elliptic norm projection. Its columns identify projected elliptic images,
not divisor classes in the full `Jac(C)`; deck-conjugate divisors can differ
in the Prym component. The retained fixture and controls therefore establish
bounded norm-projection correctness, not a hyperelliptic construction,
full-Jacobian index calculus, scaling, or a speed result. See the mirrored
[`quartic kernel`](../../suite/src/cryptanalysis/bielliptic_quartic.rs),
[`quartic-ic` command](../../suite/src/bin/quartic_ic.rs), and
[`replay check`](../../tools/check_bielliptic_quartic.mjs).

## Source parity

The implementation head represented here is crypto producer
`13a26504db9a45f1e8763ceddbdbd619d70e0d01`; the binary transfer and its
independent oracle use their earlier identical producer revision
`5829623030e4b1a71b870b4cff25f99e846e2a37`. The original audit baseline is
`5874ce8b393dccc4c735cc7ca5a47de7fe196c59`. Unchanged files keep their
historical per-file revisions. From the repository root, run
`cargo run --locked --manifest-path suite/Cargo.toml --bin hyperelliptic-source-parity --`
to check the local mirror. Append `--crypto-root PATH` after `--` to load every
source file with `git show <file.source_commit>:<source_path>` from a crypto
checkout and compare the recorded source bytes. Schema v4 requires all 23
source/mirror pairs; deleting a record is itself a verification failure.

| Crypto source | Source revision | Cryptanalysis mirror | SHA-256 status |
| --- | --- | --- | --- |
| `src/binary_ecc/hyperelliptic.rs` | `333c0f0a2390c57f245730ab9294e7ee905d9cd3` | `suite/src/binary_ecc/hyperelliptic.rs` | reviewed wide-order-rho successor: source `816d2316e80b74220b912ff0c3cfc8d1173d67aacc945fff4a2e63c5afa59c15`, mirror `c213ae9a4a21e7b7af064ce4ba054dda11d0d2899486739a0a11ec8ce6d46b3f` |
| `src/binary_ecc/cover_transfer.rs` | `5829623030e4b1a71b870b4cff25f99e846e2a37` | `suite/src/binary_ecc/cover_transfer.rs` | exact: `2e33419979251c1365dd264ca823e2c24ddeeb2045f56e15809a0542c0cd9595` |
| `src/binary_ecc/mod.rs` | `5829623030e4b1a71b870b4cff25f99e846e2a37` | `suite/src/binary_ecc/mod.rs` | adapter: source `d678c33b5187d31ff691e000604c0322624985d09caee24dffdc094e84f954d9`, mirror `b266cf9af081009329b0ca100cf827427228e349b344b0226e240d30da7e3596` |
| `src/cryptanalysis/curve_traits/arith.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/cryptanalysis/curve_traits.rs` | probable-prime forwarder: source `3e5468c640775052ed091d89af50c178352745b54d962235a977dbd41c06a2b9`, mirror `bb9355d447a6c527cf476a69676c89d7807da04afcd0b86250e63d4ee6f39f79` |
| `src/cryptanalysis/isogeny_class_search.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/cryptanalysis/isogeny_class_search.rs` | exact: `495f41452ec343c42118ac533443eb67a1a8a79dc765679abfe1d3cea052ae43` |
| `src/cryptanalysis/mod.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/cryptanalysis/mod.rs` | private route: source `0cf9e1f503a03e9249e3a8d720dafda35b765e828633a0f27749ffd8241c9e4b`, mirror `813fd8b3b88e748f6c21af0bae5f8850d49747bec2ad4c785b18b8ab56f6ed8b` |
| `tests/binary_cover_transfer_oracle.rs` | `5829623030e4b1a71b870b4cff25f99e846e2a37` | `suite/tests/binary_cover_transfer_oracle.rs` | crate-import adapter: source `159d00e0dd48b5ab923469936919d64eaf5e2b1eeeb49119d8899b1dc9d2fbe1`, mirror `ce0e7f09d81b5dab7f38a7ed89801bc3eea7c6a8a33b61f65c66f1e9c6a85537` |
| `tests/prime_extension_balanced_transfer_oracle.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/tests/prime_extension_balanced_transfer_oracle.rs` | crate-import adapter: source `48513b10d0e829f2fadb4212b7238e80524829cde268aaf77ee55079ba5cbf61`, mirror `a23f446e337cfbbf86a3ea1d0af5245ec196a15deb8d797a1f39fc86e016aae3` |
| `src/prime_hyperelliptic/balanced.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/prime_hyperelliptic/balanced.rs` | exact: `a900897741a7bfcec0ac9441ee632a1b3af4af7187ab0c5adcc609325b8f533b` |
| `src/prime_hyperelliptic/balanced_k2.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/prime_hyperelliptic/balanced_k2.rs` | exact: `b10d2c1487e8b99b8ee4909f4c5163c9b065869d67b85f7b9b18707850600b55` |
| `src/prime_hyperelliptic/cover_transfer.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/prime_hyperelliptic/cover_transfer.rs` | exact: `2ed8c6afb9d8321d75018f1502ec83949fafb11bde9edc06175d9b5692ea6385` |
| `src/prime_hyperelliptic/cover_transfer_k2.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/prime_hyperelliptic/cover_transfer_k2.rs` | exact: `8571f27d0a5e98bc77aa9596f5b75f2c5f0d3fce0cd89798b5f886e935c86555` |
| `src/prime_hyperelliptic/curve.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/prime_hyperelliptic/curve.rs` | exact: `4d336e5b0770030f71d77af008893802e934a07a1fa3a747866c0c1580d12a6c` |
| `src/prime_hyperelliptic/extension_field.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/prime_hyperelliptic/extension_field.rs` | exact: `6229d22594de29ff9b00de7ae791e08d3343c470afba2d2715270c3680b420af` |
| `src/prime_hyperelliptic/fp2.rs` | `3b8664a466efd56121509cd77866a07e3cb55741` | `suite/src/prime_hyperelliptic/fp2.rs` | exact: `b833bdff5247f2eea0cde7feb89d0378cfe8305671f9065d2dae7ab538c03e55` |
| `src/prime_hyperelliptic/model_transfer.rs` | `0ef48efe0ae9593e2420f3b3795e6b5530684606` | `suite/src/prime_hyperelliptic/model_transfer.rs` | exact: `91b188548d085232530ddb55e3c9e2b9cdef8521e615bd293b4790d004fbccd2` |
| `src/prime_hyperelliptic/normalized_cover_transfer.rs` | `0ef48efe0ae9593e2420f3b3795e6b5530684606` | `suite/src/prime_hyperelliptic/normalized_cover_transfer.rs` | exact: `34d01715cdb20c7956a308039fe62f09ed75ff9acc51287bf15c9b97510412b7` |
| `src/prime_hyperelliptic/mod.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/prime_hyperelliptic/mod.rs` | adapter: source `ea7dd1b7f5a70d548ba06defbfdd797c8b3c43e20feac5df9601dcf308dbeef4`, mirror `89aa4dde36b01d0eeeed2c0b818a94a6f7aafc69917672be11209ae78594fff5` |
| `src/prime_hyperelliptic/rational_cover.rs` | `4b1134d7066c9efcb68ad549bc1ceb52953b6a4c` | `suite/src/prime_hyperelliptic/rational_cover.rs` | exact: `5755cb8f4779e1aaa23b301ec00ccd14c6f98cb3f7b8d13338f2b87a6443a269` |
| `src/prime_hyperelliptic/fp_poly.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/prime_hyperelliptic/fp_poly.rs` | exact: `20bba7310673b1591d1f8c2dc1b6bf851e9a310801a803d31bf7a6bb1e189f44` |
| `src/prime_hyperelliptic/ops.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/prime_hyperelliptic/ops.rs` | private no-op adapter: source `668c2ea7804578fe09b8b3dc2dd905b1564be5ebbf0f5e6571d785fa7ad842f4`, mirror `5896b0b213dccfcbad20a326e659bf9832b5acb7833821896a808d15a64ba93f` |
| `src/prime_hyperelliptic/primality.rs` | `153ac585d3b1ece0ebb0d49312b13267f651c94b` | `suite/src/prime_hyperelliptic/primality.rs` | exact: `3b055ac166717960963e4e80b7d75eaba6c1681a7bc2e7ddfbb0d4af4d5aaf1c` |
| `src/utils/mod.rs` | `13a26504db9a45f1e8763ceddbdbd619d70e0d01` | `suite/src/utils/mod.rs` | exact: `f2e3414962f6a06fbacacae5b01ba020fa95d6cf05074a256ed70d8522619400` |

Cryptanalysis commit `948a52864659314d8aaeb60747bac1323dff68b7`
subsequently widened the binary HCDLP rho start-scalar and step-budget handling.
That current-tree custody record is an unrelated binary successor, not Edwards
evidence and not byte-exact crypto parity; the manifest pins both complete
file hashes and predecessor/successor fragments. The binary module adapter
preserves two existing unlinked rustdoc references, omits crypto-only `efd`,
operation-tally, and trace-zero modules, retains the cover/Jacobian exports,
and adds only the reviewed wide-order HCDLP exports. Its remaining bytes match
after those declared transformations.

The prime-module adapter omits crypto-owned catalog replay and its helper
re-export, changes the operation-pricing module to a private compatibility
module, and otherwise retains the producer routing, including the exact
quadratic-extension modules. The private compatibility hooks are no-ops: this
mirror does not claim producer operation tallies or priced advantage. The
producer's full curve-traits registry also remains omitted; the one required
primality predicate forwards privately to the already byte-exact fixed-base
implementation. Both integration tests use one literal crate-import rewrite.
Full deterministic adapter output and both source and mirror digests are
checked before parity; mutated bytes fail before an adapter can normalize them.
Custody-only modes pin full-file digests plus their reviewed source and mirror
fragments.

This custody establishes source identity and bounded tests only. It does not
establish a catalog-wide subgroup certificate, completeness of a cover search,
a Jacobian index-calculus solver, key recovery, or computational advantage.
Exact machine-readable identities and adapter rules live in
[`source-parity.json`](source-parity.json).
