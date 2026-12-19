# Research problems and obstructions

Track the major named blockers that prevent a research claim, proof step,
implementation, experiment, or audit conclusion from being established.
The [agent rule](../AGENTS.md#name-the-obstruction) requires each record to
explain the gap and what would let the work move past it.

## Index

| Problem | Status | What it blocks | What would unblock it |
| --- | --- | --- | --- |
| [The Section 7 analytic box evaluator returns wrong values silently and costs about 1e14 cells per CRT lift](section7-box-evaluator-silent-wrong-values-and-work-floor.md) | open; library cell value (-1.601, -0.840) vs self-converged reference (+0.991, +0.571) at Taylor order 0 [pcc:unverified] | Any end-to-end analytic Section 6 → 7 control for Zhang L[1/2] on binary curves | A range check with an error return in `moment_cube_integral`; coarse cell within 1e-6 of the reference in under 10 s; the 3x2 instance driven through Section 7 equals the direct box sum [pcc:unverified] |
| [The Rust suite cannot act as a validation gate: two tests never terminate, and the documented gates strip the checks that fire](suite-tests-non-termination-and-profile-blindness.md) | open; 4,517 of 4,519 reported, two never terminate; nine debug-only assertion violations byte-identical on `main`, [pcc:unverified] | Any "the Rust suite is green" claim, reading why any suite test is red, and the release-only CI job proposed in the plane-trigonal record | The two `sym_techniques::trails` tests terminate or are bounded; the owner picks a CI profile knowing debug and release see disjoint defects; the three assertion sites are triaged; `fpext.rs:513`'s guard is made overflow-safe [pcc:unverified] |
| [Prime-field split-graph index calculus: cost per relation is linear in the group order](prime-field-split-graph-ic-cost-per-relation-linear-in-order.md) | open; measured on `p <= 16381` (PR `#2900`, `#2904`), derived scaling under a stated oracle model, [pcc:unverified] | A prime-field index-calculus relation step with complete cost per relation below linear in `r`, hence any end-to-end gain over matched rho beyond toy scale | A decomposition oracle whose cost per signed tuple falls with `d` (slope at most `-1.5` on the PR `#2900` cells) and a charged end-to-end DLP below matched rho on `probe-p4099-d5` and `probe-p16381-d6` [pcc:unverified] |
| [Prime-field curve-gluing Clifford–Riemann–Roch residual-degree conservation](prime-field-gluing-clifford-residual-obstruction.md) | open; Lean 4.36.0 `thm01`–`thm08` proved obstruction + 3-replicate `p <= 10007` Pure-IC ladders (`PR #2786`), [pcc:unverified] | Beating frozen native `S_3` Pure-IC over prime fields `F_p` via same-field curve gluings `C/F_p -> E/F_p` (including universal Frobenius `(2,2)`-self-gluing `C_{EE}`) on ordinary `j != 0, 1728` curves | A non-principal-divisor prime-field Pure-IC algebraic operator (`|B U L| = o(n^{1/2})`) beating matched 2-core `S_3` `FPM`, or extension-field `m >= 2` Weil descent (`EXP-PEXT-c1a403`, `EXP-ECDLP-c05e33`) [pcc:unverified] |
| [Merge queue blocked: required `gate` context ungeneratable + required `records` red on pre-existing debt](merge-queue-blocked-by-ruleset-and-record-debt.md) | open; evidence complete (ruleset updated 12-08 10:51 UTC), [pcc:unverified] | Landing of every main-targeted PR — including the session's 29 cipher-registry PRs (auto-merge cannot fire) | Owner: fix the ruleset's required contexts and/or resolve the records debt (store the 8 records' raw files / manifest them; decide the Dec-4 record) |
| [Genus-four plane-trigonal seeded test stale after the `lattice_index` fix; no CI runs the Rust suite](highgenus-plane-trigonal-seed-regression.md) | open; bisected to `66aae4523` (passing parent, failing culprit), [pcc:unverified] | Green `main` suite for `genus_four_plane_line_rows_feed_a_verified_dlp`; CI visibility of deterministic Rust-suite regressions | Owning thread re-aims the fixed-seed smoothness claim (or revisits `lattice_index`); owner decides on a suite-test CI workflow |
| [Fixed-genus implicit relation operator is missing](fixed-genus-implicit-relation-operator.md) | open, narrowed; exact explicit-seed operator, coverage charge remains, [pcc:unverified] | Generic fixed-genus prime-field Jacobian DLP with `p^o(1)` end-to-end work | A compressed large logged set and log functional with proved target inversion, setup, linear algebra, and verification bounds |
| [Lifting to Q only decodes short factor-base relations that already hold](lifts-only-decode-existing-short-relations.md) | open; Theorem X′ (paper) and measured L2 harvest, [pcc:unverified] | Harvesting factor-base relations from Xedni-style lifts (relation_leads_20261202 L2) | Non-collinear factor-base relations at a per-lift rate flat in p (rank ≥ 3 lifts), or a height lower bound closing the route |
| [Rho walks that harvest factor-base relations pay the birthday bound](collision-relation-harvest-birthday-bound.md) | open; measured on the generic bound, [pcc:unverified] | Relation collection by collisions of factor-base-step walks (relation_leads_20261202 L3) | A walk using a non-generic property whose relations cost less than √(2q/c) each, paired against rho in the same code |
| [Riemann–Roch presentations narrow PKM F4 matrices but do not extend the reachable N](rr-presentation-narrows-but-does-not-reach.md) | open; measured, phase-1 gate FAIL (rr, rrsub) at `--jobs 2`; rr's FAIL rests on contention timeouts, `--jobs 1` rerun in progress (A2, #2254), [pcc:unverified] | Principal-divisor (L(nO) norm) presentations of the PKM tower as a route past raw/sym reach (relation_leads_20261202 L1) | A first-level presentation narrower than raw on the frontier rows at m = 2..4, or a reach gain with no lost row; or per-level widths showing the frontier width is the tower's |
| [`lll_reduce_hp` / `lll_reduce` return `Ok` on unreduced bases](lll-reduce-hp-silent-ok.md) | fixed in branch, pending CI (F4/F5 handled in working tree) [pcc:unverified] | Trusting any LLL result from `lattice.rs` outside the ≤30-dim / ≤256-bit envelope (`hnp_ecdsa` callers, Coppersmith lattices) | `is_lll_reduced` postcondition returning `Err` on failure, P-521 HNP fixtures confirmed, callers audited |
| [CM point-to-ideal scalar bridge](cm-point-to-ideal-scalar-bridge.md) | investigating [pcc:unverified] | Turning smooth horizontal-isogeny relations into a point-dependent equation in the ECDLP scalar and a charged same-target gain | Replayable target-coefficient relation, controlled mechanism gain, then full cold cost comparison |
| [Distributed-rho coordinator peers are not authenticated](coord-unauthenticated-peer-identity.md) | open; impossible reports now refused | Progress figures (steps, units completed) that hold against a token holder writing under another peer's name | Per-peer authenticator on each check-in line, verified in `ca_coord_apply`, with forged-name tests |
| [NIST base-point generation provenance](nist-base-point-generation-provenance.md) | investigating; six older `Gx` sources recovered, 14 origins open | Complete generator/seed/root-rule provenance for later NIST prime, binary and Koblitz sample points; retained bounded search | Checkpoint access for the frozen run, plus historical source or an exact full-point reconstruction |
| [NIST `(3,3,3)` destination Weil marking and dual correspondence](nist-333-destination-weil-and-dual-map.md) | investigating [pcc:unverified] | Signed P-224/P-256 quotient map and executable `pi^dagger pi=[3]` | Exact destination Weil bridge, signed divisor roots, and NIST-specific forward/transpose correspondence after checkpoint admission |
| [NIST P-224 quartic lacks independent Frobenius counts](nist-333-independent-frobenius-counts.md) | open [pcc:unverified] | Independent coefficientwise certification that the descended quartic has the `E^3` L-polynomial | Hash-bound direct counts over degrees 1, 2, 3, verifier pass, and independent replay |
| [Explicit descended genus-3 model of the GHS `F_{p^6}` cover](ghs-fq6-explicit-genus3-model.md) | investigating; explicit `F_{p^2}`-rational model + finite `#H(F_{p^2})=p^2` check DONE, `Y^2=f(t)` reduction + Mumford round-trip remain [pcc:unverified] | A directly-loadable `F_{p^2}[t]` hyperelliptic model + Mumford DLP round-trip for lever 7 (study `ghs-cover-fq6-20261208`) | Rational parametrisation of the genus-0 quotient `Q` + ∞/singular corrections (count-checked), or the Momose–Chao/Thériault closed form |
| [Controlled curve-representation launch](curve-representation-controlled-admission.md) | open [pcc:unverified] | Timed growing-instance panel, including all requested metrics | Working checkpoint/host admission or the explicit CPU/Git exception, then execute the frozen panel |
| [H116 verifier checkpoint access](h116-verifier-checkpoint-access.md) | open; source gate pushed, [pcc:unverified] | First H116 target-admission run and every later packet replay in PR #1744 | Valid checkpoint upload token or configured permitted AWS profile, successful push and passing gate |
| [Chained-transfer v2 sequence-timing confounding](chained-transfer-v2-order-timing-confounding.md) | investigating; synthetic-null falsifier, [pcc:unverified] | Causal interpretation of deterministic ABBA/BAAB cold transfer timing without sequence-conditioned nuisance controls | Independently checked first-four-slot same-route sham and randomized-order calibration, then authorized native matched cold panel |
| [Fixed-nu12 geometric prime-field Hom obstruction](fixed-nu12-geometric-prime-field-hom-obstruction.md) | investigating; fixed class algebraically excluded, [pcc:unverified] | Algebraic F223 elliptic ECDLP transfer into fixed-nu12 Weil-restriction class, over any finite extension | New source-matched geometric CM target and explicit subgroup-injective map; independent whole native 695/701, admitted primitive costs and full matched cold ECDLP |
| [Plain logs used as recompute proofs](pcc-raw-log-recompute-proofs.md) | resolved for format | Former PCC refusal of two non-JSON proof inputs | Exact-head PCC gate accepts the additive unsigned report on df6d8afb; raw failures and original history retained |
| [Prime-field auxiliary-map IC measurement qualification](prime-field-auxiliary-ic-validation.md) | open, narrowed | Qualified IC timing claims; core phases and projective row arithmetic are implemented with unsigned controls | Resumable Git/PR checkpoint (S3 waived by user), admitted fresh panel/execution, complete upstream/cold accounting, signed independent replay, and maintainer classification of retained CI alerts |
| [Prime-field lane 2 leaves exact group replay uncharged](prime-field-lane2-uncharged-group-replay.md) | resolved counted-replay defect; full panel remains censored, [pcc:unverified] | Complete charged GAG/balanced/cone/direct comparison on the frozen prime-field toy systems | Counted sums, exact controls and fresh record retained; complete F101/F127 coverage remains a separate resource obligation |
| [Live GLV source/proof binding drift](live-glv-source-pin-drift.md) | open | Corpus source-binding controls refuse current main and the IC PR before native proofs | Reviewed current-source binding, retained prior evidence, complete selector/native proof checks and a passing exact-head corpus gate |
| [Prepared/joint collector runtime qualification](point-table-joint-runtime-qualification.md) | open | matched native point-table/joint runtime result | current-source S3 upload/readback, authenticated exact native image/execution, admitted matched comparison |
| [Native hashed-EC Rust floor](hashed-ecdl-rust-msrv.md) | open, narrowed | Exact-head hosted and minimum-version correctness qualification after the reviewed Rust 1.85 update | Hosted locked checks and original correctness controls at the accepted minimum; local all-target minimum compilation now passes |
| [The `sym_ir` vocabulary cannot host three `symmetric/` ciphers](symmetric-cipher-vocabulary-blockers.md) | open; three instances (Blowfish tables-as-state, RC4 data-dependent addressing, AEGIS GF(2^64) mult) | Full `symmetric/` registry coverage (the 2026-12-08 sweep stopped at 28 primitives) | A state-resident S-box lookup (Blowfish), a mux + addressing verdict or op (RC4), a GF(2^64) multiply op (AEGIS) — each with checkable acceptance in the entry |
| [IC computation window omits teardown](ic-probe-teardown-window.md) | investigating | complete-cold and primary-online interpretation of earlier internal clocks | explicit ownership-boundary clocks and fresh frozen comparisons |
| [IC matrix candidate filenames](ic-candidate-matrix-filename-alias.md) | investigating; local repair passes | historical LA stage/name mismatch | source merge then paired strict-validator mirror |
| [IC SIMD host capability](ic-simd-host-capability.md) | resolved for recorded CPU backends | vector performance admission across separate allocations | native dual-backend controls and same-allocation diagnostics in compatible panel |
| [IC probe lookup pricing](ic-probe-lookup-pricing.md) | observed; future repair | complete interpretation of archived partial model costs | positive shared calibration and a fresh panel; old raw records retained |
| [Full IC pipeline build envelope](ic-pipeline-build-envelope.md) | resolved for preparation | original330-second build cap prevented algorithm execution | separate pinned binaries and complete frozen matrix retained; timing qualification remains open |
| [Parallel PCC appends for native IC](pcc-parallel-append-ic-native.md) | open | PR1621 integration after main/branch append different suffixes at167 | accepted custody-preserving reconciliation and actual current-main prefix/hash-link checks |
| [Native IC controlled timing qualification](native-ic-timing-qualification.md) | investigating | current-baseline timing promotion and independent claim standing | prepared host or equivalent v1-aware preflight, passing frozen controls, and signed evidence |
| [CT304 pinned artifact-tool parity](chained-transfer-ct304-artifact-tool-parity.md) | open; exact pre-S3 mismatch | original/fixed-chain 695/701 replay halts at historical artifact tool/config byte parity before S3 | artifact owner approves and pins coherent audited tool + config; both exact comparisons then approved six-object custody |
| [CT245 original-model S3 HeadObject access](chained-transfer-ct245-model-artifact-headobject-access.md) | open (observed 403; PCC unverified) | authenticated original model hydration, CT244 native typecheck and subsequent 695/701 replay | restore approved read for six exact manifest keys, verify every SHA-256/length, then rerun bounded CT245 without weakened custody checks |
| [Original FB30 character extension](chained-transfer-original-FB30-character-extension-02.md) | investigating | Collected FB30 constraints admit a finite noncharacter functional | Prospective unassisted actual-relation completion, full-population checks and separately admitted matched costs. [pcc:unverified] |
| [Cold preflight build envelope update](chained-transfer-cold-preflight-build-budget-update-20261114.md) | partial | Original full cold120 compile remains unmet | Explicit900setup/full39phase replay e6f380 completes locally; preserve earlier124, audit whole CI artifact; no cold120 waiver. [pcc:unverified] |
| [Census supervisor lifetime](chained-transfer-census-process-lifetime.md) | resolved for detached04 | Old03 remains interrupted/unknown | Detached04 records actualcold124/reuse0/sourceguards0; original fullcensus requirement remains open. [pcc:unverified] |
| [Incomplete cold arithmetic census](chained-transfer-incomplete-cold-arithmetic-census.md) | open | Complete120cold900 requirement unmet after actual04cold124/18success receipts; bothreuse0 | Whole partial-data parity/control audit then preserve all negatives; any new optimization must meet unchanged full criterion. [pcc:unverified] |
| [Actual new-target IC compatibility and complete cost coverage](chained-transfer-new-jacobian-ic-cost-coverage.md) | partial; finite native compatibility supplied,cost/formal gaps open | Complete cold+online FpR/model/map/admission/verification coverage and global bridges | 8a77f3 all20pairs/fouractualP0s/1004raw92triples/3304guards;57existingconditionalbindings;genuinewholedataf5a805/4fda8d;next755full/16CI then operationcoverage. [pcc:unverified] |
| [SHA-256 semi-free-start beyond 25 steps](sha256-sfs-beyond-25-steps.md) | open [pcc:unverified] | A checked SHA-256 SFS pair on 26+ steps (25 reached; one local collision is bounded by 25) | Register values for the derived 27-step path `{4, 12, 13}`, then a pair passing the three-way check |
| [Transported52 kernels and complete odd-degree coordinates](chained-transfer-odd-product-kernel-and-odd-factor.md) | open; bounded panel obstruction/coordinate gap | Free52 for three actual targets and complete odddegree13^3 beta coordinates | Native147b66/d3,2,1/nonefree; matched beta coordinates open. Nondual second-hop27fb3a fixed HLP(2,1) smooth/D12nonsquare unsupported for suppliedsource; allsixretained/strictomission101/report14b605. Additional fixededge6d2c97 uniquelyHLP(0,0)D24unsupported; finite-residue68cd8c/reporta1ee6b. Wholepublication/replay then coldcensus remedy. [pcc:unverified] |
| [Fixed q223 prime-field polarized two-kernel](chained-transfer-primefield-polarized-two-kernel.md) | investigating; unsigned derived fixed-degree obstruction | Another F223-rational polarized(2,2,2) Jacobian target from fixedJ | c88589/907dfc/c2270b; fullb9cd55/CI48edee and gluing06b112/aefb67 done. Actual alternative maps7c9bf4; kernel29830a/2e21d5 and same-product collapse; kernel fullf4c0a7/CI6add5b done; actual degree13 different productde87bd/b9a91f; actual3 Aprime targets/complete maps9561ce,both52/source recovery/written1fd6e7;675input clean full/CI,kernel type/cost next. [pcc:unverified] |
| [Actual q223 geometric two-torsion and nondual map](chained-transfer-geometric-two-torsion.md) | open | Actual geometric coordinates, Frobenius, kernel and nondual codomain | Actual old Jac2/Jac4 divisor bases remain open; four complete maps7c9bf4, full06b112/CIaefb67; actual product intersections29830a and geometric free4 types2e21d5; actual degree13 different source productde87bd; actual3 Aprime targets/both52/source recovery9561ce;full geometric kernel type/cost next. [pcc:unverified] |
| [Public-target chained-transfer destination bridge](chained-transfer-public-target-destination-bridge.md) | partial; public solutions/complete q223 maps/alternative targets/actual odd source | Complete chained Jacobian transfer with full costs and independent evidence | P1/completed/gluing/kernel fullCI settled; source13de87bd/b9a91f,50 partial bindings; actual3 Aprime Jacobian maps9561ce/both52/recovery,52 partial bindings;own675input replay/full geometric kernel/cost open. [pcc:unverified] |
| [q223 prime-field elliptic shortcut](q223-prime-field-elliptic-shortcut.md) | fixed shortcut excluded; formal integer scope only | Hasse count195..253 cannot divide11092292 | Three original Lean bindings d8f845/180a3c/7c5dfe; positive Jacobian descent retained; actual geometry formalization open |
| [Independent chained-transfer input closure](chained-transfer-independent-input-closure.md) | resolved | exactf656 CI43246121013 succeeds:25/98+five and32/23/twooutputs/32modules;fullf58004 | preserve settled sources,pins,negative attempts and whole logs;future integration requires a new protocol |

---

| [Native hashed-EC Rust floor](hashed-ecdl-rust-msrv.md) | open | Rust 1.78 qualification of the current getrandom 0.4 native graph | approved compatible graph or reviewed minimum-version update, with locked checks at the stated floor |
| [Native hashed-EC Rust floor](hashed-ecdl-rust-msrv.md) | open, narrowed | Exact-head hosted and minimum-version correctness qualification after the reviewed Rust 1.85 update | Hosted locked checks and original correctness controls at the accepted minimum; local all-target minimum compilation now passes |
=======
>>>>>>> origin/main
| [Chained-transfer frozen ledger synchronization](https://github.com/isogeny-labs/crypto/blob/research/chained-jacobian-transfer-20261110/problems/chained-transfer-admission-and-ledger-sync.md) | open | Merge1484 and its CT21 continuation after main61/frozenPhi60 diverged at row56 | Accepted reconciliation retaining both histories and passing actual prefix/hash-link/current-head CI/review;native evidence in chained-transfer-reference/evidence/seven-consumer-ledger-fork-01.json |
| [Xedni experiment checkpoint access](xedni-affine-cvp-checkpoint-access.md) | open; two exact toy panels ran under narrow waivers, [pcc:unverified] | Fresh target-bearing selector panel and other unwaived Xedni experiments | Valid checkpoint upload and passing gate, then the unchanged frozen command |
| [Xedni rank-decay execution, evidence, point-map, and power gaps](xedni-rank-decay-tool-map-and-power.md) | open, [pcc:unverified] | Two-tool certified 16--32-bit rank/useful-recovery decay decision, including `r=7..9` | Checkpoint transport, licensed Magma, trusted verifier/keyring, integrated authorizing freeze, natural cubic constructor/global map, trusted full saturated basis, and powered discovery/fresh replication resources |
| [Xedni two-torsion rank-one gap](xedni-two-torsion-rank-one-gap.md) | investigating, [pcc:unverified] | Forced dependence from the public two-selected-point lift; published prime-value rows certify only rank at most two | Public rank-at-most-one two-point member or rank-at-most-two three-point member, exact target-bearing relation and source replay, then fresh replication with full cost |
| [Prime IC Jacobian timing checkpoint access](prime-ic-jacobian-checkpoint-access.md) | open | Measured relation-collection speedup claim for the new Jacobian lane backend | Successful checkpoint gate plus a retained paired run on an isolation-qualified host |
| [Prime-field arity-three CDCL(T) implementation](prime-field-m3-cdclt-implementation.md) | open, narrowed | Freezing and running the corrected `m=3`, `s=6..14` prime-field PDP exponent screen | Development oracle and representation sizing now pass; still need the production typed IR, source-bound `F_p` theory and explanation/proof checker, matched exporters, complete accounting, power/preflight and immutable freeze |
| [Xedni successor native proof qualification](xedni-successor-native-proof-qualification.md) | investigating | Qualifying the five bounded-witness declarations and resolving the original circular-hypothesis review | Exact-source native compilation and five foundation audits, with complete retained diagnostics and all applicable CI passing |
| [Transfer audit completeness and geometric proof bridges](transfer-audit-completeness.md) | investigating | classification of all efficient transfers and cryptographic-size isogeny paths | explicit transfer universe, verified path provider, geometric Lean bridges and restored checkpoint transport |
| [D39 scalar-closure execution](hecke-d39-scalar-closure-execution.md) | resolved for this session | Checkpoint access for finite audit | Successful uploads, six-arm audit and independent controls retained |
| [Sparse Hecke closure and target descent](hecke-d39-sparse-closure-and-descent.md) | open | Scalable and fully measured IC improvement; sparse Hecke constraints now verified | Reduce12 remaining bootstrap logs, fresh-target descent, complete costs and strong-rho comparison |
| [Hashed ECDL tensor backend](https://github.com/isogeny-labs/crypto/blob/main/problems/hashed-ecdl-tensor-backend.md) | open | full conditional subexponential replication | canonical crypto record: compact encoder, exact fast contraction backend and independent validation |
| [Concrete source field and discriminant/resultant bridge](hecke432-discriminant-field-bridge.md) | open | Saved polynomial and relative-factor discriminant norms are not yet connected in Lean to the concrete degree-18 source field. | Concrete encodings and axiom-audited connecting lemmas; see acceptance criteria |
| [Concrete integral basis and field-index discriminants](hecke432-field-index-integral-basis-bridge.md) | open | The general trace-Gram determinant theorem and saved integer equalities do not identify the saved discriminants with those of the concrete degree-18 field and integral basis. | Concrete encodings and axiom-audited connecting lemmas; see acceptance criteria |
| [Concrete prime ideals and valuation-table interpretation](hecke432-relative-ideal-encoding-bridge.md) | open | The eight kernel-checked finite table declarations do not prove that their rows are valuations of the serialized elements at the specified prime ideals of K. | Concrete encodings and axiom-audited connecting lemmas; see acceptance criteria |
| [Local quartic factorization and Frobenius interpretation](hecke432-local-hensel-frobenius-bridge.md) | open | The exact local-factor census and ring identities lack the full Lean Hensel, scaled Taylor and Frobenius-discriminant bridges for the pinned L/K quartics. | Concrete encodings and axiom-audited connecting lemmas; see acceptance criteria |
| [Galois pair partitions and degree-four Kummer isomorphism](hecke432-galois-partition-kummer-bridge.md) | open | The universal cubic-resolvent identities do not yet prove the concrete V4 Galois group or identify its splitting field with the stated rank-two Kummer extension. | Concrete encodings and axiom-audited connecting lemmas; see acceptance criteria |
| [Known-label Lean corpus admission](lean-corpus-known-label-admission.md) | investigating | passing current-main Lean corpus gate and native evidence for four proposed ring identities | exact-source native build, named and module axiom audits, all current-head CI, guarded merge |

| [Known labels in a thin coordinate domain](known-label-thin-coordinate-construction.md) | Open | Efficient known-label construction plus lower complete relation cost; polynomial signed-pair index has correctness controls but no measured gain | Compare the new coordinate index, signed pair dictionary and tuned reusable BSGS with complete matched costs and replayable witnesses |
| [Ubuntu 26 static-analysis runner drift](static-analysis-ubuntu26-tool-drift.md) | investigating | exact-head code-validation gate for modular arithmetic assay PR #1109; 36 newer-tool candidate findings in unchanged C files | reproduce on unchanged base, triage each finding, then pass exact-head checks |
| [PR 1104 inherited CI failures](ghs-pr-1104-inherited-ci-failures.md) | investigating | final merge of Rust GHS research PR; reviewed main repairs integrated and local gates pass | green final-head hosted checks and a verified guarded merge |
| [Binary cubic gluing target and novelty](binary-cubic-gluing-target-and-novelty.md) | investigating | explicit quotient identification and globally novel affected-family claim; 33 spectral quartics and a CM criterion now recorded | primary-text priority comparison, polarized source-to-quartic identification and checked subgroup/log map |
| [a=0 native genus-two full-solve compute](binary-genus2-a0-full-solve-compute.md) | investigating | completed full-order native-Jacobian timings at r=2417851639230796216685689; a=1 native panel 8/8 verified, a=0 still censored | retained checkpoints, durable compute or a verified new method, and actual full-target recoveries |
| [ecbench binary genus-two full-subgroup adapter](ecbench-binary-genus2-full-subgroup-adapter.md) | open | sealed cross-representation n=83 comparison and qualified speed ratio; 24 external resumable completions do not satisfy it | explicit wide subgroup selection, registered Mumford-image adapter, common costs and independent replay |
| [Binary genus-two geometric formalization](https://github.com/aburan28/crypto/blob/ad73d4bea330eddc4e7db0c660aa91a0255ff3a1/problems/binary-genus2-cover-geometric-formalization.md) | Open | full Lean theorem for the paired native cover construction | geometric and Picard bridge proofs; canonical record is in crypto |
| [Fixed-width chooser and terminal census formal coverage](prime-j0-hex-terminal-formal-coverage.md) | Investigating | Full Lean coverage of the secp256k1 Voronoi terminal table | All-scalar chooser theorem and checked finite census |
| [Six-class GLV rho secp256k1 throughput unmeasured](sixclass-secp-throughput-unmeasured.md) | Open | A measured secp256k1 cost or success improvement from the six-class approach | Fixed-limb worker, independent trail replay and matched ladder |
| [Large-field curve-audit certificates and extension transfer](curve-audit-large-field-certificates-and-extension-transfer.md) | Open | Independent 192–252-bit orders and extension-field cover/isogeny assessment | Replayable order certificates, field arithmetic, exact maps and subgroup checks |
| [ECC2K-130 public gateway activation and device validation](ecc2k130-public-gateway-activation.md) | Open | Global contributor endpoint and live CUDA/RDS path after image publication | Approved cloud resources and a pinned end-to-end device receipt |
| [KernelAgent bridge to the ECC2K-130 CUDA walk](ecc2k130-kernelagent-cuda-bridge.md) | Investigating | Direct KernelAgent optimization of the production compatible CUDA walk | Verified same-workload input, provider, and accessible GPU profiling |
| [ECC2K-130 Frobenius GPU critical path](ecc2k130-frobenius-gpu-critical-path.md) | Investigating | A confirmed production-compatible useful-update speedup after source-correlated profiling and additional bounded screens | Proved and checked grouped-inverse synchronization change, then matched correctness and timing confirmation |
| [ECC2K-130 index-calculus relation yield](ecc2k130-index-calculus-relation-yield.md) | open | Full-size relation collection, rank, target descent, and scalar recovery for the exact public challenge | A frozen wider factor base with measured nonzero ordinary-target yield, affordable resumable decomposition, enough verified independent relations, and scalar replay |
| [Cryptanalysis Git remote rejects PR branch push](cryptanalysis-git-remote-rejects-push.md) | resolved for transport | publishing and reviewing the committed Lean evidence audit | Git read/write restored and branch pushed; hosted PR gate remains separate |
| [PDP oracle PS-5: no GPU and no allocation, device gate and 50x claim unevaluated](pdp-ps5-gpu-device-run-blocked.md) | open | the device replay of the PS-0 corpus, pairs per second, A/A and ABAB against PS-3, the 50x/20x thresholds and the expected ratio; CPU emulation parity and counted operations are done | an owner-approved allocation and cap, a device `gpu` block, the corpus replayed on the device with equal digests, then an A/A and ABAB timing |

## Add or update a problem

1. Check this index and the affected work for an existing record. Reuse it when
   the obstruction is the same; link the canonical record across repositories
   rather than duplicating its evidence.
2. Copy [TEMPLATE.md](TEMPLATE.md) to a stable, descriptive filename such as
   `subgroup-preserving-transfer-not-established.md`. Name the mechanism or
   missing obligation, not a vague "hard problem". The filename above is an
   illustration, not a recorded finding.
3. State the exact blocked task or claim and its parameters, assumptions, and
   acceptance criteria. Separate evidence from conjecture and cite durable
   artifacts, proofs, reproductions, or source records.
4. Specify the evidence or capability needed to move past the obstruction and
   one concrete next experiment or proof obligation that can distinguish
   explanations. Link an existing execution protocol where applicable; this
   record does not replace it or impose a new campaign spending cap.
5. Add the index row and link the problem from the affected note, plan, audit
   finding, or PR. Update these pointers and the record together as work lands.

Use this directory for consequential or recurring blockers. Routine defects
and TODOs can stay in their existing trackers. Record a blocker even when its
cause is unknown; explicit unknowns are useful, invented explanations are not.

## Status and evidence

- `open`: the obstruction remains and its next action is recorded.
- `investigating`: work on that action is underway; link the task or run.
- `resolved`: linked evidence meets the stated exit criteria for this specific
  obstruction. State any remaining limitations.
- `superseded`: a linked successor now tracks this obstruction; this is not a
  claim that it was solved. [pcc:unverified]

These statuses describe the problem record, not the scientific status of a
hypothesis or the completion of a campaign. Stopping work does not resolve
a problem or authorize abandoning the user's requirement.

Keep observations, calculations, hypotheses, resource/access/assistance gaps,
and proved limits distinct. Bound a negative result by its exact inputs and
search limits. A resource ceiling, missing implementation, or failed search
does not establish a mathematical obstruction or a security theorem. [pcc:unverified]

Preserve historical evidence and append dated updates explaining corrections.
A resolution cites its evidence and the criteria met; a supersession cites its
successor and the reason for replacing the record. Follow the repository's
existing review, archival, and claim-promotion rules.


- [Lean CI evidence source admission](lean-ci-evidence-source-admission.md): resolved: complete report discovery restored; actual pinned native job checked77 added modules and all three original engineering audits.



| [Complete LP presentation projection](chained-transfer-full-large-prime-presentation.md) | investigating | Captured all_available rank is not complete raw-graph projection | Frozen sixty-call A/P/C/U certificates, full lifts and independent replay; compare captured/cap/full-graph dimensions without oracle feedback. [pcc:unverified] |
| [Diagnostic checkpoint sparse status](chained-transfer-diagnostic-checkpoint-sparse-status.md) | investigating | Original checkpoint/readbacks0 then finalstatus1; native step skipped | Version02 exact original fetch-depth0 setup, actualstatus0 and complete whole diagnostic run; failuresce239f retained. [pcc:unverified] |
| [Whole comparator memory envelope and schema updates](chained-transfer-whole-comparator-memory-bound-updates.md) | resolved for fixed historical comparator03 | Original allocation134, then false rank-count rejection1; both preserved | All26 phases, whole positive and elapsed-only0, eight negatives1/no accepted output, original constrained-coordinate audit101; unchanged2GiB cap. Fresh diagnostic CI remains open. [pcc:unverified] |
| [Original FB30 character extension](chained-transfer-original-FB30-character-extension-02.md) | investigating | Collected FB30 constraints admit a finite noncharacter functional | Prospective unassisted actual-relation completion, full-population checks and separately admitted matched costs. [pcc:unverified] |
| [Cold preflight build envelope update](chained-transfer-cold-preflight-build-budget-update-20261114.md) | partial | Original full cold120 compile remains unmet | Explicit900setup/full39phase replay e6f380 completes locally; preserve earlier124, audit whole CI artifact; no cold120 waiver. [pcc:unverified] |
| [Census supervisor lifetime](chained-transfer-census-process-lifetime.md) | resolved for detached04 | Old03 remains interrupted/unknown | Detached04 records actualcold124/reuse0/sourceguards0; original fullcensus requirement remains open. [pcc:unverified] |
| [Incomplete cold arithmetic census](chained-transfer-incomplete-cold-arithmetic-census.md) | open | Complete120cold900 requirement unmet after actual04cold124/18success receipts; bothreuse0 | Whole partial-data parity/control audit then preserve all negatives; any new optimization must meet unchanged full criterion. [pcc:unverified] |
| [Actual new-target IC compatibility and complete cost coverage](chained-transfer-new-jacobian-ic-cost-coverage.md) | partial; finite native compatibility supplied,cost/formal gaps open | Complete cold+online FpR/model/map/admission/verification coverage and global bridges | 8a77f3 all20pairs/fouractualP0s/1004raw92triples/3304guards;57existingconditionalbindings;genuinewholedataf5a805/4fda8d;next755full/16CI then operationcoverage. [pcc:unverified] |
| [Transported52 kernels and complete odd-degree coordinates](chained-transfer-odd-product-kernel-and-odd-factor.md) | open; bounded panel obstruction/coordinate gap | Free52 for three actual targets and complete odddegree13^3 beta coordinates | Native147b66/d3,2,1/nonefree; matched beta coordinates open. Nondual second-hop27fb3a fixed HLP(2,1) smooth/D12nonsquare unsupported for suppliedsource; allsixretained/strictomission101/report14b605. Additional fixededge6d2c97 uniquelyHLP(0,0)D24unsupported; finite-residue68cd8c/reporta1ee6b. Wholepublication/replay then coldcensus remedy. [pcc:unverified] |
| [Fixed q223 prime-field polarized two-kernel](chained-transfer-primefield-polarized-two-kernel.md) | investigating; unsigned derived fixed-degree obstruction | Another F223-rational polarized(2,2,2) Jacobian target from fixedJ | c88589/907dfc/c2270b; fullb9cd55/CI48edee and gluing06b112/aefb67 done. Actual alternative maps7c9bf4; kernel29830a/2e21d5 and same-product collapse; kernel fullf4c0a7/CI6add5b done; actual degree13 different productde87bd/b9a91f; actual3 Aprime targets/complete maps9561ce,both52/source recovery/written1fd6e7;675input clean full/CI,kernel type/cost next. [pcc:unverified] |
| [Actual q223 geometric two-torsion and nondual map](chained-transfer-geometric-two-torsion.md) | open | Actual geometric coordinates, Frobenius, kernel and nondual codomain | Actual old Jac2/Jac4 divisor bases remain open; four complete maps7c9bf4, full06b112/CIaefb67; actual product intersections29830a and geometric free4 types2e21d5; actual degree13 different source productde87bd; actual3 Aprime targets/both52/source recovery9561ce;full geometric kernel type/cost next. [pcc:unverified] |
| [Public-target chained-transfer destination bridge](chained-transfer-public-target-destination-bridge.md) | partial; public solutions/complete q223 maps/alternative targets/actual odd source | Complete chained Jacobian transfer with full costs and independent evidence | P1/completed/gluing/kernel fullCI settled; source13de87bd/b9a91f,50 partial bindings; actual3 Aprime Jacobian maps9561ce/both52/recovery,52 partial bindings;own675input replay/full geometric kernel/cost open. [pcc:unverified] |
| [q223 prime-field elliptic shortcut](q223-prime-field-elliptic-shortcut.md) | fixed shortcut excluded; formal integer scope only | Hasse count195..253 cannot divide11092292 | Three original Lean bindings d8f845/180a3c/7c5dfe; positive Jacobian descent retained; actual geometry formalization open |
| [Independent chained-transfer input closure](chained-transfer-independent-input-closure.md) | resolved | exactf656 CI43246121013 succeeds:25/98+five and32/23/twooutputs/32modules;fullf58004 | preserve settled sources,pins,negative attempts and whole logs;future integration requires a new protocol |














| [IC computation window omits teardown](ic-probe-teardown-window.md) | investigating | complete-cold and primary-online interpretation of earlier internal clocks | explicit ownership-boundary clocks and fresh frozen comparisons |
| [IC matrix candidate filenames](ic-candidate-matrix-filename-alias.md) | investigating; local repair passes | historical LA stage/name mismatch | source merge then paired strict-validator mirror |
| [IC SIMD host capability](ic-simd-host-capability.md) | resolved for recorded CPU backends | vector performance admission across separate allocations | native dual-backend controls and same-allocation diagnostics in compatible panel |
| [IC probe lookup pricing](ic-probe-lookup-pricing.md) | observed; future repair | complete interpretation of archived partial model costs | positive shared calibration and a fresh panel; old raw records retained |
| [Full IC pipeline build envelope](ic-pipeline-build-envelope.md) | resolved for preparation | original330-second build cap prevented algorithm execution | separate pinned binaries and complete frozen matrix retained; timing qualification remains open |
| [Parallel PCC appends for native IC](pcc-parallel-append-ic-native.md) | open | PR1621 integration after main/branch append different suffixes at167 | accepted custody-preserving reconciliation and actual current-main prefix/hash-link checks |
| [Native IC controlled timing qualification](native-ic-timing-qualification.md) | investigating | linear-group and binary-curve native timing promotion; retained noisy controls and unsigned standing | separately admitted tier/placement receipt, passing frozen controls, and signed evidence |

---

| [Native hashed-EC Rust floor](hashed-ecdl-rust-msrv.md) | open | Rust 1.78 qualification of the current getrandom 0.4 native graph | approved compatible graph or reviewed minimum-version update, with locked checks at the stated floor |












































































| [Prime IC Jacobian timing checkpoint access](prime-ic-jacobian-checkpoint-access.md) | open | Jacobian relation timing and CM-transfer complete cold-cost follow-up | Successful checkpoint gate plus a retained paired run on an isolation-qualified host |


























































| [Production binary-subtraction speed frontier](binary-subtract-speed-frontier.md) | open | admitted matched native/external speed-frontier result after production integration | existing EKS/budget/pool/checkpoint access, frozen binary/image, L2/A-A/replay, external timing and independent verification |




















































































































































































| [Collector regression after indexed preparation](ic-collector-regression-after-indexed-preparation.md) | investigating | Causal explanation of N24/N27 collector slowdown and broad pipeline gain | Matched N24 instruction evidence, then a frozen causal counterfactual and full primary replay |
























































































































































































































































































































































| [Curve25519 representation archive qualification](curve25519-representation-evidence-qualification.md) | open [pcc:unverified] | Durable archive delivery and independent scientific standing | Restore store upload/readback; separately admitted protocol and signed scientific checks |
| [Research vault key unavailable on this host](research-vault-key-unavailable.md) | open; key asked twice in-session [pcc:unverified] | Official C1/C2 conservation verdict for coset-typed Semaev factor bases (PR #2763), atlas dispositions for #2757/#2763, vault image-instrument amendment | Owner provides the vault key on the session host (or plaintext mirrors of the frozen runner, trial plan and GF(2) closure modules); then re-score C1, charge C2, land amendment, update atlas |
| [The F₁₃ Hasse multiset grid caps at width 13](s4-hasse-grid-width-cap.md) | open; cap measured and width-14 decomposition asserted [pcc:unverified] | Any S₄ direction-panel extension past width 13 over F₁₃ (persistence of the #2793 one-row drop and evaluation directions) | An F₁₇ (or larger) panel with the restriction analysis redone, or a repeated-node grid generalization with spanning at widths 14-15 |













































































































































































































































































































































































































































































































































































































































































































