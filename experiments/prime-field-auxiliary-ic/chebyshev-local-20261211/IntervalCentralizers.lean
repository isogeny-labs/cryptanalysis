import IntervalSquares

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}

variable {T U : Subgroup (Effective H K)}

theorem interval_contains_center (ht : T ∈ joinInterval u S) :
    subCentral S.val ≤ subCentral T := by
  intro c hc
  let z : subNormal S.val := ⟨c,Subgroup.centralizer_le_normalizer _ hc⟩
  have hz := (normal_center_iff u S z).mpr hc
  apply Subgroup.mem_centralizer_iff.mpr
  intro t hm
  let b : subNormal S.val := ⟨t,join_le_original_normalizer u S (ht.2 hm)⟩
  exact congrArg Subtype.val (Subgroup.mem_center_iff.mp hz b)

theorem interval_central_bound (ht : T ∈ joinInterval u S) :
    subCentral T ≤ Subgroup.zpowers u.val ⊔ subCentral S.val := by
  intro a ha
  have hn : a ∈ subNormal T := Subgroup.centralizer_le_normalizer _ ha
  rw [interval_normalizer ht] at hn
  obtain ⟨p,hp,_⟩ := normal_factor_unique (cube_order u) S ⟨a,hn⟩
  change p.1.val*p.2.val = a at hp
  rw [← hp] at ha ⊢
  have hs := ((subCentral T).mul_mem_cancel_right (interval_contains_center ht p.2.property)).mp ha
  have hx : Commute p.1.val u.val :=
    (Subgroup.mem_centralizer_iff.mp hs _ (Subgroup.zpowers_le.mp ht.1)).symm
  exact Subgroup.mul_mem_sup (rotation_of_commuting (cube_order u) S _ p.1.property hx) p.2.property

theorem abelian_interval_central (ht : T ∈ joinInterval u S) (ha : IsMulCommutative ↥T) :
    subCentral T = Subgroup.zpowers u.val ⊔ subCentral S.val := by
  refine le_antisymm (interval_central_bound ht) (sup_le ?_ (interval_contains_center ht))
  intro a hm
  exact Subgroup.mem_centralizer_iff.mpr fun b hb =>
    congrArg Subtype.val (isMulCommutative_iff.mp ha ⟨b,hb⟩ ⟨a,ht.1 hm⟩)

theorem nonabelian_interval_central (ht : T ∈ joinInterval u S) (ha : ¬ IsMulCommutative ↥T) :
    subCentral T = subCentral S.val := by
  refine le_antisymm ?_ (interval_contains_center ht)
  rcases interval_split u S T (Subgroup.zpowers_le.mp ht.1) ht.2 with he|⟨V,hv⟩
  · exfalso
    apply ha
    rw [he]
    exact flat_abelian u S inf_le_right
  · have hl : V.val ≤ T := le_sup_left.trans hv.ge
    rw [six_central_map u S,← six_central_map u V]
    intro a hm
    exact Subgroup.mem_centralizer_iff.mpr fun b hb =>
      Subgroup.mem_centralizer_iff.mp hm b (hl hb)

theorem interval_central_formula (ht : T ∈ joinInterval u S) :
    subCentral T = if IsMulCommutative ↥T then
      Subgroup.zpowers u.val ⊔ subCentral S.val else subCentral S.val := by
  split
  · exact abelian_interval_central ht (by assumption)
  · exact nonabelian_interval_central ht (by assumption)

#print axioms interval_contains_center
#print axioms interval_central_bound
#print axioms abelian_interval_central
#print axioms nonabelian_interval_central
#print axioms interval_central_formula

end Effective
end ChebyshevLocal
