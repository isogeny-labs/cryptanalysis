import JointMultiplicityCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def fixedWeightCount (P : KleinClasses K → Prop) (n : ℕ) :=
  Nat.card {a : {a // P a} // kleinWeight a.val = n}

variable [Fintype K]

theorem rotation_histogram (n : ℕ) :
    fixedWeightCount (byRotation (K := K)) n =
      atWeight (singleEntries (Fintype.card K-1)) n := by
  have he := selected_fibers (forgetKlein (K := K)) (kleinPart n 1) 1 (fun _ h => h.2)
  rw [mul_one] at he
  refine Eq.trans ?_ (he.trans (klein_split_histogram (K := K) n).1)
  rw [fixedWeightCount,Nat.card_congr (Equiv.subtypeSubtypeEquivSubtypeInter byRotation
    (fun a : KleinClasses K => kleinWeight a = n))]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro a
  rw [kleinPart,forget_klein_weight,rotation_single,byRotation,and_comm]

-- A fixed set with one point over each selected orbit and none elsewhere.
theorem fixed_selection (P : KleinClasses K → Prop) (Q : JointClasses K → Prop)
    (hP : ∀ a, P a → Q (forgetAll a)) (hQ : ∀ z, Q z → fixedOver P z = 1) (n : ℕ) :
    fixedWeightCount P n = Nat.card {z // classWeight z = n ∧ Q z} := by
  let f : {a // P a} → JointClasses K := fun a => forgetAll a.val
  have he (z : JointClasses K) (h : classWeight z = n ∧ Q z) :
      Nat.card {a // f a = z} = 1 := by
    refine Eq.trans ?_ (hQ z h.2)
    exact Nat.card_congr (Equiv.subtypeSubtypeEquivSubtypeInter P (fun a => forgetAll a = z))
  have hc := selected_fibers f _ 1 he
  rw [mul_one] at hc
  refine Eq.trans ?_ hc
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro a
  have hz : classWeight (f a) = kleinWeight a.val :=
    (forget_weight _).trans (forget_klein_weight _)
  rw [hz]
  exact ⟨fun h => ⟨h,hP a.val a.property⟩,And.left⟩

theorem reflection_histogram (n : ℕ) :
    fixedWeightCount (byReflection (K := K)) n =
      jointEntries (Fintype.card K-1) n 1 + jointEntries (Fintype.card K-1) n 3 := by
  rw [← joint_part_histogram (K := K),← joint_part_histogram (K := K)]
  refine Eq.trans (fixed_selection byReflection (fun z => parityCount z = 1)
    reflection_single (fun z h => by simp [reflection_count,h]) n) ?_
  apply part_union id _ n 1 3 (by decide)
  intro z
  rw [parity_from_size,and_or_left]
  rfl

theorem common_histogram (n : ℕ) :
    fixedWeightCount (byBoth (K := K)) n = jointEntries (Fintype.card K-1) n 1 := by
  have he (a : KleinClasses K) (h : byBoth a) : jointMultiplicity (forgetAll a) = 1 := by
    have hp := (parity_from_size _).mp (reflection_single a h.2)
    have hr := (rotation_from_size _).mp h.1
    omega
  rw [← joint_part_histogram (K := K)]
  exact fixed_selection byBoth (fun z => jointMultiplicity z = 1) he
    (fun z h => by simp [common_count,h]) n

def jointTable (t : ℕ) (m : ℕ) : Fin 7 → ℕ :=
  let h := Nat.gcd 2 t
  let g := Nat.gcd 3 t
  if m = 1 then ![1,0,0,2,0,0,1]
  else if m = 2 then ![0,0,0,0,0,0,(g-1)/2]
  else if m = 3 then ![0,1,2,0,1+h,h,t-1]
  else if m = 6 then ![0,0,0,1,(t-h)/2,(t-h)/2,(t^2+3-(3*t+g))/6]
  else 0

def reflectionTable (t : ℕ) : Fin 7 → ℕ :=
  ![1,1,2,2,1+Nat.gcd 2 t,Nat.gcd 2 t,t]

theorem joint_table_entries (t : ℕ) (ht : 0 < t) (n : Fin 7) (m : ℕ) :
    jointEntries t n.val m = jointTable t m n := by
  have hh := split_two_exact t ht
  have hf := split_full_exact t
  have hg : Nat.gcd 3 t = 1 ∨ Nat.gcd 3 t = 3 := by
    exact (Nat.dvd_prime (by decide : Nat.Prime 3)).mp (Nat.gcd_dvd_left _ _)
  have hd : t ≤ t^2 := Nat.le_self_pow (by decide) _
  have hp : Nat.gcd 3 t ≤ t := Nat.gcd_le_right 3 ht
  have hs : (Nat.gcd 3 t - 1)/2 ≤ splitFull t := by
    rcases hg with h|h
    · omega
    · have he := Nat.mul_le_mul_right t (show 3 ≤ t by omega)
      rw [← sq] at he
      omega
  have hm : m = 1 ∨ m = 2 ∨ m = 3 ∨ m = 6 ∨
      (m ≠ 1 ∧ m ≠ 2 ∧ m ≠ 3 ∧ m ≠ 6) := by omega
  unfold splitTwo at hh
  rcases hm with rfl|rfl|rfl|rfl|⟨h₁,h₂,h₃,h₆⟩
  all_goals try solve | simp [jointEntries,jointTable,h₁,h₂,h₃,h₆]
  all_goals fin_cases n <;> norm_num [jointEntries,jointPairs,atWeight,singleEntries,
    tripleEntries,splitEntries,splitTwo,jointTable] <;> omega

theorem joint_table (n : Fin 7) (m : ℕ) :
    jointPartCount K n.val m = jointTable (Fintype.card K-1) m n := by
  rw [joint_part_histogram,joint_table_entries _ (Nat.sub_pos_of_lt Fintype.one_lt_card)]

theorem fixed_table (n : Fin 7) :
    let t := Fintype.card K-1
    fixedWeightCount (byRotation (K := K)) n.val = singleEntries t n ∧
    fixedWeightCount (byReflection (K := K)) n.val = reflectionTable t n ∧
    fixedWeightCount (byBoth (K := K)) n.val = jointTable t 1 n := by
  have ht : 0 < Fintype.card K-1 := Nat.sub_pos_of_lt Fintype.one_lt_card
  dsimp only
  rw [rotation_histogram,reflection_histogram,common_histogram,
    joint_table_entries _ ht,joint_table_entries _ ht]
  fin_cases n <;> norm_num [atWeight,reflectionTable,jointTable]
  omega

#print axioms rotation_histogram
#print axioms fixed_selection
#print axioms reflection_histogram
#print axioms common_histogram
#print axioms joint_table_entries
#print axioms joint_table
#print axioms fixed_table

end ChebyshevLocal
