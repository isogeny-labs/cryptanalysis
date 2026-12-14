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
Host wrx90, shell 2758704, /home/adamburan/work/.T801. exp build -- g++ -std=c++17 -O3 ../multiset_scaled_20261214/degree9.cpp -o "$w/degree9" && exp compute -- python3 -B "$w/audit.py" "$w"
## Stop and success conditions
Require all 57 rows to pass dual checks, 18 at cap nine and 39 at cap ten, before export.
