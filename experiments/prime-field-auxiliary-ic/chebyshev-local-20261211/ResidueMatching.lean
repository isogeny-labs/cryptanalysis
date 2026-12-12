import QuotientCopies

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

variable {g : ℕ}

def SharesPosition (a b : ResidueTriple S) := ∃ i, a.val i = b.val i

theorem share_test (hr : CoordinateRule U D S) (a b : TargetBlock h U) :
    SharesPosition (blockProjection hr a) (blockProjection hr b) ↔
      ∃ i, (vertexWeights a.out / vertexWeights b.out).val i ∈ S := by
  rw [projection_out,projection_out,SharesPosition]
  apply exists_congr
  intro i
  exact QuotientGroup.eq_iff_div_mem

theorem hit_positive {z : ↥(productTriples K)} :
    0 < hitCount S z ↔ ∃ i, z.val i ∈ S := by
  constructor
  · intro hp
    by_contra! hn
    simp only [hitCount,hn,ite_false,sum_const_zero,lt_self_iff_false] at hp
  · rintro ⟨i,hi⟩
    apply sum_pos' (fun _ _ => Nat.zero_le _)
    exact ⟨i,mem_univ _,by rw [ite_eq_left hi]; exact Nat.zero_lt_one⟩

theorem hit_different (hr : CoordinateRule U D S) {a b : TargetBlock h U}
    (hne : blockProjection hr a ≠ blockProjection hr b) :
    hitCount S (vertexWeights a.out / vertexWeights b.out) =
      if SharesPosition (blockProjection hr a) (blockProjection hr b) then 1 else 0 := by
  rw [share_test hr,← hit_positive]
  rcases coordinate_hits S (vertexWeights a.out / vertexWeights b.out) with h0|h1|⟨_,hm⟩
  · simp only [h0,lt_self_iff_false,ite_false]
  · simp only [h1,Nat.zero_lt_one,ite_true]
  · exact (hne ((same_projection hr a b).mpr hm)).elim

def modelWeight (d : ℕ) (p q : TripleCopy S g) :=
  if p = q then 3 * (d - 1)
  else if p.1 = q.1 then 3 * d
  else if SharesPosition p.1 q.1 then d else 0

variable [Fintype K]

theorem copy_weight (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
    (a b : TargetBlock h U) : quotientWeight a b =
      modelWeight (Nat.card D) (copyChart hc hr hu a) (copyChart hc hr hu b) := by
  change quotientWeight a b =
    if copyChart hc hr hu a = copyChart hc hr hu b then 3 * (Nat.card D - 1)
    else if blockProjection hr a = blockProjection hr b then 3 * Nat.card D
    else if SharesPosition (blockProjection hr a) (blockProjection hr b) then Nat.card D else 0
  simp only [Equiv.apply_eq_iff_eq]
  by_cases he : a = b
  · subst b
    rw [ite_eq_left rfl]
    exact internal_degree hc hr ((block_equivalence h U).refl _)
  have hn : targetOf U a.out ≠ b := fun e => he ((Quotient.out_eq a).symm.trans e)
  rw [ite_eq_right he]
  by_cases eq : blockProjection hr a = blockProjection hr b
  · rw [ite_eq_left eq]
    exact (coarse_external hc hr hn).mpr ((same_projection hr a b).mp eq)
  · rw [ite_eq_right eq,quotientWeight,rowDegree,external_degree hc hr (mt (target_eq b).mpr hn),
      hit_different hr eq]
    by_cases ht : SharesPosition (blockProjection hr a) (blockProjection hr b) <;>
      simp only [ht,ite_true,ite_false,mul_zero,mul_one]

#print axioms share_test
#print axioms hit_positive
#print axioms hit_different
#print axioms copy_weight

end Effective
end ChebyshevLocal
