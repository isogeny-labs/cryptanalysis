# Pre-Registered Predictions (`PRIME-FIELD-M4-QQ-PROFILE-20261214`)

Frozen before any profile measurement on branch `research/prime-m4-qqprofile-20261214` `[pcc:unverified]`. This is a diagnostic study: no solver changes, so the predictions concern where the ops go.

- **P1 (gcd dominates):** The pseudo-gcd stage is at least `70%` of qq evaluation ops at `d=5` (both cells) `[pcc:unverified]`.
- **P2 (division is small):** The Horner division is at most `15%` and root extraction at most `5%` of qq ops at `d=5` `[pcc:unverified]`.
- **P3 (degree scaling):** Mean pseudo-gcd ops per extraction grow by at least `4.0x` from `d=3` to `d=5`, because the gcd inputs have degree about `2(d-1)` and Euclid costs about the square of that `[pcc:unverified]`.
- **P4 (most gcds are trivial):** Fewer than `5%` of extractions at `probe-p4099-d5` have a non-trivial gcd, since a common slope needs a vanishing resultant `[pcc:unverified]`.
- **P5 (no free filter):** I do not expect a cheap exact test for a vanishing resultant to exist below Euclid cost. This is a hypothesis to check, not a prediction I can confirm with this workload; the profile only bounds what an ideal filter could save as `P1 share x (1 - non-trivial fraction)` `[pcc:unverified]`.

## Kill criteria

- If the gcd share at `d=5` is below `50%`, report that the gcd is not the bottleneck and name the dominant stage from the profile.
- If the stage ops do not sum to within `2%` of the PR `#2890` unpruned per-target ops, report an accounting gap before drawing any conclusion.
