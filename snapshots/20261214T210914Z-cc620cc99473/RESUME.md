# Resume T-818
## Goal
Improve 37–39 after #2901.
## Lead / hypothesis
Test paired small extensions of six large selections and signed prices.
## Spec
suite/research/multiset_six_20261214/protocol.txt on research/multiset-six-20261214, draft #2901.
## State
Parent cache at ~/work/.T797/fresh/parent from #2889. Results in /home/adamburan/work/.T818.
## Next steps
From suite/research/multiset_six_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 3595524, /home/adamburan/work/.T818. cd "$w";exp build -- g++ -O3 res.cpp -o res && exp compute -- bash -c "cat ../.T816/p/{high4-128,high512-128,x4,x512}|./res >candidates;cut -d\\  -f1 candidates|sort|uniq -c"
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
