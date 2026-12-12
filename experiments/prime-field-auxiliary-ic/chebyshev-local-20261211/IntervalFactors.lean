import JoinQuotient

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem twos_same (u : CubeFiber K h) (S T : ThroughSix u.val) :
    centralTwos u S = centralTwos u T := by
  ext c
  change c ∈ subCentral S.val ∧ c^2 = 1 ↔ c ∈ subCentral T.val ∧ c^2 = 1
  rw [six_central_map u S,six_central_map u T]

theorem join_same (u : CubeFiber K h) (S T : ThroughSix u.val) :
    fiberJoin S = fiberJoin T := by
  have hl (A B : ThroughSix u.val) : fiberJoin A ≤ fiberJoin B := by
    rw [fiber_join_eq u A,twos_same u A B]
    apply sup_le (fiber_join_contains u B A)
    rw [fiber_join_eq u B]
    exact le_sup_right
  exact le_antisymm (hl S T) (hl T S)

theorem join_twos_le (u : CubeFiber K h) (S : ThroughSix u.val) :
    centralTwos u S ≤ fiberJoin S := by
  rw [fiber_join_eq u S]
  exact le_sup_right

theorem join_finite (u : CubeFiber K h) (S : ThroughSix u.val) : Finite ↥(fiberJoin S) :=
  Nat.finite_of_card_ne_zero (by rw [fiber_join_order u S]; split <;> decide)

theorem outside_rotation (u : CubeFiber K h) (S : ThroughSix u.val)
    (s : Effective H K) (hs : s ∈ S.val) (hn : s ∉ Subgroup.zpowers u.val) :
    orderOf s = 2 ∧ s*u.val*s⁻¹ = u.val⁻¹ := by
  obtain ⟨z,rfl⟩ := generated_six_surjective (cube_order u) S
  rcases (six_elements (cube_order u) z s).mp hs with rfl|rfl|rfl|hr
  · exact (hn (Subgroup.one_mem _)).elim
  · exact (hn (Subgroup.mem_zpowers _)).elim
  · exact (hn (Subgroup.inv_mem _ (Subgroup.mem_zpowers _))).elim
  · exact reflection_inverts (cube_order u) z hr

-- If an intermediate subgroup contains no fiber member, only rotations
-- can appear in the first coordinate of the direct product.
theorem interval_split (u : CubeFiber K h) (S : ThroughSix u.val)
    (T : Subgroup (Effective H K)) (hx : u.val ∈ T) (ht : T ≤ fiberJoin S) :
    T = Subgroup.zpowers u.val ⊔ (T ⊓ centralTwos u S) ∨
      ∃ U : ThroughSix u.val, T = U.val ⊔ (T ⊓ centralTwos u S) := by
  by_cases hm : ∃ U : ThroughSix u.val, U.val ≤ T
  · obtain ⟨U,hu⟩ := hm
    refine Or.inr ⟨U,le_antisymm ?_ (sup_le hu inf_le_left)⟩
    rw [join_same u S U] at ht
    rw [twos_same u S U]
    intro a ha
    obtain ⟨s,hs,c,hc,rfl⟩ := join_parts u U a (ht ha)
    exact Subgroup.mul_mem_sup hs ⟨(T.mul_mem_cancel_left (hu hs)).mp ha,hc⟩
  · left
    apply le_antisymm _ (sup_le (Subgroup.zpowers_le.mpr hx) inf_le_left)
    intro a ha
    obtain ⟨s,hs,c,hc,rfl⟩ := join_parts u S a (ht ha)
    by_cases hr : s ∈ Subgroup.zpowers u.val
    · have hle : Subgroup.zpowers u.val ≤ T := Subgroup.zpowers_le.mpr hx
      exact Subgroup.mul_mem_sup hr ⟨(T.mul_mem_cancel_left (hle hr)).mp ha,hc⟩
    · let z : Inverters u.val := ⟨s,outside_rotation u S s hs hr⟩
      exact (hm ⟨twistSix u S z hs ⟨c,hc⟩,six_le.mpr ⟨hx,ha⟩⟩).elim

#print axioms twos_same
#print axioms join_same
#print axioms join_twos_le
#print axioms join_finite
#print axioms outside_rotation
#print axioms interval_split

end Effective
end ChebyshevLocal
