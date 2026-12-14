# Resume: cryptanalysis @ research/sembin-coset-typing-stage2-20261213

## Goal
Pursue LEAD-ICE-semaev-yield-model-coset-typing: run the in-regime coset-typed Semaev solver-degree conservation test (EXP-SEMBIN-d830d5 Stage 2, rescoped cells (30,7,3) and (36,8,4), frozen seeds 2026091805-07) as a faithful Rust re-implementation per the frozen spec, with the image-instrument refinement per DEC-20261003-67bf9d (raise the 2.5M domain cap via the Rust backend), arms untyped/additive-coset-typed/degenerate/randomized-null, measuring exact yield, image-over-cap under both readings, independent rank, and complete cost per verified independent relation; deliver one O-* label. Draft PR #2763 tracks the work. Public toy curves only; every figure [pcc:unverified].

## Lead / hypothesis
H-SEMBIN-558848 (frozen 2026-10-02): in HEUR-YT's declared regime, additive coset typing reaches ≥0.9 of the exact finite-k image cap on ≥2/3 ladder cells AND reduces complete cost per verified independent relation by ≥20% vs matched untyped Semaev at three increasing sizes with no rank loss; else the combinatorial (m!) gain is exchanged into solver degree / Macaulay growth / rank loss. Sources: research-kb source records for the lead card, H-SEMBIN-558848, H-SEMBIN-c59e50, IDEA-20260918-c05e71, IDEA-20261006-839ced, EXP-SEMBIN-d830d5 spec + Stage 0-1 analysis, EXP-SEMBIN-92724f spec (arm-D semantics), Semaev 2015 (KN/inputs). Cap identity verified in-run: 2^k·∏(2^k+j) = m!·C(2^k+m−1,m).

## Spec
- Frozen contract: experiments/EXP-SEMBIN-d830d5/specification.yaml (vault, read via research-kb); Stage 0-1 analysis (cap identity, regime screen, cost schema [setup,search,solver,extract,verify,rank,LA]).
- Instrument: suite/src/cryptanalysis/ic_framework/sembin_coset_typing.rs (+ _tests.rs), registered in ic_framework/mod.rs; driver suite/examples/sembin_coset_typing_measure.rs.
- Reconstruction deviations (declared before any run, module docs): vault runner/trial-plan/October-artifacts unreadable on this host (no vault key) -> Rust re-implementation per the frozen spec under the Rust-first rule; resolved-point image convention (domain ≈2^{m(k−1)} vs the predecessor's raw-x 2^{mk}) recorded, C1 scored under both cap readings; 64 random + 1 planted target per instance; cost phases [solver,extract,LA] = O-IMPEDIMENT (vault GF(2) closure inaccessible).

## State
- Unit controls: 10/10 pass (release, 2026-12-14 00:23) with the serial enumeration. Two implementation bugs found and fixed by the controls before any measurement: the bit-vector GCD off-by-one (Euclidean loop could not terminate) and the pentanomial scan excluding the constant term (impossible for an irreducible polynomial of degree ≥ 2).
- Performance: the affine group law inverts per addition (~30 µs at m=36 with the allocation-heavy F2m mul); the (36,8,4) transversal domain is ~2.7×10⁸ leaves — serial would be ~6.75 h per heavy instance. enumerate_domain was parallelized over the first family's points (transversal) / first chosen index (multiset) with scoped worker threads (4-48, cpuset 4-31,36-63) and exact hash-partitioned merge; ~8-16 min per heavy instance expected.
- Chained run launched 2026-12-14 01:0x under nohup+taskset (session scope; the exp build slice was throttled over memory.high by concurrent session builds): tests first (verify the parallel enumeration against the controls), then `cargo run --release --example sembin_coset_typing_measure` (primary B=1) → research/sembin_coset_typing_stage2_20261213/measurements-b-primary.json. Logs: /tmp/opencode/sembin-test2.log, /tmp/opencode/sembin-measure.log.
- Machine contention note: multiple concurrent session builds; nohup'd runs survive server restarts.

## Next steps
1. Check /tmp/opencode/sembin-test2.log (10/10 must pass) and /tmp/opencode/sembin-measure.log (measurement results; ~1.5-2.5 h).
2. Run analyze.py on the results; fill REPORT.md (verdict, measurements, controls, interpretation, limits); commit the instrument + summary + report; push.
3. Mark PR #2763 ready; enable auto-merge; track to merge.
4. Optionally run the secondary B variant (--b-random) if the session continues.
5. Owed follow-ups (blocked on the vault key, asked twice, interrupted by server restarts): fidelity cross-check against the frozen runner; vault amendment for the image instrument; atlas-row updates for this and the previous lead.

## Runs in flight
None yet. (The Stage-2 measurement will run under exp compute once started; command recorded in Next steps.)

## Stop and success conditions
Success: unit controls pass; every frozen cell × seed × arm measured or openly censored; degenerate and planted controls pass; one O-* label delivered with the declared readings; REPORT.md committed; PR #2763 merged. Stop: if the (36,8,4) domain exceeds the wall budget, record the censoring with the exact command and extrapolation rather than shrinking silently; if a control fails, stop and diagnose before reporting anything else.
