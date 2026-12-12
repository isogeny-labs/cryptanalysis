import AllInvolutionClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G]

def conjSize (x : G) := Nat.card {y : G // IsConj x y}

def centralOrder (x : G) := Nat.card (Subgroup.centralizer ({x} : Set G))

def toConjugate (x z : G) : {y : G // IsConj x y} :=
  ⟨z*x*z⁻¹,isConj_iff.mpr ⟨z,rfl⟩⟩

theorem conjugator_count (x : G) (y : {y : G // IsConj x y}) :
    Nat.card {z // toConjugate x z = y} = centralOrder x := by
  obtain ⟨y,hy⟩ := y
  obtain ⟨w,rfl⟩ := isConj_iff.mp hy
  symm
  apply Nat.card_congr
  refine Equiv.subtypeEquiv (Equiv.mulLeft w) ?_
  intro z
  rw [Subtype.ext_iff,Subgroup.mem_centralizer_singleton_iff]
  change z*x = x*z ↔ (w*z)*x*(w*z)⁻¹ = w*x*w⁻¹
  rw [mul_inv_eq_iff_eq_mul,mul_assoc w z,mul_assoc (w*x),inv_mul_cancel_left,
    mul_assoc w x,mul_right_inj]

theorem class_product [Finite G] (x : G) :
    conjSize x * centralOrder x = Nat.card G :=
  (card_fibers (toConjugate x) _ (conjugator_count x)).symm

theorem central_formula [Finite G] (x : G) : centralOrder x = Nat.card G / conjSize x := by
  have hp : 0 < conjSize x := Nat.card_pos_iff.mpr ⟨⟨toConjugate x 1⟩,inferInstance⟩
  exact Nat.eq_div_of_mul_eq_left hp.ne' ((mul_comm _ _).trans (class_product x))

theorem class_formula [Finite G] (x : G) : conjSize x = Nat.card G / centralOrder x :=
  Nat.eq_div_of_mul_eq_left (Nat.card_pos (α := ↥(Subgroup.centralizer ({x} : Set G)))).ne'
    (class_product x)

variable [Fintype K]

theorem effective_order (H : Subgroup FourPerm) :
    Nat.card (Effective H K) = Nat.card H * (Fintype.card K-1)^4 := by
  rw [Nat.card_congr (splitCoords H K),Nat.card_prod,diag_card,mul_comm]

theorem effective_central (x : Effective H K) :
    centralOrder x = Nat.card H * (Fintype.card K-1)^4 / conjSize x := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  rw [central_formula,effective_order]

#print axioms conjugator_count
#print axioms class_product
#print axioms central_formula
#print axioms class_formula
#print axioms effective_order
#print axioms effective_central

end Effective
end ChebyshevLocal
