import SixFamily

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

def sixMeeting (x : G) (S : Subgroup G) : Set G :=
  {y | IsConj x y ∧ y ∈ S}

theorem conjugate_order {y : G} (he : IsConj x y) : orderOf y = orderOf x := by
  obtain ⟨a,rfl⟩ := isConj_iff.mp he
  exact MulEquiv.orderOf_eq (MulAut.conj a) x

theorem six_meeting_pair (hx : orderOf x = 3) (S : SixFamily x)
    (y : G) (hy : y ∈ sixMeeting x S.val) :
    sixMeeting x S.val = {y,y⁻¹} := by
  obtain ⟨hc,hm⟩ := hy
  have ho := (conjugate_order hc).trans hx
  let T : ThroughSix y := ⟨S.val,hm,S.property.2⟩
  obtain ⟨w,hw⟩ := generated_six_surjective ho T
  have he : sixGroup y w.val = S.val := congrArg Subtype.val hw
  ext z
  constructor
  · rintro ⟨hz,ht⟩
    rw [← he] at ht
    exact (six_threes ho w z).mp ⟨ht,(conjugate_order hz).trans hx⟩
  · rintro (rfl|hz)
    · exact ⟨hc,hm⟩
    · have hzi : z = y⁻¹ := hz
      rw [hzi]
      exact ⟨hc.trans (isConj_iff.mpr ⟨w.val,w.property.2⟩),S.val.inv_mem hm⟩

theorem six_meeting_count (hx : orderOf x = 3) (S : SixFamily x) :
    Nat.card (sixMeeting x S.val) = 2 := by
  obtain ⟨y,hy,hm⟩ := S.property.1
  rw [six_meeting_pair hx S y ⟨hy,hm⟩]
  exact Set.ncard_pair (three_not_self ((conjugate_order hy).trans hx))

variable {h : ThreeVertex H}

theorem normalizes_through (u : CubeFiber K h) (S : ThroughSix u.val) (a : Effective H K) :
    a ∈ Subgroup.normalizer (S.val : Set (Effective H K)) ↔ a*u.val*a⁻¹ ∈ S.val := by
  rw [sub_normalizes]
  constructor
  · intro he
    exact he ▸ (sub_conj_apply a u.val S.val).mpr S.property.1
  · intro hm
    have hp : u.val ∈ subConj a⁻¹ S.val := by rw [sub_conj_mem,inv_inv]; exact hm
    let T : ThroughSix u.val :=
      ⟨_,hp,sub_conj_properties a⁻¹ _ S.property.2.1 S.property.2.2⟩
    have he := (six_no_fusion u S T).mp ⟨a⁻¹,rfl⟩
    have ht : S.val = subConj a⁻¹ S.val := congrArg Subtype.val he
    exact (congrArg (subConj a) ht).trans (by rw [← sub_conj_mul,mul_inv_cancel,sub_conj_one])

def normalizerImage (u : CubeFiber K h) (S : ThroughSix u.val)
    (a : Subgroup.normalizer (S.val : Set (Effective H K))) : ↥(sixMeeting u.val S.val) :=
  ⟨a.val*u.val*a.val⁻¹,isConj_iff.mpr ⟨_,rfl⟩,(normalizes_through u S a.val).mp a.property⟩

theorem normalizer_fiber (u : CubeFiber K h) (S : ThroughSix u.val)
    (y : ↥(sixMeeting u.val S.val)) :
    Nat.card {a // normalizerImage u S a = y} = centralOrder u.val := by
  rw [← conjugator_count u.val ⟨y.val,y.property.1⟩]
  apply Nat.card_congr
  let p := fun a : Effective H K => a ∈ Subgroup.normalizer (S.val : Set (Effective H K))
  let q := fun a : Effective H K => a*u.val*a⁻¹ = y.val
  refine Equiv.trans ?_ ((Equiv.subtypeSubtypeEquivSubtypeInter p q).trans ?_)
  · apply Equiv.subtypeEquivRight
    intro a
    exact Subtype.ext_iff
  · apply Equiv.subtypeEquivRight
    intro a
    rw [Subtype.ext_iff]
    change p a ∧ q a ↔ q a
    refine and_iff_right_of_imp (fun he => (normalizes_through u S a).mpr ?_)
    unfold q at he
    rw [he]
    exact y.property.2

#print axioms conjugate_order
#print axioms six_meeting_pair
#print axioms six_meeting_count
#print axioms normalizes_through
#print axioms normalizer_fiber

end Effective
end ChebyshevLocal
