import ParityStabilizers

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable [Fintype K]

theorem even_fixing_count (q : Six K) :
    evenFixCount q = 12 * (Fintype.card K - 1)^5 / evenVectorSize q := by
  have hp : 0 < evenVectorSize q := by
    have : Nonempty (EvenVectors (evenOf q)) := ⟨q,rfl⟩
    exact Nat.card_pos
  rw [← even_stabilizer q,Nat.mul_div_cancel_left _ hp]

theorem unsplit_halves (q : Six K) (h : ¬ splitsOrbit (jointClass q)) :
    evenFixCount q = fixingTuples q / 2 ∧ oddFixCount q = fixingTuples q / 2 := by
  rw [fixing_sum,← unsplit_fix_equal q h]
  omega

theorem even_size_law [DecidableEq K] (q : Six K) (s : FourPerm)
    (hs : vectorBits (permSix s q) = graphBits (vectorShape q)) :
    evenVectorSize q = if directSplit q then sizeLaw q s / 2 else sizeLaw q s := by
  rw [← size_law q s hs]
  split
  next h =>
    rw [split_vector_size q ((direct_split_iff q).mp h)]
    omega
  next h => exact (unsplit_vector_size q (mt (direct_split_iff q).mpr h)).symm

theorem parity_fixing_law [DecidableEq K] (q : Six K) (s : FourPerm)
    (hs : vectorBits (permSix s q) = graphBits (vectorShape q)) :
    let f := 24 * (Fintype.card K - 1)^5 / sizeLaw q s
    (evenFixCount q, oddFixCount q) = if directSplit q then (f,0) else (f/2,f/2) := by
  dsimp only
  rw [← (joint_counts q s hs).2]
  split
  next h =>
    have he := (direct_split_iff q).mp h
    rw [split_all_even q he,split_odd_zero q he]
  next h =>
    obtain ⟨he,ho⟩ := unsplit_halves q (mt (direct_split_iff q).mpr h)
    rw [he,ho]

#print axioms even_fixing_count
#print axioms unsplit_halves
#print axioms even_size_law
#print axioms parity_fixing_law

end ChebyshevLocal
