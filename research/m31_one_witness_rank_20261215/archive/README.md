# One-witness rank audit

The accompanying note proves a sufficient condition for rank growth, with a random-base argument and an opaque-label limitation. The local census tests the condition on fixed interval bases on the public M31 curve. It computes forward statistics only. It has no query interface, discrete logarithm input, or key recovery step. [pcc:unverified]

## Reproduce the tables on a 64-bit Linux host

Use a C++17 compiler and at least 3 GiB of free memory. Keep assertions enabled.

```sh
g++ -O3 -std=c++17 -Wall -Wextra -Werror census.cpp -o census
./census > reproduced.txt
diff -u full.txt reproduced.txt
g++ -O2 -std=c++17 -Wall -Wextra -Werror -fsanitize=undefined -fno-sanitize-recover=all check.cpp -o check
./check > controls.txt
diff -u checks.txt controls.txt
pdflatex -halt-on-error rank.tex
```

The code follows the interval convention in the [Isogeny Labs worker](https://github.com/isogeny-labs/cryptanalysis/blob/6837f39cd07f7db2e7549894b67bc3bb2fbdfd60/crates/prime-field-auxiliary-ic/src/bin/m31-fast.rs). This separate forward audit uses the first B liftable abscissae starting at zero. Each sign orientation for a representative yields the same statistics. There are no repeated columns within a row.

One representative of each pair of globally opposite rows is visited by taking the first occupied sign positive. Opposite sums have the same x and the same multiplicity. The identity fiber consists of pairs and has no isolated rows. The first pass saturates nonidentity counts at two. The second counts rows whose x occurs exactly once in the folded traversal. Counts are expanded back to both signs. The field modulus is p, and r is the prime group order, checked by trial division and the order of the nonidentity generator together with Hasse's bound.

In full.txt, gamma_lower equals max(0,2u-1) and escape_constant equals kappa when u exceeds one half, or zero otherwise. The sums over columns of isolated counts must equal m times the isolated row count. The control in check.cpp runs an unbatched, both-sign traversal at B=12 with intentionally dependent points, sharing elementary field and point arithmetic. It checks every observed nonidentity fiber against the saturated table, the identity count, and every per-column isolated count. It is a traversal check only.

The census costs order B^m visits plus initialization and scanning of p bytes. It is an experimental diagnostic outside the proposed collection budget. No asymptotic assumption for interval bases is inferred from it.
