# Resume T-854
## Goal
Improve 37–39 after #2920.
## Lead / hypothesis
Check both allocations of the last miss and test subsequent endpoints.
## Spec
suite/research/multiset_one_miss_20261214/protocol.txt on research/multiset-one-miss-20261214, draft #2923.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T854.
## Next steps
From suite/research/multiset_one_miss_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 1691940, /home/adamburan/work/.T854. cd "$w";exp compute -- python3 -B pub40.py publish40 "cert*.json";cd preview/suite/research/multiset_endpoint_sites_20261214;cp "$w"/publish40/{charges.txt,trees.json} .;cp "$w/reduced.csv" ledger.csv;exp compute -- python3 -B "$w/test40.py";exp compute -- python3 -B test_endpoint_sites.py "$w/../.T831/fresh/data/data/data/data/data/data/data/data" >"$w/test40.log" 2>&1
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
