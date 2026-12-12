import StrongCycles

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem permutation_options (s : FourPerm) :
    s^2 = 1 ∨ s^3 = 1 ∨ vertexRow s = 4 := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  revert i
  simp only [Equiv.ext_iff,pow_succ,pow_zero,one_mul]
  decide +kernel

theorem four_data (s : FourPerm) (hs : vertexRow s = 4) :
    s^4 = 1 ∧ s^2 ≠ 1 ∧ ∀ i : Idx, i = 0 ∨ i = s 0 ∨ i = s (s 0) ∨ i = s (s (s 0)) := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  revert hs i
  simp only [Equiv.ext_iff,pow_succ,pow_zero,one_mul,ne_eq]
  decide +kernel

theorem four_order (s : FourPerm) (hs : vertexRow s = 4) : orderOf s = 4 := by
  obtain ⟨ha,hb,_⟩ := four_data s hs
  have hd := orderOf_dvd_of_pow_eq_one ha
  have hn : ¬ orderOf s ∣ 2 := fun h => hb (orderOf_dvd_iff_pow_eq_one.mp h)
  obtain ⟨k,hk⟩ := hd
  have hl : orderOf s ≤ 4 := Nat.le_of_dvd (by decide) ⟨k,hk⟩
  interval_cases (orderOf s) <;> simp at hk hn ⊢
  omega

theorem four_powers (s : FourPerm) (hs : vertexRow s = 4) (t : FourPerm)
    (ht : t ∈ Subgroup.zpowers s) : t = 1 ∨ t = s ∨ t = s*s ∨ t = s*s*s := by
  obtain ⟨k,rfl⟩ := Subgroup.mem_zpowers_iff.mp ht
  rw [← zpow_mod_orderOf s k,four_order s hs]
  have he : k % (↑(4 : ℕ) : ℤ) = 0 ∨ k % (↑(4 : ℕ) : ℤ) = 1 ∨
      k % (↑(4 : ℕ) : ℤ) = 2 ∨ k % (↑(4 : ℕ) : ℤ) = 3 := by omega
  rcases he with e|e|e|e <;> rw [e] <;> norm_num [pow_succ]

-- A short list of words suffices for every strictly larger subgroup.
def neighborWords (s t : FourPerm) : Fin 6 → FourPerm :=
  ![t,s*t,t*t,s*t*s*t,t*s*s*t,t*s*s*t*t]

theorem neighbor_mem (s t : FourPerm) (hs : s ∈ H) (ht : t ∈ H) (k : Fin 6) :
    neighborWords s t k ∈ H := by
  fin_cases k <;> simp only [neighborWords]
    <;> repeat' first | exact hs | exact ht | apply H.mul_mem

set_option maxHeartbeats 10000000 in
theorem neighbor_table (s t : FourPerm) (hs : vertexRow s = 4) :
    t = 1 ∨ t = s ∨ t = s*s ∨ t = s*s*s ∨
      ∃ k, let b := neighborWords s t k
           b*b = 1 ∧ ∀ i, b i = s i ∨ b i = s⁻¹ i := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  obtain ⟨j,rfl⟩ := vertex_bijective.2 t
  revert j hs i
  simp only [Equiv.ext_iff]
  decide +kernel

#print axioms permutation_options
#print axioms four_data
#print axioms four_order
#print axioms four_powers
#print axioms neighbor_mem
#print axioms neighbor_table

end Effective
end ChebyshevLocal
