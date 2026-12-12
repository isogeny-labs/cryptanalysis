import RealThreeClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable [Fintype K]

theorem inversion_rows (P : FourPerm → Prop) [DecidablePred P] (hm : ∀ s, s ∈ H ↔ P s)
    (m : Fin 5 → ℕ) (ht : ∀ j, vertexRowCount P j = m j) :
    Nat.card (RealCubes H K) * Nat.card H =
      ∑ j, m j * Nat.gcd 3 (Fintype.card K-1) ^ evenCycles j := by
  rw [inverter_average,← Fintype.sum_fiberwise (fun w : H => vertexRow w.val)]
  apply sum_congr rfl
  intro j _
  have he : ∀ w : {w : H // vertexRow w.val = j}, vertexRow w.val.val = j :=
    fun w => w.property
  simp only [he,sum_const,card_univ,smul_eq_mul,← Nat.card_eq_fintype_card,
    vertex_row_count P hm,ht]

theorem klein_real_count :
    let g := Nat.gcd 3 (Fintype.card K-1)
    Nat.card (RealThrees kleinSubgroup K) = (1+3*g^2)/4-1 := by
  have h := inversion_rows (K := K) keepsPairs klein_mem ![1,0,3,0,0] (by decide +kernel)
  rw [klein_order] at h
  simp [Fin.sum_univ_succ,evenCycles] at h
  dsimp only
  rw [real_three_sum,no_real_klein]
  omega

theorem matching_real_count :
    let g := Nat.gcd 3 (Fintype.card K-1)
    Nat.card (RealThrees matchingSubgroup K) = (1+4*g+3*g^2)/8-1 := by
  have h := inversion_rows (K := K) preservesFirst matching_mem ![1,2,3,0,2] (by decide +kernel)
  rw [matching_order] at h
  simp [Fin.sum_univ_succ,evenCycles] at h
  dsimp only
  rw [real_three_sum,no_real_matching]
  omega

theorem full_real_count :
    let g := Nat.gcd 3 (Fintype.card K-1)
    Nat.card (RealThrees ⊤ K) = (9+12*g+3*g^2)/24 := by
  have h := inversion_rows (K := K) (fun _ => True)
    (fun s => iff_of_true (Subgroup.mem_top s) trivial) ![1,6,3,8,6] (by decide +kernel)
  rw [all_vertex_order] at h
  simp [Fin.sum_univ_succ,evenCycles] at h
  dsimp only
  rw [real_three_sum,full_real_projected]
  rcases three_gcd (Fintype.card K-1) with e|e <;> rw [e] at h ⊢ <;> norm_num at h ⊢ <;> omega

def inversionProfile (K : Type*) [Field K] :=
  ((Nat.card (RealThrees kleinSubgroup K), Nat.card (ThreeGroups kleinSubgroup K)),
   (Nat.card (RealThrees matchingSubgroup K), Nat.card (ThreeGroups matchingSubgroup K)),
   (Nat.card (RealThrees ⊤ K), Nat.card (ThreeGroups ⊤ K)))

theorem inversion_profile :
    inversionProfile K = if Nat.gcd 3 (Fintype.card K-1) = 3 then
      ((6,16),(4,12),(3,10)) else ((0,0),(0,0),(1,1)) := by
  have hk := three_group_total (K := K) kleinSubgroup
  have hm := three_group_total (K := K) matchingSubgroup
  have hf := three_group_total (K := K) ⊤
  rw [(klein_three_counts (K := K)).2,klein_real_count] at hk
  rw [(matching_three_counts (K := K)).2,matching_real_count] at hm
  rw [(full_three_counts (K := K)).2,full_real_count] at hf
  rw [inversionProfile,klein_real_count,matching_real_count,full_real_count]
  rcases three_gcd (Fintype.card K-1) with e|e <;>
    rw [e] at hk hm hf ⊢ <;> norm_num [Nat.choose,Prod.mk.injEq] at hk hm hf ⊢
  · exact ⟨hk,hm,hf⟩
  · omega

theorem inversion_extra_roots (hd : 3 ∣ Fintype.card K-1) :
    inversionProfile K = ((6,16),(4,12),(3,10)) := by
  rw [inversion_profile,ite_eq_left (Nat.gcd_eq_left hd)]

theorem inversion_char_three (hc : ringChar K = 3) :
    inversionProfile K = ((0,0),(0,0),(1,1)) := by
  rw [inversion_profile,← full_three_classes,full_three_char_three hc]
  rfl

theorem inversion_power_two (n : ℕ) (hn : Fintype.card K = 2^n) :
    inversionProfile K = if n%2 = 0 then
      ((6,16),(4,12),(3,10)) else ((0,0),(0,0),(1,1)) := by
  rw [inversion_profile,← full_three_classes,full_three_power_two n hn]
  split <;> rfl

#print axioms inversion_rows
#print axioms klein_real_count
#print axioms matching_real_count
#print axioms full_real_count
#print axioms inversion_profile
#print axioms inversion_extra_roots
#print axioms inversion_char_three
#print axioms inversion_power_two

end Effective
end ChebyshevLocal
