import IntervalLines

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

def cyclicBranch (u : CubeFiber K h) (S : ThroughSix u.val) (p : SignPoint u S) :=
  flatJoin u (Subgroup.zpowers p.val.val)

theorem cyclic_branch_order (u : CubeFiber K h) (S : ThroughSix u.val) (p : SignPoint u S) :
    Nat.card ↥(cyclicBranch u S p) = 6 := by
  rw [cyclicBranch,flat_order u S (point_le u S p),Nat.card_zpowers,point_order u S p]

theorem cyclic_branch_type (u : CubeFiber K h) (S : ThroughSix u.val) (p : SignPoint u S) :
    IsCyclic ↥(cyclicBranch u S p) := by
  have hc : Commute u.val p.val.val :=
    Subgroup.mem_centralizer_iff.mp p.val.property.1 _ S.property.1
  let a : cyclicBranch u S p := ⟨_,Subgroup.mul_mem_sup (Subgroup.mem_zpowers u.val)
    (Subgroup.mem_zpowers p.val.val)⟩
  let _ : Finite ↥(cyclicBranch u S p) := Nat.finite_of_card_ne_zero (by rw [cyclic_branch_order]; decide)
  apply isCyclic_of_orderOf_eq_card a
  rw [← Subgroup.orderOf_coe a,cyclic_branch_order]
  change orderOf (u.val*p.val.val) = 6
  rw [hc.orderOf_mul_eq_mul_orderOf_of_coprime (by rw [cube_order u,point_order u S p]; decide),
    cube_order u,point_order u S p]

theorem cyclic_branch_injective (u : CubeFiber K h) (S : ThroughSix u.val) :
    Function.Injective (cyclicBranch u S) := by
  intro p q he
  have ht : Subgroup.zpowers p.val.val = Subgroup.zpowers q.val.val := by
    rw [← factor_recover u S (rotation_in_six u S) (point_le u S p),
      ← factor_recover u S (rotation_in_six u S) (point_le u S q)]
    exact congrArg (fun B => B ⊓ centralTwos u S) he
  have hm := Subgroup.mem_zpowers p.val.val
  rw [ht] at hm
  rcases two_power_mem (point_order u S q) hm with hp|hp
  · exact (p.property (Subtype.ext hp)).elim
  · exact Subtype.ext (Subtype.ext hp)

theorem through_count_all (u : CubeFiber K h) (S : ThroughSix u.val) :
    Nat.card (ThroughSix u.val) = if ringChar K = 2 then 1 else 4 := by
  obtain ⟨z,he⟩ := generated_six_surjective (cube_order u) S
  have hz : z.val ∈ S.val := by rw [← he]; exact (six_members _ _).2
  rw [← Nat.card_congr (Equiv.ofBijective _ (twist_bijective u S z hz)),central_twos_card]

theorem through_finite (u : CubeFiber K h) (S : ThroughSix u.val) :
    Finite (ThroughSix u.val) :=
  Nat.finite_of_card_ne_zero (by rw [through_count_all u S]; split <;> decide)

def sixLayer (u : CubeFiber K h) (S : ThroughSix u.val) :=
  Set.range (cyclicBranch u S) ∪ Set.range (fun U : ThroughSix u.val => U.val)

theorem six_layer_order (u : CubeFiber K h) (S : ThroughSix u.val)
    {T : Subgroup (Effective H K)} (ht : T ∈ sixLayer u S) : Nat.card ↥T = 6 := by
  rcases ht with ⟨p,rfl⟩|⟨U,rfl⟩
  · exact cyclic_branch_order u S p
  · exact U.property.2.1

theorem six_layer_disjoint (u : CubeFiber K h) (S : ThroughSix u.val) :
    Disjoint (Set.range (cyclicBranch u S)) (Set.range (fun U : ThroughSix u.val => U.val)) := by
  apply Set.disjoint_left.mpr
  rintro _ ⟨p,rfl⟩ ⟨U,he⟩
  have ht := flat_abelian u S (point_le u S p)
  change IsMulCommutative ↥(cyclicBranch u S p) at ht
  change U.val = cyclicBranch u S p at he
  rw [← he] at ht
  exact U.property.2.2 ht

theorem six_layer_count (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2) :
    (sixLayer u S).ncard = 7 := by
  let _ := through_finite u S
  let _ := twos_finite u S
  rw [sixLayer,Set.ncard_union_eq (six_layer_disjoint u S) (Set.finite_range _) (Set.finite_range _),
    Set.ncard_range_of_injective (cyclic_branch_injective u S),
    Set.ncard_range_of_injective Subtype.val_injective,point_count u S hc,
    through_count_all u S,ite_eq_right hc]

#print axioms cyclic_branch_order
#print axioms cyclic_branch_type
#print axioms cyclic_branch_injective
#print axioms through_count_all
#print axioms through_finite
#print axioms six_layer_order
#print axioms six_layer_disjoint
#print axioms six_layer_count

end Effective
end ChebyshevLocal
