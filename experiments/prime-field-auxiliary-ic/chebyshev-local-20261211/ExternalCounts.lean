import BlockDegrees

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

theorem coordinate_hits (S : Subgroup Kˣ) (a : ↥(productTriples K)) :
    hitCount S a = 0 ∨ hitCount S a = 1 ∨ (hitCount S a = 3 ∧ a ∈ smallBlock S) := by
  have hp := (product_triple_iff _).mp a.property
  have last {u v w : Kˣ} (e : u * v * w = 1) (hu : u ∈ S) (hv : v ∈ S) : w ∈ S :=
    inv_eq_of_mul_eq_one_right e ▸ S.inv_mem (S.mul_mem hu hv)
  have h2 := last hp
  have h1 := last (show a.val 0 * a.val 2 * a.val 1 = 1 by rw [mul_right_comm,hp])
  have h0 := last (show a.val 1 * a.val 2 * a.val 0 = 1 by rw [mul_comm,← mul_assoc,hp])
  rw [hitCount,Fin.sum_univ_three]
  by_cases e0 : a.val 0 ∈ S <;> by_cases e1 : a.val 1 ∈ S <;> by_cases e2 : a.val 2 ∈ S <;>
    simp [e0,e1,e2]
  · intro j
    fin_cases j
    · exact e0
    · exact e1
    · exact e2
  · exact e2 (h2 e0 e1)
  · exact e1 (h1 e0 e2)
  · exact e0 (h0 e1 e2)

variable [Fintype K]

include hc in
theorem small_external_values (he : ¬blockRelation h (smallBlock D) x y) :
    blockDegree (blockRelation h (smallBlock D)) x y = 0 ∨
    blockDegree (blockRelation h (smallBlock D)) x y = Nat.card D := by
  rw [external_degree hc (small_rule D) he]
  rcases coordinate_hits D (vertexWeights x / vertexWeights y) with h0|h1|⟨_,hm⟩
  · exact Or.inl (by rw [h0,mul_zero])
  · exact Or.inr (by rw [h1,mul_one])
  · exact (he hm).elim

include hc in
theorem large_external_values (he : ¬blockRelation h (largeBlock D) x y) :
    blockDegree (blockRelation h (largeBlock D)) x y = 0 ∨
    blockDegree (blockRelation h (largeBlock D)) x y = Nat.card D ∨
    blockDegree (blockRelation h (largeBlock D)) x y = 3 * Nat.card D := by
  rw [external_degree hc (large_rule D) he]
  rcases coordinate_hits (cubePreimage D) (vertexWeights x / vertexWeights y) with h0|h1|⟨h3,_⟩
  · exact Or.inl (by rw [h0,mul_zero])
  · exact Or.inr (Or.inl (by rw [h1,mul_one]))
  · exact Or.inr (Or.inr (by rw [h3,mul_comm]))

#print axioms coordinate_hits
#print axioms small_external_values
#print axioms large_external_values

end Effective
end ChebyshevLocal
