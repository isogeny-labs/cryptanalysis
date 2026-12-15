import MeasureSupport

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

variable {s t : Finset (TargetBlock h U)} {a b : TargetBlock h U}

include hc hr hu in
theorem walk_reverse (hw : InteriorWalk (weightMatrix h U) s a b) :
    InteriorWalk (weightMatrix h U) s b a := by
  induction hw with
  | @edge i j hpos =>
    have he : weightMatrix h U j i = weightMatrix h U i j :=
      congrArg (fun A => A i j) (weight_symmetric hc hr hu)
    exact .edge (he.symm ▸ hpos)
  | via hk _ _ hl hr => exact .via hk hr hl

include hc hr hu in
theorem reachable_component (ha : a ∉ s) (hb : b ∉ s)
    (hw : InteriorWalk (weightMatrix h U) s a b) :
    reachableBoundary s a = reachableBoundary s b := by
  ext i
  simp only [reachableBoundary,Finset.mem_filter]
  exact ⟨fun h => ⟨h.1,.via ha (walk_reverse hc hr hu hw) h.2⟩,
    fun h => ⟨h.1,.via hb hw h.2⟩⟩

include hc hr hu in
theorem reachable_nonempty (hs : s.Nonempty) (ha : a ∉ s) :
    (reachableBoundary s a).Nonempty := by
  by_contra hn
  have hz (i : TargetBlock h U) : setMeasure s a i = 0 :=
    (measure_support_zero hc hr hu hs ha i).mpr (fun hi => hn ⟨i,hi⟩)
  obtain ⟨b,hb⟩ := hs
  have he : ∑ i, setMeasure s a i = 1 :=
    measure_sum hc hr hu (p := fun k => k ∈ s) hb a
  simp [hz] at he

#print axioms walk_reverse
#print axioms reachable_component
#print axioms reachable_nonempty

end Effective
end ChebyshevLocal
