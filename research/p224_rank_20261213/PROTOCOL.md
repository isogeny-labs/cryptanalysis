# Independent P-224 rank screen

[pcc:unverified] PR #2770 on fb22140fa. Prior contact outcome known.
Freeze before sampling. SHA-256 identities follow.

    99c9891a5b9a605794eef2a88fea7ff5da7dc5389d3a8c78bef2d6dd338af1f8  research/p224_rank_20261213/tape.bin
    745571776b24081a13fcb3fb3a9e80968d6dee79afc63d160b646480d052eb5c  research/p224_rank_20261213/seeds.json

First valid ticket per stream. Group consecutive streams into three
ordered triples. Abort on exhaustion, repeated streams, collinearity
within a triple or arithmetic failure. No replacement. Relative to P2
check m, 3m, 3m+1 on every sum and record triviality. Test the original
contact difference at m and m/q for the prime q from #2768.
Accept only if all three sums are nontrivial, killed by 3m and survive
3m+1. Under rational q-rank below three use per-triple bound
6·27^6·(m/9)^3/(q·(p+1−6·2^112−8)^3), cubed for the panel.
Independent uniform tape model only. No timing or security claims.
