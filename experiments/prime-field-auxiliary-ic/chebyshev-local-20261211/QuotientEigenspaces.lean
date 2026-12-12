import ProjectorProducts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

abbrev QuotientVector (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  TargetBlock h U → ℚ

def InWalkSpace (i : WalkMode) (v : QuotientVector h U) :=
  (weightMatrix h U).mulVec v = walkRoot K i • v

theorem split_vector (v : QuotientVector h U) :
    (projector h U constant).mulVec v + (projector h U plus).mulVec v +
      (projector h U minus).mulVec v = v := by
  rw [← Matrix.add_mulVec,← Matrix.add_mulVec,projector_sum,Matrix.one_mulVec]

include hc hr in
theorem into_walk_space (i : WalkMode) (v : QuotientVector h U) :
    InWalkSpace i ((projector h U i).mulVec v) := by
  rw [InWalkSpace,Matrix.mulVec_mulVec,projector_eigen hc hr,Matrix.smul_mulVec]

include hc hr hu in
theorem kill_other_space {v : QuotientVector h U} (hv : InWalkSpace j v) (hne : i ≠ j) :
    (projector h U i).mulVec v = 0 := by
  have he := congrArg (projector h U i).mulVec hv
  change (projector h U i).mulVec ((weightMatrix h U).mulVec v) =
    (projector h U i).mulVec (walkRoot K j • v) at he
  rw [Matrix.mulVec_mulVec,projector_right hc hr hu,Matrix.smul_mulVec,Matrix.mulVec_smul] at he
  have hz : (walkRoot K i - walkRoot K j) • (projector h U i).mulVec v = 0 := by
    rw [sub_smul,he,sub_self]
  exact (smul_eq_zero.mp hz).resolve_left (sub_ne_zero.mpr ((root_injective K).ne hne))

include hc hr hu in
theorem fix_walk_space {v : QuotientVector h U} (hv : InWalkSpace i v) :
    (projector h U i).mulVec v = v := by
  have he := split_vector v
  cases i
  · rw [kill_other_space hc hr hu hv (show plus ≠ constant by decide),
      kill_other_space hc hr hu hv (show minus ≠ constant by decide),add_zero,add_zero] at he
    exact he
  · rw [kill_other_space hc hr hu hv (show constant ≠ plus by decide),
      kill_other_space hc hr hu hv (show minus ≠ plus by decide),zero_add,add_zero] at he
    exact he
  · rw [kill_other_space hc hr hu hv (show constant ≠ minus by decide),
      kill_other_space hc hr hu hv (show plus ≠ minus by decide),zero_add,zero_add] at he
    exact he

include hc hr hu in
theorem projector_image (i : WalkMode) :
    Set.range (projector h U i).mulVec = {v | InWalkSpace i v} := by
  ext v
  constructor
  · rintro ⟨u,rfl⟩
    exact into_walk_space hc hr i u
  · intro hv
    exact ⟨v,fix_walk_space hc hr hu hv⟩

def Decomposes (v : QuotientVector h U) (c : WalkMode → QuotientVector h U) :=
  (∀ i, InWalkSpace i (c i)) ∧ c constant + c plus + c minus = v

include hc hr hu in
theorem unique_walk_split (v : QuotientVector h U) :
    ∃! c, Decomposes v c := by
  refine ⟨fun i => (projector h U i).mulVec v,⟨fun i => into_walk_space hc hr i v,split_vector v⟩,?_⟩
  rintro c ⟨he,hs⟩
  funext i
  rw [← hs,Matrix.mulVec_add,Matrix.mulVec_add]
  cases i
  · rw [fix_walk_space hc hr hu (he constant),
      kill_other_space hc hr hu (he plus) (by decide),
      kill_other_space hc hr hu (he minus) (by decide),add_zero,add_zero]
  · rw [fix_walk_space hc hr hu (he plus),
      kill_other_space hc hr hu (he constant) (by decide),
      kill_other_space hc hr hu (he minus) (by decide),zero_add,add_zero]
  · rw [fix_walk_space hc hr hu (he minus),
      kill_other_space hc hr hu (he constant) (by decide),
      kill_other_space hc hr hu (he plus) (by decide),zero_add,zero_add]

#print axioms split_vector
#print axioms into_walk_space
#print axioms kill_other_space
#print axioms fix_walk_space
#print axioms projector_image
#print axioms unique_walk_split

end Effective
end ChebyshevLocal
