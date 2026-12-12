import TwoKleinClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def refinementCount (K : Type*) [Field K] (m n : ℕ) :=
  Nat.card {q : Six K // refinesTo m q ∧ (positions q).card = n}

def atWeight (v : Fin 7 → ℕ) (n : ℕ) :=
  if h : n < 7 then v ⟨n,h⟩ else 0

def pairEntry (t n : ℕ) := if n = 6 then t^4 * (Nat.gcd 3 t - 1) else 0

def refinementEntries (t n m : ℕ) :=
  let u := atWeight (singleVectorEntries t) n
  let v := atWeight (tripleVectorEntries t) n
  let p := pairEntry t n
  let s := atWeight (splitVectorEntries t) n - p
  if m = 1 then u - p else if m = 2 then p else if m = 3 then v - s else if m = 6 then s else 0

variable [Fintype K]

theorem refinement_add (P : Six K → Prop) (i j n : ℕ) (hne : i ≠ j)
    (h : ∀ q, P q ↔ refinesTo i q ∨ refinesTo j q) :
    Nat.card {q : {q : Six K // P q} // (positions q.val).card = n} =
      refinementCount K i n + refinementCount K j n := by
  rw [Nat.card_congr (Equiv.subtypeSubtypeEquivSubtypeInter P
    (fun q : Six K => (positions q).card = n))]
  unfold refinementCount
  rw [← disjoint_count _ _ (fun _ ha hb => hne (ha.1.symm.trans hb.1))]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro q
  rw [h,or_and_right]

theorem refinement_margins (n : ℕ) :
    let t := Fintype.card K-1
    refinementCount K 1 n + refinementCount K 2 n = atWeight (singleVectorEntries t) n ∧
    refinementCount K 2 n + refinementCount K 6 n = atWeight (splitVectorEntries t) n ∧
    refinementCount K 3 n + refinementCount K 6 n = atWeight (tripleVectorEntries t) n := by
  dsimp only
  rw [← refinement_add staysKlein 1 2 n (by decide) refinement_stays,
      ← refinement_add inSplit 2 6 n (by decide) refinement_splits,
      ← refinement_add triplesKlein 3 6 n (by decide) refinement_triples]
  exact ⟨single_vector_histogram _, split_vector_histogram _, triple_vector_histogram _⟩

theorem refinement_one_full :
    refinementCount K 1 6 = (Fintype.card K-1)^4 := by
  let q : AllEdges K := ⟨1,by simp⟩
  refine Eq.trans ?_ (full_size q)
  exact Nat.card_congr (Equiv.subtypeEquivRight full_refinement_one)

theorem pair_count (n : ℕ) :
    refinementCount K 2 n = pairEntry (Fintype.card K-1) n := by
  unfold pairEntry
  split
  next h =>
    subst n
    have he := (refinement_margins (K := K) 6).1
    rw [refinement_one_full] at he
    change _ = (Fintype.card K-1)^4 * Nat.gcd 3 (Fintype.card K-1) at he
    rw [Nat.mul_sub,Nat.mul_one,← he]
    omega
  next hn =>
    have : IsEmpty {q : Six K // refinesTo 2 q ∧ (positions q).card = n} := by
      constructor
      rintro ⟨q,hq,hw⟩
      exact hn (hw.symm.trans ((six_iff_full q).mpr ((two_classes_iff q).mp hq).1))
    simp [refinementCount]

theorem refinement_histogram (n m : ℕ) :
    refinementCount K m n = refinementEntries (Fintype.card K-1) n m := by
  obtain ⟨ha,hb,hc⟩ := refinement_margins (K := K) n
  have hp := pair_count (K := K) n
  unfold refinementEntries
  dsimp only
  by_cases h : m = 1
  · subst m; simp only [ite_true]; omega
  by_cases i : m = 2
  · subst m; simpa using hp
  by_cases j : m = 3
  · subst m; norm_num; omega
  by_cases k : m = 6
  · subst m; norm_num; omega
  have : IsEmpty {q : Six K // refinesTo m q ∧ (positions q).card = n} := by
    constructor
    rintro ⟨q,hq,_⟩
    have he := refinement_cases (jointClass q)
    unfold refinesTo at hq
    omega
  simp [refinementCount,h,i,j,k]

#print axioms refinement_add
#print axioms refinement_margins
#print axioms refinement_one_full
#print axioms pair_count
#print axioms refinement_histogram

end ChebyshevLocal
