# Resume T-801
## Goal
Improve 37–40 after #2889.
## Lead / hypothesis
Pin the restrictive high covers jointly with eighteen low rows, then fill residual memberships.
## Spec
suite/research/multiset_completion_20261214/protocol.txt on research/multiset-completion-20261214, draft #2891.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T801.
## Next steps
From suite/research/multiset_completion_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 2593210, /home/adamburan/work/.T801. cd "$w";exp compute -- bash -c "grep -E \" (7|35|36|62|129|157|160|266)( |$)\" x4 >rare;wc -l rare;bash anchor.sh 21 22 23 24"
## Stop and success conditions
Require all 57 rows to pass dual checks, 18 at cap nine and 39 at cap ten, before export.
