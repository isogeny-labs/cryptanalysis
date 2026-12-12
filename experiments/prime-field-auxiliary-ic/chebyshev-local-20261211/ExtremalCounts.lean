import ExtremalDiamonds

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def extremeNumber (t : ℕ) := 1 + (t-Nat.gcd 2 t)/2 + 2*(if t=1 then 1 else 0)

def extremeOn (t : ℕ) (n : Fin 11) :=
  if n=9 then (t-Nat.gcd 2 t)/2 else tick (hitsBound t n 1)

variable [DecidableEq K] [Fintype K]

theorem largest_on_graph (n : Fin 11) :
    ∑ z : GraphFiber K n, tick (isLargest z.val) = extremeOn (Fintype.card K-1) n := by
  unfold extremeOn
  split
  next h =>
    subst n
    exact diamond_extrema
  next h =>
    have he (z : GraphFiber K n) :
        isLargest z.val ↔ hitsBound (Fintype.card K-1) n 1 := by
      obtain ⟨q,hq,hz⟩ := fiber_rep z
      obtain ⟨s,hs⟩ := canonical_vector q
      have hn : vectorShape q = n := shape_of_bits hq
      rw [← hz,largest_mk,(sharp_orbits q s hs).2,hn]
      simp [hitsBound,h]
    simp_rw [he]
    rw [sum_const,card_univ,smul_eq_mul,← Nat.card_eq_fintype_card]
    by_cases hn : n.val < 8
    · rw [small_count n hn,one_mul]
    · have hf : ¬ hitsBound (Fintype.card K-1) n 1 := by
        unfold hitsBound; omega
      simp [tick,hf]

theorem extreme_sum (t : ℕ) : ∑ n : Fin 11, extremeOn t n = extremeNumber t := by
  by_cases h : t=1 <;> simp [Fin.sum_univ_succ,extremeOn,tick,hitsBound,h,extremeNumber]

omit [DecidableEq K] in
theorem largest_classes :
    Nat.card {z : JointClasses K // isLargest z} = extremeNumber (Fintype.card K-1) := by
  have h := Fintype.sum_fiberwise (classShape (K := K)) (fun z => tick (isLargest z))
  simp only [largest_on_graph,extreme_sum] at h
  rw [h,Nat.card_eq_fintype_card,Fintype.card_subtype,card_filter]
  rfl

def extremeMap (q : {q : Six K // jointSize q = 12*(Fintype.card K-1)^4}) :
    {z : JointClasses K // isLargest z} := ⟨jointClass q.val,q.property⟩

omit [DecidableEq K] in
theorem extreme_fiber (z : {z : JointClasses K // isLargest z}) :
    Nat.card {q // extremeMap q = z} = 12*(Fintype.card K-1)^4 := by
  obtain ⟨z,hz⟩ := z
  induction z using Quotient.inductionOn with
  | _ q =>
    change jointSize q = 12*(Fintype.card K-1)^4 at hz
    refine Eq.trans ?_ hz
    apply Nat.card_congr
    refine (Equiv.subtypeEquivRight ?_).trans
      ((Equiv.subtypeSubtypeEquivSubtypeInter
        (fun r : Six K => jointSize r = 12*(Fintype.card K-1)^4)
        (fun r => jointClass q = jointClass r)).trans (Equiv.subtypeEquivRight ?_))
    · intro r
      rw [Subtype.ext_iff]
      exact eq_comm
    · intro r
      rw [← joint_eq]
      exact ⟨And.right,fun h => ⟨(joint_size_congr h).symm.trans hz,h⟩⟩

omit [DecidableEq K] in
theorem largest_vectors :
    let t := Fintype.card K-1
    Nat.card {q : Six K // jointSize q = 12*t^4} = extremeNumber t * (12*t^4) := by
  have h := card_fibers (extremeMap (K := K)) _ extreme_fiber
  rw [largest_classes] at h
  exact h

omit [DecidableEq K] in
theorem fewest_fixers :
    let t := Fintype.card K-1
    Nat.card {q : Six K // fixingTuples q = 2*t} = extremeNumber t * (12*t^4) := by
  exact (Nat.card_congr (Equiv.subtypeEquivRight (fun q : Six K => (fixing_sharp q).2))).trans
    largest_vectors

#print axioms largest_on_graph
#print axioms extreme_sum
#print axioms largest_classes
#print axioms extreme_fiber
#print axioms largest_vectors
#print axioms fewest_fixers

end ChebyshevLocal
