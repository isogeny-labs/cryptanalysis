#!/usr/bin/env bash
#
# Exercise every `ca` subcommand and check the answers that are known in
# closed form.
#
# The point is coverage, not speed: if a public header gains a function that no
# command reaches, this script is where that shows up. Every command in
# `ca`'s usage text must appear here, and the assertions are chosen so a wrong
# answer fails rather than merely a crash.
#
# Usage: scripts/cli_smoke.sh [path-to-ca]   (default: build/ca)
set -euo pipefail

CA=${1:-build/ca}
if [ ! -x "$CA" ]; then
  echo "no ca binary at $CA — build it first (cmake --build build --target ca)" >&2
  exit 2
fi

fail=0
checks=0

# Assert that running `ca $*` succeeds and its output contains a string. The
# expected string is the first argument.
want() {
  local expect=$1
  shift
  checks=$((checks + 1))
  local out
  if ! out=$("$CA" "$@" 2>&1); then
    printf 'FAIL (exit) %s\n  %s\n' "$*" "$out" >&2
    fail=$((fail + 1))
    return
  fi
  case $out in
  *"$expect"*) : ;;
  *)
    printf 'FAIL %s\n  wanted: %s\n  got:    %s\n' "$*" "$expect" "$out" >&2
    fail=$((fail + 1))
    ;;
  esac
}

# Assert that `ca $*` reports "no such object" — exit status 1 with the given
# string in its output. The CLI distinguishes three outcomes: 0 for an answer,
# 1 for a well-posed question whose answer is "there is none" (not invertible,
# not a square, not on the curve), and 2 for a malformed invocation.
want_no() {
  local expect=$1
  shift
  checks=$((checks + 1))
  local out rc=0
  out=$("$CA" "$@" 2>&1) || rc=$?
  if [ "$rc" -ne 1 ]; then
    printf 'FAIL (wanted exit 1, got %d) %s\n  %s\n' "$rc" "$*" "$out" >&2
    fail=$((fail + 1))
    return
  fi
  case $out in
  *"$expect"*) : ;;
  *)
    printf 'FAIL %s\n  wanted: %s\n  got:    %s\n' "$*" "$expect" "$out" >&2
    fail=$((fail + 1))
    ;;
  esac
}

# Assert that `ca $*` exits non-zero. Used for the refusals that matter.
want_fail() {
  checks=$((checks + 1))
  if "$CA" "$@" >/dev/null 2>&1; then
    printf 'FAIL (expected non-zero exit) %s\n' "$*" >&2
    fail=$((fail + 1))
  fi
}

# Malformed options must fail before any solver work starts.
want_bad() {
  local expect=$1
  shift
  checks=$((checks + 1))
  local out rc=0
  out=$("$CA" "$@" 2>&1) || rc=$?
  if [ "$rc" -ne 2 ] || [[ "$out" != *"$expect"* ]]; then
    printf 'FAIL (wanted exit 2 and %s, got %d) %s\n  %s\n' "$expect" "$rc" "$*" "$out" >&2
    fail=$((fail + 1))
  fi
}

# ── information ─────────────────────────────────────────────────────────────
want '"version"' version
want '"cuda_compiled"' gpu-info

# ── number theory (ca_modarith.h) ───────────────────────────────────────────
# 3^100 mod 1000003, cross-checked against Python: 189751.
want '"result":"189751"' num powmod --base 3 --exp 100 --mod 1000003
# 2 is invertible mod 1000003 and 2 * 500002 = 1000004 = 1 (mod 1000003).
want '"result":"500002"' num invmod --a 2 --mod 1000003
# 6 is not invertible mod 9: gcd is 3.
want_no '"invertible":false' num invmod --a 6 --mod 9
want '"result":"6"' num gcd --a 24 --b 42
want '"result":"1000","exact":true' num isqrt --n 1000000
want '"exact":false' num isqrt --n 1000001
want '"result":"100"' num iroot --n 1000000 --k 3
# 4 is a square mod 1000003; its roots are +/-2, and -2 = 1000001.
want '"square":true' num sqrtmod --a 4 --p 1000003
want '"result":-1' num legendre --a 5 --p 1000003
want '"result":1' num legendre --a 4 --p 1000003
# x = 2 mod 3, x = 3 mod 5  =>  x = 8 mod 15.
want '"result":"8","modulus":"15"' num crt --r1 2 --m1 3 --r2 3 --m2 5
want_fail num crt --r1 1 --m1 4 --r2 1 --m2 6   # moduli not coprime
want '"result":"1000003"' num next-prime --n 1000000
# 1000003 is prime, so a primitive root has order p-1.
want '"order":"1000002"' num primitive-root --p 1000003
# pi(1000) = 168, first prime 2, last 997.
want '"count":168' num sieve --bound 1000
want '"last":997' num sieve --bound 1000
# The Montgomery domain must agree with schoolbook arithmetic on every op.
want '"agree":true' num mont --p 1000003 --a 12345 --b 67890
want '"agree":true' num mont --p 2147483647 --a 123456789 --b 987654321
want_fail num mont --p 1000004                   # even modulus
want_fail num mont --p 1                          # below the Montgomery floor
want_fail num mont --p 0                          # would divide by zero
want_fail num powmod --base 3 --exp 4 --mod 1     # degenerate modulus
# m1 * m2 must not wrap: the result is reduced against it, so a wrapped modulus
# would be printed alongside an answer not taken modulo it.
want_fail num crt --r1 1 --m1 18446744073709551557 --r2 1 --m2 3
want_fail num sieve --bound 99999999999           # would be an absurd allocation
want_fail num nonsense

# ── factorisation and primality ─────────────────────────────────────────────
want '"is_prime":true' prime 1000003
want '"is_prime":false' prime 1000001
# 2^32 - 1 = 3 * 5 * 17 * 257 * 65537.
want '65537' factor 4294967295

# ── groups (ca_group.h) ─────────────────────────────────────────────────────
ZP=(--group zp --p 1000003 --order 1000002)
want '"order":"1000002"' group generator "${ZP[@]}"
# 2^100 mod 1000003 = 253109, so the group's scalar multiple must agree with
# `num powmod` — the same computation through two different abstractions.
want '"result":"253109"' group exp "${ZP[@]}" --elem 2 --k 100
want '"result":"253109"' num powmod --base 2 --exp 100 --mod 1000003
want '"result":"2"' group div "${ZP[@]}" --a 6 --b 3
want '"divides_group_order":true' group order "${ZP[@]}" --elem 2
want '"exponent"' group random "${ZP[@]}" --seed 7
want_bad 'Zp element must be an unsigned integer' group exp "${ZP[@]}" --elem 2junk --k 1
want_bad 'element coordinate is not an unsigned integer' group exp "${ZP[@]}" --elem -2 --k 1
want_bad 'element coordinate exceeds uint64 range' group exp "${ZP[@]}" --elem 18446744073709551616 --k 1

EC=(--group ec --p 1000003 --a 2 --b 3)
want_bad 'element coordinate is not an unsigned integer' group exp "${EC[@]}" --elem 1, --k 1
want_bad 'EC element must be x,y or inf' group exp "${EC[@]}" --elem 1,2junk --k 1
want_bad 'element coordinate exceeds uint64 range' group exp "${EC[@]}" --elem 1,18446744073709551616 --k 1
want '"order":999708' ec-order --p 1000003 --a 2 --b 3
# x = 5 is not the x of a point of this curve; some x is, and the command must
# distinguish the two cases rather than guessing.
want_no '"on_curve":false' group lift-x "${EC[@]}" --x 5
lifted=0
for x in $(seq 1 40); do
  if "$CA" group lift-x "${EC[@]}" --x "$x" >/dev/null 2>&1; then
    want '"on_curve":true' group lift-x "${EC[@]}" --x "$x"
    lifted=1
    break
  fi
done
checks=$((checks + 1))
if [ "$lifted" -ne 1 ]; then
  echo 'FAIL no x in 1..40 lifted to a curve point' >&2
  fail=$((fail + 1))
fi
want_fail group lift-x "${ZP[@]}" --x 5           # lift-x is EC-only
want_fail group nonsense "${ZP[@]}"

# ── key generation and the solvers ──────────────────────────────────────────
want '"h"' gen "${ZP[@]}" --x 123456 --seed 1
for alg in bsgs rho kangaroo grumpy dlog; do
  # x = 123456 is planted; every algorithm must find exactly it.
  want '"x":123456' solve --alg "$alg" "${ZP[@]}" --g 858101 \
    --h "$("$CA" group exp "${ZP[@]}" --elem 858101 --k 123456 | sed 's/.*"\([0-9]*\)".*/\1/')" \
    --lo 0 --hi 1000002 --seed 1
done
# The public algorithm commands share the solver implementation and result
# contract with `solve --alg`, including exact scalar recovery.
want '"x":123456' bsgs "${ZP[@]}" --g 858101 \
  --h "$("$CA" group exp "${ZP[@]}" --elem 858101 --k 123456 | sed 's/.*"\([0-9]*\)".*/\1/')"
want '"x":123456' rho "${ZP[@]}" --g 858101 \
  --h "$("$CA" group exp "${ZP[@]}" --elem 858101 --k 123456 | sed 's/.*"\([0-9]*\)".*/\1/')" \
  --seed 1
rho_tmp=$(mktemp -d)
RHO=(rho --group zp --p 1019 --order 509 --g 4 --h 818 --seed 1984 \
  --dp-bits 0 --walks 4 --state-dir "$rho_tmp" --verbose --progress-every 1)
want_no '"status":"limit reached"' "${RHO[@]}" --max-ops 20
want '"x":177' "${RHO[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$rho_tmp/manifest.json" ] || [ ! -s "$rho_tmp/rho.dp" ] || \
   [ ! -s "$rho_tmp/rho.dp.progress.json" ] || [ ! -s "$rho_tmp/result.json" ]; then
  printf 'FAIL: rho checkpoint artifacts missing\n' >&2
  fail=$((fail + 1))
fi
want_bad 'run manifest does not match' rho --group zp --p 1019 --order 509 \
  --g 4 --h 818 --seed 1985 --dp-bits 0 --walks 4 --state-dir "$rho_tmp" --resume
want_bad 'live progress and resumable state require --alg' \
  solve --alg unsupported --group zp --p 1019 --order 509 --g 4 --h 818 --state-dir "$rho_tmp"
rm -rf "$rho_tmp"
precomp_tmp=$(mktemp -d)
PRECOMP=(solve --alg precomp --group zp --p 1019 --order 509 --g 4 --h 818 \
  --seed 17 --table 64 --state-dir "$precomp_tmp")
want '"x":177' "${PRECOMP[@]}"
want '"x":177' "${PRECOMP[@]}" --resume
checks=$((checks + 1))
if [ ! -s "$precomp_tmp/precomp.table.ckpt" ] || \
   [ ! -s "$precomp_tmp/precomp.online.ckpt" ] || \
   [ ! -s "$precomp_tmp/result.json" ]; then
  printf 'FAIL: precomp checkpoint artifacts missing\n' >&2
  fail=$((fail + 1))
fi
rm -rf "$precomp_tmp"
bsgs_tmp=$(mktemp -d)
BSGS=(bsgs "${ZP[@]}" --g 858101 --h 218146 --lo 0 --hi 1000001 \
  --state-dir "$bsgs_tmp" --verbose --progress-every 1)
want_no '"status":"limit reached"' "${BSGS[@]}" --max-ops 100
want '"x":123456' "${BSGS[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$bsgs_tmp/manifest.json" ] || [ ! -s "$bsgs_tmp/bsgs.ckpt" ] || \
   [ ! -s "$bsgs_tmp/bsgs.ckpt.progress.json" ] || [ ! -s "$bsgs_tmp/result.json" ]; then
  printf 'FAIL: bsgs checkpoint artifacts missing\n' >&2
  fail=$((fail + 1))
fi
want_bad 'run manifest does not match' bsgs "${ZP[@]}" --g 858101 --h 218146 \
  --lo 0 --hi 1000001 --table 17 --state-dir "$bsgs_tmp" --resume
rm -rf "$bsgs_tmp"
grumpy_tmp=$(mktemp -d)
GRUMPY=(grumpy --group zp --p 1019 --order 509 --g 4 --h 818 \
  --lo 0 --hi 508 --state-dir "$grumpy_tmp" --verbose --progress-every 1)
want_no '"status":"limit reached"' "${GRUMPY[@]}" --max-ops 20
want '"x":177' "${GRUMPY[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$grumpy_tmp/manifest.json" ] || [ ! -s "$grumpy_tmp/grumpy.ckpt" ] || \
   [ ! -s "$grumpy_tmp/grumpy.ckpt.progress.json" ] || [ ! -s "$grumpy_tmp/result.json" ]; then
  printf 'FAIL: grumpy checkpoint artifacts missing\n' >&2
  fail=$((fail + 1))
fi
want_bad 'run manifest does not match' grumpy --group zp --p 1019 --order 509 \
  --g 4 --h 818 --lo 0 --hi 507 --state-dir "$grumpy_tmp" --resume
rm -rf "$grumpy_tmp"
kangaroo_tmp=$(mktemp -d)
KANGAROO=(kangaroo --group zp --p 1019 --order 509 --g 4 --h 818 \
  --lo 0 --hi 508 --seed 17 --dp-bits 0 --herd 2 \
  --state-dir "$kangaroo_tmp" --verbose --progress-every 1)
want_no '"status":"limit reached"' "${KANGAROO[@]}" --max-ops 40
want '"x":177' "${KANGAROO[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$kangaroo_tmp/manifest.json" ] || [ ! -s "$kangaroo_tmp/kangaroo.ckpt" ] || \
   [ ! -s "$kangaroo_tmp/kangaroo.ckpt.progress.json" ] || \
   [ ! -s "$kangaroo_tmp/result.json" ]; then
  printf 'FAIL: kangaroo checkpoint artifacts missing\n' >&2
  fail=$((fail + 1))
fi
want_bad 'run manifest does not match' kangaroo --group zp --p 1019 --order 509 \
  --g 4 --h 818 --lo 0 --hi 507 --seed 17 --dp-bits 0 --herd 2 \
  --state-dir "$kangaroo_tmp" --resume
rm -rf "$kangaroo_tmp"
kangaroo_s3_test=$(mktemp -d)
mkdir "$kangaroo_s3_test/bin" "$kangaroo_s3_test/remote"
cat > "$kangaroo_s3_test/bin/aws" <<'AWS'
#!/usr/bin/env bash
set -euo pipefail
src=$3 dst=$4
if [[ $src == s3://* ]]; then src=$CA_TEST_S3_ROOT; fi
if [[ $dst == s3://* ]]; then dst=$CA_TEST_S3_ROOT; fi
mkdir -p "$dst"
if compgen -G "$src/*" >/dev/null; then cp "$src/"* "$dst/"; fi
AWS
chmod +x "$kangaroo_s3_test/bin/aws"
KANGAROO_S3=(kangaroo --group zp --p 1019 --order 509 --g 4 --h 818 \
  --lo 0 --hi 508 --seed 17 --dp-bits 0 --herd 2 \
  --state-dir "$kangaroo_s3_test/local" --s3-uri s3://test/kangaroo --sync-every 1)
PATH="$kangaroo_s3_test/bin:$PATH" CA_TEST_S3_ROOT="$kangaroo_s3_test/remote" \
  want_no '"status":"limit reached"' "${KANGAROO_S3[@]}" --max-ops 40
rm -rf "$kangaroo_s3_test/local"
PATH="$kangaroo_s3_test/bin:$PATH" CA_TEST_S3_ROOT="$kangaroo_s3_test/remote" \
  want '"x":177' "${KANGAROO_S3[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$kangaroo_s3_test/remote/kangaroo.ckpt" ] || \
   ! grep -q '"x":177' "$kangaroo_s3_test/remote/result.json"; then
  printf 'FAIL: kangaroo S3 mirror/restore artifacts missing\n' >&2
  fail=$((fail + 1))
fi
rm -f "$kangaroo_s3_test/remote/"*
BSGS_S3=(bsgs "${ZP[@]}" --g 858101 --h 218146 --lo 0 --hi 1000001 \
  --state-dir "$kangaroo_s3_test/bsgs-local" --s3-uri s3://test/bsgs --sync-every 1)
PATH="$kangaroo_s3_test/bin:$PATH" CA_TEST_S3_ROOT="$kangaroo_s3_test/remote" \
  want_no '"status":"limit reached"' "${BSGS_S3[@]}" --max-ops 100
rm -rf "$kangaroo_s3_test/bsgs-local"
PATH="$kangaroo_s3_test/bin:$PATH" CA_TEST_S3_ROOT="$kangaroo_s3_test/remote" \
  want '"x":123456' "${BSGS_S3[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$kangaroo_s3_test/remote/bsgs.ckpt" ] || \
   ! grep -q '"x":123456' "$kangaroo_s3_test/remote/result.json"; then
  printf 'FAIL: bsgs S3 mirror/restore artifacts missing\n' >&2
  fail=$((fail + 1))
fi
want_fail bsgs --alg rho "${ZP[@]}" --g 858101 --h 123456
want_fail rho --curve unknown
want_fail rho --curve ecc2k130 --backend unknown
want_fail rho --curve ecc2k130 --backend metal --kat fixture
want '"x":123456' solve --alg gpu-rho "${ZP[@]}" --g 858101 \
  --h "$("$CA" group exp "${ZP[@]}" --elem 858101 --k 123456 | sed 's/.*"\([0-9]*\)".*/\1/')" \
  --seed 1
gpu_tmp=$(mktemp -d)
GPU_RHO=(solve --alg gpu-rho "${ZP[@]}" --g 858101 --h 218146 \
  --backend emulate --seed 3 --blocks 1 --tpb 4 --steps 16 --dp-bits 2 \
  --state-dir "$gpu_tmp" --verbose --progress-every 1)
want_no '"status":"limit reached"' "${GPU_RHO[@]}" --max-ops 1000
want '"x":123456' "${GPU_RHO[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$gpu_tmp/gpu-rho.dp" ] || \
   [ ! -s "$gpu_tmp/gpu-rho.dp.progress.json" ] || \
   ! grep -q '"x":123456' "$gpu_tmp/result.json"; then
  printf 'FAIL: GPU rho checkpoint artifacts missing\n' >&2
  fail=$((fail + 1))
fi
want_bad 'run manifest does not match' solve --alg gpu-rho "${ZP[@]}" \
  --g 858101 --h 218146 --backend emulate --seed 4 --blocks 1 --tpb 4 \
  --steps 16 --dp-bits 2 --state-dir "$gpu_tmp" --resume
printf X >> "$gpu_tmp/gpu-rho.dp"
cp "$gpu_tmp/gpu-rho.dp" "$gpu_tmp/corrupt-copy"
want_no 'checkpoint is damaged or incompatible' "${GPU_RHO[@]}" \
  --max-ops 100000 --resume
checks=$((checks + 1))
if ! cmp -s "$gpu_tmp/gpu-rho.dp" "$gpu_tmp/corrupt-copy"; then
  printf 'FAIL: invalid GPU rho checkpoint was overwritten\n' >&2
  fail=$((fail + 1))
fi
rm -rf "$gpu_tmp"
want_fail solve --alg dlog --group zp --p 12x34    # malformed number

# Bernstein-Lange precomputation (ca_precomp.h).  The method needs a base that
# generates the whole group, so work in the prime-order subgroup (order 166667,
# where 1000002 = 2 * 3 * 166667): g^6 is such a base.  Plant x = 12345 and
# solve it online against the precomputed table.
PSUB=(--group zp --p 1000003 --order 166667)
PBASE=$("$CA" group exp "${ZP[@]}" --elem 858101 --k 6 | sed 's/.*"\([0-9]*\)".*/\1/')
PH=$("$CA" group exp "${PSUB[@]}" --elem "$PBASE" --k 12345 | sed 's/.*"\([0-9]*\)".*/\1/')
want '"precomp_ops"' solve --alg precomp "${PSUB[@]}" --g "$PBASE" --h "$PH" --seed 1
want '"x":12345' solve --alg precomp "${PSUB[@]}" --g "$PBASE" --h "$PH" --seed 1

# Curve-aware dispatch (ca_curve.h): the GLV endomorphism families are
# detected from name or parameters, and solve --alg glv folds the rho walk.
want '"endomorphism":"j0"' curve --name glv-j0-26
want '"endomorphism":"j1728"' curve --name glv-j1728-26
want '"endomorphism":"none"' curve --name generic-26
want '"aut_order":6' curve --group ec --p 67108933 --a 0 --b 7 --order 16773703
want '"curves"' curve --list
want_no '"status":"not found"' curve --name no-such-curve
CJ0=(--group ec --p 67108933 --a 0 --b 7 --order 16773703)
GJ0=$("$CA" group generator "${CJ0[@]}" | sed 's/.*"generator":"\([^"]*\)".*/\1/')
HJ0=$("$CA" group exp "${CJ0[@]}" --elem "$GJ0" --k 424242 | sed 's/.*"result":"\([^"]*\)".*/\1/')
want '"x":424242' solve --alg glv "${CJ0[@]}" --g "$GJ0" --h "$HJ0" --seed 3
want '"endomorphism":"j0"' solve --alg glv "${CJ0[@]}" --g "$GJ0" --h "$HJ0" --seed 3
glv_tmp=$(mktemp -d)
GLV=(solve --alg glv "${CJ0[@]}" --g "$GJ0" --h "$HJ0" --seed 3 \
  --state-dir "$glv_tmp" --verbose --progress-every 1)
want_no '"status":"limit reached"' "${GLV[@]}" --max-ops 750
want '"x":424242' "${GLV[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$glv_tmp/glv.ckpt" ] || [ ! -s "$glv_tmp/glv.ckpt.progress.json" ] || \
   ! grep -q '"x":424242' "$glv_tmp/result.json"; then
  printf 'FAIL: GLV checkpoint artifacts missing\n' >&2
  fail=$((fail + 1))
fi
cold_glv=$(
  "$CA" solve --alg glv "${CJ0[@]}" --g "$GJ0" --h "$HJ0" --seed 3 --max-ops 100000
)
cold_steps=$(printf '%s\n' "$cold_glv" | sed 's/.*"iterations":\([0-9]*\).*/\1/')
resumed_steps=$(sed 's/.*"iterations":\([0-9]*\).*/\1/' "$glv_tmp/result.json")
checks=$((checks + 1))
if [ "$cold_steps" != "$resumed_steps" ]; then
  printf 'FAIL: resumed GLV steps differ from uninterrupted walk\n' >&2
  fail=$((fail + 1))
fi
want_bad 'run manifest does not match' solve --alg glv "${CJ0[@]}" \
  --g "$GJ0" --h "$HJ0" --seed 4 --state-dir "$glv_tmp" --resume
printf X >> "$glv_tmp/glv.ckpt"
cp "$glv_tmp/glv.ckpt" "$glv_tmp/corrupt-copy"
want_no 'checkpoint is damaged or incompatible' "${GLV[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if ! cmp -s "$glv_tmp/glv.ckpt" "$glv_tmp/corrupt-copy"; then
  printf 'FAIL: invalid GLV checkpoint was overwritten\n' >&2
  fail=$((fail + 1))
fi
rm -rf "$glv_tmp"
rm -f "$kangaroo_s3_test/remote/"*
GLV_S3=(solve --alg glv "${CJ0[@]}" --g "$GJ0" --h "$HJ0" --seed 3 \
  --state-dir "$kangaroo_s3_test/glv-local" --s3-uri s3://test/glv --sync-every 1)
PATH="$kangaroo_s3_test/bin:$PATH" CA_TEST_S3_ROOT="$kangaroo_s3_test/remote" \
  want_no '"status":"limit reached"' "${GLV_S3[@]}" --max-ops 750
rm -rf "$kangaroo_s3_test/glv-local"
PATH="$kangaroo_s3_test/bin:$PATH" CA_TEST_S3_ROOT="$kangaroo_s3_test/remote" \
  want '"x":424242' "${GLV_S3[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$kangaroo_s3_test/remote/glv.ckpt" ] || \
   ! grep -q '"x":424242' "$kangaroo_s3_test/remote/result.json"; then
  printf 'FAIL: GLV S3 mirror/restore artifacts missing\n' >&2
  fail=$((fail + 1))
fi
rm -f "$kangaroo_s3_test/remote/"*
GPU_S3=(solve --alg gpu-rho "${ZP[@]}" --g 858101 --h 218146 \
  --backend emulate --seed 3 --blocks 1 --tpb 4 --steps 16 --dp-bits 2 \
  --state-dir "$kangaroo_s3_test/gpu-local" --s3-uri s3://test/gpu-rho --sync-every 1)
PATH="$kangaroo_s3_test/bin:$PATH" CA_TEST_S3_ROOT="$kangaroo_s3_test/remote" \
  want_no '"status":"limit reached"' "${GPU_S3[@]}" --max-ops 1000
rm -rf "$kangaroo_s3_test/gpu-local"
PATH="$kangaroo_s3_test/bin:$PATH" CA_TEST_S3_ROOT="$kangaroo_s3_test/remote" \
  want '"x":123456' "${GPU_S3[@]}" --max-ops 100000 --resume
checks=$((checks + 1))
if [ ! -s "$kangaroo_s3_test/remote/gpu-rho.dp" ] || \
   ! grep -q '"x":123456' "$kangaroo_s3_test/remote/result.json"; then
  printf 'FAIL: GPU rho S3 mirror/restore artifacts missing\n' >&2
  fail=$((fail + 1))
fi
rm -rf "$kangaroo_s3_test"

# ── index calculus ──────────────────────────────────────────────────────────
want '"status":"ok"' ic --p 1099511627791 --g 3 --h 123456789 --threads 2
want '"x":69,"check":3' ic --p 101 --g 2 --h 3 --method rexp --B 13 --seed 1 --threads 1
ic_tmp=$(mktemp -d)
want '"status":"ok"' ic --p 1000003 --g 2 --h 123456 --seed 7 --verbose \
  --state-dir "$ic_tmp" --progress-every 1
want '"status":"ok"' ic --p 1000003 --g 2 --h 123456 --seed 7 --verbose \
  --state-dir "$ic_tmp" --progress-every 1 --resume
checks=$((checks + 1))
if [ ! -s "$ic_tmp/relations.ckpt" ] || [ ! -s "$ic_tmp/relations.ckpt.precomp" ] || \
   [ ! -s "$ic_tmp/progress.json" ]; then
  printf 'FAIL: ic checkpoint artifacts missing\n' >&2
  fail=$((fail + 1))
fi
# A remote copy must never replace a local run's mismatched identity.
ic_s3_test=$(mktemp -d)
mkdir "$ic_s3_test/bin" "$ic_s3_test/local"
cat > "$ic_s3_test/bin/aws" <<'AWS'
#!/usr/bin/env bash
set -euo pipefail
touch "$CA_TEST_S3_CALLED"
if [[ $3 == s3://* ]]; then
  cp "$CA_TEST_S3_FIXTURE/"* "$4/"
fi
AWS
chmod +x "$ic_s3_test/bin/aws"
printf 'another run\n' > "$ic_s3_test/local/manifest.json"
cp "$ic_s3_test/local/manifest.json" "$ic_s3_test/original-manifest"
PATH="$ic_s3_test/bin:$PATH" CA_TEST_S3_FIXTURE="$ic_tmp" \
  CA_TEST_S3_CALLED="$ic_s3_test/called" \
  want_bad 'run manifest does not match these arguments' \
  ic --p 1000003 --g 2 --h 123456 --seed 7 --resume \
  --state-dir "$ic_s3_test/local" --s3-uri s3://test/checkpoint
checks=$((checks + 1))
if [ -e "$ic_s3_test/called" ] || \
   ! cmp -s "$ic_s3_test/original-manifest" "$ic_s3_test/local/manifest.json"; then
  printf 'FAIL: mismatched local manifest was exposed to S3 restore\n' >&2
  fail=$((fail + 1))
fi
rm "$ic_s3_test/local/manifest.json"
printf 'preserve\n' > "$ic_s3_test/local/unrelated"
PATH="$ic_s3_test/bin:$PATH" CA_TEST_S3_FIXTURE="$ic_tmp" \
  CA_TEST_S3_CALLED="$ic_s3_test/called" \
  want_bad 'nonempty directory without a run manifest' \
  ic --p 1000003 --g 2 --h 123456 --seed 7 --resume \
  --state-dir "$ic_s3_test/local" --s3-uri s3://test/checkpoint
checks=$((checks + 1))
if [ -e "$ic_s3_test/called" ] || [ -e "$ic_s3_test/local/manifest.json" ]; then
  printf 'FAIL: unidentified local files were exposed to S3 restore\n' >&2
  fail=$((fail + 1))
fi
rm "$ic_s3_test/local/unrelated"
PATH="$ic_s3_test/bin:$PATH" CA_TEST_S3_FIXTURE="$ic_tmp" \
  CA_TEST_S3_CALLED="$ic_s3_test/called" \
  want '"status":"ok"' ic --p 1000003 --g 2 --h 123456 --seed 7 --resume \
  --state-dir "$ic_s3_test/local" --s3-uri s3://test/checkpoint
rm -rf "$ic_tmp" "$ic_s3_test"
rexp_tmp=$(mktemp -d)
REXP=(ic --p 101 --g 2 --h 3 --method rexp --B 13 --seed 1 --threads 1 \
  --state-dir "$rexp_tmp" --progress-every 1)
want '"x":69,"check":3' "${REXP[@]}"
want '"x":69,"check":3' "${REXP[@]}" --resume
checks=$((checks + 1))
if [ ! -s "$rexp_tmp/relations.ckpt" ] || [ ! -s "$rexp_tmp/relations.ckpt.precomp" ]; then
  printf 'FAIL: rexp checkpoint artifacts missing\n' >&2
  fail=$((fail + 1))
fi
rm -rf "$rexp_tmp"
want_bad '--max-relation-tries requires --method rexp' \
  ic --p 101 --g 2 --h 3 --method lsieve --max-relation-tries 1
want_bad '--method must be lsieve or rexp' ic --p 101 --g 2 --h 3 --method unknown
want_bad 'option requires a value' ic --p 101 --g 2 --h 3 --method
want_bad 'option value exceeds uint32 range' ic --p 101 --g 2 --h 3 --B 4294967296
want_bad 'option value must be nonnegative' ic --p -101 --g 2 --h 3
want_bad 'option value is not a valid uint64 integer' ic --p 18446744073709551616 --g 2 --h 3

# ── Cheon's attack ──────────────────────────────────────────────────────────
# Cheon needs a *prime* group order, so work in the prime-order subgroup:
# 1000002 = 2 * 3 * 166667, and g^6 generates the subgroup of order 166667.
# Then d = 2 divides q - 1 = 166666 = 2 * 83333.
SUBG=$("$CA" group exp "${ZP[@]}" --elem 858101 --k 6 | sed 's/.*"\([0-9]*\)".*/\1/')
want '"status":"ok"' cheon --group zp --p 1000003 --order 166667 --g "$SUBG" --d 2 --alpha 4242

# ── the distributed protocol ────────────────────────────────────────────────
# The job document is the whole agreement between participants, so the smoke
# test covers minting one, refusing a malformed one, and walking it: `work`
# with no --coordinator walks alone, which is the same code path a fleet
# runs, minus the socket.
H=$("$CA" group exp "${ZP[@]}" --elem 858101 --k 123456 | sed 's/.*"\([0-9]*\)".*/\1/')
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

want '"job_id"' coord-job "${ZP[@]}" --g 858101 --h "$H" --dp-bits 4 --unit-size 64 \
  --seed 42 --out "$tmp/job.txt"
want_fail coord-job "${ZP[@]}" --g 858101            # --h is required
want_fail coord-job "${ZP[@]}" --g 858101 --h "$H" --r 2   # r must be in [4, 4096]

# The same job twice is the same id: that is what lets two agents agree
# without exchanging anything.
first=$("$CA" coord-job "${ZP[@]}" --g 858101 --h "$H" --dp-bits 4 --unit-size 64 --seed 42)
second=$("$CA" coord-job "${ZP[@]}" --g 858101 --h "$H" --dp-bits 4 --unit-size 64 --seed 42)
checks=$((checks + 1))
if [ "$first" != "$second" ]; then
  printf 'FAIL: the same job minted two different ids\n' >&2
  fail=$((fail + 1))
fi

want '"x":123456' work --job "$tmp/job.txt" --node solo --threads 2 --max-seconds 60

# Sharding: the count rides in the document, so it changes the id, and a
# document that declares it says so.
sharded=$("$CA" coord-job "${ZP[@]}" --g 858101 --h "$H" --dp-bits 4 --unit-size 64 --seed 42 --shards 4)
checks=$((checks + 1))
if [ "$sharded" = "$first" ]; then
  printf 'FAIL: --shards did not change the job id\n' >&2
  fail=$((fail + 1))
fi
want 'sh=4' coord-job "${ZP[@]}" --g 858101 --h "$H" --dp-bits 4 --unit-size 64 --seed 42 --shards 4
want_fail coord-job "${ZP[@]}" --g 858101 --h "$H" --shards 0
want_fail coord-job "${ZP[@]}" --g 858101 --h "$H" --shards 99999
# A sharded job needs one coordinator URL per shard, in shard order; one
# URL for four shards is refused rather than silently under-split.
"$CA" coord-job "${ZP[@]}" --g 858101 --h "$H" --dp-bits 4 --unit-size 64 --seed 42 \
    --shards 4 --out "$tmp/sharded.txt" >/dev/null 2>&1
want_fail work --job "$tmp/sharded.txt" --coordinator http://127.0.0.1:1 --max-seconds 1
# And with no coordinator at all it still walks: sharding is about where
# points are sent, not whether they are found.
want '"shards":4' work --job "$tmp/sharded.txt" --node solo --threads 2 --max-seconds 60
want_fail coord-status --coordinator http://127.0.0.1:1   # nothing is listening

# ── sibling Rust CLI dispatch ───────────────────────────────────────────────
# Direct argv forwarding keeps whitespace and shell metacharacters literal,
# and the child exit status must reach the caller unchanged.
cat >"$tmp/forwarded" <<'SH'
#!/bin/sh
printf '%s\n' "$@"
exit 7
SH
chmod +x "$tmp/forwarded"
checks=$((checks + 1))
rc=0
# shellcheck disable=SC2016  # '$HOME' is deliberately literal: this checks argv forwarding.
out=$(CA_CRYPTO_BIN="$tmp/forwarded" "$CA" crypto 'two words' '$HOME') || rc=$?
if [ "$rc" -ne 7 ] || [ "$out" != $'two words\n$HOME' ]; then
  printf 'FAIL: crypto delegation changed argv or exit status (rc=%d, out=%s)\n' "$rc" "$out" >&2
  fail=$((fail + 1))
fi
export CA_ICX_BIN=/bin/echo
want 'solve-prime --p 271' icx solve-prime --p 271
want 'summation-gb --p 5 --target-x 0 --domain 0 --json' summation-gb --p 5 --target-x 0 --domain 0 --json
unset CA_ICX_BIN
checks=$((checks + 1))
rc=0
out=$(CA_ICX_BIN="$tmp/forwarded" "$CA" summation-gb --domain 'two words') || rc=$?
if [ "$rc" -ne 7 ] || [ "$out" != $'summation-gb\n--domain\ntwo words' ]; then
  printf 'FAIL: summation-gb changed argv or exit status (rc=%d, out=%s)\n' "$rc" "$out" >&2
  fail=$((fail + 1))
fi
export CA_CRAX_BIN=/bin/echo
want 'hash --algorithm sha256' crax hash --algorithm sha256
unset CA_CRAX_BIN
export CA_ISOGENY_WALK_BIN=/bin/echo
want 'verify --dir example' isogeny-walk verify --dir example
unset CA_ISOGENY_WALK_BIN
checks=$((checks + 1))
rc=0
CA_CRYPTO_BIN="$tmp/missing" "$CA" crypto --help >/dev/null 2>&1 || rc=$?
if [ "$rc" -ne 127 ]; then
  printf 'FAIL: missing delegated binary returned %d, expected 127\n' "$rc" >&2
  fail=$((fail + 1))
fi

# ── m4gb: the external Groebner solver, through stub solvers ────────────
# A stub that behaves like M4GB on a one-point system: writes the basis to -o.
cat >"$tmp/solver_m4gb_n8_gf2" <<'SH'
#!/bin/sh
out=""; while [ $# -gt 0 ]; do [ "$1" = "-o" ] && out=$2; shift; done
printf 'X1 + 1\nX0\n^2 + \n' >"$out"
echo '[m4gb]  P lcmdegree=3'
echo 'Total CPU time : 0.01 s'
echo 'Peak memory    : 3 MiB'
SH
# A wider stub that must not be chosen for a 2-variable system.
cp "$tmp/solver_m4gb_n8_gf2" "$tmp/solver_m4gb_n64_gf2"
# A stub that reports the unit ideal the way M4GB does: exit 1, no basis file.
cat >"$tmp/solver_m4gb_n8_gf31" <<'SH'
#!/bin/sh
echo 'Caught exception:' >&2
echo 'contradiction: 1=0' >&2
exit 1
SH
chmod +x "$tmp"/solver_m4gb_n*
# shellcheck disable=SC2016  # '$fieldsize' and '$vars' are M4GB's literal header keywords.
printf '$fieldsize 2\n$vars 2 X\nX0*X1+X1\nX1+1\n' >"$tmp/sys2.in"
# shellcheck disable=SC2016
printf '$fieldsize 31\n$vars 2 X\nX0+1\nX0+2\n' >"$tmp/sys31.in"
want '"solution":{"X1":1,"X0":0}' m4gb --input "$tmp/sys2.in" --bin-dir "$tmp"
want "solver_m4gb_n8_gf2\"" m4gb --input "$tmp/sys2.in" --bin-dir "$tmp"
want '"basis_size":2' m4gb --input "$tmp/sys2.in" --bin-dir "$tmp"
want '"max_degree":3' m4gb --input "$tmp/sys2.in" --bin-dir "$tmp"
want '"unit_ideal":true' m4gb --input "$tmp/sys31.in" --bin-dir "$tmp"
export CA_M4GB_DIR="$tmp"
want '"field":31' m4gb --input "$tmp/sys31.in"
unset CA_M4GB_DIR
want_bad 'no M4GB solver' m4gb --input "$tmp/sys2.in"
want_bad '--input FILE required' m4gb
want_bad 'no solver_m4gb_n<N>_gf2 with N >= 100' m4gb --input "$tmp/sys2.in" --bin-dir "$tmp" --vars 100
want_bad '--format must be default or mqchallenge' m4gb --input "$tmp/sys2.in" --bin-dir "$tmp" --format anf

# ── 64-bit groups (above 2^53, where doubles stop being exact) ──────────────
# A prime-order subgroup of (Z/pZ)^* with p = 2^64 - 3059 and q = (p - 1) / 4,
# and the secret 2^62 - 904 planted near the top of the order (checked in Python:
# g^q = 1 and g^x = h mod p).
p64=18446744073709548557
q64=4611686018427387139
g64=12910664209932258132
h64=7504920991599792976
want '"h":"7504920991599792976"' gen --group zp --p $p64 --order $q64 --x 4611686018427387000 --seed 3
for alg in kangaroo bsgs grumpy; do
  want '"x":4611686018427387000' $alg --group zp --p $p64 --order $q64 --g $g64 --h $h64 \
    --lo 4611686017353645000 --hi 4611686018427387138
done
# #E for y^2 = x^3 + 5x + 5 over a 64-bit prime: 7 * 2635249150157186267.
want '"order":18446744051100303869' ec-order --p 18446744056529682403 --a 5 --b 5
# Counts are 32-bit: an out-of-range value is refused, not truncated.
want_bad 'exceeds uint32 range' rho --group zp --p $p64 --order $q64 --g $g64 --h $h64 \
  --threads 4294967297
want_bad 'exceeds int32 range' kangaroo --group zp --p $p64 --order $q64 --g $g64 --h $h64 \
  --lo 1 --hi 5 --dp-bits 4294967301

# ── wide: numbers up to 2^256 ───────────────────────────────────────────────
k1p=0xfffffffffffffffffffffffffffffffffffffffffffffffffffffffefffffc2f
k1n=0xfffffffffffffffffffffffffffffffebaaedce6af48a03bbfd25e8cd0364141
k1g="0x79be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798,0x483ada7726a3c4655da4fbfc0e1108a8fd17b448a68554199c47d08ffb10d4b8"
# secp256k1 point h = (2^255 + 1000) * G, computed independently; the interval
# solvers recover x = 2^255 + 1000 = this decimal:
x255=57896044618658097711785492504343953926634992332820282019728792003956564820968
lo255=57896044618658097711785492504343953926634992332820282019728792003956564819968
k1h="9323104903608400369497620919537760648912170357990365103312854691013158675178,12496853744678863900549903980103441690960513521742042210037706006265978048853"
# gen on a 128-bit smooth-order prime field reports the group it built.
want '"status":"ok"' wide gen --group zp --p 0xd302d8d87fd531574118980354fb92bb --seed 3
# BSGS and kangaroo find x in a 2^20 window at the top of secp256k1's range.
want "\"x\":\"$x255\"" wide bsgs --group ec --p $k1p --a 0 --b 7 --order $k1n \
  --g "$k1g" --h "$k1h" --lo $lo255 --width 1048576
want "\"x\":\"$x255\"" wide kangaroo --group ec --p $k1p --a 0 --b 7 --order $k1n \
  --g "$k1g" --h "$k1h" --lo $lo255 --width 1048576 --seed 1
# A target outside the interval is reported as not found (exit 1).
want_no '"status":"not found"' wide bsgs --group ec --p $k1p --a 0 --b 7 --order $k1n \
  --g "$k1g" --h "$k1h" --lo 1 --width 1048576
# secp256k1 has 256-bit prime order: Pohlig-Hellman is unsupported there.
want_fail wide dlog --group ec --p $k1p --a 0 --b 7 --order $k1n --g "$k1g" --h "$k1g"
# A bogus subgroup order (does not divide p - 1) is refused.
want_no "does not divide" wide gen --group zp --p 0xd302d8d87fd531574118980354fb92bb --order 100

# ── usage and unknown commands ──────────────────────────────────────────────
want_fail
want_fail not-a-command

printf '%d checks, %d failures\n' "$checks" "$fail"
[ "$fail" -eq 0 ]
