# Amendment A4: artifact-root correction

Date: 2026-12-10, before any relation outcome rows.

At the parent's coordination correction, all and only this lane's artifacts were
moved with `git mv` from the stale search root to
`research/prime_field_relation_execution_20261210/lanes/lane9a/`. The required
research note is now
`research_notes/prime_field_relation_execution_20261210/lane9a.md`.
Historical build/run logs retain the actual old command strings; no historical
evidence was rewritten. The A3 mathematical protocol, sampler and controls are
unchanged by the move. Conductor conflict check on the two new lane scopes
returned `allow`; `coord_start_work(attach_to="T-173")` was attempted but the
service returned internal error 500, so no valid lease is claimed.
