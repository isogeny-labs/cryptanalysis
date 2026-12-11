# Amendment A6: correct projective-point reduction

Date: 2026-12-10, after the A5 diagnostic and before any relation outcome rows.

A5 isolated the common rejection to global index 3. The existing
`PlaneCubicPoint::new` canonicalizes `[-12:4:1]` to the projectively equivalent
`[12:-4:-1]`; the lane reducer incorrectly required `Z=1` and therefore rejected
a valid point. A6 replaces that assumption with exact affine reduction
`(X/Z, Y/Z) mod p` for nonzero `Z`, using the prime-field Fermat inverse already
available through `BigUint::modpow`. A zero denominator remains invalid for this
affine factor base. This is a plumbing correctness fix, not a change to the
fixture, mathematical selection rule, sampler, predictions, aliases, costs or
held-out inputs. The earlier selection failures remain retained as failures of
the incorrect reducer, not as mathematical negative yield.
