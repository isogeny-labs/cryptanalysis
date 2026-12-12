# Protocol for the walk-free review algebra controls

The task is to implement reusable Rust controls, replay the Python fixtures, and test coverage, exact evaluation, implicit products, query dependences, and output buffering. All objects are ordinary polynomials and small abstract cyclic groups.

## Frozen workloads

- Replay the previous Python study from its materialized inputs. Match its signed-shell summaries for both existing seeds, 24719 and 95011. Regenerate the two polynomial corpora from the frozen Python producer, including fixed and answer-dependent queries and packed four-value words. Compare exact outputs in the same order with independent Rust routines. Reuse of the old corpus is intentional.
- Extend the cyclic census to deterministic orders 101, 1009, and 8191, weights 1 through 10 and powers of three, and every arity from one through ten. Check image sizes, ordered collisions, maximal multiplicities, and incremental sign-orbit coverage.
- Test exact integer evaluation on the full grid from −3 through 3 in each coordinate. Use one, two, and three variables and individual degrees two, four, and six. For exponent vector a, assign the coefficient ((sum((i+1)*a[i])+sum(a[i]^2)) mod 19)-9. Evaluate against direct checked evaluation. Measure CRT precision, table slots, and canonical serialized length separately from construction and online operation costs.
- Replay the three families of product polynomials over 257, with degrees 4, 8, 16, 32, and 64. Evaluate every output at each field element using a product circuit and dense Horner evaluation. Record multiplication count, depth, retained values, and encoded representation sizes. Extend the same comparison to degree 128, using a larger field as needed for disjoint factors.
- Replay materialized and streamed output reduction on 512, 2048, and 8192 evaluations, then extend to 32768. Compare integer checksums and object-buffer bytes separately from process memory. For timing, alternate execution order on the same inputs and retain every sample.

## Input provenance

The historical Python producer uses CPython 3.12 MT19937, with the existing explicit master seeds and the original stream mapping. Its ordered output is the common input to both languages. The SHA-256 of the materialized input is recorded before the native run. Extended workloads are deterministic integer formulas and use no new randomness.

## Acceptance

Exact equality is required per case and per output. The runner records failures. Durations vary by execution, while exact replay outputs are compared byte-for-byte. These controls study finite coverage, exact arithmetic, and implementation costs. The original monograph benchmarks require its original code and inputs.
