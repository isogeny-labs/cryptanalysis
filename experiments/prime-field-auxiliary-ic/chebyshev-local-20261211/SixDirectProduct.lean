import InnerSixAction

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

def normalProduct (S : Subgroup G) : (↥S × ↥(subCentral S)) →* ↥(subNormal S) where
  toFun p := ⟨p.1.val*p.2.val,(subNormal S).mul_mem (Subgroup.le_normalizer p.1.property)
    (Subgroup.centralizer_le_normalizer _ p.2.property)⟩
  map_one' := Subtype.ext (one_mul _)
  map_mul' p q := by
    apply Subtype.ext
    change (p.1.val*q.1.val)*(p.2.val*q.2.val) = (p.1.val*p.2.val)*(q.1.val*q.2.val)
    have he := Subgroup.mem_centralizer_iff.mp p.2.property q.1.val q.1.property
    rw [mul_assoc,← mul_assoc q.1.val,he,mul_assoc,mul_assoc]

theorem normal_product_bijective (hx : orderOf x = 3) (S : ThroughSix x) :
    Function.Bijective (normalProduct S.val) := by
  constructor
  · apply (injective_iff_map_eq_one _).mpr
    intro p he
    have ht : p.1.val*p.2.val = 1 := congrArg Subtype.val he
    have hc : p.1.val ∈ subCentral S.val := by
      rw [mul_eq_one_iff_eq_inv.mp ht]
      exact Subgroup.inv_mem _ p.2.property
    have hs := six_intersection hx S _ p.1.property hc
    rw [hs,one_mul] at ht
    exact Prod.ext (Subtype.ext hs) (Subtype.ext ht)
  · obtain ⟨z,rfl⟩ := generated_six_surjective hx S
    intro a
    obtain ⟨b,hb,hc⟩ := inner_six hx z a.val a.property
    exact ⟨(⟨b,hb⟩,⟨b⁻¹*a.val,hc⟩),Subtype.ext (mul_inv_cancel_left b a.val)⟩

def normalSplit (hx : orderOf x = 3) (S : ThroughSix x) :
    (↥S.val × ↥(subCentral S.val)) ≃* ↥(subNormal S.val) :=
  MulEquiv.ofBijective _ (normal_product_bijective hx S)

theorem normal_factor_unique (hx : orderOf x = 3) (S : ThroughSix x) (a : subNormal S.val) :
    ∃! p : ↥S.val × ↥(subCentral S.val), p.1.val*p.2.val = a.val := by
  obtain ⟨p,hp⟩ := (normalSplit hx S).surjective a
  exact ⟨p,congrArg Subtype.val hp,fun _ hq =>
    (normalSplit hx S).injective ((Subtype.ext hq).trans hp.symm)⟩

def sixDihedral (hx : orderOf x = 3) (S : ThroughSix x) : DihedralGroup 3 ≃* ↥S.val := by
  obtain ⟨z,hz⟩ := Classical.indefiniteDescription _ (generated_six_surjective hx S)
  rw [← hz]
  exact sixIso hx z

#print axioms normalProduct
#print axioms normalSplit
#print axioms sixDihedral
#print axioms normal_product_bijective
#print axioms normal_factor_unique

end Effective
end ChebyshevLocal
