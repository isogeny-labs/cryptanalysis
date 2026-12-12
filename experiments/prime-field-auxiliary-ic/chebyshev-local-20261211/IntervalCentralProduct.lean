import IntervalCentralizers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

variable {T U : Subgroup (Effective H K)}

theorem rotation_central_le (u : CubeFiber K h) (S : ThroughSix u.val) :
    subCentral S.val ≤ subCentral (Subgroup.zpowers u.val) :=
  fun _ ha => Subgroup.mem_centralizer_iff.mpr fun b hb =>
    Subgroup.mem_centralizer_iff.mp ha b (rotation_in_six u S hb)

def rotationCenterProduct (u : CubeFiber K h) (S : ThroughSix u.val) :
    (↥(Subgroup.zpowers u.val) × ↥(subCentral S.val)) →* Effective H K :=
  centralMultiply _ _ (rotation_central_le u S)

theorem rotation_product_injective (u : CubeFiber K h) (S : ThroughSix u.val) :
    Function.Injective (rotationCenterProduct u S) := by
  apply (injective_iff_map_eq_one _).mpr
  intro p he
  change p.1.val*p.2.val = 1 at he
  have hc : p.1.val ∈ subCentral S.val := by
    rw [mul_eq_one_iff_eq_inv.mp he]
    exact Subgroup.inv_mem _ p.2.property
  have hr := six_intersection (cube_order u) S _
    (rotation_in_six u S p.1.property) hc
  rw [hr,one_mul] at he
  exact Prod.ext (Subtype.ext hr) (Subtype.ext he)

theorem rotation_product_range (ht : T ∈ joinInterval u S) (ha : IsMulCommutative ↥T) :
    (rotationCenterProduct u S).range = subCentral T := by
  rw [abelian_interval_central ht ha]
  exact central_multiply_range _ _ (rotation_central_le u S)

def intervalCentralEquiv (ht : T ∈ joinInterval u S) (ha : IsMulCommutative ↥T) :
    (↥(Subgroup.zpowers u.val) × ↥(subCentral S.val)) ≃* ↥(subCentral T) :=
  (MonoidHom.ofInjective (rotation_product_injective u S)).trans
    (MulEquiv.subgroupCongr (rotation_product_range ht ha))

theorem interval_central_apply (ht : T ∈ joinInterval u S) (ha : IsMulCommutative ↥T)
    (r : Subgroup.zpowers u.val) (c : subCentral S.val) :
    (intervalCentralEquiv ht ha (r,c)).val = r.val*c.val := rfl

theorem interval_central_order [Fintype K] (ht : T ∈ joinInterval u S) :
    Nat.card ↥(subCentral T) =
      (if IsMulCommutative ↥T then 3 else 1) * (Fintype.card K-1)^2 := by
  split
  next ha =>
    rw [← Nat.card_congr (intervalCentralEquiv ht ha).toEquiv,Nat.card_prod,
      Nat.card_zpowers,cube_order u,six_central_size u S]
  next ha =>
    rw [nonabelian_interval_central ht ha,six_central_size u S,one_mul]

#print axioms intervalCentralEquiv

#print axioms rotation_central_le
#print axioms rotation_product_injective
#print axioms rotation_product_range
#print axioms interval_central_apply
#print axioms interval_central_order

end Effective
end ChebyshevLocal
