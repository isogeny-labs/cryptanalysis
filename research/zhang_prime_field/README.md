# Zhang prime-field sphere search

Public benchmark implementation for the Curve Smash P-256 profile, following
[Zhang's sphere-search preprint](https://github.com/kzoacn/math/tree/90fe9f2/preprints/Elliptic-Curve-Discrete-Logarithms-in-L-half-Time-December-16-2026).

- `solver.py` takes a challenge point in the published JSON format. It evaluates
  rank-two net weights and recovers the scalar by fixing digits of a nonzero
  sphere sum, then checks the point equation.
- `tate.py` implements Section 5 in a prime field. Newton doubling lifts the
  common Tate family and both ordinate branches. The regular quotient uses a
  finite geometric sum at theta zeros. A specialization helper reconstructs a
  cleared polynomial when the caller supplies its degree bound.
- `gaussian.py` implements Appendix A using rational lattice geometry and
  dyadic accumulation. It uses Voronoi closest-vector descent, half-translate
  doubling, and one-child quadratic-phase recursion via Poisson-transformed
  Gram entries.
- `experiment.py` contains deterministic correctness controls. The P-256
  recovery fixture is generated independently with OpenSSL. The quadratic
  lattice sum is compared to an independently generated high-precision sum.

Run the controls with a Python 3.11+ standard-library environment:

```sh
printf '{}\n' | python3 -B research/zhang_prime_field/experiment.py
```

The sphere solver uses exact enumeration. The signed shell and interval filters
and the lifting and CRT bridge remain open for the fast sphere path. The
controls establish finite behavior only and carry no production score claim.
