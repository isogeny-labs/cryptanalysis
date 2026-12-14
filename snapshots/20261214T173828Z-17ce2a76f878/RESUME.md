# Resume T-792
## Goal
Improve 36–40 after #2886.
## Lead / hypothesis
The cover bound from #2882 loses information on scopes including 7 and either 2 or 9.
## Spec
suite/research/multiset_deficit_20261214/protocol.txt on research/multiset-deficit-20261214, draft #2888. Parent #2881 replay cached at /tmp/T783/extra.
## State
Merged #2886. Outputs in /tmp/T792 on wrx90.
## Next steps
From suite/research/multiset_deficit_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 2224685, /tmp/T792. set -e;w=/tmp/T792;exp build -- g++ -O3 -march=native pairs.cpp -o $w/pairs;for i in 0 1 2 3;do exp compute -- $w/pairs $i 4 </tmp/T783/extra/nine >$w/pair$i 2>$w/p$i.log & done;wait;wc -l $w/pair?
## Stop and success conditions
Require an integer certificate below 21 units for global improvement. Record conditional results separately.
