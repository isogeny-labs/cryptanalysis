import ProjectionHistogram

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

set_option maxHeartbeats 3000000 in
theorem klein_projected_hist [Fintype K] (n : ℕ) :
    let t := Fintype.card K-1
    let g := Nat.gcd 2 t
    let d := t^2/g
    projectedHistogram kleinSubgroup K n = 3*g^2*sizeHit n d := by
  let r : Fin 3 → FourPerm := ![doubleSwap,crossSwap,cycleRep 2]
  have hr : vertexTransversal keepsPairs r := by
    simp only [vertexTransversal,ne_eq,Equiv.ext_iff]
    refine ⟨?_,?_,?_⟩ <;> decide +kernel
  have ha : ∀ i, 4 / vertexCommuters keepsPairs (r i) = ![1,1,1] i := by decide +kernel
  have hj : ∀ i, vertexRow (r i) = ![2,2,2] i := by decide +kernel
  dsimp only
  rw [projected_hist_rows keepsPairs klein_mem r hr,klein_order]
  simp only [ha,hj]
  simp [Fin.sum_univ_succ,orbitTable]
  ring

set_option maxHeartbeats 3000000 in
theorem matching_projected_hist [Fintype K] (n : ℕ) :
    let t := Fintype.card K-1
    let g := Nat.gcd 2 t
    let d := t^2/g
    projectedHistogram matchingSubgroup K n = g^2*(sizeHit n d + sizeHit n (2*d) + sizeHit n (2*t)) := by
  let r : Fin 3 → FourPerm := ![doubleSwap,crossSwap,Equiv.swap 0 1]
  have hr : vertexTransversal preservesFirst r := by
    simp only [vertexTransversal,ne_eq,Equiv.ext_iff]
    refine ⟨?_,?_,?_⟩ <;> decide +kernel
  have ha : ∀ i, 8 / vertexCommuters preservesFirst (r i) = ![1,2,2] i := by decide +kernel
  have hj : ∀ i, vertexRow (r i) = ![2,2,1] i := by decide +kernel
  dsimp only
  rw [projected_hist_rows preservesFirst matching_mem r hr,matching_order]
  simp only [ha,hj]
  simp [Fin.sum_univ_succ,orbitTable]
  ring

set_option maxHeartbeats 3000000 in
theorem full_projected_hist [Fintype K] (n : ℕ) :
    let t := Fintype.card K-1
    let g := Nat.gcd 2 t
    let d := t^2/g
    projectedHistogram ⊤ K n = g^2*(sizeHit n (3*d) + sizeHit n (6*t)) := by
  let r : Fin 2 → FourPerm := ![doubleSwap,Equiv.swap 0 1]
  have hr : vertexTransversal (fun _ => True) r := by
    simp only [vertexTransversal,ne_eq,Equiv.ext_iff]
    refine ⟨?_,?_,?_⟩ <;> decide +kernel
  have ha : ∀ i, 24 / vertexCommuters (fun _ => True) (r i) = ![3,6] i := by decide +kernel
  have hj : ∀ i, vertexRow (r i) = ![2,1] i := by decide +kernel
  dsimp only
  rw [projected_hist_rows (fun _ => True) (fun _ => iff_of_true (Subgroup.mem_top _) trivial) r hr,all_vertex_order]
  simp only [ha,hj]
  simp [Fin.sum_univ_succ,orbitTable]
  ring

#print axioms klein_projected_hist
#print axioms matching_projected_hist
#print axioms full_projected_hist

end Effective
end ChebyshevLocal
