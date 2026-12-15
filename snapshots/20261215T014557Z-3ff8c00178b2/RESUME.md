# Resume T-852
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test full selections for both four-support families and the exchange at five.
## Spec
suite/research/multiset_full_interval_20261214/protocol.txt on research/multiset-full-interval-20261214, draft #2920.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T852.
## Next steps
From suite/research/multiset_full_interval_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1588810, /home/adamburan/work/.T852. w="$w/../.T854";cd "$w/preview/suite/research/multiset_one_miss_20261214";base="$PWD";cd "$w";exp compute -- python3 -B publish.py publish "cert*.json";cp publish/{charges.txt,trees.json} "$base";cd "$base/../multiset_full_interval_20261214";exp compute -- python3 -B "$w/after.py";cd "$base";cp "$w/left.csv" ledger.csv;bash check.sh "$w/../.T831/fresh/data/data/data/data/data/data/data/data" >"$w/replay.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
