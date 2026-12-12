import ProjectorTraces

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

include hr hu in
theorem quotient_index_positive : 0 < D.index / g := by
  rw [(rule_factorization hr hu).2.2,Subgroup.index_eq_card]
  exact Nat.card_pos

include hc hr hu in
theorem constant_dimension : Module.finrank ℚ (walkSpace h U constant) = 1 := by
  have he := walkSpace_finrank hc hr hu constant
  rw [projector,mean_trace hc hr hu] at he
  exact_mod_cast he

include hc hr hu in
theorem plus_dimension : Module.finrank ℚ (walkSpace h U plus) = 3 * (D.index / g - 1) := by
  apply Nat.cast_injective (R := ℚ)
  rw [walkSpace_finrank hc hr hu,projector,plus_trace hc hr hu,Nat.cast_mul,
    Nat.cast_sub (quotient_index_positive hr hu)]
  norm_num

include hc hr hu in
theorem minus_dimension : Module.finrank ℚ (walkSpace h U minus) =
    Fintype.card (TargetBlock h U) - 1 - 3 * (D.index / g - 1) := by
  have ht := (trace_nonnegative hc hr hu).2
  have hp := quotient_index_positive hr hu
  have hn : 1 ≤ Fintype.card (TargetBlock h U) := by omega
  have hb : 3 * (D.index / g - 1) ≤ Fintype.card (TargetBlock h U) - 1 := by omega
  apply Nat.cast_injective (R := ℚ)
  rw [walkSpace_finrank hc hr hu,minus_trace hc hr hu,Nat.cast_sub hb,Nat.cast_sub hn,
    Nat.cast_mul,Nat.cast_sub hp]
  norm_num

theorem minus_size_zero (q g : ℕ) (hq : 0 < q) (hg : 0 < g) :
    q^2*g - 1 - 3*(q-1) = 0 ↔ g = 1 ∧ (q = 1 ∨ q = 2) := by
  by_cases h1 : q = 1
  · subst q
    norm_num
    omega
  by_cases h2 : q = 2
  · subst q
    norm_num
    omega
  obtain ⟨a,ha⟩ := Nat.exists_eq_add_of_le (show 3 ≤ q by omega)
  have hs := Nat.le_mul_of_pos_right (q^2) hg
  have he : q^2 = 9 + 6*a + a^2 := by rw [ha]; ring
  omega

include hc hr hu in
theorem plus_space_zero : walkSpace h U plus = ⊥ ↔ D.index / g = 1 := by
  have hp := quotient_index_positive hr hu
  rw [← Submodule.finrank_eq_zero,plus_dimension hc hr hu]
  omega

include hc hr hu in
theorem minus_space_zero :
    walkSpace h U minus = ⊥ ↔ g = 1 ∧ (D.index / g = 1 ∨ D.index / g = 2) := by
  have he := rule_factorization hr hu
  rw [← Submodule.finrank_eq_zero,minus_dimension hc hr hu,target_factorization hc hr hu,
    ← he.2.2]
  exact minus_size_zero _ _ (quotient_index_positive hr hu) he.1

#print axioms quotient_index_positive
#print axioms constant_dimension
#print axioms plus_dimension
#print axioms minus_dimension
#print axioms minus_size_zero
#print axioms plus_space_zero
#print axioms minus_space_zero

end Effective
end ChebyshevLocal
