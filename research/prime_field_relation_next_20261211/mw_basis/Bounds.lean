import Mathlib

/-!
# Lane 9b successor: conditional two-section coefficient bound

This file formalizes only the elementary consequence of the computed quadratic
height identity `h(mS+nT)=m^2+n^2`.  It does not define elliptic surfaces or
prove that identity, the Shioda pairing, a MW basis, or scalar recovery.
-/

namespace Lane9bMwBasis

variable {V : Type*} [AddCommGroup V]

/-- If the exact height of `mS+nT` is `m²+n²`, then every global two-section
relation is trivial.  The height identity is an explicit hypothesis, not a
formalized geometric computation. -/
theorem no_two_section_relation_of_height_eq_sq_add_sq
    (S T : V) (height : V → ℤ)
    (hzero : height 0 = 0)
    (hheight : ∀ m n : ℤ, height (m • S + n • T) = m ^ 2 + n ^ 2)
    {m n : ℤ} (hrel : m • S + n • T = 0) :
    m = 0 ∧ n = 0 := by
  have hz : height (m • S + n • T) = 0 := by rw [hrel, hzero]
  have hsq : m ^ 2 + n ^ 2 = 0 := by
    rw [← hheight m n]
    exact hz
  constructor <;> nlinarith [sq_nonneg m, sq_nonneg n]

#print axioms no_two_section_relation_of_height_eq_sq_add_sq

end Lane9bMwBasis
