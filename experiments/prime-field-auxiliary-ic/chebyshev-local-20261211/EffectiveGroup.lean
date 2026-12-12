import EffectiveStabilizers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- A wrapper keeps the composition law separate from pointwise tuple operations.
structure Effective (H : Subgroup FourPerm) (K : Type*) [Field K] where
  params : NormalTuples H K

namespace Effective

variable {H : Subgroup FourPerm}

def raw (x : Effective H K) := x.params.val

def run (x : Effective H K) := tupleAction x.raw

def unitElem : Effective H K := ⟨⟨(1,1),rfl⟩⟩

def compose (x y : Effective H K) : Effective H K :=
  ⟨normalizeTuple (postSubgroup x.raw y.raw)⟩

def reverseElem (x : Effective H K) : Effective H K :=
  ⟨normalizeTuple (x.raw.1⁻¹, (moveScales x.raw.1.val⁻¹ x.raw.2)⁻¹)⟩

theorem run_injective : Function.Injective (run (H := H) (K := K)) := by
  rintro ⟨x⟩ ⟨y⟩ h
  exact congrArg Effective.mk (normal_faithful (show tupleAction x.val = tupleAction y.val from h))

theorem run_unit (q : Six K) : run (unitElem (H := H)) q = q := by
  change rescale 1 (permSix 1 q) = _
  rw [permSix_one,rescale_one]

theorem run_compose (x y : Effective H K) (q : Six K) :
    run (compose x y) q = run x (run y q) := by
  change tupleAction (normalizeTuple _).val q = _
  rw [normal_action]
  exact subgroup_apply x.raw y.raw q

theorem run_reverse (x : Effective H K) (q : Six K) :
    run (reverseElem x) (run x q) = q := by
  change tupleAction (normalizeTuple _).val (run x q) = q
  rw [normal_action]
  change rescale (moveScales x.raw.1.val⁻¹ x.raw.2)⁻¹
    (permSix x.raw.1.val⁻¹ (rescale x.raw.2 (permSix x.raw.1.val q))) = _
  rw [move_rescale,← rescale_mul,inv_mul_cancel,rescale_one,permSix_mul,
    mul_inv_cancel,permSix_one]

instance : Group (Effective H K) where
  one := unitElem
  mul := compose
  inv := reverseElem
  mul_assoc x y z := by
    apply run_injective
    funext q
    change run (compose (compose x y) z) q = run (compose x (compose y z)) q
    simp only [run_compose]
  one_mul x := by
    apply run_injective
    funext q
    exact (run_compose unitElem x q).trans (run_unit _)
  mul_one x := by
    apply run_injective
    funext q
    exact (run_compose x unitElem q).trans (congrArg (run x) (run_unit (H := H) q))
  inv_mul_cancel x := by
    apply run_injective
    funext q
    exact (run_compose (reverseElem x) x q).trans
      ((run_reverse x q).trans (run_unit (H := H) q).symm)

theorem run_mul (x y : Effective H K) (q : Six K) :
    run (x*y) q = run x (run y q) := run_compose x y q

instance : MulAction (Effective H K) (Six K) where
  smul := run
  one_smul := run_unit
  mul_smul := run_mul

instance : FaithfulSMul (Effective H K) (Six K) where
  eq_of_smul_eq_smul h := run_injective (funext h)

def projection (H : Subgroup FourPerm) (K : Type*) [Field K] : Effective H K →* ↥H where
  toFun x := x.raw.1⁻¹
  map_one' := inv_one
  map_mul' x y := mul_inv_rev y.raw.1 x.raw.1

def purePerm (K : Type*) [Field K] (h : H) : Effective H K := ⟨⟨(h⁻¹,1),rfl⟩⟩

theorem run_pure (h : H) (q : Six K) : run (purePerm K h) q = permSix h.val⁻¹ q :=
  rescale_one _

def sectionMap (H : Subgroup FourPerm) (K : Type*) [Field K] : ↥H →* Effective H K where
  toFun := purePerm K
  map_one' := by
    apply run_injective
    funext q
    rw [run_pure]
    change permSix (1 : FourPerm)⁻¹ q = run unitElem q
    rw [inv_one,permSix_one,run_unit]
  map_mul' g h := by
    apply run_injective
    funext q
    rw [run_mul,run_pure,run_pure,run_pure,permSix_mul,Subgroup.coe_mul,mul_inv_rev]

theorem projection_section (h : H) : projection H K (sectionMap H K h) = h := inv_inv h

theorem projection_surjective : Function.Surjective (projection H K) :=
  fun h => ⟨sectionMap H K h,projection_section h⟩

#print axioms run_injective
#print axioms run_unit
#print axioms run_compose
#print axioms run_reverse
#print axioms run_mul
#print axioms run_pure
#print axioms projection_section
#print axioms projection_surjective

end Effective
end ChebyshevLocal
