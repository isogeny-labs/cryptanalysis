import SquareCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def rowTally (P : FourPerm → Prop) [DecidablePred P] (j : Fin 5) :=
  (univ.filter fun i => P (vertexIndex i) ∧ vertexRow (vertexIndex i) = j).card

theorem vertex_multiplicity (P : FourPerm → Prop) [DecidablePred P]
    (hm : ∀ s, s ∈ H ↔ P s) (j : Fin 5) :
    vertexMultiplicity H j = rowTally P j := by
  have e : {h : H // vertexRow h.val = j} ≃
      {i // P (vertexIndex i) ∧ vertexRow (vertexIndex i) = j} := by
    refine (Equiv.subtypeSubtypeEquivSubtypeInter (fun s => s ∈ H)
      (fun s => vertexRow s = j)).trans ?_
    symm
    exact Equiv.subtypeEquiv (Equiv.ofBijective _ vertex_bijective)
      (fun i => and_congr_left' (hm _).symm)
  rw [vertexMultiplicity,Nat.card_congr e,Nat.card_eq_fintype_card,Fintype.card_subtype]
  rfl

theorem klein_multiplicity (j : Fin 5) :
    vertexMultiplicity kleinSubgroup j = ![1,0,3,0,0] j := by
  rw [vertex_multiplicity keepsPairs klein_mem]
  revert j
  decide +kernel

theorem matching_multiplicity_row (j : Fin 5) :
    vertexMultiplicity matchingSubgroup j = ![1,2,3,0,2] j := by
  rw [vertex_multiplicity preservesFirst matching_mem]
  revert j
  decide +kernel

theorem full_multiplicity (j : Fin 5) :
    vertexMultiplicity ⊤ j = ![1,6,3,8,6] j := by
  rw [vertex_multiplicity (fun _ => True) (fun _ => iff_of_true (Subgroup.mem_top _) trivial)]
  revert j
  decide +kernel

def orderTwoCount (t k : ℕ) :=
  let g := Nat.gcd 2 t
  g^4 + k*(t*g^2) + 3*(t^2*g) - 1

variable [Fintype K]

theorem klein_involutions :
    Nat.card {x : Effective kleinSubgroup K // orderOf x = 2} =
      orderTwoCount (Fintype.card K-1) 0 := by
  rw [involution_total]
  simp [klein_multiplicity,Fin.sum_univ_succ,liftTable,orderTwoCount]

theorem matching_involutions :
    Nat.card {x : Effective matchingSubgroup K // orderOf x = 2} =
      orderTwoCount (Fintype.card K-1) 2 := by
  rw [involution_total]
  simp [matching_multiplicity_row,Fin.sum_univ_succ,liftTable,orderTwoCount,add_assoc]

theorem full_involutions :
    Nat.card {x : Effective ⊤ K // orderOf x = 2} =
      orderTwoCount (Fintype.card K-1) 6 := by
  rw [involution_total]
  simp [full_multiplicity,Fin.sum_univ_succ,liftTable,orderTwoCount,add_assoc]

theorem binary_involutions (h : Fintype.card K = 2) :
    Nat.card {x : Effective kleinSubgroup K // orderOf x = 2} = 3 ∧
    Nat.card {x : Effective matchingSubgroup K // orderOf x = 2} = 5 ∧
    Nat.card {x : Effective ⊤ K // orderOf x = 2} = 9 := by
  rw [klein_involutions,matching_involutions,full_involutions,h]
  decide +kernel

theorem characteristic_two_count (h : ringChar K = 2) (k : ℕ) :
    orderTwoCount (Fintype.card K-1) k = k*(Fintype.card K-1) + 3*(Fintype.card K-1)^2 := by
  have hm := FiniteField.even_card_of_char_two h
  have hp : 1 < Fintype.card K := Fintype.one_lt_card
  have hg : Nat.gcd 2 (Fintype.card K-1) = 1 := by
    rcases (Nat.dvd_prime Nat.prime_two).mp (Nat.gcd_dvd_left 2 (Fintype.card K-1)) with he|he
    · exact he
    · have hd := Nat.gcd_dvd_right 2 (Fintype.card K-1)
      rw [he] at hd
      omega
  simp only [orderTwoCount,hg,one_pow,mul_one]
  omega

#print axioms characteristic_two_count
#print axioms vertex_multiplicity
#print axioms klein_multiplicity
#print axioms matching_multiplicity_row
#print axioms full_multiplicity
#print axioms klein_involutions
#print axioms matching_involutions
#print axioms full_involutions
#print axioms binary_involutions

end Effective
end ChebyshevLocal
