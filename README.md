# cryptanalysis

[OpenResearch setup and agent integration](docs/openresearch.md).

The native [prime-field auxiliary IC crate](crates/prime-field-auxiliary-ic/README.md)
is available through the safe Rust bindings and `ca-ic auxiliary`, including a
random-base and same-base direct controls, fixed-prefix relation collection, and an optional repository rho reference.

A [retrospective prime-field auxiliary-map IC import](experiments/prime-field-auxiliary-ic/README.md)
contains the standalone resultant/GCD/SIMD implementation and shared-arithmetic
rho control. Its archived producer timings are exploratory CPU observations,
with no signed independent performance verdict or baseline promotion.
[pcc:unverified]

For genus-five hyperelliptic Jacobians over prime fields, see the
[paired-cubic proof notes and F19 fixture](experiments/prime-field-genus5-pencils/README.md).

The Rust API includes a [hashed-factor-base elliptic-curve tensor
implementation](docs/hashed-ecdl.md) for the Bochum v0.2 paper: compact
encodings, exact contraction and certificate replay. Correctness controls
do not establish the conditional asymptotic bound or a practical speedup.

A separate [scalar tensor companion](experiments/hashed-ecdl-tensor-reference/README.md)
adds independently implemented binary and prime-field coordinate checks and the
Certicom ECCp-131 target. Its development checks do not recover either published
challenge scalar or establish a practical speedup.

The [prime-field subexponential research note](experiments/prime-field-subexponential/README.md)
covers an embedding-degree-one genus-two family, a fixed-genus decomposition
problem, and an order-free bound for growing hyperelliptic genus. It includes
two exact Sage fixtures. [pcc:unverified]

A fast, self-contained C11 library of discrete-logarithm algorithms with
Rust, Go and Python bindings, and, in [`suite/`](suite/README.md), the Rust
attack suite (symmetric, hash, ECDLP, nonce, lattice and post-quantum
cryptanalysis) that grew up alongside it.

`ca m4gb` runs the external Gröbner-basis solver M4GB on a polynomial system
over a small finite field and reports the basis or root as JSON
([docs/m4gb.md](docs/m4gb.md)); the solver is built separately at a pinned
commit by `scripts/m4gb_build.sh` and never linked in.

### S4 summation polynomials

`cryptanalysis summation-gb` computes the reduced Gröbner basis in lexicographic
order `x > y > z` for `S4(x,y,z,t)` on a shared domain. The Rust solver
interpolates along groups of solutions with the same final coordinates.
Use `ca summation-gb` for the same command. Both launch the bundled
`ca-icx` on your PATH. Set `CA_ICX_BIN` to select a different build.

```sh
D=0,1,3,4,5,6,7,9,11,12,13,17,18,19
cryptanalysis summation-gb --p 23 --target-x 0 --domain "$D"
cryptanalysis summation-gb --p 23 --target-x 0 --domain "$D" --json
```

The curve is `Y² = X³ + aX + b`. Both `--a` and `--b` default to 1.
Use a nonsingular curve, a prime `3 < p < 2^32` and residues in `0..p`
with the upper bound excluded. Supply 1 to 161 distinct domain elements.
The solver counts ordered grid zeros without checking for rational lifts.
An empty zero set returns the unit basis. More than 4,096 zeros cause an
error before interpolation.

The summary separates field operations for the grid scan and interpolation.
Each inverse counts once. The scan tests one representative per permutation
class. Add `--json` for the full basis. Each term `[[i,j,k],c]` denotes
`c x^i y^j z^k` modulo `p`. The report also includes `grid_evaluations`,
`grid_cells` and both sets of counts in `field_operations`.

> **Status note on ECC2K-130 and isogeny-volcano work (as of 2026-10-01).**
> This repository contains no ECDLP speedup, and none is claimed. The
> volcano / descendant-curve experiments (`experiments/volcano-ic`, and the
> ECC2K-130 pull requests, for example #62, #65, #66, #70 and #116) are
> measurements, and every one of them is a null or negative result:
> no descendant curve is easier than E0, E0 needs 0.996x the attempts of its
> descendants in the n = 19 end-to-end study (95% CI 0.976-1.017), and the
> Groebner degree stays the same on every curve tested. Pull requests that
> propose further experiments are plans, not results, and say so in their
> descriptions. Pull request titles alone are not evidence of a finding.
>
> Why curve choice cannot help here, in short: every constructible curve in the
> ECC2K-130 isogeny class other than E0 sits one 263-isogeny below it; the
> remaining ~2^65 curves require an isogeny of 57-bit prime degree whose kernel
> lives in a degree-~2^53 extension field; the curve enters the Gaudry-Diem
> algorithm only through one field element c = a6^(1/2); and a 263-isogeny
> (about 2^15.6 field multiplications) maps any instance back to E0.
> A census of full-density factor-base subspaces at n = 11, 13, 17 and 19 shows
> curve-derived sets at or slightly below a random set of the same density, so
> adapted factor bases give no structural gain (scripts and raw data:
> [`experiments/factorbase-census`](experiments/factorbase-census/README.md)).
>
> We know of no public 2025-2026 result in classical index calculus for binary
> elliptic curves that says otherwise. If you have a source for one, please open
> an issue with the link.
> **P-256 isogeny-class status (2026-10-05).** The complete,
> certificate-checked factorization of the Frobenius discriminant is frozen in
> [`experiments/p256-isogeny-search-20261005`](experiments/p256-isogeny-search-20261005/README.md).
> It is fundamental, so `Z[pi]` is already the maximal order: this class has no
> vertical volcano levels, no `j=0` or `j=1728` member, and no useful low-degree
> non-scalar endomorphism. The remaining work is a horizontal explicit-path
> search with separately charged discovery, mapping, and ECDLP costs. The
> initial timing is an unisolated Python control; no P-256 ECDLP speedup is
> claimed.

| algorithm | header | problem | cost |
|-----------|--------|---------|------|
| Baby-step giant-step (Shanks), amortised tables | `ca_bsgs.h` | interval / whole group | `1.5 sqrt(N)` ops, `O(sqrt N)` memory |
| Pollard rho: r-adding walks, distinguished points, multi-threaded, negation map with fruitless-cycle handling | `ca_rho.h` | whole group | `~1.25 sqrt(n)` ops (`/sqrt 2` on curves), tiny memory |
| Pollard kangaroo / lambda (van Oorschot-Wiener herds) | `ca_kangaroo.h` | interval | `~2 sqrt(N)` ops, tiny memory |
| Two grumpy giants and a baby (Bernstein-Lange) | `ca_grumpy.h` | interval / whole group | `1.18 sqrt(n)` whole group, `1.78 sqrt(N)` interval |
| Discrete logs with precomputation (Bernstein-Lange free precomputation) | `ca_precomp.h` | whole group, amortised over many targets in a fixed group | `~n^{2/3}` precompute once, `~n^{1/3}` per target, `~n^{1/3}` memory |
| Curve-aware dispatch: GLV endomorphism-accelerated rho (j-invariant 0 / 1728) | `ca_curve.h` | `E(F_p)` CM curves, by name or parameters | `sqrt(m)` fewer rho ops than a plain search (`m = 6` or `4`), picked automatically |
| Pohlig-Hellman + solver dispatch (`ca_dlog`) | `ca_pohlig.h` | composite order | sum over prime factors |
| Cheon's attack on the strong Diffie-Hellman problem (`d \| p-1`) | `ca_cheon.h` | recover `alpha` from `g, g^alpha, g^(alpha^d)` | `2 sqrt((p-1)/d) + 2 sqrt(d)` exponentiations |
| Index calculus in `(Z/pZ)^*`: linear sieve, Pohlig-Hellman for small factors, structured elimination + Lanczos, Hensel lifting, verified logs | `ca_indexcalc.h` | `Z_p^*`, `p < 2^63` | `L_p[1/2, 1]`; 56-bit `p` in 1.3 s |
| **Distributed Pollard rho**: one coordinator with a URL, agents that dial out to it and are pushed to over the same socket (van Oorschot-Wiener check-ins, a CRDT over self-verifying distinguished points) | `ca_coord.h` | whole group, many machines | the same `sqrt(n)` split `m` ways across machines that cannot reach each other |
| **GPU Pollard rho**: a CUDA kernel (CUDA C) with 8 walks per thread sharing one modular inversion, atomic distinguished-point output, plus a host emulator that runs the same code | `ca_gpu.h` | whole group | same `sqrt(n)` with tens of thousands of concurrent walks |

Everything is written against one generic cyclic-group interface
(`ca_group.h`) with two concrete groups: subgroups of `(Z/pZ)^*` and of
`E(F_p)` for short Weierstrass curves, both over 64-bit primes using
Montgomery arithmetic.  Curve walks use batched affine addition (one
inversion per 256 additions, 21.8 ns per addition on one core).  Every
solver reports its work in a `ca_stats` struct so that results can be
compared in the unit `S = operations / sqrt(N)`; see
[docs/BENCHMARKS.md](docs/BENCHMARKS.md) for the measured tables and
[docs/ALGORITHMS.md](docs/ALGORITHMS.md) for the mathematics, design
decisions and references.

The 64-bit core is deliberate.  The library exists to measure algorithm
constants, to serve as the reference implementation that research code is
compared against, and to give higher-level languages a fast native core;
it is not an attack tool for cryptographic sizes.  For primes, group
orders and scalars up to `2^256` there is a separate multi-precision layer
([`ca_wide.h`](include/cryptanalysis/ca_wide.h); `ca wide` on the command
line): `(Z/pZ)^*` and `E(F_p)` over primes below `2^256`, Pohlig-Hellman
over a 256-bit order whose prime factors are each below `2^64`, and BSGS,
kangaroo and rho whose searched quantity (interval width, prime subgroup
order) stays below `2^64`.  It does not lower the cost of any search: what
is 256 bits wide is the field, the points, the order and the answer, never
the square-root work.  The 64-bit paths, their ABI and their checkpoints
are unchanged.

On `j=0` curves, `ca_curve_solve` runs the same GLV walk as on `j=1728`
curves, with generic double-and-add for its jump table and restarts.  Two
earlier `j=0` variants were removed with their build options: the Jacobian
`tau = 1-omega` setup (`CA_J0_TAU_RHO`, `CA_J0_TAU_RHO_WIDTH`) and the
oriented ("covariant") walk (`CA_J0_RHO_COVARIANT_WALK`).  Since #437 the
solver reached neither, and a paired measurement found the current walk
cheaper below 36 bits (#1059, #1061).  The tau scalar functions
(`ca_ec_mul_tau2`, `ca_ec_mul_tau4`, `ca_ec_mul_tau4_tripling`,
`ca_ec_triple_j0`) remain.  The
[tau setup measurements](experiments/prime-j0-tau-20260930/README.md) and the
[oriented-walk experiment](experiments/prime-j0-rho-coordinate-canon-20261002/README.md)
record the earlier variants; commit `f962323` is the last that builds them.

## Elliptic-curve surface tools

[`tools/ecdlp-surfaces`](tools/ecdlp-surfaces/README.md) is a standalone Rust
crate with four command-line tools: `surface_search` enumerates containing
quadrics, `transfer_check` checks the transported group law and prime subgroup,
and `frobenius_filter` applies necessary conditions to supplied abelian-surface
polynomials. `binary_surface_check` checks the pinned a=0/a=1 Koblitz fixtures
over GF(2^83), including exact pencil counts and subgroup transport. The
odd-prime arithmetic uses primes up to 10,000. Equivalent embeddings preserve
the ECDLP; no destination-solver speedup is established. The
[report](docs/ecdlp-surfaces/REPORT.md) includes the diagram, PDF, fixtures,
and native identity certificates. Run `tools/ecdlp-surfaces/check.sh` to
validate the crate and replay its examples. The
[n=83 report](research/ecdlp_surfaces_n83_20261012/reports/run-20261012T0331Z/REPORT.md)
records the binary checks and includes an inspected PDF.

For genus-2 and higher Jacobian transfers, use the
[`ecdlp-surfaces` skill](https://github.com/isogeny-labs/workspace/blob/main/.agents/skills/ecdlp-surfaces/SKILL.md) and its
[higher-genus reference](https://github.com/isogeny-labs/workspace/blob/main/.agents/skills/ecdlp-surfaces/references/higher-genus.md)
for the existing cover/arithmetic tools, native pullback APIs, and construction
and subgroup-validation requirements.

## Install

Install the latest published CPU-only CLI release on Linux x86-64 or ARM64,
or on Apple Silicon macOS. The installer verifies the archive's SHA-256 and
places the commands in `~/.local/bin`.

```sh
curl -fsSL https://github.com/isogeny-labs/cryptanalysis/releases/latest/download/install.sh | sh
cryptanalysis version
crax --version
```

For a specific release, fetch its installer from the matching
tag and pass that tag to `sh -s --`. Set `PREFIX` in the installer's
environment to choose a different absolute installation directory.

## Build

To build and install from a checkout, use CMake 3.16 or newer, a C11
compiler with `__int128` and pthreads, Rust with Cargo, and Go with cgo.

```sh
make
make install PREFIX="$HOME/.local"
```

`make install` also builds from a fresh checkout. It follows CMake's
configured install prefix when `PREFIX` is omitted and supports `DESTDIR`
for packaging. The default build includes the C tools and libraries, every
Rust suite binary, and the Go coordinator. The separate CUDA, Metal, FPGA,
and service deployment targets retain their platform-specific requirements.
Use `make lib` for a C-only build.

Local Sage experiments use the optimized workspace build through `./sage`:
run `./sage --runtime-info` to verify its installed modules and native
arithmetic, or `./sage -python path/to/job.py` to start a job. The launcher
checks the accepted build before each run and gives child processes the
same Sage. See [the Sage runtime instructions](experiments/sage-binary-arithmetic/README.md#current-apis)
for installation receipts, the user-level `sage` command, and available APIs.
For local workers, subprocesses, and jobs launched from another directory,
use `/Volumes/SSD990/cryptanalysis/sage -python /absolute/path/to/job.py`.
Save `./sage --runtime-info` with measured results before starting their
timed workload. The [local Sage rules](AGENTS.md#local-sage-runs) apply to
new and resumed agent-run jobs as well.

Requirements for the core library: CMake >= 3.16 and a C11 compiler with
`__int128` (gcc or clang; pthreads). The optional cuPQC example
(`-DCA_CUPQC=ON`) needs a Linux CUDA host, CMake >= 3.24 and a separately
installed SDK; see [docs/CUPQC.md](docs/CUPQC.md) for setup. The CPU-only
build is:

```sh
cmake -S . -B build -DCMAKE_BUILD_TYPE=Release -DCA_CUPQC=OFF
cmake --build build -j
ctest --test-dir build            # 11 test programs, ~1 minute
sudo cmake --install build        # headers, library, cryptanalysis, ca, pkg-config
```

Useful options: `-DCA_NATIVE=ON` (`-march=native`), `-DCA_SANITIZE=ON`
(ASan + UBSan), `-DCA_WERROR=ON`, `-DCA_BUILD_SHARED/STATIC/TOOLS/TESTS`,
and `-DCA_CUDA=ON` for the GPU backend (see [docs/GPU.md](docs/GPU.md)).
The independent `CA_CUPQC` option defaults to OFF; when ON it builds NVIDIA's batched
ML-KEM example using a separately installed cuPQC SDK; see [docs/CUPQC.md](docs/CUPQC.md)
for dependencies, build commands and validation limits.
`make test`, `make bench`, `make asan`, `make cuda`, `make cuda-kernel`,
`make bindings` wrap the common invocations.

The GPU kernel can be compiled and measured without a GPU or a CUDA
install: `scripts/build_cuda_kernel.sh --fetch` builds it for sm_70 through
sm_90 and reports registers, local memory and spills.

## Command line

**`crax` is the toolkit's single command line**: one subcommand per attack,
over both halves of the repository — the generic discrete-log solvers of
this C library (through the Rust bindings), and the suite's weak-curve,
factoring (GNFS, SNFS, SIQS, ECM, p−1), RSA, index-calculus, symmetric,
hash, lattice and isogeny attacks.  Every command takes `--json`, and every
answer it reports has been verified independently of the solver.  See
[docs/CRAX.md](docs/CRAX.md).

```sh
cd suite && cargo build --release --bin crax
./target/release/crax rho --p 2000000579 --order 1000000289 --x 123456789
./target/release/crax challenge solve fp-anomalous-b128     # Smart's attack, 62 ms
./target/release/crax ecdlp --curve p256 --x 5 --analyze-only
./target/release/crax factor '2^128+1'
./target/release/crax snfs '2^227-1'
./target/release/crax rsa wiener <n> --e <e>
./target/release/crax ic prime --curve secp256k1 --bits 20 --targets 4
```

The C tools below remain for the library on its own. `cryptanalysis` is
the main C command; `ca` remains a compatible alias. Generic
BSGS and rho are top-level algorithm commands. `ic` currently solves DLPs in
the multiplicative group of a prime field; the experimental binary-curve IC
pipeline is separate and has no complete released DLP command yet.

```sh
./build/cryptanalysis bsgs --group zp --p 1000003 --order 166667 --g 533154 --h 579795
./build/cryptanalysis rho --group zp --p 1000003 --order 166667 --g 533154 --h 579795 --seed 1
./build/cryptanalysis ic --p 1099511627791 --g 3 --h 123456789 --threads 2
```

For a long `ic` linear-sieve run, `--verbose` prints stage starts, relation
counts, sieve-unit counts, and elapsed time to stderr while stdout remains one
JSON result. `--progress-every` sets the reporting interval in seconds.
`--state-dir` saves completed sieve units after each durable journal write,
then saves verified factor-base logs and the final result. Resume with the
same arguments plus `--resume`:

```sh
./build/cryptanalysis ic --p 1099511627791 --g 3 --h 123456789 \
  --threads 2 --seed 7 --verbose --progress-every 5 \
  --state-dir ./ic-p41

./build/cryptanalysis ic --p 1099511627791 --g 3 --h 123456789 \
  --threads 2 --seed 7 --verbose --progress-every 5 \
  --state-dir ./ic-p41 --resume
```

The directory contains `manifest.json` (exact command identity),
`relations.ckpt` (completed linear-sieve units),
`relations.ckpt.precomp` (verified factor-base logs), `progress.json`
(live counts and phase), and `result.json` (`running` until the command
finishes). A partial last journal record is
discarded and its sieve unit is recomputed. A mismatched manifest or corrupt
precomputation is rejected. If an interruption occurs during linear algebra
or the individual logarithm, the next run reuses the completed relation or
precomputation artifact and repeats the interrupted stage.

To copy the state to S3, supply a dedicated empty prefix and an AWS CLI with
credentials for that bucket. The CLI syncs during the run and again before it
returns; a failed final sync causes exit status 1 while retaining the local
artifacts. Resume on another host by using an empty local state directory:

```sh
./build/cryptanalysis ic --p 1099511627791 --g 3 --h 123456789 \
  --threads 2 --seed 7 --verbose --state-dir ./ic-p41 \
  --s3-uri s3://YOUR-BUCKET/ic-p41 --sync-every 60

./build/cryptanalysis ic --p 1099511627791 --g 3 --h 123456789 \
  --threads 2 --seed 7 --verbose --state-dir ./ic-p41-restored \
  --s3-uri s3://YOUR-BUCKET/ic-p41 --resume
```

Use one writer per state directory and S3 prefix. When a matching local
manifest exists, the local journal is the resume source; use an empty local
directory to restore the S3 copy. `--method rexp` supports live verbose
progress, while durable relation checkpointing is currently for `lsieve`.

Each generic command prints one JSON object per invocation. The existing
`solve --alg ...` form remains available:

```sh
$ ./build/ca gen --group zp --p 2000000579 --order 1000000289 --x 123456789 --seed 1
{"status":"ok","group":"zp","p":2000000579,"order":1000000289,"cofactor":2,"g":"1422302461","h":"1216411080","x":123456789}

$ ./build/ca solve --alg rho --group zp --p 2000000579 --order 1000000289 \
      --g 1422302461 --h 1216411080 --threads 4
{"status":"ok","alg":"rho","x":123456789,"ops":63915,"iterations":1808,...,"threads":4}

$ ./build/ca ec-order --p 1000003 --a 1 --b 7
{"status":"ok","p":1000003,"order":999720,"factors":[[2,3],[3,2],[5,1],[2777,1]],...}

$ ./build/ca solve --alg dlog --group ec --p 1000003 --a 1 --b 7 --order 2777 \
      --g 965127,959535 --h 484062,675069
{"status":"ok","alg":"dlog","x":2130,"ops":2134,...}

$ ./build/ca cheon --group zp --p 2000000579 --order 1000000289 --g 1422302461 --alpha 987654321
{"status":"ok","alpha":987654321,"d":30512,"exponentiations":552,"ops":22606,...}

$ ./build/ca gpu-info
{"cuda_compiled":false,"devices":0,"walks_per_thread":8,"names":[]}

$ ./build/ca solve --alg gpu-rho --group zp --p 2000000579 --order 1000000289 \
      --g 1422302461 --h 1216411080 --backend emulate --seed 3
{"status":"ok","alg":"gpu-rho","x":123456789,"launches":5,"ops":18307,...}

# Precomputation (Bernstein-Lange): build a table once, solve each target in
# ~n^{1/3} online operations; "ops" is the online cost, "precomp_ops" the
# one-time build.
$ ./build/ca solve --alg precomp --group zp --p 2000000579 --order 1000000289 \
      --g 1422302461 --h 1216411080 --seed 1 --threads 4
{"status":"ok","alg":"precomp","x":123456789,"precomp_ops":995774,"chains":710,"dp_bits":10,"r":20,"ops":1324,...}

# Curve-aware dispatch: name (or params) in, the detected endomorphism and the
# solver the library will use out.  `solve --alg glv` then folds the rho walk.
$ ./build/ca curve --name glv-j0-26
{"status":"ok","p":67108933,"a":0,"b":7,"order":16773703,"endomorphism":"j0","aut_order":6,"beta":41880117,"lambda":10765107,"rho_speedup":2.4495,"solver":"glv-rho"}

$ ./build/ca solve --alg glv --group ec --p 67108933 --a 0 --b 7 --order 16773703 \
      --g 45431017,59233864 --h 58299698,55135518 --seed 5
{"status":"ok","alg":"glv","x":999999,"endomorphism":"j0","aut_order":6,"lambda":10765107,"rho_speedup":2.4495,"ops":11774,...}

$ ./build/ca ic --p 1099511627791 --g 3 --h 123456789 --threads 4
{"status":"ok","x":240852468320,"check":123456789,"factor_base":143,"unknowns":1094,
 "relations":1505,"verified_logs":143,"sieve_seconds":0.001,"linalg_seconds":0.049,...}
```

The big-integer [curve audit](bindings/rust/curve-audit/README.md) embeds a
versioned weak-curve criteria catalog and reports the evidence for each check.
Build it with `cargo build --locked --manifest-path bindings/rust/Cargo.toml -p
ca-curve-audit`, then run `bindings/rust/target/debug/ca-curve-audit audit
--input bindings/rust/curve-audit/examples/nist-p192.json --max-k 6`.

Other commands: `ca factor N`, `ca prime N`, `ca solve --alg bsgs|kangaroo|grumpy
... --lo L --hi U` for interval problems, `ca_bench generic|interval|ic|cheon|gpu|ops`
for the benchmark tables.

### Every public header is reachable

`ca num` and `ca group` expose the primitives the solvers are built from — the
whole of `ca_modarith.h` and `ca_group.h` — because a solver that misbehaves is
only debuggable by hand if its parts are callable by hand.

```sh
$ ./build/ca num powmod --base 3 --exp 100 --mod 1000003
{"result":"189751"}

$ ./build/ca num primitive-root --p 1000003
{"found":true,"generator":"2","order":"1000002"}

$ ./build/ca num sieve --bound 1000
{"bound":"1000","count":168,"first":2,"last":997}

# The Montgomery domain, checked against schoolbook arithmetic in the same call
$ ./build/ca num mont --p 1000003 --a 12345 --b 67890
{"product":"99536","product_ref":"99536",...,"agree":true}

$ ./build/ca group exp --group zp --p 1000003 --order 1000002 --elem 2 --k 100
{"result":"253109"}

$ ./build/ca group order --group zp --p 1000003 --order 1000002 --elem 2
{"order":"1000002","divides_group_order":true}

# A job's identity and expected cost, before spending a fleet's time on it
$ ./build/ca coord-job --group zp --p 1000003 --order 1000002 --g 858101 --h 57332 \
      --dp-bits 5 --seed 42
{"status":"ok","job_id":"...","order":1000002,"dp_bits":5,"r":32,...}
```

Full list: `num powmod|invmod|gcd|isqrt|iroot|sqrtmod|legendre|crt|next-prime|
order|primitive-root|sieve|mont` and `group exp|div|order|generator|random|lift-x`.

Exit status distinguishes three outcomes, so a shell caller can branch without
parsing the JSON:

| status | meaning |
|---|---|
| 0 | an answer |
| 1 | a well-posed question whose answer is that there is none — not invertible, not a square, not on the curve, log not found |
| 2 | a malformed invocation — unknown command, missing or unparseable option |

`scripts/cli_smoke.sh` runs every subcommand and checks the answers that are
known in closed form (67 assertions). It is the guard on the claim in this
section's title: a newly exported function that no command reaches shows up
there, and `make cli` runs it.

## Many machines

One process solving one instance is `ca solve`.  A *fleet* needs the van
Oorschot-Wiener protocol, where every walker iterates the same function and
reports only its distinguished points, so that P machines finish in expected
`1/P` of the time for the same total work -- rather than running P independent
searches, which is what P copies of `ca solve` are.

The shape that deploys is a hub: on a cloud fleet the workers sit in private
subnets, behind NAT or on spot instances and cannot accept connections, while
one host is reachable by all of them.  So agents **dial out**, and the
coordinator answers on the same socket -- the *reverse channel* -- pushing
everyone else's points and the solution to a machine it could never have
dialled.

```sh
# Anywhere: the job document every participant shares.
$ ./build/ca coord-job --group zp --p 4503599627372423 --order 2251799813686211 \
      --g 1456600859624672 --h 4047005209878851 --dp-bits 16 --out job.txt

# On the reachable host: the coordinator.  It is a Go service -- deployed,
# fronted and restarted by a scheduler -- and it reuses this library through
# cgo rather than reimplementing any of it.
$ make coordinator && ./build/ca-coordinator -job job.txt -listen :8080 \
      -token-file /etc/ca/token

# On every agent, anywhere.  The agent speaks plain HTTP to a local TLS
# sidecar (stunnel/nginx/socat) that dials the public https:// hub; see
# "8a. TLS: terminate it in a sidecar" in docs/COORDINATOR.md.  It needs no
# inbound rule, no address of its own, not even a copy of the job document.
$ export CA_COORDINATOR_URL=http://127.0.0.1:8443 CA_COORDINATOR_TOKEN=...
$ ./build/ca work --node "$(hostname)" --threads "$(nproc)"
$ ./build/ca coord-status
```

On Kubernetes that is one command:

```sh
helm install rho deploy/helm/ca-coordinator \
    --set-file job.document=job.txt \
    --set auth.token="$(openssl rand -hex 32)" --set agents.replicaCount=10
```

The coordinator is a rendezvous, not an authority: it holds the same CRDT
every agent holds, verifies every point the way an agent does, assigns no
work, and losing it costs only reachability -- agents keep walking and
reconverge when it returns.  Every check-in is self-certifying
(`a*G + b*H == point`, two scalar multiplications to check work worth
`2^dp_bits` steps), so a participant who lies can only waste their own time.
See [docs/COORDINATOR.md](docs/COORDINATOR.md) for the protocol, the CRDT and
the trust model, [deploy/helm/ca-coordinator/](deploy/helm/ca-coordinator/)
for the chart, and [deploy/ca-coordinator/](deploy/ca-coordinator/) for
systemd units on a plain VM.

## Cloud GPU (ECC2K-130)

One entrypoint for Modal fanout, the RunPod GPU campaign, and the MiG ingest
host that feeds the status page:

```sh
./scripts/cloud_launch.sh doctor
./scripts/cloud_launch.sh ingest start   # RunPod MiG pod "ingest"
./scripts/cloud_launch.sh modal long     # 24h × 4 × RTX PRO 6000
make runpod-status
```

Docs: [docs/CLOUD_LAUNCH.md](docs/CLOUD_LAUNCH.md). Usecase notes and the
20 B/s geometry: [usecases/ecc2k130-gpu/](usecases/ecc2k130-gpu/). GitHub
one-click: Actions → **Cloud ECC2K-130** → Run workflow.

## Hardware

The migrated [ECC2K-130 CPU/CUDA runner](ecc2k130/README.md) includes a shared
Modal/Runpod container path, S3 checkpoint recovery, and direct reporting to an
existing RDS rho-dp store. Its cloud worker does not require a separate ingester.

`fpga/` is a synthesisable Pollard rho core for the Certicom **ECC2K-130**
challenge -- the Koblitz curve `y^2 + xy = x^3 + 1` over `F_2^131` -- with a
golden C model, testbenches that compare the two value by value, and measured
area and cycle counts.

The field is carried in a type-II optimal normal basis, which makes squaring
(and therefore the Frobenius the attack is built on) a permutation of the
coefficients -- free in hardware -- and turns multiplication into a cyclic
convolution that a digit-serial unit computes shift-and-xor.  One step of the
walk is one affine addition: an Itoh-Tsujii inversion, two multiplications and
a squaring.

```sh
cd fpga && scripts/run_sim.sh     # model checks, vectors, every testbench, host tools
make fpga-lint fpga-synth         # verilator -Wall, and a yosys area report
```

Measured here: 362 cycles per walk step and 7,941 LUT4 for one core at
`DIGIT=4`, scaling linearly to 31,437 LUT4 for four.  Deliberately *not*
quoted: fmax, device utilisation or points per second, all of which need a
vendor place-and-route this flow does not run.  See
[fpga/README.md](fpga/README.md) for the derivation of the curve's group
order, what each testbench establishes, and what the next improvement is
(batched inversion, ~3x).

## First use case: the live ECC2K-130 campaign

[`usecases/ecc2k130/`](usecases/ecc2k130/README.md) connects the live
ECC2K-130 run to its AWS corpus and status store:

```text
s3://ecc2k130-590183823895/dp/
  ── object ref ─▶ durable Redis Stream ─▶ RDS rho-dp
                                           └▶ s3://ecc2k130-status-590183823895/status.json
```

The integration removes the long-running importer that repeatedly listed the
whole S3 prefix. S3 remains the authoritative immutable corpus; a persistent,
`noeviction` Redis-compatible service carries object references through a
consumer group; and one idempotent RDS transaction verifies and indexes each
object before its stream entry is atomically acknowledged and deleted.

Queue depth, bytes, oldest-entry age and Redis memory pressure drive explicit
green/yellow/red backpressure. At red, producers retain their local spool and
retry instead of dropping DPs or filling Redis. The queue is deliberately
separate from the fail-open Redis cache used for disposable fleet hints.
The coordinator ships as a Helm chart with publisher and consumer Deployments,
guarded schema-migration init containers and an S3 reconciliation CronJob.

```sh
make ecc2k130-usecase ecc2k130-helm
```


## GPU client for ECC2K-130

`ecc2k130/` is a rho walker for the same challenge on a CUDA device, over the
packed GF(2^131) arithmetic from
[aburan28/crypto](https://github.com/aburan28/crypto): one walk per
thread-slot, products on the carry-less multiplier (`clmad`, sm_80+, CUDA
13.3), one batched inversion per 16 slots.  Its default build walks what the
live [ecc2k-130 campaign](https://aburan28.github.io/crypto/status/) walks --
the FPGA core's `sigma^j(R) + R` from Certicom's challenge points,
distinguished at weight 32 -- so its points are that campaign's, record for
record; `make test` proves it on 48 records the campaign's own client wrote.
The Linux release packages that curve-specific CUDA kernel as a private
backend of `cryptanalysis rho --curve ecc2k130`. The existing `ec2k-gpu`
archive remains available for current runners. The unified command dispatches
to the campaign walk; it does not turn it into an arbitrary-target DLP solver.
`WALK=table` builds an r-adding table walk instead, measured on one RTX PRO
6000 Blackwell at **20.08 billion iterations per second**, 0.90 of the
carry-less unit's ceiling for the 33 `clmad` an iteration costs; it is a
different iteration function, so its points do not meet the campaign's.  The
arithmetic is checked against the golden model in `fpga/model` -- the same
field, two implementations, compared bit for bit -- and every report the
device makes can be re-walked on that model:

```sh
make ecc2k130                   # host test against the golden model, no CUDA needed
make ecc2k130-gpu               # with nvcc >= 13.3 on PATH, or:
make ecc2k130-gpu NVCC=$(ecc2k130/scripts/fetch_cuda.sh)/bin/nvcc   # CUDA 13.3 from pip wheels
ecc2k130/build/ec2k-gpu walk --run-id R --dp-file dps.bin --checkpoint state.ck   # collect
ecc2k130/build/ec2k-gpu bench                                         # iterations per second
```

For a downloaded `cryptanalysis` release archive, use
`bin/cryptanalysis rho --curve ecc2k130 --check --kat
share/cryptanalysis/campaign-kat.hex` before starting a walk, then
`bin/cryptanalysis rho --curve ecc2k130 --run-id R --dp-file dps.bin
--checkpoint state.ck`. The release also includes a pinned Sage source patch
kit; [docs/SAGE_RELEASE.md](docs/SAGE_RELEASE.md) explains how to build and use
the optimized local Sage for elliptic-curve experiments. Local jobs must use
the [checked-launcher rule](AGENTS.md#local-sage-runs). The
[hardware compatibility suite](experiments/sage-binary-hardware/README.md#current-compatibility-gate)
checks installed scalar, batch, CPU and selected GPU paths and records their
actual runtime identities.

The macOS arm64 archive exposes the separate Metal table walk through
`bin/cryptanalysis rho --curve ecc2k130 --backend metal`. Run `--check` for its
host arithmetic check, then use `--run-id R --dp-file table-dps.bin --verify N`
to collect and re-walk table-walk reports. Those points cannot join the live
CUDA sigma-walk campaign corpus. The Metal shader is compiled at start-up.

The macOS arm64 archive exposes the separate Metal table walk through
`bin/cryptanalysis rho --curve ecc2k130 --backend metal`. Run `--check` for its
host arithmetic check, then use `--run-id R --dp-file table-dps.bin --verify N`
to collect and re-walk table-walk reports. Those points cannot join the live
CUDA sigma-walk campaign corpus. The Metal shader is compiled at start-up.

Two more clients run the table walk from the same headers and write the same
reports, for developing and testing a campaign's pipeline without renting a
card: `ec2k-cpu` on host cores, its products on PMULL (AArch64) or PCLMULQDQ
(x86-64), and `ec2k-metal` on an Apple GPU, the kernel rewritten as Metal
Shading Language and compiled at start-up.  Measured on an M4 Pro: 145 M
iterations per second on its 14 cores, 390 M on its 20-core GPU.

```sh
make ecc2k130-cpu   && ecc2k130/build/ec2k-cpu bench
make ecc2k130-metal && ecc2k130/build/ec2k-metal bench       # macOS
```

See [ecc2k130/README.md](ecc2k130/README.md) for the measurement, the
boundary it is measured against, and how the last 15% was found.

The same walk is also a GPU health check. `ec2k-gpu health` loads a GPU for a
fixed time at a test weight and checks every point the GPU reports on the
host: the point is on the curve, its weight and bookkeeping are right, and a
sample is re-walked on the golden model. It also reports a throughput that
barely moves between runs. [deploy/gpu-health/](deploy/gpu-health/README.md)
packages it as a container that checks every GPU of a node in 60-120 s and
returns one verdict. Its README covers what the check establishes, what it
does not (tensor cores, memory, interconnect), and how close it comes to each
part's power limit. The Helm chart
[deploy/helm/gpu-health/](deploy/helm/gpu-health/README.md) uses a
MutatingAdmissionPolicy to inject the check into the NVIDIA device plugin's
pods. A node that comes up then offers no GPU to the scheduler until its
GPUs have passed.

The [ECC2K-130 cloud runner](ecc2k130/runner/README.md) packages the deployed
120,320-worker Frobenius profile with Modal/Runpod launch support, durable S3
checkpoints, and direct reporting to the existing RDS collision pool. Its
source, DP32 compatibility checks, and four-GPU deployment receipts live in
`ecc2k130/runner/` alongside the standalone clients above.

## Running it across machines

`ca_rho_solve` divides one instance across the threads of one process.
`ca_coord.h` divides it across machines that cannot reach each other —
the usual cloud case, where the workers are in private subnets or behind
NAT and only one host is reachable by all of them.  Agents **dial out**
to that host and it pushes everyone else's distinguished points and the
solution back down the connection each agent opened (a *reverse
channel*, opened with an HTTP upgrade so it passes through an ALB or
nginx), so no agent needs an inbound rule, a public address, or even a
copy of the job document:

```sh
# Anywhere: the job document everyone shares.
ca coord-job --group zp --p 4503599627372423 --order 2251799813686211 \
    --g 1456600859624672 --h 4047005209878851 --dp-bits 16 --out job.txt

# On the reachable host: the coordinator.  It is a Go service -- it has
# to be deployed, fronted and restarted by a scheduler -- and it reuses
# this library through cgo rather than reimplementing any of it.
cd bindings/go && go build ./cmd/ca-coordinator
./ca-coordinator -job ../../job.txt -listen :8080 -token-file /etc/ca/token

# On every agent, anywhere.  The agent speaks plain HTTP to a local TLS
# sidecar that dials the public https:// hub (see docs/COORDINATOR.md §8a).
export CA_COORDINATOR_URL=http://127.0.0.1:8443 CA_COORDINATOR_TOKEN=…
ca work --node "$(hostname)" --threads "$(nproc)"
ca coord-status
```

On Kubernetes that is one command:

```sh
helm install rho deploy/helm/ca-coordinator \
    --set-file job.document=job.txt \
    --set auth.token="$(openssl rand -hex 32)" --set agents.replicaCount=10
```

The hub is a rendezvous, not an authority: it holds the same CRDT every
agent holds, verifies every point the way an agent does, assigns no
work, and losing it costs only reachability — agents keep walking and
reconverge when it returns.  Every check-in is self-certifying
(`a*G + b*H == point`, two scalar multiplications to check work worth
`2^dp_bits` steps), so a participant who lies can only waste their own
time.  Design notes: [docs/COORDINATOR.md](./docs/COORDINATOR.md);
Helm chart: [deploy/helm/ca-coordinator/](./deploy/helm/ca-coordinator/);
images: [deploy/docker/](./deploy/docker/); systemd units for a plain VM:
[deploy/ca-coordinator/](./deploy/ca-coordinator/).

## The attack suite

The C library is the narrow, fast end: one group interface, a handful of
solvers, 64-bit groups, measured constants.  [`suite/`](suite/README.md) is
the wide end -- a Rust crate of about 150 attack modules with the primitives they
target, moved here from the [crypto](https://github.com/aburan28/crypto)
study repository and put under this repository's checks: S-box, Boolean
and statistical primitives; the reduced-round AES catalogue and the
boomerang / rectangle framework; MD5 and SHA-1 differentials and the
hash-attack runner; Pollard rho variants, index calculus on prime-field,
`F_{p^3}`, binary Koblitz and hyperelliptic curves, Weil descent, the
Smart attack and its p-adic relatives; hidden-number-problem and
Bleichenbacher nonce attacks; and lattice estimators plus working
key-recovery attacks against ML-KEM and ML-DSA.

```sh
cd suite && cargo build --release
./target/release/ca-suite auto --cipher aes-2r          # every applicable attack, as a report
./target/release/ca-suite mlwe margins                  # ML-KEM / ML-DSA against the NIST floors
./target/release/ca-suite rho-collab init --curve demo-32 --secret 0x1234567 --out job.json
./target/release/ca-suite ec-challenges summary         # curve corpus: shapes, j, endomorphisms, volcanoes
./target/release/ca-ic run --degree 11 --curve-a 1 --known-log 53 --solver enumerate
./target/release/ca-ic prime --curve secp256k1 --bits 28      # prime-field IC by curve type, against rho
```

The curve corpus is [`challenges/elliptic/`](challenges/elliptic/README.md):
known-answer discrete logs, and order-known parameter sets up to 768 bits,
across prime fields, `F_{2^m}` (prime and composite `m`, Koblitz and proper
subfields), `F_{3^m}`, and odd extensions `F_{p^n}`.  j-invariants 0, 1728
and generic; supersingular, anomalous and twist-insecure pairs; isogeny
volcanoes with more than one level.  `open` instances are there to be
solved, `bench` instances to time a faster implementation of the same
solver, `shape` instances to check field arithmetic at the large end.

`make suite` runs its gates (fmt, clippy `-D warnings`, rustdoc `-D
warnings`, cargo-deny, the release test suite, the Python engine's lint and
tests).  The suite links the C library through `bindings/rust` for
`crax`'s generic solvers; the C library does not depend on the suite.

## C API in one screen

```c
#include <cryptanalysis/cryptanalysis.h>

ca_group g;
ca_group_zp_init(&g, 2000000579ULL, 1000000289ULL);   /* order-q subgroup */
ca_elem gen, h;
ca_group_find_generator(&g, &gen, /*seed*/ 1);
ca_group_mul(&g, &h, &gen, 123456789, NULL);          /* h = 123456789 * gen */

uint64_t x;
ca_stats st = {0};
ca_status rc = ca_dlog(&g, &gen, &h, &x, &st);        /* Pohlig-Hellman + auto solver */
/* or: ca_rho_solve, ca_bsgs_solve, ca_kangaroo_solve, ca_grumpy_solve,
       ca_cheon_solve, ca_precomp_solve (and the reusable ca_precomp_table_*) */

uint64_t y;
ca_ic_solve(1099511627791ULL, 3, 123456789, NULL, &y, NULL);   /* index calculus */
```

Elliptic curves: `ca_group_ec_init(&g, p, a, b, order)`, `ca_ec_count_points`
(Mestre BSGS point counting), `ca_ec_random_point`, `ca_ec_lift_x`.  All
solvers take a parameter struct (`ca_rho_params` etc., filled by a
`*_params_default` function) and optional `ca_stats`.

## Language bindings

All three bindings sit on the flat ABI in `ca_ffi.h` (opaque handles,
`uint64_t[4]` elements, POD option/stat structs whose sizes are checked at
load time).  See [docs/FFI.md](docs/FFI.md).

**Rust** (`bindings/rust`, crates `cryptanalysis-sys` and `cryptanalysis`;
the sys crate compiles the C sources with `cc`, no CMake needed):

```rust
use cryptanalysis::{Group, Options};
let g = Group::zp(2_000_000_579, 1_000_000_289)?;
let gen = g.find_generator(1)?;
let h = g.mul(&gen, 123_456_789)?;
let (x, stats) = g.dlog(&gen, &h, &Options::default())?;
assert_eq!(x, 123_456_789);
let (y, _) = cryptanalysis::index_calculus::solve(1_099_511_627_791, 3, 123_456_789, &Default::default())?;
```

**Go** (`bindings/go`, module `github.com/aburan28/cryptanalysis/bindings/go`,
cgo; compiles the C sources itself):

```go
g, _ := cryptanalysis.NewZp(2000000579, 1000000289)
defer g.Close()
gen, _ := g.FindGenerator(1)
h, _ := g.Mul(gen, 123456789)
x, stats, err := g.Dlog(gen, h, nil)
y, _, _ := cryptanalysis.ICSolve(1099511627791, 3, 123456789, nil)
```

**Rust, on the GPU.** Two routes, both running the same kernel source.
Through the C library:

```rust
use cryptanalysis::{Group, GpuBackend, GpuOptions};
let (x, stats) = g.gpu_rho(&gen, &h, &GpuOptions::default())?;   // CUDA if present
let (x, _) = g.gpu_rho(&gen, &h, &GpuOptions { backend: GpuBackend::Emulate, ..Default::default() })?;
```

Or driving the device from Rust directly with `cryptanalysis-cuda`, which
compiles `cuda/rho_kernel.cu` to PTX at build time (or with NVRTC at run
time) and launches it through the CUDA driver API, so the kernel is shared
with the C library rather than reimplemented.

**Python** (`bindings/python`, ctypes, no compile step beyond building the
shared library):

```python
import cryptanalysis as ca
g = ca.Group.zp(2000000579, 1000000289)
gen = g.find_generator(seed=1)
h = g.mul(gen, 123456789)
x, stats = g.dlog(gen, h)
y, ic_stats = ca.ic_solve(1099511627791, 3, 123456789)
```

The Python binding also has its own command line, `python -m cryptanalysis`,
which is the cheapest way to check that the shared library it found actually
works — loading, symbol resolution and the ABI, in one command — and saves a
Python pipeline from shelling out to `ca` and parsing its JSON:

```sh
$ python3 -m cryptanalysis version
{"version": "0.1.0", "library": "/path/to/libcryptanalysis.so"}

$ python3 -m cryptanalysis solve --alg dlog --p 1000003 --order 1000002 \
      --g 164623 --h 57332
{"found": true, "x": "123456", "stats": {...}}
```

Subcommands: `version`, `prime`, `factor`, `powmod`, `invmod`,
`primitive-root`, `group {info,generator,exp,order,random,lift-x,count-points}`,
`solve --alg {bsgs,rho,kangaroo,grumpy,precomp,dlog}`, `ic`, `cheon`,
`cheon-divisor`. Same exit-status convention as `ca`, and the same
one-JSON-object-per-invocation output.

Run the binding tests with `make rust`, `make go`, `make python` (or see
each binding's README).

## Layout

```
include/cryptanalysis/   public headers (cryptanalysis.h is the umbrella)
src/                     library sources (+ internal linalg.h, ca_internal.h)
cuda/                    the CUDA kernel (ca_device.cuh is shared C11/CUDA code)
tests/                   C test programs (ctest)
tools/                   ca (CLI) and ca_bench
fpga/                    ECC2K-130 rho core: golden C model, Verilog, testbenches, host tool
usecases/ecc2k130/        live ECC2K-130 S3/Redis Streams/RDS integration
ecc2k130/                ECC2K-130 clients: packed GF(2^131) table walk (CUDA, CPU, Metal), host tests vs the model
scripts/                 build_cuda_kernel.sh, cli_smoke.sh (every ca subcommand)
bindings/{rust,go,python} plus bindings/rust/cryptanalysis-cuda (Rust GPU driver)
suite/                   the attack suite: Rust crate cryptanalysis-suite, ca-suite / ca-ic / ca-curves CLIs, Python engine
challenges/ecc/          elliptic-curve challenge corpus (Koblitz, CM, char 3, extensions, volcanoes)
docs/                    ALGORITHMS.md, BENCHMARKS.md, FFI.md, GPU.md, COORDINATOR.md,
                         CLOUD_LAUNCH.md (Modal + RunPod + ingest MiG),
                         RUNPOD_CURSOR_WORKER.md (Cursor My Machines on a RunPod)
usecases/ecc2k130-gpu/   ECC2K-130 20 B/s GPU rho notes and patches
bindings/go/cmd/ca-coordinator  the coordinator service (Go, cgo onto this library)
deploy/helm/ca-coordinator      Helm chart: the coordinator and its agents
deploy/docker/                  one Dockerfile, two images (coordinator, agent)
deploy/ca-coordinator/          systemd units and EC2 user-data for a plain VM
deploy/gpu-health/              GPU health-check image (ec2k-gpu health) and a workload init-container manifest
deploy/helm/gpu-health          Helm chart: the check injected into the device plugin by a MutatingAdmissionPolicy, or a node gate
cloud/                   Runpod pods hosting Cursor workers, and Modal jobs, for work too big for an agent VM (cloud/README.md)
fuzz/                    libFuzzer harnesses and their seed corpora
.github/workflows/       ci, analysis, bindings, suite, deploy, fpga, ecc2k130, fuzz, codeql,
                         nightly, cloud-ecc2k130 (manual Modal/RunPod launch)
```

## Checks

Everything below is a gate: the tree is clean under all of it, so a finding
means new code rather than a backlog.  `make checks` runs the pull-request
set locally, in the order that fails fastest.

| Workflow | What it gates |
|---|---|
| `ci` | gcc, clang, macOS and arm64 builds with `-Werror`; ctest; every `ca` subcommand via `scripts/cli_smoke.sh`, with the answers checked where they are known in closed form; AddressSanitizer plus UndefinedBehaviorSanitizer; ThreadSanitizer over the pthreads solvers; valgrind memcheck on the fast suites; install and consume through both `find_package` and a relocated `pkg-config` prefix; the CUDA kernel compiled for sm_70 to sm_90 with a register report |
| `analysis` | clang-tidy (warnings are errors), cppcheck, `gcc -fanalyzer`, clang-format on the lines a change touches, shellcheck, actionlint, and coverage with a floor |
| `bindings` | Rust fmt/clippy/doc/tests and a measured MSRV floor, cargo-deny, Go across three toolchains with the race detector and golangci-lint, Python 3.8 to 3.13 plus an installed-package run, ruff and mypy |
| `suite` | the attack suite: fmt, clippy `-D warnings` over every target, rustdoc `-D warnings`, the release test suite (2,395 unit and 31 integration tests), a checked answer from each tool, the declared MSRV rebuilt and tested, cargo-deny, and the Python engine's ruff and unit tests on three interpreters |
| `fuzz` | seven libFuzzer harnesses: corpus replay and a one-minute run per harness on every change, a ten-minute soak per harness nightly |
| `fpga` | the ECC2K-130 core: the golden model's own checks, then every testbench against the vectors it produces, at three multiplier widths; verilator `-Wall`; a yosys area report |
| `ecc2k130-usecase` | packed-record/key/manifest compatibility, durable Redis consumer groups, pending recovery, dead-lettering, producer backpressure, transactional PostgreSQL indexing, and status publication |
| `ecc2k130` | the GPU client: the packed arithmetic, the table walk's selection and the walk itself against `fpga/model` on gcc and clang; the kernel compiled for sm_120 with CUDA 13.3 from pip wheels, with its register and spill report |
| `deploy` | the Helm chart and the container images: `helm lint`, a render with every optional piece enabled whose manifests are parsed and asserted (one coordinator replica, `Recreate`, and an agent NetworkPolicy that allows no ingress at all), the three configurations the chart must refuse, and a build of both image targets that then runs each one |
| `gpu-health` | the health-check orchestrator's tests on Python 3.8 and 3.12; the Helm chart linted, and its MutatingAdmissionPolicy run on a real kube-apiserver; the image built on x86_64 and aarch64 (which compiles `ec2k-gpu` for sm_80 to sm_120 and runs the host test and `check --kat`) and smoke-run: without a GPU it must fail and say why, against scripted GPUs it must pass; then, on x86_64, the chart on kind, where the injected check gates a stand-in device plugin |
| `codeql` | C, Go and Python, with the `security-and-quality` query pack |
| `nightly` | valgrind on the two slow suites, the benchmarks under both sanitizer sets, a recorded benchmark run, and a wider OS matrix |

Individual targets: `make tidy cppcheck analyzer format shellcheck cli asan tsan
valgrind coverage`.  Formatting is enforced only on changed lines, because the
sources predate `.clang-format` and a wholesale reformat would bury every
future diff; `make format FORMAT_BASE=origin/main` shows what a branch owes.

## Status and roadmap

Implemented and tested: everything in the table above, for groups of order
below `2^64`.  Every solver verifies its answer before returning it.  The
multi-precision layer ([`ca_wide.h`](include/cryptanalysis/ca_wide.h))
extends `(Z/pZ)^*`, `E(F_p)`, Pohlig-Hellman and the interval/rho solvers
to primes and orders up to `2^256` (see the note above); its known-answer
tests (`tests/test_wide256.c`) cover 128-, 192- and 256-bit groups,
secp256k1 and P-256.

The GPU backend ships the kernel, the host driver, the CLI and benchmark
integration, and a Rust driver. It is verified by compiling to a real cubin
for sm_70 through sm_90 and by running the identical kernel body through the
host emulator; **it has not yet been run on a physical GPU**, because this
development container has neither a device nor a complete CUDA toolkit. See
the end of [docs/GPU.md](docs/GPU.md) for exactly what that means.

Not implemented (documented in `docs/ALGORITHMS.md`): the number field
sieve (the state of the art for `F_p` above ~100 bits), and index calculus on
curves over extension fields (Semaev/Gaudry/Diem summation polynomials,
which need Groebner-basis machinery and do not beat rho at any
cryptographic size).  The `d | p+1` case of Cheon's attack **is** implemented
(`ca_cheon_solve_p_plus_1`, `src/cheon.c`); deferred work is tracked in
[`docs/DEFERRED.md`](docs/DEFERRED.md).  The group
interface is the extension point for all of these.  Multi-precision moduli
up to `2^256` now exist in [`ca_wide.h`](include/cryptanalysis/ca_wide.h)
(above); Cheon, precomputation, GLV dispatch, index calculus and the
GPU/distributed backends remain 64-bit only.  The language bindings wrap the
wide layer (`bindings/rust/cryptanalysis/src/wide.rs`,
`bindings/go/wide256.go`, `bindings/python/cryptanalysis/wide.py`).

## License

MIT, see [LICENSE](LICENSE); third-party code and patches keep their own licences, listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md). To report a vulnerability, and for the acceptable-use and dual-use policy, see [SECURITY.md](SECURITY.md).

## Verified Boolean solver comparisons

See [the Gröbner comparison protocol](groebner_compare/README.md) for the bounded
Boolean worker runner, independent basis certificates, learn/apply fallback
accounting, and immutable diagnostic receipts. These are solver-stage controls;
no full-DLP speedup or research-state transition is implied.
