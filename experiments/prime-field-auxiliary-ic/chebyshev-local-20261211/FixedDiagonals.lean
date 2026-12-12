import DiagonalConjugacy

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem fixed_single (u a b c : Kˣ) :
    (u,a,b,c) ∈ fixedDiagonal K (cycleRep 1) ↔ b = a := by
  change (u*1^2,b*(1:Kˣ)⁻¹,a*(1:Kˣ)⁻¹,c*(1:Kˣ)⁻¹) = (u,a,b,c) ↔ _
  simp [eq_comm (a := a)]

theorem fixed_double (u a b c : Kˣ) :
    (u,a,b,c) ∈ fixedDiagonal K (cycleRep 2) ↔ c^2 = 1 ∧ b = a*c := by
  change (u*c^2,b*c⁻¹,a*c⁻¹,1*c⁻¹) = (u,a,b,c) ↔ _
  simp only [Prod.mk.injEq,mul_eq_left,one_mul]
  constructor
  · rintro ⟨hc,hb,_,_⟩
    exact ⟨hc,mul_inv_eq_iff_eq_mul.mp hb⟩
  · rintro ⟨hc,rfl⟩
    have hi : c⁻¹ = c := (inv_eq_iff_mul_eq_one.mpr (by simpa only [pow_two] using hc))
    exact ⟨hc,mul_inv_cancel_right _ _,by rw [hi],hi⟩

def singleFixedEquiv (K : Type*) [Field K] :
    Kˣ × Kˣ × Kˣ ≃ ↥(fixedDiagonal K (cycleRep 1)) where
  toFun z := ⟨(z.1,z.2.1,z.2.1,z.2.2),(fixed_single _ _ _ _).mpr rfl⟩
  invFun z := (z.val.1,z.val.2.1,z.val.2.2.2)
  left_inv _ := rfl
  right_inv z := by
    obtain ⟨⟨u,a,b,c⟩,hz⟩ := z
    obtain rfl := (fixed_single _ _ _ _).mp hz
    rfl

def doubleFixedEquiv (K : Type*) [Field K] :
    Kˣ × Kˣ × Signs K ≃ ↥(fixedDiagonal K (cycleRep 2)) where
  toFun z := ⟨(z.1,z.2.1,z.2.1*z.2.2.val,z.2.2.val),
    (fixed_double _ _ _ _).mpr ⟨z.2.2.property,rfl⟩⟩
  invFun z := (z.val.1,z.val.2.1,⟨z.val.2.2.2,((fixed_double _ _ _ _).mp z.property).1⟩)
  left_inv _ := rfl
  right_inv z := by
    obtain ⟨⟨u,a,b,c⟩,hz⟩ := z
    obtain ⟨_,rfl⟩ := (fixed_double _ _ _ _).mp hz
    rfl

def fixedTransport (K : Type*) [Field K] (s u : FourPerm) :
    ↥(fixedDiagonal K s) ≃ ↥(fixedDiagonal K (u⁻¹*s*u)) := by
  refine Equiv.subtypeEquiv (relabelDiag K u⁻¹).toEquiv ?_
  intro d
  change relabelDiag K s d = d ↔ relabelDiag K (u⁻¹*s*u) (relabelDiag K u⁻¹ d) =
    relabelDiag K u⁻¹ d
  rw [← relabel_mul,mul_inv_cancel_right,relabel_mul,(relabelDiag K u⁻¹).injective.eq_iff]

theorem fixed_row (K : Type*) [Field K] (s : FourPerm) :
    Nat.card (fixedDiagonal K s) = Nat.card (fixedDiagonal K (cycleRep (vertexRow s))) := by
  obtain ⟨u,hu⟩ := row_conjugate s
  exact (congrArg (fun w => Nat.card (fixedDiagonal K w)) hu).trans
    (Nat.card_congr (fixedTransport K _ u)).symm

variable [Fintype K]

theorem diag_card :
    Nat.card (DiagCoords K) = (Fintype.card K-1)^4 := by
  simp only [DiagCoords,Nat.card_prod,Nat.card_units,Nat.card_eq_fintype_card (α := K)]
  ring

theorem fixed_identity_card :
    Nat.card (fixedDiagonal K (cycleRep 0)) = (Fintype.card K-1)^4 := by
  rw [← diag_card (K := K)]
  apply Nat.card_congr
  exact Equiv.subtypeUnivEquiv (fun d => relabel_one d)

theorem fixed_single_card :
    Nat.card (fixedDiagonal K (cycleRep 1)) = (Fintype.card K-1)^3 := by
  rw [Nat.card_congr (singleFixedEquiv K).symm]
  simp only [Nat.card_prod,Nat.card_units,Nat.card_eq_fintype_card (α := K)]
  ring

theorem fixed_double_card :
    Nat.card (fixedDiagonal K (cycleRep 2)) =
      (Fintype.card K-1)^2 * Nat.gcd 2 (Fintype.card K-1) := by
  rw [Nat.card_congr (doubleFixedEquiv K).symm]
  simp only [Nat.card_prod,signs_card,Nat.card_units,Nat.card_eq_fintype_card (α := K)]
  ring

#print axioms fixed_single
#print axioms fixed_double
#print axioms fixed_row
#print axioms diag_card
#print axioms fixed_identity_card
#print axioms fixed_single_card
#print axioms fixed_double_card

end Effective
end ChebyshevLocal
