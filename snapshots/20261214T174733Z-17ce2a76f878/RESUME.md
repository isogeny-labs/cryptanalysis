# Resume T-792
## Goal
Improve 36–40 after #2886.
## Lead / hypothesis
The cover bound from #2882 loses information on scopes including 7 and either 2 or 9.
## Spec
suite/research/multiset_deficit_20261214/protocol.txt on research/multiset-deficit-20261214, draft #2888.
## State
K3 candidate budget -20708429. Prior tmpfs removed. Regenerate from determinants in /home/adamburan/work/.T792 on wrx90.
## Next steps
From suite/research/multiset_deficit_20261214 follow protocol.txt. Run command below then inspect outputs.
## Runs in flight
Host wrx90, shell 2337673, /home/adamburan/work/.T792. set -e;exp build -- g++ -O3 base.cpp -o "$w/bases";for i in {0..7};do exp compute -- "$w/bases" "$i" 8 <"$w/nine" >"$w/base$i" 2>"$w/b$i.log" & done;wait;wc -l "$w"/base[0-7]
## Stop and success conditions
Require an integer certificate below 21 units for global improvement. Record conditional results separately.
