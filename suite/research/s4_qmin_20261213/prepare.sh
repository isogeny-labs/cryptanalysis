#!/usr/bin/env bash
set -euo pipefail
../s4_nine_20261213/prepare.sh "$1"
# Let #2818 elimination use exactly the selected slots.
sed -i 's/j: usize, d: usize)/j: usize, d: usize, vars:usize)/;s/j == 11/j+1 == vars/;s/j + 1, d - i);/j + 1, d - i,vars);/;s/seed:bool/forms:\&[Form]/;s/0, d);/0, d,forms.len()+3);/;s/cost,seed/cost,forms/;s/assert_eq!(cols,91);/assert_eq!(cols,(forms.len()+4)*(forms.len()+5)\/2);/;s/quot:cols-9/quot:cols-forms.len()/' "$1/build/elimination.inc"
