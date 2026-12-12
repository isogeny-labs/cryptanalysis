import FanoJoins

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}
variable {A B L M : Subgroup (Effective H K)}

def directionPoint (u : CubeFiber K h) (S : ThroughSix u.val) (P : FiberPair u.val) :=
  pairBranch u P ⊓ abelianLine u S

theorem direction_mem (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (P : FiberPair u.val) : directionPoint u S P ∈ sixLayer u S :=
  line_meet_point hc (pair_line_mem u S P) (abelian_line_mem u S) (pair_ne_abelian u S P)

theorem direction_cyclic (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (P : FiberPair u.val) : IsCyclic ↥(directionPoint u S P) :=
  (cyclic_point_iff (direction_mem u S hc P)).mpr inf_le_right

theorem unique_cyclic_on_pair (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (P : FiberPair u.val) : ∃! A, A ∈ pointsOn u S (pairBranch u P) ∧ IsCyclic ↥A := by
  have hp := direction_mem u S hc P
  refine ⟨_,⟨⟨hp,inf_le_left⟩,direction_cyclic u S hc P⟩,?_⟩
  rintro A ⟨⟨ha,hl⟩,ht⟩
  exact point_eq_of_le ha hp (le_inf hl ((cyclic_point_iff ha).mp ht))

theorem direction_ne_fiber (u : CubeFiber K h) (S U : ThroughSix u.val) (P : FiberPair u.val) :
    directionPoint u S P ≠ U.val := by
  intro he
  exact fiber_not_flat u S U (he.symm.le.trans inf_le_right)

theorem pair_points (u : CubeFiber K h) (S : ThroughSix u.val) (hc : ringChar K ≠ 2)
    (P : FiberPair u.val) (U V : ThroughSix u.val) (he : P.val = {U,V}) :
    pointsOn u S (pairBranch u P) = {directionPoint u S P,U.val,V.val} := by
  ext A
  constructor
  · rintro ⟨ha,hl⟩
    rcases ha with ⟨p,rfl⟩|⟨W,rfl⟩
    · left
      exact point_eq_of_le (u := u) (S := S) (Or.inl ⟨p,rfl⟩) (direction_mem u S hc P)
        (le_inf hl (sup_le_sup_left (point_le u S p) _))
    · have hm := (pair_incidence u P W).mp hl
      rw [he,Finset.mem_insert,Finset.mem_singleton] at hm
      rcases hm with rfl|rfl <;> simp
  · rintro (rfl|rfl|rfl)
    · exact ⟨direction_mem u S hc P,inf_le_left⟩
    · exact ⟨Or.inr ⟨U,rfl⟩,(pair_incidence u P U).mpr (by simp [he])⟩
    · exact ⟨Or.inr ⟨V,rfl⟩,(pair_incidence u P V).mpr (by simp [he])⟩

theorem line_degree (hc : ringChar K ≠ 2) (hl : L ∈ twelveLayer u S) :
    (pointsOn u S L).ncard = 3 := by
  rcases hl with rfl|⟨P,rfl⟩
  · change (pointsOn u S (abelianLine u S)).ncard = _
    rw [abelian_points,Set.ncard_range_of_injective (cyclic_branch_injective u S),point_count u S hc]
  · obtain ⟨U,V,hn,he⟩ := Finset.card_eq_two.mp P.property
    exact Set.ncard_eq_three.mpr ⟨_,_,_,direction_ne_fiber u S U P,direction_ne_fiber u S V P,
      fun e => hn (Subtype.ext e),pair_points u S hc P U V he⟩

#print axioms direction_mem
#print axioms direction_cyclic
#print axioms unique_cyclic_on_pair
#print axioms direction_ne_fiber
#print axioms pair_points
#print axioms line_degree

end Effective
end ChebyshevLocal
