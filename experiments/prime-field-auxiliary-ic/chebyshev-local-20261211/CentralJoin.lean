import TwistFiber

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

def centralMultiply (S D : Subgroup G) (hd : D ≤ subCentral S) :
    (↥S × ↥D) →* G where
  toFun p := p.1.val*p.2.val
  map_one' := one_mul _
  map_mul' p q := by
    change (p.1.val*q.1.val)*(p.2.val*q.2.val) = (p.1.val*p.2.val)*(q.1.val*q.2.val)
    have he := Subgroup.mem_centralizer_iff.mp (hd p.2.property) q.1.val q.1.property
    rw [mul_assoc,← mul_assoc q.1.val,he,mul_assoc,mul_assoc]

theorem central_multiply_range (S D : Subgroup G) (hd : D ≤ subCentral S) :
    (centralMultiply S D hd).range = S ⊔ D := by
  apply le_antisymm
  · rintro _ ⟨p,rfl⟩
    exact Subgroup.mul_mem_sup p.1.property p.2.property
  · apply sup_le
    · exact fun a ha => ⟨(⟨a,ha⟩,1),mul_one a⟩
    · exact fun b hb => ⟨(1,⟨b,hb⟩),one_mul b⟩

theorem central_multiply_injective (hx : orderOf x = 3) (S : ThroughSix x)
    (D : Subgroup G) (hd : D ≤ subCentral S.val) :
    Function.Injective (centralMultiply S.val D hd) := by
  apply (injective_iff_map_eq_one _).mpr
  intro p he
  change p.1.val*p.2.val = 1 at he
  have hc : p.1.val ∈ subCentral S.val := by
    rw [mul_eq_one_iff_eq_inv.mp he]
    exact Subgroup.inv_mem _ (hd p.2.property)
  have hs := six_intersection hx S _ p.1.property hc
  rw [hs,one_mul] at he
  exact Prod.ext (Subtype.ext hs) (Subtype.ext he)

def centralJoinEquiv (hx : orderOf x = 3) (S : ThroughSix x)
    (D : Subgroup G) (hd : D ≤ subCentral S.val) :
    (↥S.val × ↥D) ≃* ↥(S.val ⊔ D : Subgroup G) := by
  rw [← central_multiply_range S.val D hd]
  exact MonoidHom.ofInjective (central_multiply_injective hx S D hd)

theorem central_join_card (hx : orderOf x = 3) (S : ThroughSix x)
    (D : Subgroup G) (hd : D ≤ subCentral S.val) :
    Nat.card ↥(S.val ⊔ D : Subgroup G) = 6 * Nat.card ↥D := by
  rw [← Nat.card_congr (centralJoinEquiv hx S D hd).toEquiv,Nat.card_prod,S.property.2.1]

variable {h : ThreeVertex H}

theorem twist_join (u : CubeFiber K h) (S : ThroughSix u.val) (z : Inverters u.val)
    (hz : z.val ∈ S.val) (c : centralTwos u S) :
    S.val ⊔ (twistSix u S z hz c).val = S.val ⊔ Subgroup.zpowers c.val := by
  apply le_antisymm
  · apply sup_le le_sup_left
    have hl : S.val ≤ S.val ⊔ Subgroup.zpowers c.val := le_sup_left
    exact six_le.mpr ⟨hl S.property.1,Subgroup.mul_mem_sup hz (Subgroup.mem_zpowers _)⟩
  · apply sup_le le_sup_left
    apply Subgroup.zpowers_le.mpr
    let T := twistSix u S z hz c
    have hl : S.val ≤ S.val ⊔ T.val := le_sup_left
    have hr : T.val ≤ S.val ⊔ T.val := le_sup_right
    exact (Subgroup.mul_mem_cancel_left _ (hl hz)).mp (hr (twist_generator u S z hz c))

#print axioms centralMultiply
#print axioms centralJoinEquiv

#print axioms central_multiply_range
#print axioms central_multiply_injective
#print axioms central_join_card
#print axioms twist_join

end Effective
end ChebyshevLocal
