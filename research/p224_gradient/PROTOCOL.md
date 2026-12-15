# Selected P-224 quotient gradient test

[pcc:unverified] Draft #2929 on 9a2538b30. Pin the P-224 basis
and alternate rows of handoff/nist_333_kernel_input.m (SHA-256
48c4eb76510092f7a634adefe3744cc58df4f2fbfd0cbdf45e2379137fd695b4)
and p224_setup in src/finite_field_theta.py (SHA-256
bf5566e3ccce6ea7667f0e2ea3f95021f49f096ed1b387bb2800fc5a5bf60df4).
Verify 27 elements and maximal isotropy. Work in rational coordinates
Y=y/u. Recover projective translations from all nine flexes, require
the cubic identity and translation on a generic point. Normalize
by inversion and order three. Take the unique common invariant
trilinear form. Evaluate all 64 two-torsion triples in the cubic
field. Label characteristic c by c+(11,11,11) in paired bits
using w,w^p as the first two roots. Require exactly the 28 odd
zeros. Compute invariant differentials there. Require a unique
projective identification with the 28 labeled bitangents by
solving all incidence equations at once. Independently check
bitangency on the pinned quartic. Mutate a label and a generator.
Retain any failures before revision. No fitted sign choices.
