import IntervalTotals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x y : G}

theorem three_distinct_trivial (hx : orderOf x = 3) (hy : orderOf y = 3)
    (hn : Subgroup.zpowers x ≠ Subgroup.zpowers y) (a : G)
    (ha : a ∈ Subgroup.zpowers x) (hb : a ∈ Subgroup.zpowers y) : a = 1 := by
  by_contra he
  have ht {z : G} (hz : orderOf z = 3) (hm : a ∈ Subgroup.zpowers z) :
      Subgroup.zpowers a = Subgroup.zpowers z := by
    rcases three_generators hz he hm with h|h
    · rw [h]
    · rw [h,Subgroup.zpowers_inv]
  exact hn ((ht hx ha).symm.trans (ht hy hb))

theorem order_three_two (hx : orderOf x = 3) (hy : y ∈ Subgroup.zpowers x)
    (he : y^2 = 1) : y = 1 := by
  have ht := rotation_square_root hx hy
  rwa [inv_pow,he,inv_one,eq_comm] at ht

variable {h k : ThreeVertex H} {u : CubeFiber K h} {v : CubeFiber K k}
variable {S : ThroughSix u.val} {T : ThroughSix v.val}

abbrev joinMeet (S : ThroughSix u.val) (T : ThroughSix v.val) := fiberJoin S ⊓ fiberJoin T

abbrev diagMeet (u : CubeFiber K h) (S : ThroughSix u.val)
    (v : CubeFiber K k) (T : ThroughSix v.val) := centralTwos u S ⊓ centralTwos v T

theorem join_meet_square (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val)
    {a : Effective H K} (ha : a ∈ joinMeet S T) : a^2 = 1 :=
  three_distinct_trivial (cube_order u) (cube_order v) hn _
    (join_square u S a ha.1) (join_square v T a ha.2)

theorem join_meet_elementary (S : ThroughSix u.val) (T : ThroughSix v.val)
    (hn : Subgroup.zpowers u.val ≠ Subgroup.zpowers v.val) :
    IsMulCommutative ↥(joinMeet S T) ∧ Monoid.exponent ↥(joinMeet S T) ∣ 2 := by
  have hs (a : joinMeet S T) : a^2 = 1 := Subtype.ext (join_meet_square hn a.property)
  refine ⟨?_,Monoid.exponent_dvd_iff_forall_pow_eq_one.mpr hs⟩
  have hi (a : joinMeet S T) : a⁻¹ = a :=
    inv_eq_iff_mul_eq_one.mpr (by rw [← pow_two,hs])
  apply isMulCommutative_iff.mpr
  intro a b
  exact (hi (a*b)).symm.trans (by rw [mul_inv_rev,hi,hi])

theorem diag_meet_le (u : CubeFiber K h) (S : ThroughSix u.val)
    (v : CubeFiber K k) (T : ThroughSix v.val) : diagMeet u S v T ≤ joinMeet S T :=
  inf_le_inf (join_twos_le u S) (join_twos_le v T)

#print axioms three_distinct_trivial
#print axioms order_three_two
#print axioms join_meet_square
#print axioms join_meet_elementary
#print axioms diag_meet_le

end Effective
end ChebyshevLocal
