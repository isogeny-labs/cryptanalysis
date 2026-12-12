import SplitVectors

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def evenOf (q : Six K) := evenClass (diagClass q)

abbrev EvenVectors (a : EvenClasses K) := {r : Six K // evenOf r = a}

def evenVectorSize (q : Six K) := Nat.card (EvenVectors (evenOf q))

def flipVectors (a : EvenClasses K) : EvenVectors a ≃ EvenVectors (oddFlip a) := by
  refine Equiv.subtypeEquiv (relabelling oddSwap) ?_
  intro r
  change evenOf r = a ↔ oddFlip (evenOf r) = oddFlip a
  exact (Function.Involutive.injective odd_involution).eq_iff.symm

theorem flip_vectors_apply (a : EvenClasses K) (r : EvenVectors a) :
    (flipVectors a r).val = permSix oddSwap r.val := rfl

theorem even_same_size {a b : EvenClasses K} (h : forgetEven b = forgetEven a) :
    Nat.card (EvenVectors b) = Nat.card (EvenVectors a) := by
  rcases (forget_fiber_iff a b).mp h with rfl|rfl
  · rfl
  · exact (Nat.card_congr (flipVectors a)).symm

theorem vector_partition (q r : Six K) :
    jointClass r = jointClass q ↔ evenOf r = evenOf q ∨ evenOf r = oddFlip (evenOf q) :=
  forget_fiber_iff (evenOf q) (evenOf r)

theorem split_disjoint (q r : Six K) (h : splitsOrbit (jointClass q))
    (he : evenOf r = evenOf q) : evenOf r ≠ oddFlip (evenOf q) := by
  rw [he]
  exact Ne.symm (split_odd_pair (evenOf q) h).1

theorem unsplit_intact (q r : Six K) (h : ¬ splitsOrbit (jointClass q)) :
    jointClass r = jointClass q ↔ evenOf r = evenOf q := by
  have hf : oddFlip (evenOf q) = evenOf q := by
    change ¬ splitsOrbit (forgetEven (evenOf q)) at h
    rw [splitsOrbit,parity_count] at h
    by_contra hn
    simp [hn] at h
  rw [vector_partition,hf,or_self]

variable [Fintype K]

theorem split_vector_size (q : Six K) (h : splitsOrbit (jointClass q)) :
    jointSize q = 2 * evenVectorSize q := by
  rw [← joint_fiber]
  have e := Equiv.subtypeEquivRight (vector_partition q)
  rw [Nat.card_congr e,disjoint_count _ _ (fun r => split_disjoint q r h),two_mul]
  exact congrArg (evenVectorSize q + ·) (Nat.card_congr (flipVectors (evenOf q))).symm

omit [Fintype K] in
theorem unsplit_vector_size (q : Six K) (h : ¬ splitsOrbit (jointClass q)) :
    jointSize q = evenVectorSize q := by
  rw [← joint_fiber]
  exact Nat.card_congr (Equiv.subtypeEquivRight (fun r => unsplit_intact q r h))

theorem joint_even_product (q : Six K) :
    jointSize q = parityCount (jointClass q) * evenVectorSize q := by
  by_cases h : splitsOrbit (jointClass q)
  · rw [split_vector_size q h,show parityCount (jointClass q) = 2 from h]
  · rw [unsplit_vector_size q h,(parity_cases _).resolve_right h,one_mul]

#print axioms flip_vectors_apply
#print axioms even_same_size
#print axioms vector_partition
#print axioms split_disjoint
#print axioms unsplit_intact
#print axioms split_vector_size
#print axioms unsplit_vector_size
#print axioms joint_even_product

end ChebyshevLocal
