import Mathlib

/-!
# Lane 5 successor: projective two-coordinate collision normalization

These lemmas cover only the two nonzero-window cases used by the frozen
`p=1, ell=2` projective Stern arm. They do not prove full Stern completeness,
minimum-weight decoding, pivot-reuse correctness, empirical costs, or any ECDLP
statement. The parent quotient-lift theorem remains in lane 5 `PQND.lean`.
-/

namespace Lane5PQNDNext

variable {K : Type*} [Field K]

/-- Equal normalized two-coordinate keys with nonzero first coordinates imply
that the original window vectors are proportional by a nonzero scalar. -/
theorem projective_key_collision_first_nonzero
    (a0 a1 b0 b1 : K) (ha : a0 ≠ 0) (hb : b0 ≠ 0)
    (h : a1 / a0 = b1 / b0) :
    ∃ c : K, c ≠ 0 ∧ b0 = c * a0 ∧ b1 = c * a1 := by
  refine ⟨b0 / a0, div_ne_zero hb ha, ?_, ?_⟩
  · field_simp [ha]
  · field_simp [ha, hb] at h ⊢
    linear_combination -h

/-- Equal normalized keys in the zero-first/nonzero-second case likewise give
a nonzero proportionality scalar. -/
theorem projective_key_collision_first_zero
    (a0 a1 b0 b1 : K) (ha0 : a0 = 0) (hb0 : b0 = 0)
    (ha1 : a1 ≠ 0) (hb1 : b1 ≠ 0) :
    ∃ c : K, c ≠ 0 ∧ b0 = c * a0 ∧ b1 = c * a1 := by
  refine ⟨b1 / a1, div_ne_zero hb1 ha1, ?_, ?_⟩
  · simp [ha0, hb0]
  · field_simp [ha1]

#print axioms projective_key_collision_first_nonzero
#print axioms projective_key_collision_first_zero

end Lane5PQNDNext
