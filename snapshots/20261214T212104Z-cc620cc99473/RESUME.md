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
Host wrx90, shell 3647839, /home/adamburan/work/.T818. exp build -- g++ -O3 -march=native -I../multiset_packing_20261214 "$w/directcheap.cpp" -o "$w/directcheap";cd "$w";for i in 7679 8187 8127 8183 8191 8175 4095;do exp compute -- ./directcheap $i <../.T816/p/ten >dir$i.log & done;wait
## Stop and success conditions
Require integer replay over all scopes before publishing exclusions.
