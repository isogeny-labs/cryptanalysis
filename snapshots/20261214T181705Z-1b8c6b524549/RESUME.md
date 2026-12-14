# Resume T-797
## Goal
Improve 37–40 after #2888.
## Lead / hypothesis
The cover bound from #2888 permits generic covers which may fail the interpolation test.
## Spec
suite/research/multiset_twenty_20261214/protocol.txt on research/multiset-twenty-20261214, draft #2889.
## State
Parent cache at ~/work/.T792 from #2888. Results in /home/adamburan/work/.T797.
## Next steps
From suite/research/multiset_twenty_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 2478321, /home/adamburan/work/.T797. exp build -- g++ -O3 types.cpp -o "$w/types";exp compute -- "$w/types" <~/work/.T792/ten >"$w/types.log"
## Stop and success conditions
Require an integer certificate below 20 units for global improvement. Record conditional results separately.
