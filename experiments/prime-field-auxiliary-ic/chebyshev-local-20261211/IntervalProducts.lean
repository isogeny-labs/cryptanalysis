import IntervalFactors

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem rotation_in_six (u : CubeFiber K h) (S : ThroughSix u.val) :
    Subgroup.zpowers u.val ≤ S.val := Subgroup.zpowers_le.mpr S.property.1

theorem factor_central (u : CubeFiber K h) (S : ThroughSix u.val)
    {B D : Subgroup (Effective H K)} (hb : B ≤ S.val) (hd : D ≤ centralTwos u S) :
    D ≤ subCentral B :=
  fun _ ha => Subgroup.mem_centralizer_iff.mpr fun b h =>
    Subgroup.mem_centralizer_iff.mp (hd ha).1 b (hb h)

theorem factor_card (u : CubeFiber K h) (S : ThroughSix u.val)
    {B D : Subgroup (Effective H K)} (hb : B ≤ S.val) (hd : D ≤ centralTwos u S) :
    Nat.card ↥(B ⊔ D : Subgroup _) = Nat.card ↥B * Nat.card ↥D := by
  let f := centralMultiply B D (factor_central u S hb hd)
  have hi : Function.Injective f := by
    apply (injective_iff_map_eq_one _).mpr
    intro p he
    change p.1.val*p.2.val = 1 at he
    have hc : p.1.val ∈ subCentral S.val := by
      rw [mul_eq_one_iff_eq_inv.mp he]
      exact Subgroup.inv_mem _ (hd p.2.property).1
    have hs := six_intersection (cube_order u) S _ (hb p.1.property) hc
    rw [hs,one_mul] at he
    exact Prod.ext (Subtype.ext hs) (Subtype.ext he)
  rw [← central_multiply_range B D (factor_central u S hb hd),
    ← Nat.card_congr (MonoidHom.ofInjective hi).toEquiv,Nat.card_prod]

theorem factor_recover (u : CubeFiber K h) (S : ThroughSix u.val)
    {B D : Subgroup (Effective H K)} (hb : B ≤ S.val) (hd : D ≤ centralTwos u S) :
    (B ⊔ D) ⊓ centralTwos u S = D := by
  refine le_antisymm ?_ (le_inf le_sup_right hd)
  rintro a ⟨ha,hc⟩
  rw [← central_multiply_range B D (factor_central u S hb hd)] at ha
  obtain ⟨p,rfl⟩ := ha
  change p.1.val*p.2.val ∈ centralTwos u S at hc
  have ht := ((centralTwos u S).mul_mem_cancel_right (hd p.2.property)).mp hc
  change p.1.val*p.2.val ∈ D
  rw [six_intersection (cube_order u) S _ (hb p.1.property) ht.1,one_mul]
  exact p.2.property

def flatJoin (u : CubeFiber K h) (D : Subgroup (Effective H K)) :=
  Subgroup.zpowers u.val ⊔ D

theorem flat_order (u : CubeFiber K h) (S : ThroughSix u.val)
    {D : Subgroup (Effective H K)} (hd : D ≤ centralTwos u S) :
    Nat.card ↥(flatJoin u D) = 3 * Nat.card ↥D := by
  rw [flatJoin,factor_card u S (rotation_in_six u S) hd,Nat.card_zpowers,cube_order u]

theorem flat_abelian (u : CubeFiber K h) (S : ThroughSix u.val)
    {D : Subgroup (Effective H K)} (hd : D ≤ centralTwos u S) :
    IsMulCommutative ↥(flatJoin u D) := by
  unfold flatJoin
  rw [← central_multiply_range _ _ (factor_central u S (rotation_in_six u S) hd)]
  apply isMulCommutative_iff.mpr
  rintro ⟨_,p,rfl⟩ ⟨_,q,rfl⟩
  apply Subtype.ext
  change p.1.val*p.2.val*(q.1.val*q.2.val) = q.1.val*q.2.val*(p.1.val*p.2.val)
  have hc (a b : ↥D) : Commute a.val b.val := by
    let c : subNormal S.val := ⟨b.val,Subgroup.centralizer_le_normalizer _ (hd b.property).1⟩
    let d : subNormal S.val := ⟨a.val,Subgroup.centralizer_le_normalizer _ (hd a.property).1⟩
    exact congrArg Subtype.val (Subgroup.mem_center_iff.mp
      ((normal_center_iff u S c).mpr (hd b.property).1) d)
  have ht (a : ↥(Subgroup.zpowers u.val)) (b : ↥D) : Commute a.val b.val :=
    Subgroup.mem_centralizer_iff.mp (factor_central u S (rotation_in_six u S) hd b.property) _ a.property
  have hr : Commute p.1.val q.1.val :=
    congrArg Subtype.val (IsCyclic.commGroup.mul_comm p.1 q.1)
  exact (hr.mul_right (ht _ _)).mul_left ((ht _ _).symm.mul_right (hc _ _))

#print axioms rotation_in_six
#print axioms factor_central
#print axioms factor_card
#print axioms factor_recover
#print axioms flat_order
#print axioms flat_abelian

end Effective
end ChebyshevLocal
