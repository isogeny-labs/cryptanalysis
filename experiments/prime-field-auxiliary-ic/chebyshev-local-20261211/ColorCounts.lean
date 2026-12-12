import ColorOrbits

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def vertexRowCount (P : FourPerm → Prop) [DecidablePred P] (j : Fin 5) :=
  (univ.filter (fun i => P (vertexIndex i) ∧ vertexRow (vertexIndex i) = j)).card

theorem vertex_row_count (P : FourPerm → Prop) [DecidablePred P] (hm : ∀ s, s ∈ H ↔ P s)
    (j : Fin 5) : Nat.card {w : H // vertexRow w.val = j} = vertexRowCount P j := by
  let e : {w : H // vertexRow w.val = j} ≃
      {i // P (vertexIndex i) ∧ vertexRow (vertexIndex i) = j} := by
    refine (Equiv.subtypeSubtypeEquivSubtypeInter (fun s => s ∈ H)
      (fun s => vertexRow s = j)).trans ?_
    symm
    exact Equiv.subtypeEquiv (Equiv.ofBijective _ vertex_bijective)
      (fun i => and_congr_left' (hm _).symm)
  rw [Nat.card_congr e,Nat.card_eq_fintype_card,Fintype.card_subtype]
  rfl

theorem three_gcd (n : ℕ) : Nat.gcd 3 n = 1 ∨ Nat.gcd 3 n = 3 :=
  (Nat.dvd_prime (by decide : Nat.Prime 3)).mp (Nat.gcd_dvd_left _ _)

variable [Fintype K]

theorem color_sum (P : FourPerm → Prop) [DecidablePred P] (hm : ∀ s, s ∈ H ↔ P s)
    (m : Fin 5 → ℕ) (ht : ∀ j, vertexRowCount P j = m j) :
    Nat.card (KernelCubes H K) * Nat.card H =
      ∑ j, m j * Nat.gcd 3 (Fintype.card K-1) ^ colorCycles j := by
  rw [kernel_cube_burnside,← Fintype.sum_fiberwise (fun w : H => vertexRow w.val)]
  apply sum_congr rfl
  intro j _
  have he : ∀ w : {w : H // vertexRow w.val = j}, vertexRow w.val.val = j :=
    fun w => w.property
  simp only [he,sum_const,card_univ,smul_eq_mul,← Nat.card_eq_fintype_card,
    vertex_row_count P hm,ht]

theorem klein_color_total :
    let g := Nat.gcd 3 (Fintype.card K-1)
    Nat.card (KernelCubes kleinSubgroup K) = (g^4 + 3*g^2)/4 := by
  have h := color_sum (K := K) keepsPairs klein_mem ![1,0,3,0,0] (by decide +kernel)
  rw [klein_order] at h
  simp [Fin.sum_univ_succ,colorCycles] at h
  dsimp only
  omega

theorem matching_color_total :
    let g := Nat.gcd 3 (Fintype.card K-1)
    Nat.card (KernelCubes matchingSubgroup K) = (g^4 + 2*g^3 + 3*g^2 + 2*g)/8 := by
  have h := color_sum (K := K) preservesFirst matching_mem ![1,2,3,0,2] (by decide +kernel)
  rw [matching_order] at h
  simp [Fin.sum_univ_succ,colorCycles] at h
  dsimp only
  omega

theorem full_color_total :
    Nat.card (KernelCubes ⊤ K) = Nat.choose (Nat.gcd 3 (Fintype.card K-1) + 3) 4 := by
  have h := color_sum (K := K) (fun _ => True)
    (fun s => iff_of_true (Subgroup.mem_top s) trivial) ![1,6,3,8,6] (by decide +kernel)
  rw [all_vertex_order] at h
  simp [Fin.sum_univ_succ,colorCycles] at h
  rcases three_gcd (Fintype.card K-1) with e|e <;> rw [e] at h ⊢ <;> norm_num [Nat.choose] at h ⊢ <;>
    omega

#print axioms vertex_row_count
#print axioms three_gcd
#print axioms color_sum
#print axioms klein_color_total
#print axioms matching_color_total
#print axioms full_color_total

end Effective
end ChebyshevLocal
