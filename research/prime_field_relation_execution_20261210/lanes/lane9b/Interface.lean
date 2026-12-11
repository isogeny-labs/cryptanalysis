import Mathlib

/-!
# Lane 9b: the linear target-link interface

This file proves only the linear-algebra selector used in the report.  It does
not define elliptic surfaces, specializations, Mordell--Weil groups, or finite
fields, and it does not assert that a geometric target link exists.
-/

namespace Lane9b

variable {F V W : Type*}
variable [Field F] [AddCommGroup V] [Module F V]
variable [AddCommGroup W] [Module F W]

/-- Two solutions of the same consistent inhomogeneous system have the same
scalar when the target column is independent of the auxiliary column space. -/
theorem target_scalar_unique_of_not_mem_range
    (A : V →ₗ[F] W) (b c : W) (k₀ k₁ : F) (x₀ x₁ : V)
    (h₀ : A x₀ + k₀ • b = c) (h₁ : A x₁ + k₁ • b = c)
    (hb : b ∉ LinearMap.range A) : k₀ = k₁ := by
  by_contra hk
  have hsub : k₀ - k₁ ≠ 0 := sub_ne_zero.mpr hk
  have hdiff : A (x₁ - x₀) = (k₀ - k₁) • b := by
    calc
      A (x₁ - x₀) = A x₁ - A x₀ := map_sub A x₁ x₀
      _ = (A x₁ + k₁ • b) - (A x₀ + k₀ • b) + (k₀ • b - k₁ • b) := by
        abel
      _ = (k₀ - k₁) • b := by
        rw [h₁, h₀]
        simp only [sub_self, zero_add, sub_smul]
  have hb_mem : b ∈ LinearMap.range A := by
    refine ⟨(k₀ - k₁)⁻¹ • (x₁ - x₀), ?_⟩
    rw [map_smul, hdiff, smul_smul, inv_mul_cancel₀ hsub, one_smul]
  exact hb hb_mem

/-- If the target column lies in the auxiliary column space, shifting the
scalar by one can be absorbed by a compensating auxiliary vector. -/
theorem target_scalar_add_one_solution_of_mem_range
    (A : V →ₗ[F] W) (b c : W) (k₀ : F) (x₀ : V)
    (h₀ : A x₀ + k₀ • b = c) (hb : b ∈ LinearMap.range A) :
    ∃ x₁ : V, A x₁ + (k₀ + 1) • b = c := by
  rcases hb with ⟨v, hv⟩
  refine ⟨x₀ - v, ?_⟩
  rw [map_sub, add_smul, one_smul]
  calc
    A x₀ - A v + (k₀ • b + b) = A x₀ + k₀ • b + (b - A v) := by abel
    _ = A x₀ + k₀ • b := by rw [hv]; simp
    _ = c := h₀

/-- The exact target-link dichotomy: uniqueness of the scalar in a consistent
system is equivalent to independence of the target column from the auxiliary
column space. -/
theorem target_scalar_unique_iff_not_mem_range
    (A : V →ₗ[F] W) (b c : W) (k₀ : F) (x₀ : V)
    (h₀ : A x₀ + k₀ • b = c) :
    (∀ k₁ : F, ∀ x₁ : V, A x₁ + k₁ • b = c → k₁ = k₀) ↔
      b ∉ LinearMap.range A := by
  constructor
  · intro huniq hb
    obtain ⟨x₁, h₁⟩ := target_scalar_add_one_solution_of_mem_range A b c k₀ x₀ h₀ hb
    have heq := huniq (k₀ + 1) x₁ h₁
    have h10 : (1 : F) = 0 := by
      apply add_left_cancel (a := k₀)
      simpa only [add_zero] using heq
    exact one_ne_zero h10
  · intro hb k₁ x₁ h₁
    exact target_scalar_unique_of_not_mem_range A b c k₁ k₀ x₁ x₀ h₁ h₀ hb

#print axioms target_scalar_unique_of_not_mem_range
#print axioms target_scalar_add_one_solution_of_mem_range
#print axioms target_scalar_unique_iff_not_mem_range

end Lane9b
