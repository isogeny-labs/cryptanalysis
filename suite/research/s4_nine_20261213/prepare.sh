#!/usr/bin/env bash
set -euo pipefail
../s4_double_20261213/prepare.sh "$1"
# Share the exact tagged quotient elimination. Stop after quadratic columns.
sed -n '/^    fn layer10/,/^        assert_eq!(standard.len(), n);/p' ../s4_nested_20261213/main.rs |
  sed 's/layer10/layer12/g;s/term10/term12/g;s/j == 9/j == 11/;s/0\.\.10/0..12/g;s/\[0; 10\]/[0; 12]/;s/m: \&Matrix)/m: \&Matrix,seed:bool)/;s/for d in 0\.\.=n/for d in 0..=2/;s/apply(g, \&cache\[\&parent\], j, \&mut cost)/apply(g, \&cache[\&parent], j, \&mut cost,seed)/' >"$1/build/elimination.inc"
cat >>"$1/build/elimination.inc" <<'RS'
        if profile.last()!=Some(&0){profile.push(0);}
        assert_eq!(cols,91);
        Output{profile,basis,cost,cols,quot:cols-9}
    }
RS
