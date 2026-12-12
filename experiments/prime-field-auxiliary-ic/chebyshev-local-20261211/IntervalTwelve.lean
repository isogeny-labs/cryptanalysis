import IntervalPairs

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem pair_branch_nonabelian (u : CubeFiber K h) (P : FiberPair u.val) :
    ¬ IsMulCommutative ↥(pairBranch u P) := by
  obtain ⟨S,T,_,he⟩ := Finset.card_eq_two.mp P.property
  have hl := (pair_incidence u P S).mpr (by simp [he])
  intro ha
  apply S.property.2.2
  apply isMulCommutative_iff.mpr
  intro a b
  apply Subgroup.inclusion_injective hl
  rw [map_mul,map_mul,isMulCommutative_iff.mp ha]

def twelveLayer (u : CubeFiber K h) (S : ThroughSix u.val) :=
  insert (flatJoin u (centralTwos u S)) (Set.range (pairBranch u))

theorem twelve_layer_order (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    {T : Subgroup (Effective H K)} (ht : T ∈ twelveLayer u S) : Nat.card ↥T = 12 := by
  rcases ht with rfl|⟨p,rfl⟩
  · rw [flat_order u S le_rfl,central_twos_card,ite_eq_right hc]
  · exact pair_branch_order u p

theorem twelve_layer_count (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    (twelveLayer u S).ncard = 7 := by
  have hn : flatJoin u (centralTwos u S) ∉ Set.range (pairBranch u) := by
    rintro ⟨p,he⟩
    apply pair_branch_nonabelian u p
    rw [he]
    exact flat_abelian u S le_rfl
  let _ : Finite (FiberPair u.val) := Nat.finite_of_card_ne_zero (by rw [fiber_pair_count u S hc]; decide)
  rw [twelveLayer,Set.ncard_insert_of_notMem hn (Set.finite_range _),
    Set.ncard_range_of_injective (pair_branch_injective u),fiber_pair_count u S hc]

theorem sign_join_pair (u : CubeFiber K h) (S U : ThroughSix u.val) (p : SignPoint u S) :
    U.val ⊔ Subgroup.zpowers p.val.val ∈ Set.range (pairBranch u) := by
  obtain ⟨z,he⟩ := generated_six_surjective (cube_order u) U
  have hz : z.val ∈ U.val := by rw [← he]; exact (six_members _ _).2
  let c : centralTwos u U := ⟨p.val.val,by rw [twos_same u U S]; exact p.val.property⟩
  let V := twistSix u U z hz c
  have hn : U ≠ V := by
    intro hv
    have ht := (twist_injective u U z hz) ((twist_one u U z hz).trans hv)
    exact p.property (Subtype.ext (congrArg (fun a : centralTwos u U => a.val) ht.symm))
  let P : FiberPair u.val := ⟨{U,V},by simp [hn]⟩
  exact ⟨P,(pair_eq u P U V rfl).trans (twist_join u U z hz c)⟩

theorem six_layer_bounds (u : CubeFiber K h) (S : ThroughSix u.val)
    {T : Subgroup (Effective H K)} (ht : T ∈ sixLayer u S) :
    Subgroup.zpowers u.val ≤ T ∧ T ≤ fiberJoin S := by
  rcases ht with ⟨p,rfl⟩|⟨U,rfl⟩
  · exact ⟨le_sup_left,sup_le (join_rotation_le u S) ((point_le u S p).trans (join_twos_le u S))⟩
  · exact ⟨rotation_in_six u U,fiber_join_contains u S U⟩

theorem twelve_layer_bounds (u : CubeFiber K h) (S : ThroughSix u.val)
    {T : Subgroup (Effective H K)} (ht : T ∈ twelveLayer u S) :
    Subgroup.zpowers u.val ≤ T ∧ T ≤ fiberJoin S := by
  rcases ht with rfl|⟨P,rfl⟩
  · exact ⟨le_sup_left,sup_le (join_rotation_le u S) (join_twos_le u S)⟩
  · obtain ⟨A,B,_,he⟩ := Finset.card_eq_two.mp P.property
    rw [pair_eq u P A B he]
    exact ⟨(rotation_in_six u A).trans le_sup_left,
      sup_le (fiber_join_contains u S A) (fiber_join_contains u S B)⟩

#print axioms pair_branch_nonabelian
#print axioms twelve_layer_order
#print axioms twelve_layer_count
#print axioms sign_join_pair
#print axioms six_layer_bounds
#print axioms twelve_layer_bounds

end Effective
end ChebyshevLocal
