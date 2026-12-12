import LabelAction

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {ι : Type*} [Fintype ι] [Nonempty ι]
variable [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

theorem label_orbit_product (p : CartesianFamilies K h ι) :
    Nat.card (familyOrbit hc hq p) * Nat.card (familyStabilizer hc hq p) =
      (Fintype.card ι).factorial := by
  let _ := labelAction (ι := ι) hc hq
  let _ : Fintype (CartesianFamilies K h ι) :=
    Fintype.ofEquiv _ (assignmentChart hc hq).symm
  have he := MulAction.card_orbit_mul_card_stabilizer_eq_card_group (Equiv.Perm ι) p
  rw [Fintype.card_perm,← Nat.card_eq_fintype_card,← Nat.card_eq_fintype_card] at he
  exact he

theorem label_orbit_count (p : CartesianFamilies K h ι) :
    Nat.card (familyOrbit hc hq p) =
      (Fintype.card ι).factorial / (Fintype.card ι - Nat.card (usedCoordinates p)).factorial := by
  have he := label_orbit_product hc hq p
  rw [label_stabilizer_count] at he
  rw [← he,Nat.mul_div_cancel _ (Nat.factorial_pos _)]

theorem assignment_fixed (σ : Equiv.Perm ι) (p : CartesianFamilies K h ι) :
    relabelFamily hc hq σ p = p ↔
      ∀ q, σ (assignmentChart hc hq p q) = assignmentChart hc hq p q := by
  rw [← (assignmentChart hc hq).injective.eq_iff,relabel_assignment]
  exact funext_iff

def fixedAssignmentEquiv (σ : Equiv.Perm ι) :
    familyFixedBy hc hq σ ≃ (↥(Fintype.card K - 1).primeFactors → {i // σ i = i}) where
  toFun p q := ⟨assignmentChart hc hq p.val q,(assignment_fixed hc hq σ p.val).mp p.property q⟩
  invFun f := by
    refine ⟨(assignmentChart hc hq).symm (fun q => (f q).val),?_⟩
    apply (assignment_fixed hc hq σ _).mpr
    intro q
    rw [Equiv.apply_symm_apply]
    exact (f q).property
  left_inv p := by
    apply Subtype.ext
    exact (assignmentChart hc hq).symm_apply_apply p.val
  right_inv f := by
    funext q
    apply Subtype.ext
    exact congrFun ((assignmentChart hc hq).apply_symm_apply (fun x => (f x).val)) q

theorem label_fixed_count (σ : Equiv.Perm ι) :
    Nat.card (familyFixedBy hc hq σ) =
      Nat.card {i // σ i = i} ^ (Fintype.card K - 1).primeFactors.card := by
  rw [Nat.card_congr (fixedAssignmentEquiv hc hq σ),Nat.card_eq_fintype_card,
    Fintype.card_fun,Fintype.card_coe,Nat.card_eq_fintype_card]

#print axioms label_orbit_product
#print axioms label_orbit_count
#print axioms assignment_fixed
#print axioms label_fixed_count

end Effective
end ChebyshevLocal
