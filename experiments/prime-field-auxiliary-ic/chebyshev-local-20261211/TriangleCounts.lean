import SingularCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def triEdges (w : Edges K) : Prop :=
  let (x,y,z) := w
  (x.1 ≠ 0 ∧ y.1 ≠ 0 ∧ z.2 ≠ 0) ∨ (x.1 ≠ 0 ∧ y.2 ≠ 0 ∧ z.1 ≠ 0) ∨
  (x.2 ≠ 0 ∧ y.1 ≠ 0 ∧ z.1 ≠ 0) ∨ (x.2 ≠ 0 ∧ y.2 ≠ 0 ∧ z.2 ≠ 0)

set_option maxHeartbeats 1200000 in
theorem triangle_pack (w : Edges K) : Triangle (midMatrix (packEdges w)) ↔ triEdges w := by
  obtain ⟨x,y,z⟩ := w
  change Triangle (hollow x.1 y.1 z.1 z.2 y.2 x.2) ↔ _
  constructor
  · rintro ⟨i,j,k,h1,h2,h3⟩
    fin_cases i <;> fin_cases j <;> fin_cases k <;>
      simp [hollow] at h1 h2 h3 <;> simp only [triEdges] <;> grind
  · rintro (⟨ha,hb,hd⟩ | ⟨ha,he,hc⟩ | ⟨hf,hb,hc⟩ | ⟨hf,he,hd⟩)
    · exact ⟨0,1,2,ha,hb,hd⟩
    · exact ⟨0,1,3,ha,hc,he⟩
    · exact ⟨0,2,3,hb,hc,hf⟩
    · exact ⟨1,2,3,hd,he,hf⟩

-- The four possible triangles are disjoint when all opposite products vanish.
def corners (w : Edges K) :=
  box fstEdge fstEdge sndEdge w + box fstEdge sndEdge fstEdge w +
    box sndEdge fstEdge fstEdge w + box sndEdge sndEdge sndEdge w

set_option maxHeartbeats 1600000 in
theorem corner_identity (w : Edges K) :
    box (onProd 0) (onProd 0) (onProd 0) w * tick (¬ triEdges w) + corners w =
    box (onProd 0) (onProd 0) (onProd 0) w := by
  obtain ⟨x,y,z⟩ := w
  simp only [corners, box, onProd, ep, mul_eq_zero, fstEdge, sndEdge, triEdges, tick]
  grind

theorem line_identity [Fintype K] (w : Edges K) :
    lines (onProd 0) w * tick (¬ triEdges w) = lines offPair w := by
  obtain ⟨x,y,z⟩ := w
  rw [eval_lines, eval_lines, add_mul, add_mul]
  have h (p : EdgePair K) : ep p ≠ 0 ↔ p.1 ≠ 0 ∧ p.2 ≠ 0 := mul_ne_zero_iff
  simp only [singleLine, h, onProd, offPair, triEdges, tick]
  congr 1
  · congr 1 <;> unfold ep <;> simp only [mul_eq_zero] <;> grind
  · unfold ep; simp only [mul_eq_zero]; grind

theorem dense_triangle (w : Edges K) :
    tick (interior (ep w.1) (ep w.2.1) (ep w.2.2)) * tick (¬ triEdges w) = 0 := by
  obtain ⟨x,y,z⟩ := w
  by_cases ht : triEdges (x,y,z)
  · simp [ht, tick]
  · have h : ¬ interior (ep x) (ep y) (ep z) := by
      simp only [interior, ep, mul_ne_zero_iff, triEdges] at *
      grind
    simp [h,tick]

def lowEdges (w : Edges K) := singularEdges w ∧ ¬ triEdges w

theorem low_identity [Fintype K] (w : Edges K) :
    tick (lowEdges w) + corners w =
      box (onProd 0) (onProd 0) (onProd 0) w + lines offPair w := by
  have h : tick (singularEdges w) =
      box (onProd 0) (onProd 0) (onProd 0) w + lines (onProd 0) w +
        tick (interior (ep w.1) (ep w.2.1) (ep w.2.2)) := by
    obtain ⟨x,y,z⟩ := w
    rw [eval_lines]
    exact conic_boundary (ep x) (ep y) (ep z)
  rw [lowEdges, tick_mul, h, add_mul, add_mul, dense_triangle, line_identity,
    add_zero, add_right_comm, corner_identity]

theorem low_count [Fintype K] :
    tally (@lowEdges K _) + (Fintype.card K - 1)^3 = (1 + 2*(Fintype.card K - 1))^3 := by
  have h := sum_congr (s₁ := univ) rfl (fun w : Edges K => fun _ => low_identity w)
  obtain ⟨ho,hf,hs⟩ := pair_counts (K := K)
  simp only [corners, sum_add_distrib, sum_box, sum_lines, ho, hf, hs, zero_product_count] at h
  unfold tally
  linear_combination (norm := ring) h

#print axioms triangle_pack
#print axioms corner_identity
#print axioms line_identity
#print axioms dense_triangle
#print axioms low_identity
#print axioms low_count

end ChebyshevLocal
