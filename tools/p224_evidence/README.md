# P-224 evidence index

[pcc:unverified] [Draft audit #2979](https://github.com/isogeny-labs/cryptanalysis/pull/2979)
records four GitHub head IDs observed on 2026-12-17. The first four
records in [inventory.tsv](inventory.tsv) bind PR numbers to commits.
Each following row names the PRs sharing an exact path, mode, Git blob
and SHA-256. Paths are relative to the cryptanalysis repository.

The workspace checkout at `6fa797b174d753940d88b2935ad1f11b361f182b`
pins repos/cryptanalysis at `03a609d27e93d8719fbd05403011dbfae1255ff4`
and repos/crypto at `c49c493414351cae1ab14d854d98ec3235603add`.
Check with `git ls-tree 6fa797b174d753940d88b2935ad1f11b361f182b repos/cryptanalysis repos/crypto`
in the workspace repository. The four PR heads are separate research
snapshots. The workspace pins do not establish their integration.

## Read the evidence in order

All four entries are producer reports. None of the indexed checks
supplies an independent signed verdict. References below use the version
of each file at the corresponding head, even where a later PR reused the path.

| PR | Recorded claim and evidence | Limit |
| --- | --- | --- |
| [2784](https://github.com/isogeny-labs/cryptanalysis/pull/2784) | [Jets report](https://github.com/isogeny-labs/cryptanalysis/blob/d5de22230d14588dc707794180a1a4e50c306e05/research/p224_jets_20261213/REPORT.md) reports a negative elliptic factor trace for the stored quartic. See the last line of the adjacent expected.txt, p224_contact_20261213/expected.txt and p224_quotient_20261213/triples.txt. | The stored equation and the prediction for the quotient are different subjects. |
| [2927](https://github.com/isogeny-labs/cryptanalysis/pull/2927) | [Sign report](https://github.com/isogeny-labs/cryptanalysis/blob/9a2538b30f5f4aa13beccc2b2d97e970620734de/research/p224_sign_audit/REPORT.md) reports opposite odd coefficients before final plane descent. See expected.txt and the earlier trace.txt beside it. | Trace data alone cannot identify a polarized variety. |
| [2929](https://github.com/isogeny-labs/cryptanalysis/pull/2929) | [Gradient report](https://github.com/isogeny-labs/cryptanalysis/blob/61d8543018cf4a46bccd717962c5988b108d8343/research/p224_gradient/REPORT.md) cites 28 labeled lines and 63 distinct signatures in expected.txt. Sections 4–6 argue for a geometric identification and quadratic twist. | The geometric argument needs independent review. Test counts and clean replay are author statements. |
| [2932](https://github.com/isogeny-labs/cryptanalysis/pull/2932) | [Appended proposal](https://github.com/isogeny-labs/cryptanalysis/blob/f67c9496acf4dd5e5b9b9a2838b4ede196b1e41f/research/p224_gradient/REPORT.md) describes a conditional test. The finite evidence in p224_tian_sign_obstruction.json and p224_basis_homomorphism.json already existed in #2784. | Documentation only. The title states an objective. The 23-pair comparison is proposed, with no new evaluation, implementation or demonstrated speedup. |

For the last row run `git diff --name-only 61d854301 f67c9496a`.
Only the report, problem record and active task list changed.
The gradient transcript has identical bytes at both heads. An independent
calculation in the same research series is still a producer report.

## Offline check

Use a trusted checkout of this audit with the four commits, their trees
and scoped blobs present locally. A shallow or filtered clone may lack
objects. Run from the cryptanalysis root with Git 2.56 and Python 3.12.

```sh
python3 -B tools/p224_evidence/check.py
python3 -B tools/p224_evidence/test_check.py -v
```

The default check uses historical Git objects, ignoring working files.
Add `--files /absolute/path/to/snapshot --pr 2929` for a separate
unpacked tree. This checks listed files only. Extra files are ignored.
The tests use disposable copies to challenge missing, changed, substituted
and stale content, plus revision substitution and manifest truncation.
Use `--emit` to inspect regenerated rows. It skips the comparison.

Scope includes research/p224_* directories, the additional quartic_rank
tape, the quartic_order module, suite/examples/p224_* and the tracked
nist-333-transfer-20261120 experiment tree. The checker matches 36 named
input digests from the sign obstruction receipt by path and checks that
each quoted lowercase SHA-256 literal in indexed Rust files occurs in the
same revision's digest set. Set membership alone does not establish how
a program uses a file. Other embedded references and external storage
are outside this check.

The trust anchor is the reviewed audit commit and its recorded PR mapping.
Offline Git cannot authenticate historical GitHub metadata, detect later
branch movement or establish who ran an experiment. No mathematical code
runs here. A match establishes byte identity only.
