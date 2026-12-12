import WeakNormalForm

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def noFourKernel (H : Subgroup FourPerm) :=
  ∀ s : FourPerm, vertexRow s = 4 → H ≠ Subgroup.zpowers s

theorem klein_no_four : noFourKernel kleinSubgroup := by
  intro s hs he
  have hm : s ∈ kleinSubgroup := he.symm ▸ Subgroup.mem_zpowers s
  have h := (keeps_rows s).mp ((klein_mem _).mp hm)
  rw [hs] at h
  exact (by decide : ¬ ((4 : Fin 5) = 0 ∨ (4 : Fin 5) = 2)) h

theorem size_no_four (hc : Nat.card H ≠ 4) : noFourKernel H := by
  intro s hs he
  apply hc
  rw [he,Nat.card_zpowers,four_order s hs]

theorem matching_no_four : noFourKernel matchingSubgroup :=
  size_no_four (by rw [matching_order]; decide)

theorem full_no_four : noFourKernel ⊤ :=
  size_no_four (by rw [all_vertex_order]; decide)

theorem strong_iff_real (h : noFourKernel H) (x : Effective H K) (ho : orderOf x = 3) :
    strong x ↔ IsConj x x⁻¹ := by
  refine ⟨strong_real,fun hr => ?_⟩
  by_contra hn
  obtain ⟨w,_,_,he,_⟩ := (weak_normal_form x).mp ⟨ho,hr,hn⟩
  exact h _ (relabeled_row w) he

abbrev StrongThrees (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : AllThrees H K // ∃ x : Effective H K, ConjClasses.mk x = C.val ∧ strong x}

theorem strong_class_count (h : noFourKernel H) :
    Nat.card (StrongThrees H K) = Nat.card (RealThrees H K) := by
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro C
  obtain ⟨x,ho,he⟩ := C.property
  rw [← he,real_mk,← strong_iff_real h x ho]
  constructor
  · rintro ⟨y,hc,hy⟩
    exact strong_move (ConjClasses.mk_eq_mk_iff_isConj.mp hc) hy
  · exact fun hx => ⟨x,rfl,hx⟩

def strongProfile (K : Type*) [Field K] :=
  (Nat.card (StrongThrees kleinSubgroup K),Nat.card (StrongThrees matchingSubgroup K),
    Nat.card (StrongThrees ⊤ K))

theorem strong_profile_eq :
    strongProfile K = ((inversionProfile K).1.1,(inversionProfile K).2.1.1,
      (inversionProfile K).2.2.1) := by
  rw [strongProfile,strong_class_count klein_no_four,strong_class_count matching_no_four,
    strong_class_count full_no_four]
  rfl

variable [Fintype K]

theorem strong_counts :
    strongProfile K = if 3 ∣ Fintype.card K-1 then (6,4,3) else (0,0,1) := by
  rw [strong_profile_eq,inversion_profile]
  simp only [Nat.gcd_eq_left_iff_dvd]
  split <;> rfl

theorem strong_char_three (hc : ringChar K = 3) : strongProfile K = (0,0,1) := by
  rw [strong_profile_eq,inversion_char_three hc]

theorem strong_power_two (n : ℕ) (hn : Fintype.card K = 2^n) :
    strongProfile K = if n%2 = 0 then (6,4,3) else (0,0,1) := by
  rw [strong_profile_eq,inversion_power_two n hn]
  split <;> rfl

#print axioms klein_no_four
#print axioms size_no_four
#print axioms matching_no_four
#print axioms full_no_four
#print axioms strong_iff_real
#print axioms strong_class_count
#print axioms strong_profile_eq
#print axioms strong_counts
#print axioms strong_char_three
#print axioms strong_power_two

end Effective
end ChebyshevLocal
