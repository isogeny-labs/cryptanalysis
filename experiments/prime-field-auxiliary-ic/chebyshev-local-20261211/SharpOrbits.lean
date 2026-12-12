import TupleKernel

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def hitsBound (t : ℕ) (n : Fin 11) (w : ℕ) :=
  n=7 ∨ (n=9 ∧ w=2) ∨ (t=1 ∧ (n=2 ∨ n=6))

def partialSize (t : ℕ) (n : Fin 11) (w : ℕ) :=
  if n.val < 8 then labellings n * t^(graphWeight n)
  else labellings n * t^(graphWeight n-1) * w

set_option maxHeartbeats 1500000 in
theorem partial_bound (t : ℕ) (n : Fin 11) (w : ℕ) (ht : 0 < t) (hn : n ≠ 10)
    (hw : w=1 ∨ w=2) :
    partialSize t n w ≤ 12*t^4 ∧ (partialSize t n w = 12*t^4 ↔ hitsBound t n w) := by
  have ha : t ≤ t^4 := Nat.le_self_pow (by decide) _
  have hb : t^2 ≤ t^4 := Nat.pow_le_pow_right ht (by decide)
  have hc : t^3 ≤ t^4 := Nat.pow_le_pow_right ht (by decide)
  have he : t=1 ∨ (t^2 < t^4 ∧ t^3 < t^4) := by
    by_cases h : 1 < t
    · exact Or.inr ⟨Nat.pow_lt_pow_right h (by decide),Nat.pow_lt_pow_right h (by decide)⟩
    · exact Or.inl (by omega)
  have hf : t=1 → t^2=t^4 ∧ t^3=t^4 := by intro h; simp [h]
  rcases hw with rfl|rfl <;> fin_cases n <;> try contradiction
  all_goals norm_num [partialSize,labellings,graphWeight,hitsBound]
  all_goals omega

variable [DecidableEq K] [Fintype K]

theorem sharp_orbits (q : Six K) (s : FourPerm)
    (hs : vectorBits (permSix s q) = graphBits (vectorShape q)) :
    let t := Fintype.card K-1
    jointSize q ≤ 12*t^4 ∧
    (jointSize q = 12*t^4 ↔ hitsBound t (vectorShape q) (ratioWidth (permSix s q))) := by
  let t := Fintype.card K-1
  have ht : 0 < t := Nat.sub_pos_of_lt Fintype.one_lt_card
  dsimp only
  by_cases hn : vectorShape q = 10
  · let a : AllEdges K := ⟨q,(full_shape q).mp hn⟩
    have hw : width (Quotient.mk (combinedSetoid K) a) < 12 := by
      have h := widths_allowed (Quotient.mk (combinedSetoid K) a)
      omega
    have hl : jointSize q < 12*t^4 := by
      change jointSize a.val < _
      rw [full_joint_size]
      exact Nat.mul_lt_mul_of_pos_right hw (pow_pos ht _)
    refine ⟨hl.le,?_⟩
    rw [hn]
    norm_num [hitsBound]
    exact hl.ne
  · have hw : ratioWidth (permSix s q) = 1 ∨ ratioWidth (permSix s q) = 2 := by
      unfold ratioWidth; split <;> simp
    have hc : (positions q).card = graphWeight (vectorShape q) := (weight_mk q).symm
    rw [size_law q s hs]
    unfold sizeLaw
    dsimp only
    rw [dite_eq_right (mt (full_shape q).mpr hn),hc]
    exact partial_bound t _ _ ht hn hw

omit [DecidableEq K] in
theorem fixing_sharp (q : Six K) :
    let t := Fintype.card K-1
    2*t ≤ fixingTuples q ∧ (fixingTuples q = 2*t ↔ jointSize q = 12*t^4) := by
  let t := Fintype.card K-1
  have ht : 0 < t := Nat.sub_pos_of_lt Fintype.one_lt_card
  have hm : jointSize q * fixingTuples q = 12*t^4*(2*t) := by
    rw [joint_stabilizer]
    unfold t
    ring
  have hp : 0 < jointSize q := by
    let _ : Nonempty {r : Six K // jointOrbit q r} := ⟨q,joint_equivalence.refl _⟩
    exact Nat.card_pos
  obtain ⟨s,hs⟩ := canonical_vector q
  have hu := (sharp_orbits q s hs).1
  constructor
  · apply Nat.le_of_mul_le_mul_left _ hp
    rw [hm]
    exact Nat.mul_le_mul_right _ hu
  · constructor
    · intro h
      rw [h] at hm
      exact Nat.eq_of_mul_eq_mul_right (show 0 < 2*t by omega) hm
    · intro h
      apply Nat.eq_of_mul_eq_mul_left hp
      rw [hm,h]

theorem extremal_cases (q : Six K) (s : FourPerm)
    (hs : vectorBits (permSix s q) = graphBits (vectorShape q)) :
    fixingTuples q = 2*(Fintype.card K-1) ↔
      vectorShape q = 7 ∨
      (vectorShape q = 9 ∧ (opp (permSix s q) 0 / opp (permSix s q) 1)^2 ≠ 1) ∨
      (Fintype.card K = 2 ∧ (vectorShape q = 2 ∨ vectorShape q = 6)) := by
  rw [(fixing_sharp q).2,(sharp_orbits q s hs).2]
  have he : Fintype.card K-1=1 ↔ Fintype.card K = 2 := by omega
  simp [hitsBound,ratioWidth,he]

omit [DecidableEq K] in
theorem extremal_attained :
    ∃ q : Six K, jointSize q = 12*(Fintype.card K-1)^4 ∧
      fixingTuples q = 2*(Fintype.card K-1) := by
  let q := fillSupport (K := K) (bitSet (graphBits 7)) 1
  have hq : vectorBits q = graphBits 7 := (bits_iff _ _).mpr (fill_positions _ _)
  have hn : vectorShape q = 7 := shape_of_bits hq
  obtain ⟨s,hs⟩ := canonical_vector q
  have he := (sharp_orbits q s hs).2.mpr (Or.inl hn)
  exact ⟨q,he,(fixing_sharp q).2.mpr he⟩

#print axioms partial_bound
#print axioms sharp_orbits
#print axioms fixing_sharp
#print axioms extremal_cases
#print axioms extremal_attained

end ChebyshevLocal
