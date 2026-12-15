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
Host wrx90, shell 1537228, /home/adamburan/work/.T852. cd "$w";mkdir -p extras;cp ../.T845/cert{0,1},15,16,17,19:13:7.json ../.T845/cert9,14,17,19:15:6.json ../.T845/cert8,9,14,17:15:11.json ../.T845/cert14,16,17,19:15:{6,10}.json extras/;sed "s@w/\"plain\"@w/\"extras\"@" plain.py >extras.py;for i in extras/*.json;do f=$(basename "$i" .json);exp compute -- python3 -Bu extras.py "$f" "$f.json" >"$f.log" 2>&1 || echo "failed $f";done
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
