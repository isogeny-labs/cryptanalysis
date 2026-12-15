import GraphFamilies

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

def setMeasure (s : Finset (TargetBlock h U)) : QuotientMatrix h U :=
  harmonicMeasure (fun i => i ∈ s)

def reachableBoundary (s : Finset (TargetBlock h U)) (a : TargetBlock h U) :=
  s.filter (fun b => InteriorWalk (weightMatrix h U) s a b)

include hc hr hu in
theorem measure_positive_at_boundary (ha : a ∉ s) (hb : b ∈ s) :
    0 < setMeasure s a b ↔ InteriorWalk (weightMatrix h U) s a b := by
  have hne : a ≠ b := fun h => ha (h.symm ▸ hb)
  have he := flux_pivot_row hc hr hu (p := fun i => i ∈ s) (q := fun i => i ∈ insert a s)
    hb (fun _ hi => mem_insert_of_mem hi) (mem_insert_self a s) ha
    (fun _ hi hn => (mem_insert.mp hi).resolve_right hn) b
  rw [Matrix.one_apply_ne hne,zero_sub] at he
  have hp := insert_pivot_positive hc hr hu ⟨b,hb⟩ ha
  change 0 < setFlux (insert a s) a a at hp
  change -setMeasure s a b = setFlux (insert a s) a b / setFlux (insert a s) a a at he
  rw [← neg_lt_zero,he,div_lt_iff₀ hp,zero_mul,
    response_walk hc hr hu (mem_insert_self a s) (mem_insert_of_mem hb) hne,walk_insert ha]
  exact ⟨Or.inl,fun h => h.elim id And.right⟩

include hc hr hu in
theorem measure_support (ha : a ∉ s) (b : TargetBlock h U) :
    0 < setMeasure s a b ↔ b ∈ reachableBoundary s a := by
  rw [reachableBoundary,Finset.mem_filter]
  by_cases hb : b ∈ s
  · rw [measure_positive_at_boundary hc hr hu ha hb,and_iff_right hb]
  · rw [setMeasure,measure_outside (p := fun i => i ∈ s) hb]
    simp [hb]

include hc hr hu in
theorem measure_support_zero (hs : s.Nonempty) (ha : a ∉ s) (b : TargetBlock h U) :
    setMeasure s a b = 0 ↔ b ∉ reachableBoundary s a := by
  obtain ⟨i,hi⟩ := hs
  rw [← measure_support hc hr hu ha,not_lt]
  exact ⟨fun h => h.le,fun h => le_antisymm h
    (measure_nonnegative hc hr hu (p := fun k => k ∈ s) hi a b)⟩

#print axioms measure_positive_at_boundary
#print axioms measure_support
#print axioms measure_support_zero

end Effective
end ChebyshevLocal
