import KleinLocalCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def jointPart (n m : ℕ) (z : JointClasses K) := classWeight z = n ∧ jointMultiplicity z = m

def jointPartCount (K : Type*) [Field K] (n m : ℕ) :=
  Nat.card {z : JointClasses K // jointPart n m z}

theorem part_union {X : Type*} [Fintype X] (f : X → JointClasses K)
    (P : X → Prop) (n i j : ℕ) (hd : i ≠ j)
    (h : ∀ x, P x ↔ jointPart n i (f x) ∨ jointPart n j (f x)) :
    Nat.card {x // P x} =
      Nat.card {x // jointPart n i (f x)} + Nat.card {x // jointPart n j (f x)} := by
  rw [← disjoint_count _ _ (fun _ a b => hd (a.2.symm.trans b.2))]
  exact Nat.card_congr (Equiv.subtypeEquivRight h)

variable [Fintype K]

theorem parity_lift_count (n m : ℕ) :
    Nat.card {a : EvenClasses K // jointPart n m (forgetEven a)} =
      jointPartCount K n m * (if m = 1 ∨ m = 3 then 1 else 2) := by
  apply selected_fibers forgetEven (jointPart n m)
  intro z hz
  change parityCount z = _
  have he := parity_from_size z
  rw [hz.2] at he
  split
  next h => exact he.mpr h
  next h => exact (parity_cases _).resolve_left (mt he.mp h)

theorem even_single_margin (n : ℕ) :
    kleinPartCount K n 1 = jointPartCount K n 1 + 2 * jointPartCount K n 2 := by
  have he (a : EvenClasses K) :
      kleinPart n 1 a ↔ jointPart n 1 (forgetEven a) ∨ jointPart n 2 (forgetEven a) := by
    simp only [jointPart,kleinPart,forget_weight,refinement_product,← and_or_left]
    rcases parity_cases (forgetEven a) with h|h <;>
      rcases klein_one_or_three a with g|g <;> simp [h,g]
  rw [kleinPartCount,part_union forgetEven _ n 1 2 (by decide) he,
    parity_lift_count,parity_lift_count]
  simp [mul_comm]

theorem even_triple_margin (n : ℕ) :
    kleinPartCount K n 3 = jointPartCount K n 3 + 2 * jointPartCount K n 6 := by
  have he (a : EvenClasses K) :
      kleinPart n 3 a ↔ jointPart n 3 (forgetEven a) ∨ jointPart n 6 (forgetEven a) := by
    simp only [jointPart,kleinPart,forget_weight,refinement_product,← and_or_left]
    rcases parity_cases (forgetEven a) with h|h <;>
      rcases klein_one_or_three a with g|g <;> simp [h,g]
  rw [kleinPartCount,part_union forgetEven _ n 3 6 (by decide) he,
    parity_lift_count,parity_lift_count]
  simp [mul_comm]

theorem parity_split_margin (n : ℕ) :
    splitCount K n = jointPartCount K n 2 + jointPartCount K n 6 := by
  rw [splitCount,Nat.card_congr (Equiv.subtypeSubtypeEquivSubtypeInter splitsOrbit
    (fun z : JointClasses K => classWeight z = n))]
  apply part_union id _ n 2 6 (by decide)
  intro z
  have hp := parity_cases z
  have he := parity_from_size z
  have hc := refinement_cases z
  simp only [splitsOrbit,jointPart,id_eq]
  omega

theorem joint_pair_full (z : JointClasses K) (h : jointMultiplicity z = 2) :
    classWeight z = 6 := by
  induction z using Quotient.inductionOn with
  | _ q =>
    change classWeight (jointClass q) = 6
    rw [weight_mk,six_iff_full]
    exact ((two_classes_iff q).mp h).1

theorem unit_joint (z : JointClasses K) :
    jointPart 6 1 z ↔ z = jointClass (1 : Six K) := by
  induction z using Quotient.inductionOn with
  | _ q =>
    change jointPart 6 1 (jointClass q) ↔ jointClass q = _
    rw [jointPart,weight_mk,and_comm]
    change (refinesTo 1 q ∧ _) ↔ _
    rw [full_refinement_one]
    constructor
    · intro h
      exact (related_class h).symm
    · intro h
      obtain ⟨s,hs⟩ := (joint_eq _ _).mp h.symm
      exact hs

theorem joint_unit_count : jointPartCount K 6 1 = 1 := by
  exact unique_tally _ (jointClass (1 : Six K)) ((unit_joint _).mpr rfl)
    (fun z => (unit_joint z).mp)

def jointPairs (t n : ℕ) := if n = 6 then (Nat.gcd 3 t-1)/2 else 0

def jointEntries (t n m : ℕ) :=
  let p := jointPairs t n
  let s := atWeight (splitEntries t) n - p
  if m = 1 then atWeight (singleEntries t) n - 2*p
  else if m = 2 then p
  else if m = 3 then atWeight (tripleEntries t) n - 2*s
  else if m = 6 then s else 0

theorem joint_pair_count (n : ℕ) :
    jointPartCount K n 2 = jointPairs (Fintype.card K-1) n := by
  unfold jointPairs
  split
  next h =>
    subst n
    have he := (klein_split_histogram (K := K) 6).1
    rw [even_single_margin,joint_unit_count] at he
    change 1 + 2 * jointPartCount K 6 2 = Nat.gcd 3 (Fintype.card K-1) at he
    omega
  next hn =>
    have : IsEmpty {z : JointClasses K // jointPart n 2 z} := by
      constructor
      rintro ⟨z,hz,hm⟩
      exact hn (hz.symm.trans (joint_pair_full z hm))
    simp [jointPartCount]

theorem joint_part_histogram (n m : ℕ) :
    jointPartCount K n m = jointEntries (Fintype.card K-1) n m := by
  let t := Fintype.card K-1
  have ha : kleinPartCount K n 1 = atWeight (singleEntries t) n :=
    (klein_split_histogram n).1
  have hb : kleinPartCount K n 3 = atWeight (tripleEntries t) n :=
    (klein_split_histogram n).2
  have hc : splitCount K n = atWeight (splitEntries t) n := split_histogram n
  rw [even_single_margin] at ha
  rw [even_triple_margin] at hb
  rw [parity_split_margin] at hc
  unfold t at ha hb hc
  have hp := joint_pair_count (K := K) n
  unfold jointEntries
  dsimp only
  by_cases h : m = 1
  · subst m; norm_num; omega
  by_cases i : m = 2
  · subst m; simpa using hp
  by_cases j : m = 3
  · subst m; norm_num; omega
  by_cases k : m = 6
  · subst m; norm_num; omega
  have : IsEmpty {z : JointClasses K // jointPart n m z} := by
    constructor
    rintro ⟨z,_,hm⟩
    have he := refinement_cases z
    omega
  simp [jointPartCount,h,i,j,k]

#print axioms part_union
#print axioms parity_lift_count
#print axioms even_single_margin
#print axioms even_triple_margin
#print axioms parity_split_margin
#print axioms joint_pair_full
#print axioms unit_joint
#print axioms joint_unit_count
#print axioms joint_pair_count
#print axioms joint_part_histogram

end ChebyshevLocal
