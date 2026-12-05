# PCC ledger re-chain, 2026-12-05

`pcc/ledger.jsonl` is append-only and hash-chained, and `AGENTS.md` says never
to edit or rewrite it. This document records the one rewrite that was made,
why, what it changed, and who authorized it. The owner authorized the repair
on 2026-12-05 in the session named in the pull request. Everything below is
`[pcc:unverified]` in the lab's sense: it is a record, not a claim.

## What was broken

`python3 tools/pcc/pcc.py ledger verify` on `main` reported:

```
ledger[3583]: seq is 3535 (an entry was removed, inserted or reordered)
ledger: 3658 entries, BROKEN
```

Entries 0 to 3582 formed a valid chain. Lines 3584 to 3658 (75 entries) were
five separate chains that all restarted at `seq` 3535 with `prev` equal to
entry 3534's hash:

| lines | entries | first claim id |
|---|---|---|
| 3584–3590 | 7 | PCC-20261124-1ae1d5 |
| 3591–3592 | 2 | PCC-20261124-e49c2a |
| 3593 | 1 | PCC-20261124-80ad70 |
| 3594–3644 | 51 | PCC-20261123-37b587 |
| 3645–3658 | 14 | PCC-20261123-d60e2c |

All 75 are `claim` entries, unsigned, dated 2026-11-23 to 2026-11-25. None of
their claim ids appears in entries 0 to 3582, and every one has its claim file
under `pcc/claims/`. They are distinct claims, not duplicates. Each chain's
internal links held.

## How it happened

`main` was valid with 3583 entries until 2026-11-25 22:05 UTC. Five pull
requests merged within four minutes, in this order: #1964 (7 entries), #1965
(2), #1966 (1), #1960 (51), #1961 (14). Each branch had appended its own claims
to a ledger that forked `main` at entry 3534. When `main` was merged into each
branch, both sides had appended to the end of the file, and the conflict was
resolved by keeping both sides. On #1964 the two parents of the
"Merge remote-tracking branch 'origin/main' into pr-1964" commit held valid
ledgers of 3542 and 3583 entries, and the merge result held 3590 lines.

CI never checked the ledger on any of them. On all five pull requests, and
later on #2003, the `pcc-gate` job failed at its third step, "Pull
storage-backed PCC claim inputs", with `InvalidAccessKeyId` from S3, and the
ledger step was skipped. The invalid AWS key had already disabled the whole
PCC gate. The runs were red for that reason and were merged anyway; `main` has
no required status checks and no required reviews.

## What changed

The 75 fork entries were re-chained onto entry 3582, in their file order, as
`seq` 3583 to 3657. For each entry only `seq`, `prev` and `hash` changed; the
`body` (claim id, claim SHA-256, path), `type`, `at` and `schema` are untouched,
and no entry carries a signature. Entries 0 to 3582 are byte-identical to
`main`. The diff is 75 lines removed and 75 added.

The script, run with `python3 -I rechain.py tools/pcc <before> <after>`:

```python
import json, sys, copy
sys.path.insert(0, sys.argv[1])          # tools/pcc
import pcc
src, dst = sys.argv[2], sys.argv[3]
L = [json.loads(l) for l in open(src)]
errs=[]; pcc.check_chain(L, errs)
assert errs and "ledger[3583]" in errs[0], errs
good = L[:3583]; forks = L[3583:]
out = list(good); prev = good[-1]["hash"]
for e in forks:
    n = copy.deepcopy(e)
    n["seq"] = len(out); n["prev"] = prev
    n.pop("hash", None); n["hash"] = pcc.entry_hash(n)
    assert {k for k in e if e[k] != n[k]} <= {"seq", "prev", "hash"}
    out.append(n); prev = n["hash"]
errs=[]; pcc.check_chain(out, errs); assert not errs, errs
with open(dst, "w") as f:
    for e in out:
        f.write(json.dumps(e, sort_keys=True, separators=(",", ":"),
                           ensure_ascii=False) + "\n")
```

## Checks on the repaired ledger

| check | result |
|---|---|
| `pcc ledger verify` | `ledger: 3658 entries, chain ok` |
| `pcc ledger verify --base origin/main` | `ledger[3583]: differs from the base branch (history rewritten)`. Expected: this is the rewrite. A `pcc-gate` run that reached this step would fail it once; on this pull request the job stops earlier, at the S3 pull. |
| `pcc canary` | `canary: 70/70 classes behave as required` |
| `tools/pcc/test_pcc.py` | `OK` |
| `pcc standing PCC-20261124-1ae1d5` | `unverified`, as before the repair |
| `pcc verify-all` | exit 1: 121 fail, 1643 not covered, 1 pass. Identical, status line for status line, to the same command run with `main`'s ledger in the same tree. |

The `verify-all` exit 1 predates this repair and is not caused by it. The 121
failing claims are dated 2026-11-13 to 2026-11-25 and fail on missing or
unsigned proofs (54 unsigned attestations, 14 Lean projects with no kernel
build, 12 measurements without a replay or recompute proof, and so on). Until
they are fixed or withdrawn, `pcc-gate` stays red on `main` even with a valid
chain.

## What should follow

- Replace the invalid AWS key. It fails the first step of `pcc-gate`, so the
  canary, the ledger check, claim verification and prose lint have not run in
  CI since at least 2026-11-25, and it keeps `gate` and `records` red on every
  pull request.
- Branch protection on `main` that requires `pcc-gate`, so a red PCC gate
  cannot be merged again.
- A `pcc ledger rebase` subcommand that re-chains a branch's own new entries
  onto `main`'s tip before merge, with a sabotage canary for it. Concurrent
  pull requests that both append claims will otherwise produce this fork again.
- Triage the 121 failing claims.
