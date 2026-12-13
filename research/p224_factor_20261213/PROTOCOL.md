# P-224 factor test

[pcc:unverified] Draft #2773 stacked on d5800057e. Reuse #2758
pinned smooth equation and contacts and #2768 prime certificate.
No sampling. Inspect y=0 through 255 in ascending order. Select the
first fiber where gcd with X^p−X has degree two and the remaining
quadratic is irreducible. Take the two conjugate points P and P'
on this quadratic. Check D=P−P' is nonzero and nD=0 for the
standard prime P-224 order n. Abort on failure. Check the base
contact at m and m/q. Verify qn > (2·2^112 + |t|)^3 exactly
with t=n−p−1. Compare against a reduced modulus as a negative
control. Reject split extension and off-curve inputs. Check
quadratic arithmetic and a small curve independently. No claims
of multiplicity from a single factor.
