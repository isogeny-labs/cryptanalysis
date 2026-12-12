import SquareFibers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem square_identity (u a b c : Kˣ) :
    squareCondition (cycleRep 0) (u,a,b,c) ↔
      u^2 = 1 ∧ a^2 = 1 ∧ b^2 = 1 ∧ c^2 = 1 := by
  change squareCondition 1 _ ↔ _
  rw [squareCondition,relabel_one]
  simp [pow_two,Prod.ext_iff]

theorem square_single (u a b c : Kˣ) :
    squareCondition (cycleRep 1) (u,a,b,c) ↔
      u^2 = 1 ∧ b = a⁻¹ ∧ c^2 = 1 := by
  have hp : cycleRep 1 * cycleRep 1 = 1 := by apply Equiv.ext; decide +kernel
  have he : relabelDiag K (cycleRep 1) (u,a,b,c) = (u,b,a,c) := by
    change (u*1^2,b*(1:Kˣ)⁻¹,a*(1:Kˣ)⁻¹,c*(1:Kˣ)⁻¹) = _
    simp
  rw [squareCondition,hp,he]
  simp only [true_and,Prod.ext_iff,Prod.fst_mul,Prod.snd_mul,Prod.fst_one,Prod.snd_one,pow_two]
  constructor
  · rintro ⟨hu,h,_,hc⟩
    exact ⟨hu,mul_eq_one_iff_eq_inv.mp ((mul_comm b a).trans h),hc⟩
  · rintro ⟨hu,rfl,hc⟩
    exact ⟨hu,mul_inv_cancel _,inv_mul_cancel _,hc⟩

theorem square_double (u a b c : Kˣ) :
    squareCondition (cycleRep 2) (u,a,b,c) ↔
      c = a*b ∧ (u*c)^2 = 1 := by
  have hp : cycleRep 2 * cycleRep 2 = 1 := by apply Equiv.ext; decide +kernel
  have he : relabelDiag K (cycleRep 2) (u,a,b,c) =
      (u*c^2,b*c⁻¹,a*c⁻¹,1*c⁻¹) := rfl
  rw [squareCondition,hp,he]
  change (1 = (1 : FourPerm) ∧ (u*(u*c^2),a*(b*c⁻¹),b*(a*c⁻¹),c*(1*c⁻¹)) =
    ((1:Kˣ),1,1,1)) ↔ _
  rw [← mul_assoc u,← pow_two,← mul_pow,← mul_assoc a,← mul_assoc b,
    mul_comm b a,one_mul,mul_inv_cancel]
  simp only [Prod.mk.injEq,true_and,and_true,and_self,mul_inv_eq_one]
  exact ⟨fun h => ⟨h.2.symm,h.1⟩,fun h => ⟨h.2,h.1.symm⟩⟩

def identityLifts (K : Type*) [Field K] :
    Signs K × Signs K × Signs K × Signs K ≃ SquareParams K (cycleRep 0) where
  toFun z := ⟨(z.1.val,z.2.1.val,z.2.2.1.val,z.2.2.2.val),
    (square_identity _ _ _ _).mpr
      ⟨z.1.property,z.2.1.property,z.2.2.1.property,z.2.2.2.property⟩⟩
  invFun z :=
    let h := (square_identity _ _ _ _).mp z.property
    (⟨z.val.1,h.1⟩,⟨z.val.2.1,h.2.1⟩,⟨z.val.2.2.1,h.2.2.1⟩,⟨z.val.2.2.2,h.2.2.2⟩)
  left_inv _ := rfl
  right_inv _ := rfl

def singleLifts (K : Type*) [Field K] :
    Kˣ × Signs K × Signs K ≃ SquareParams K (cycleRep 1) where
  toFun z := ⟨(z.2.1.val,z.1,z.1⁻¹,z.2.2.val),
    (square_single _ _ _ _).mpr ⟨z.2.1.property,rfl,z.2.2.property⟩⟩
  invFun z :=
    let h := (square_single _ _ _ _).mp z.property
    (z.val.2.1,⟨z.val.1,h.1⟩,⟨z.val.2.2.2,h.2.2⟩)
  left_inv _ := rfl
  right_inv z := by
    obtain ⟨⟨u,a,b,c⟩,h⟩ := z
    obtain ⟨_,rfl,_⟩ := (square_single u a b c).mp h
    rfl

def doubleLifts (K : Type*) [Field K] :
    Kˣ × Kˣ × Signs K ≃ SquareParams K (cycleRep 2) where
  toFun z := ⟨(z.2.2.val*(z.1*z.2.1)⁻¹,z.1,z.2.1,z.1*z.2.1),
    (square_double _ _ _ _).mpr ⟨rfl,by rw [inv_mul_cancel_right]; exact z.2.2.property⟩⟩
  invFun z := (z.val.2.1,z.val.2.2.1,
    ⟨z.val.1*z.val.2.2.2,((square_double _ _ _ _).mp z.property).2⟩)
  left_inv z := by
    refine Prod.ext rfl (Prod.ext rfl (Subtype.ext ?_))
    exact inv_mul_cancel_right _ _
  right_inv z := by
    obtain ⟨⟨u,a,b,c⟩,h⟩ := z
    obtain ⟨rfl,_⟩ := (square_double u a b c).mp h
    exact Subtype.ext (Prod.ext (mul_inv_cancel_right _ _) rfl)

#print axioms identityLifts
#print axioms singleLifts
#print axioms doubleLifts
#print axioms square_identity
#print axioms square_single
#print axioms square_double

end Effective
end ChebyshevLocal
