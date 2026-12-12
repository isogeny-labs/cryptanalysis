import CoarseTargets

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

def externalFlag (x : OrientedLift K h) (k : ℕ) (b : TargetBlock h U) : ℕ :=
  if targetOf U x ≠ b ∧ rowDegree x b = k then 1 else 0

def sourceFlag (x : OrientedLift K h) (b : TargetBlock h U) : ℕ :=
  if targetOf U x = b then 1 else 0

def coarseFlag (S : Subgroup Kˣ) (x : OrientedLift K h) (b : TargetBlock h U) : ℕ :=
  if inCoarse (smallBlock S) x b then 1 else 0

theorem all_hits {a : ↥(productTriples K)} (ha : a ∈ smallBlock S) : hitCount S a = 3 := by
  simp only [hitCount,small_block_iff.mp ha,ite_true,sum_const,card_univ,Fintype.card_fin,
    smul_eq_mul,mul_one]

variable [Fintype K] {b : TargetBlock h U}

include hc in
theorem coarse_external (hr : CoordinateRule U D S) (he : targetOf U x ≠ b) :
    rowDegree x b = 3 * Nat.card D ↔ inCoarse (smallBlock S) x b := by
  rw [rowDegree,external_degree hc hr (mt (target_eq b).mpr he)]
  constructor
  · intro ht
    have hp : 0 < Nat.card D := Nat.card_pos
    rcases coordinate_hits S (vertexWeights x / vertexWeights b.out) with h0|h1|⟨_,hm⟩
    · rw [h0,mul_zero] at ht
      omega
    · rw [h1,mul_one] at ht
      omega
    · exact hm
  · intro hm
    rw [all_hits (show vertexWeights x / vertexWeights b.out ∈ smallBlock S from hm),mul_comm]

include hc in
theorem outside_coarse (hr : CoordinateRule U D S) (hn : ¬inCoarse (smallBlock S) x b) :
    rowDegree x b = 0 ∨ rowDegree x b = Nat.card D := by
  have he : ¬blockRelation h U x b.out := fun e => hn (coarse_le hr e)
  rw [rowDegree,external_degree hc hr he]
  rcases coordinate_hits S (vertexWeights x / vertexWeights b.out) with h0|h1|⟨_,hm⟩
  · exact Or.inl (by rw [h0,mul_zero])
  · exact Or.inr (by rw [h1,mul_one])
  · exact (hn hm).elim

include hc in
theorem row_indicators (hr : CoordinateRule U D S) (x : OrientedLift K h) (b : TargetBlock h U) :
    sourceFlag x b + externalFlag x (3 * Nat.card D) b = coarseFlag S x b ∧
    coarseFlag S x b + externalFlag x (Nat.card D) b + externalFlag x 0 b = 1 ∧
    rowDegree x b + 3 * sourceFlag x b =
      (3 * coarseFlag S x b + externalFlag x (Nat.card D) b) * Nat.card D := by
  have hp : 0 < Nat.card D := Nat.card_pos
  by_cases he : targetOf U x = b
  · have hm : inCoarse (smallBlock S) x b := coarse_le hr ((target_eq b).mp he)
    have hd : rowDegree x b = 3 * (Nat.card D - 1) :=
      internal_degree hc hr ((target_eq b).mp he)
    subst b
    simp [sourceFlag,coarseFlag,externalFlag,hd,hm,-Nat.card_eq_fintype_card]
    omega
  by_cases hm : inCoarse (smallBlock S) x b
  · have ht := (coarse_external hc hr he).mpr hm
    simp [externalFlag,sourceFlag,coarseFlag,he,hm,ht]
  · rcases outside_coarse hc hr hm with hz|hd
    · simp [externalFlag,sourceFlag,coarseFlag,he,hm,hz]
      exact (Fintype.card_pos.ne)
    · simp [externalFlag,sourceFlag,coarseFlag,he,hm,hd]

#print axioms all_hits
#print axioms coarse_external
#print axioms outside_coarse
#print axioms row_indicators

end Effective
end ChebyshevLocal
