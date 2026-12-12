import Mathlib

/-!
# Lane 5: the prescribed-target quotient lift

This is the central linear-algebra lemma used by the pinned quotient nullspace
decoder.  It is deliberately not a theorem about ECDLP complexity, decoder
running time, the Frobenius--Stickelberger determinant, or the empirical panel.
Those remain outside the formal proof map.
-/

open scoped BigOperators

namespace Lane5PQND

variable {K : Type*} [Field K] {n B : ℕ}

/-- If a coefficient vector is a dependency after projection to
`F^n / span{w}`, then it lifts to a dependency on `span{w}` with the displayed
target coefficient.  The statement keeps the exceptional coordinate `l = j`
and the hypothesis `w j ≠ 0` explicit. -/
theorem quotient_dependency_lifts
    (w : Fin n → K) (v : Fin B → Fin n → K) (c : Fin B → K)
    (j : Fin n) (hj : w j ≠ 0)
    (h : ∀ l : Fin n, l ≠ j →
      ∑ i, c i * (v i l - (w l / w j) * v i j) = 0) :
    ∀ l : Fin n,
      ∑ i, c i * v i l = ((∑ i, c i * v i j) / w j) * w l := by
  intro l
  by_cases hl : l = j
  · subst l
    field_simp [hj]
  · have h0 := h l hl
    have h1 :
        (∑ i, c i * v i l) - (w l / w j) * (∑ i, c i * v i j) = 0 := by
      calc
        (∑ i, c i * v i l) - (w l / w j) * (∑ i, c i * v i j) =
            ∑ i, (c i * v i l - (w l / w j) * (c i * v i j)) := by
              rw [Finset.mul_sum, ← Finset.sum_sub_distrib]
        _ = ∑ i, c i * (v i l - (w l / w j) * v i j) := by
              apply Finset.sum_congr rfl
              intro i _hi
              ring
        _ = 0 := h0
    have h2 : ∑ i, c i * v i l = (w l / w j) * (∑ i, c i * v i j) :=
      sub_eq_zero.mp h1
    rw [h2]
    field_simp [hj]

#print axioms quotient_dependency_lifts

end Lane5PQND
