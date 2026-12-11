# Evidence-output amendment, 2026-12-11

The first completed run and its byte-identical replay are preserved as
`raw_initial.jsonl` and `raw_initial_replay.jsonl`. They established
`controls_valid=true` and found the unselected special collision at batches 0
and 15, but the JSON row did not print that collision's residual coordinates
or `(alpha,beta)` representations.

The only subsequent change is to include `alpha_i`, `beta_i`, `alpha_j`,
`beta_j`, and the residual coordinates in the special-collision JSON object.
This permits an outside reader to check the different-beta equation directly.
No curve, seed, residual stream, locator, filter, acceptance gate, or measured
operation changed. The amended full run and replay use distinct files; the
initial evidence is not overwritten.
