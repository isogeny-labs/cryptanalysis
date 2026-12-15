# AMENDMENT-20261214 — prime admissibility

Study `PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214`. Amends `PROTOCOL.md` §3 ("Primes").
Written and committed **before any instrument reading existed**, which is the only window
`PROTOCOL.md` permits for an amendment. Nothing below depends on an outcome: the new rule is
a predicate on the prime `p` alone.

## What the first freeze showed (structural, not an outcome)

`weakclass freeze-curves` on the originally drawn primes produced **3175** of the intended
3600 curves, with the shortfall entirely in two classes:

```
class order            available at ...                    shortfall
K1   N = p - 1         13 of 24 primes                     11 primes empty
S    N = p + 1         13 of 24 primes                     11 primes empty
A    N = p (prime)     24 of 24
B, O, O2               24 of 24
```

Per bit size the realized counts were `K1` 125 / 150 / 125 and `S` 175 / 125 / **75** at
16 / 17 / 18 bits, against a target of 200.

The cause is structural and was foreseeable: **every** curve of class `K1` at a given prime
has the same group order `N = p - 1`, and every curve of class `S` has `N = p + 1`. The
protocol's subgroup floor `r >= 2^ceil(b/2)` (`r` the largest prime factor of `N`) therefore
either admits the whole class at that prime or none of it. Where `p - 1` or `p + 1` is smooth,
the class is empty by arithmetic, not by sampling. The superseded freeze is kept as frozen
evidence:

- `superseded/PRIMES-20261214T1637Z-pre-amendment.json` (sha256 prefix `d8b5f2077313af88`)
- `superseded/INSTANCES-20261214T1646Z-pre-amendment.json` (sha256 prefix `235c8011fe012881`),
  `panel_digest_sha256 = 1dd3a566c09133e4956d6286e3186fde9cadef61c8337c8a191ab5a4075019b3`

`S` at 18 bits with 75 curves falls below the 100-curve floor that `PROTOCOL.md` §10 itself
calls **inconclusive**, so leaving the panel as drawn would have retired the study's main
weak-class cell with no verdict.

## The amendment

The prime draw gains an admissibility predicate, applied at draw time:

> A candidate prime `p` at bit size `b` is **admissible** iff
> `lpf(p - 1) >= 2^ceil(b/2)` **and** `lpf(p + 1) >= 2^ceil(b/2)`,
> where `lpf` is the largest prime factor.
> The draw continues to the next frozen label until 8 admissible primes are found per bit size.

Unchanged: the `curve` stream, its label scheme `prime|b=<b>|j=<j>`, the `nextprime` rule, the
band `[2^(b-1), 2^b)`, 8 primes per bit size, 25 curves per class per prime, the classes, the
instruments, the statistics, the positive control, the cost boundary and every claim limit.
The only change is that inadmissible labels are skipped instead of accepted.

## Why this is the right repair, and what it costs

- It restores the **balanced** design: the same eight primes carry all six classes at each bit
  size, 25 curves each, 200 per class per bit size. The alternatives considered were worse:
  raising the per-prime quota at usable primes would have concentrated `S` on three primes at
  18 bits and confounded class with prime, and drawing class-specific primes would have broken
  the pairing that makes the `O` reference a matched control.
- The supersingular cell becomes a **real** DLP instance. With `N = p + 1` smooth, class `S`
  would be a Pohlig–Hellman walkover and a detector "finding" it would be finding smoothness,
  not supersingularity.
- The cost, recorded as a claim limit in `REPORT.md`: the panel is now **conditioned on `p - 1`
  and `p + 1` both having a large prime factor**. That is a property of `p`, identical across
  all six classes, so it cannot create or destroy a class contrast; but the conclusion is
  stated for such primes and is not extended to primes with smooth `p +- 1`.
- No outcome was observed before this was written. The instrument counters were at zero: the
  only commands run were `selftest`, `freeze-primes` and `freeze-curves`, none of which
  evaluates I1, I2 or I3.

## Implementation

`native/weakclass/src/panel.rs`: `prime_is_admissible(bits, p)` and `subgroup_floor(bits)`,
called from `freeze_primes`. The unit test
`panel::tests::primes_are_in_band_distinct_and_reproducible` asserts the predicate on every
frozen prime.
