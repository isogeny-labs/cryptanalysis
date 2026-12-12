import EffectiveConjugation
import Mathlib.GroupTheory.SemidirectProduct

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev SplitModel (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  SemidirectProduct (DiagCoords K) ↥H (diagonalAction H K)

def splitIso (H : Subgroup FourPerm) (K : Type*) [Field K] :
    SplitModel H K ≃* Effective H K where
  toFun z := diagonalMap H K z.left * sectionMap H K z.right
  invFun x := ⟨diagonalPart x,projection H K x⟩
  left_inv z := by
    have hz := (splitCoords H K).symm.left_inv (z.left,z.right)
    exact SemidirectProduct.ext (congrArg Prod.fst hz) (congrArg Prod.snd hz)
  right_inv := factorization
  map_mul' x y := (split_product x.left y.left x.right y.right).symm

theorem unique_factors (x : Effective H K) (d : DiagCoords K) (h : H) :
    diagonalMap H K d * sectionMap H K h = x ↔
      d = diagonalPart x ∧ h = projection H K x := by
  change (splitCoords H K).symm (d,h) = x ↔ _
  rw [Equiv.symm_apply_eq]
  change (d,h) = (diagonalPart x,projection H K x) ↔ _
  simp only [Prod.mk.injEq]

theorem product_coords (x y : Effective H K) :
    diagonalPart (x*y) = diagonalPart x * transportDiag (projection H K x) (diagonalPart y) ∧
      projection H K (x*y) = projection H K x * projection H K y := by
  have he := map_mul (splitIso H K).symm x y
  exact ⟨congrArg SemidirectProduct.left he,congrArg SemidirectProduct.right he⟩

theorem inverse_coords (x : Effective H K) :
    diagonalPart x⁻¹ = transportDiag (projection H K x)⁻¹ (diagonalPart x)⁻¹ ∧
      projection H K x⁻¹ = (projection H K x)⁻¹ := by
  have he := map_inv (splitIso H K).symm x
  exact ⟨congrArg SemidirectProduct.left he,congrArg SemidirectProduct.right he⟩

#print axioms instGroup
#print axioms instMulActionSix
#print axioms instFaithfulSMulSix
#print axioms projection
#print axioms sectionMap
#print axioms diagonalMap
#print axioms kernelIso
#print axioms splitCoords
#print axioms diagonalAction
#print axioms splitIso
#print axioms unique_factors
#print axioms product_coords
#print axioms inverse_coords

end Effective
end ChebyshevLocal
