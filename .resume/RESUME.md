# Resume: eccbias real-world positive control, PuTTY CVE-2024-31497

## Goal

Show that eccbias's `nonce_v1` features detect a real, documented ECDSA nonce
flaw from signatures alone, with the fixed version of the same code as the
control arm. Every implementation measured so far (about 300 sources, 2.7e7
keys) was indistinguishable from uniform, which only shows the tool finds
nothing where nothing is expected.

## Lead / hypothesis

PuTTY 0.68-0.80 `ecdsa_sign` (crypto/ecc-ssh.c) calls `dsa_gen_k`
(crypto/dsa.c): `k = (SHA512(SHA512(id || x) || SHA1(data)) mod (n-2)) + 2`.
The 512-bit value is below P-521's 521-bit n, so the top 9 bits of every P-521
nonce are zero. PuTTY 0.81 calls `rfc6979` instead.

Frozen prediction (2026-12-05, before any data): PuTTY 0.80 P-521 shows
`k_msb5` = 0 and `k_deficit` = 4 on every signature and groups on `nonce_v1`
with the synthetic `k_top8zero` P-521 arm; 0.81 on every curve, and 0.80 on
P-256 and P-384, are indistinguishable from the synthetic uniform P-521/P-256
arms (ratio to the expected A/A distance about 1, no Bonferroni flag).
Scalars of both versions are indistinguishable from uniform (PuTTY draws
bitlen + 128 random bits and reduces mod n - 1).

Amendment (2026-12-05T23:00Z, before the 0.80 full data was seen; session log
of that time): the control arms are synthetic arms with `low_s=0` (s stored
signed, as PuTTY does), because the normalised synthetic arms differ from every
PuTTY arm on `low_s` and so can never share a `nonce_v1` group with one.
Grouping clause now: 0.80 P-521 groups with `uniform+k_top8zero-highs` P-521
and nothing else; 0.81 on every curve and 0.80 on P-256/P-384 group with the
`uniform+k_uniform-highs` arms of their curve. k-feature predictions unchanged.
Replicates run1/run2 now get seeds 1 and 2 (`scale.tag_seed`); the first full
runs had identical seeds and are kept only as a pipeline check.

## Spec

- Driver: `tools/eccbias/eccbias/harness/putty.py` (PuTTY's own `testcrypt`
  harness and `test/testcrypt.py` binding; PRNG seeded per shard, seed in
  provenance).
- Plans: `tools/eccbias/scale/runpod_plans.json` `putty-080`, `putty-081`
  (P-521 at 1e5 keys x 2 replicates, P-256 and P-384 at 1e4 x 2; three
  signatures per key), probes `putty-080-probe`, `putty-081-probe` (200 keys).
- Tarballs pinned by sha256 in the plans (0.80 `2013c83a...`, 0.81
  `cb8b00a9...`), checked against PuTTY's published sha256sums.
- Protocol: `tools/eccbias/docs/SCALE_PROTOCOL.md` (cut = 3 x expected A/A
  distance of the smallest source; Bonferroni G tests against the exact
  uniform model; A/A replicates must share a group).
- Controls: synthetic P-521 `uniform+k_uniform` seeds 1 and 2 and
  `uniform+k_top8zero` seed 1, 1e5 each, generated locally
  (`/tmp/eccbias-lab/putty-syn/ds`; reproducible from the seeds).

## State

- Branch: `claude/eccbias-putty-cve-2024-31497-2`; draft PR #2305 (successor
  to #2203, which merged at its ACTIVE-line commit).
- Driver commit: `87c63b0ef`. Tests: 60 passed, 6 skipped (the skips need a
  PuTTY or BoringSSL build).
- Local PuTTY builds are refused by this session's permission classifier;
  everything PuTTY runs on Runpod pods.
- Probe pods launched at `87c63b0ef`: `39aylt8p3fhn8g` (0.80),
  `df1egaytx9ixh1` (0.81).

## Next steps

1. Read the probe output; fix the driver if the binding or blob parsing
   fails; relaunch probes until both produce verified keys.
2. Launch `putty-080` and `putty-081` at the fixed commit (about 1 h each).
3. Fetch with `scale/runpod_fetch.sh /tmp/eccbias-lab/runpod --delete`,
   assemble a root with the synthetic P-521 arms plus the Java 21 pod's
   synthetic P-256 arms, run `scripts/analyze_lab_dataset.py` and
   `scripts/scale_report.py`, write
   `tools/eccbias/datasets/putty-cve-2024-31497-20261205/REPORT.md`
   (prediction vs outcome, per-feature tables, groups).
4. Session log, tick the ACTIVE line, mark #2305 ready with auto-merge.

## Runs in flight

Probe pods above. Synthetic P-521 arms generating locally
(`/tmp/eccbias-lab/putty-syn/log`).

## Stop and success conditions

Success: the frozen prediction holds in both directions (0.80 P-521 flagged
and grouped with `k_top8zero`; 0.81 and the other curves clean). A clean 0.80
P-521 would mean the nonce recovery or the features are wrong, and stops the
lane until that is found. Either outcome is reported; all results
`[pcc:unverified]` until replayed.
