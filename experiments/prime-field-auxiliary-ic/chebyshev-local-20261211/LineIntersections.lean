import CliqueTies

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y z w : OrientedLift K h}
variable {i j k : Fin 3}

variable {A B : Set (OrientedLift K h)}

variable {a b : Kˣ}

theorem line_through (hc : IsConj h.val h.val⁻¹) (i : Fin 3) (a : Kˣ) :
    (joinLine h i a).Nonempty := by
  obtain ⟨j,hj⟩ := exists_ne i
  obtain ⟨u,_⟩ := (join_line_chart hc hj.symm a).2 1
  exact ⟨u.val,u.property⟩

theorem lines_cross (hc : IsConj h.val h.val⁻¹) (hn : i ≠ j) (a b : Kˣ) :
    (joinLine h i a ∩ joinLine h j b).ncard = 1 := by
  obtain ⟨u,hu,he⟩ := weight_cross ((liftChart K hc).symm (1,1)) hn a b
  apply Set.ncard_eq_one.mpr
  refine ⟨u,?_⟩
  ext x
  exact ⟨fun hx => he x hx,by rintro rfl; exact hu⟩

theorem parallel_disjoint (h : ThreeVertex H) (i : Fin 3) (hn : a ≠ b) :
    Disjoint (joinLine h i a) (joinLine h i b) := by
  apply Set.disjoint_left.mpr
  intro x hx hy
  exact hn ((show weightAt x i = a from hx).symm.trans hy)

theorem lines_meet [Fintype K] (hc : IsConj h.val h.val⁻¹) (i j : Fin 3) (a b : Kˣ) :
    (joinLine h i a ∩ joinLine h j b).ncard =
      if i = j then if a = b then Fintype.card K - 1 else 0 else 1 := by
  split
  next he =>
    subst j
    split
    next he =>
      subst b
      rw [Set.inter_self]
      exact line_size hc ⟨i,a,rfl⟩
    next hn => rw [Set.disjoint_iff_inter_eq_empty.mp (parallel_disjoint h i hn),Set.ncard_empty]
  next hn => exact lines_cross hc hn a b

def parallelLines (A B : Set (OrientedLift K h)) := A = B ∨ Disjoint A B

theorem parallel_iff [Fintype K] (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)
    (i j : Fin 3) (a b : Kˣ) :
    parallelLines (joinLine h i a) (joinLine h j b) ↔ i = j := by
  constructor
  · intro hp
    by_contra hn
    have hs := lines_cross hc hn a b
    rcases hp with he|hd
    · rw [he,Set.inter_self,line_size hc ⟨j,b,rfl⟩] at hs
      omega
    · rw [Set.disjoint_iff_inter_eq_empty.mp hd,Set.ncard_empty] at hs
      contradiction
  · rintro rfl
    by_cases he : a = b
    · exact Or.inl (by rw [he])
    · exact Or.inr (parallel_disjoint h i he)

theorem sign_intersection (x y : OrientedLift K h) :
    signBlock x ∩ signBlock y = if x ∈ signBlock y then signBlock x else ∅ := by
  split
  next he => rw [sign_block_eq.mpr he,Set.inter_self]
  next hn =>
    apply Set.eq_empty_of_forall_notMem
    intro z hz
    exact hn (sign_block_eq.mp ((sign_block_eq.mpr hz.1).symm.trans (sign_block_eq.mpr hz.2)))

theorem signs_meet (hc : ringChar K ≠ 2) (x y : OrientedLift K h) :
    (signBlock x ∩ signBlock y).ncard = if x ∈ signBlock y then 4 else 0 := by
  rw [sign_intersection]
  split
  · exact exceptional_size (block_exceptional x hc)
  · exact Set.ncard_empty _

#print axioms line_through
#print axioms lines_cross
#print axioms parallel_disjoint
#print axioms lines_meet
#print axioms parallel_iff
#print axioms sign_intersection
#print axioms signs_meet

end Effective
end ChebyshevLocal
