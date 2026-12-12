import PivotFamilies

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

def boundaryDet (s : Finset (TargetBlock h U)) : ℚ :=
  deletionDet (fun i => i ∈ s)

def setFlux (s : Finset (TargetBlock h U)) : QuotientMatrix h U :=
  boundaryFlux (fun i => i ∈ s)

def insertPivot (s : Finset (TargetBlock h U)) (a : TargetBlock h U) : ℚ :=
  setFlux (insert a s) a a

include hc hr hu in
theorem boundary_det_positive (hs : s.Nonempty) : 0 < boundaryDet s := by
  obtain ⟨b,hb⟩ := hs
  exact deletion_det_positive hc hr hu (p := fun i => i ∈ s) hb

include hc hr hu in
theorem boundary_det_insert (ha : a ∉ s) :
    boundaryDet s = insertPivot s a * boundaryDet (insert a s) := by
  exact pivot_determinant hc hr hu (p := fun i => i ∈ s) (q := fun i => i ∈ insert a s)
    (fun _ hi => mem_insert_of_mem hi) (mem_insert_self a s) ha
    (fun _ hi hn => (mem_insert.mp hi).resolve_right hn)

include hc hr hu in
theorem insert_pivot_positive (hs : s.Nonempty) (ha : a ∉ s) :
    0 < insertPivot s a := by
  obtain ⟨b,hb⟩ := hs
  exact flux_pivot_positive hc hr hu (p := fun i => i ∈ s) (q := fun i => i ∈ insert a s)
    hb (fun _ hi => mem_insert_of_mem hi) (mem_insert_self a s) ha

include hc hr hu in
theorem insert_pivot_monotone (hst : s ⊆ t) (a : TargetBlock h U) :
    insertPivot s a ≤ insertPivot t a := by
  have he := flux_energy_monotone hc hr hu (p := fun i => i ∈ insert a s)
    (q := fun i => i ∈ insert a t) (mem_insert_self a s)
    (fun _ hi => Finset.insert_subset_insert a hst hi) (Pi.single a 1)
  simpa [insertPivot,setFlux,single_dotProduct,Matrix.mulVec_single] using he

#print axioms boundary_det_positive
#print axioms boundary_det_insert
#print axioms insert_pivot_positive
#print axioms insert_pivot_monotone

end Effective
end ChebyshevLocal
