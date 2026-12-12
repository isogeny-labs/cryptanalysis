import ResponseWalk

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
theorem determinant_connected (hi : (s ∩ t).Nonempty) :
    boundaryDet (s ∩ t) * boundaryDet (s ∪ t) < boundaryDet s * boundaryDet t ↔
      WalkBetween (weightMatrix h U) (s ∩ t) (s \ t) (t \ s) := by
  rw [determinant_strict hc hr hu hi,walk_between_boundary]
  have he (i) (hi : i ∈ s \ t) (j) (hj : j ∈ t \ s) :
      setFlux (s ∪ t) i j < 0 ↔ InteriorWalk (weightMatrix h U) (s ∪ t) i j := by
    obtain ⟨his,hit⟩ := Finset.mem_sdiff.mp hi
    have hjt := (Finset.mem_sdiff.mp hj).1
    exact response_walk hc hr hu (Finset.mem_union_left _ his) (Finset.mem_union_right _ hjt)
      (fun h => hit (h.symm ▸ hjt))
  constructor
  · rintro ⟨i,hi,j,hj,hneg⟩
    exact ⟨i,hi,j,hj,(he i hi j hj).mp hneg⟩
  · rintro ⟨i,hi,j,hj,hw⟩
    exact ⟨i,hi,j,hj,(he i hi j hj).mpr hw⟩

include hc hr hu in
theorem determinant_separated (hi : (s ∩ t).Nonempty) :
    boundaryDet s * boundaryDet t = boundaryDet (s ∩ t) * boundaryDet (s ∪ t) ↔
      ¬ WalkBetween (weightMatrix h U) (s ∩ t) (s \ t) (t \ s) := by
  rw [← determinant_connected hc hr hu hi,not_lt]
  exact ⟨fun h => h.le,fun h => le_antisymm h (determinant_log_submodular hc hr hu hi)⟩

def GraphLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  (∀ (s : Finset (TargetBlock h U)) i j, i ∈ s → j ∈ s → i ≠ j →
    (setFlux s i j < 0 ↔ InteriorWalk (weightMatrix h U) s i j) ∧
    (setFlux s i j = 0 ↔ ¬ InteriorWalk (weightMatrix h U) s i j)) ∧
  (∀ (s t : Finset (TargetBlock h U)), (s ∩ t).Nonempty →
    let w := WalkBetween (weightMatrix h U) (s ∩ t) (s \ t) (t \ s)
    let x := boundaryDet s * boundaryDet t
    let y := boundaryDet (s ∩ t) * boundaryDet (s ∪ t)
    (y < x ↔ w) ∧ (x = y ↔ ¬ w))

include hc hr hu in
theorem quotient_graph_law : GraphLaw h U :=
  ⟨fun _ _ _ hi hj hne => ⟨response_walk hc hr hu hi hj hne,response_no_walk hc hr hu hi hj hne⟩,
    fun _ _ hi => ⟨determinant_connected hc hr hu hi,determinant_separated hc hr hu hi⟩⟩

include hc in
theorem small_graph_law (D : Subgroup Kˣ) : GraphLaw h (smallBlock D) :=
  quotient_graph_law hc (small_rule D) (g := 1) (by rw [one_mul,small_order])

include hc in
theorem large_graph_law (D : Subgroup Kˣ) : GraphLaw h (largeBlock D) :=
  quotient_graph_law hc (large_rule D) (large_order D)

#print axioms determinant_connected
#print axioms determinant_separated
#print axioms quotient_graph_law
#print axioms small_graph_law
#print axioms large_graph_law

end Effective
end ChebyshevLocal
