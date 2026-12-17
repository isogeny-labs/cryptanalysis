# Bit-vector decomposition systems: native SMT(QF_BV) versus a Rust bit-blaster feeding CDCL (tool-blocked arm: no SMT solver on the host)

Status: plan complete, execution pending (planning draft PR; the draft is the task's first step under the owner rule of 2026-11-16).

## Question
Does an SMT decision procedure over bit-vectors (modular add/mul as native theory) or its bit-blasted CNF approximation solve point-decomposition systems faster than msolve's F4 on the #2794 cells?

## Protocol
`PROTOCOL.md` in this directory (also filed in the registry: isogeny-labs/cryptanalysis#2987).

## Standing
Public synthetic toy instances only. Every number will be an unverified assertion tagged `[pcc:unverified]`. No `PCC-*` id without a coordinate-input evaluator. No sub-rho or NIST-size claim.
