import EvenVectorSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Equiv.Perm

def evenFixesTuple (q : Six K) (p : Transforms K) : Prop :=
  sign p.1 = 1 ∧ applyTuple p q = q

def oddFixesTuple (q : Six K) (p : Transforms K) : Prop :=
  sign p.1 = -1 ∧ applyTuple p q = q

def evenFixCount (q : Six K) := Nat.card {p // evenFixesTuple q p}
def oddFixCount (q : Six K) := Nat.card {p // oddFixesTuple q p}

theorem split_fixer_even (q : Six K) (h : splitsOrbit (jointClass q))
    (p : Transforms K) (hp : applyTuple p q = q) : sign p.1 = 1 := by
  rcases Int.units_eq_one_or (sign p.1) with he|ho
  · exact he
  · have hs := (single_vector_iff q).mpr ⟨p.1,ho,p.2,hp⟩
    unfold splitsOrbit at h
    omega

theorem split_odd_zero (q : Six K) (h : splitsOrbit (jointClass q)) :
    oddFixCount q = 0 := by
  have : IsEmpty {p // oddFixesTuple q p} := by
    constructor
    rintro ⟨p,ho,hp⟩
    exact (by decide : (1 : ℤˣ) ≠ -1) ((split_fixer_even q h p hp).symm.trans ho)
  simp [oddFixCount]

def pairFixers (q : Six K) (p : Transforms K) (hp : oddFixesTuple q p) :
    {u // evenFixesTuple q u} ≃ {u // oddFixesTuple q u} := by
  refine Equiv.subtypeEquiv (postTuple p) ?_
  intro u
  unfold evenFixesTuple oddFixesTuple
  rw [post_apply,show applyTuple p (applyTuple u q) = q ↔ applyTuple u q = q from
    ⟨fun he => applyTuple_injective p (he.trans hp.2.symm),fun he => by rw [he,hp.2]⟩]
  change _ ↔ sign (u.1 * p.1) = -1 ∧ _
  rw [map_mul,hp.1,mul_neg_one,neg_inj]

theorem unsplit_fix_equal (q : Six K) (h : ¬ splitsOrbit (jointClass q)) :
    evenFixCount q = oddFixCount q := by
  obtain ⟨s,ho,g,hg⟩ := (single_vector_iff q).mp ((parity_cases _).resolve_right h)
  exact Nat.card_congr (pairFixers q (s,g) ⟨ho,hg⟩)

variable [Fintype K]

theorem fixing_sum (q : Six K) : fixingTuples q = evenFixCount q + oddFixCount q := by
  unfold evenFixCount oddFixCount fixingTuples
  rw [← disjoint_count _ _ (fun _ he ho =>
    (by decide : (1 : ℤˣ) ≠ -1) (he.1.symm.trans ho.1))]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro p
  rw [evenFixesTuple,oddFixesTuple,← or_and_right]
  simp only [Int.units_eq_one_or,true_and]

theorem split_all_even (q : Six K) (h : splitsOrbit (jointClass q)) :
    fixingTuples q = evenFixCount q := by
  rw [fixing_sum,split_odd_zero q h,add_zero]

theorem even_stabilizer (q : Six K) :
    evenVectorSize q * evenFixCount q = 12 * (Fintype.card K - 1)^5 := by
  have hj := joint_stabilizer q
  apply Nat.eq_of_mul_eq_mul_left (by decide : 0 < 2)
  rw [← mul_assoc 2 12,show 2 * 12 = 24 by decide,← hj]
  by_cases h : splitsOrbit (jointClass q)
  · rw [split_vector_size q h,split_all_even q h,mul_assoc]
  · rw [unsplit_vector_size q h,fixing_sum,← unsplit_fix_equal q h]
    ring

#print axioms split_fixer_even
#print axioms split_odd_zero
#print axioms unsplit_fix_equal
#print axioms fixing_sum
#print axioms split_all_even
#print axioms even_stabilizer

end ChebyshevLocal
