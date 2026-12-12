import DirectSplit

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def splitLabel (z : Classes K) := splitsOrbit (forgetLabels z)

def wholeLabel (l : Labels K) : MaskClasses K univ :=
  ⟨parameterClass l, eq_of_subset_of_card_le (subset_univ _) (by simp [parameter_full])⟩

theorem whole_bijective : Function.Bijective (wholeLabel (K := K)) := by
  constructor
  · intro l m h
    exact parameter_injective (congrArg Subtype.val h)
  · intro z
    obtain ⟨x,hx⟩ := (parameter_range z.val).mp (by simp [z.property])
    exact ⟨x,Subtype.ext hx⟩

theorem whole_split (x y : Kˣ) :
    splitLabel (wholeLabel (x,y)).val ↔ x ≠ 1 ∧ y ≠ 1 ∧ y ≠ x := by
  let q := (recoverEdges (x,y) 1).val
  have hs : positions q = univ := (wholeLabel (x,y)).property
  have hk : 3 ≤ completePairs (positions q) := by rw [hs]; decide
  change splitsOrbit (jointClass q) ↔ _
  rw [split_three_products q hk,← distinct_test,distinctProducts,decide_eq_true_eq]
  have h0 : opp q 0 = x := by simp [q,recoverEdges,opp,lo,hi]
  have h1 : opp q 1 = 1 := by simp [q,recoverEdges,opp,lo,hi]
  have h2 : opp q 2 = y := by simp [q,recoverEdges,opp,lo,hi]
  rw [h0,h1,h2]
  simp only [ne_eq,Units.ext_iff,Units.val_one]
  grind

theorem marked_split {S : EdgeSet} {i j : Fin 3} (hne : i ≠ j)
    (hp : livePairs S = {i,j}) (x : Kˣ) :
    splitLabel (markedClass S i x).val ↔ x^2 ≠ 1 := by
  change splitsOrbit (jointClass (markedVec S i x)) ↔ _
  rw [split_two_products _ hne (by rw [marked_support,hp])]
  have hi : i ∈ livePairs S := by simp [hp]
  have hj : j ∈ livePairs S := by simp [hp]
  simp only [marked_opp,hi,hj,ite_true,ite_eq_right (Ne.symm hne),one_pow,
    ne_eq,Units.ext_iff,Units.val_one,Units.val_pow_eq_pow_val]

variable [Fintype K]

def splitLabels (K : Type*) [Field K] [Fintype K] (S : EdgeSet) :=
  ∑ z : MaskClasses K S, tick (splitLabel z.val)

theorem square_complement :
    ∑ x : Kˣ, tick (x^2 ≠ 1) = (Fintype.card K-1) - Nat.gcd 2 (Fintype.card K-1) := by
  have h (x : Kˣ) : tick (x^2 ≠ 1) + tick (x^2 = 1) = 1 := by
    by_cases he : x^2 = 1 <;> simp [tick,he]
  have he : ∑ x : Kˣ, (tick (x^2 ≠ 1) + tick (x^2 = 1)) = ∑ _ : Kˣ, 1 :=
    sum_congr rfl (fun x _ => h x)
  rw [sum_add_distrib,square_unit_count,sum_const,card_univ,Fintype.card_units,
    smul_eq_mul,mul_one] at he
  omega

theorem two_label_count (S : EdgeSet) (hk : completePairs S = 2) :
    splitLabels K S = (Fintype.card K-1) - Nat.gcd 2 (Fintype.card K-1) := by
  rw [← live_card,card_eq_two] at hk
  obtain ⟨i,j,hne,hp⟩ := hk
  let e := Equiv.ofBijective _ (marked_bijective (K := K) hne hp)
  rw [splitLabels,← Equiv.sum_comp e,← square_complement (K := K)]
  apply sum_congr rfl
  intro x _
  exact congrArg tick (propext (marked_split hne hp x))

theorem full_label_count :
    splitLabels K univ = (Fintype.card K-1-1)*(Fintype.card K-1-2) := by
  let e := Equiv.ofBijective _ (whole_bijective (K := K))
  rw [splitLabels,← Equiv.sum_comp e,Fintype.sum_prod_type]
  change ∑ x : Kˣ, ∑ y : Kˣ, tick (splitLabel (wholeLabel (x,y)).val) = _
  simp only [whole_split,tick]
  have hi (x : Kˣ) :
      ∑ y : Kˣ, (if x ≠ 1 ∧ y ≠ 1 ∧ y ≠ x then 1 else 0 : ℕ) =
        if x ≠ 1 then Fintype.card K-1-2 else 0 := by
    by_cases hx : x = 1
    · simp [hx]
    · have hu : (univ.filter (fun y : Kˣ => y ≠ 1 ∧ y ≠ x)) = (univ.erase 1).erase x := by
        ext y
        simp [and_comm]
      simp only [hx,ne_eq,not_false_eq_true,true_and,ite_true]
      rw [← sum_filter,hu,sum_const,smul_eq_mul,mul_one,card_erase_of_mem (by simp [hx]),
        card_erase_of_mem (mem_univ _),card_univ,Fintype.card_units]
      omega
  simp_rw [hi]
  have hu : (univ.filter (fun x : Kˣ => x ≠ 1)) = univ.erase 1 := by ext; simp
  rw [← sum_filter,hu,sum_const,smul_eq_mul,card_erase_of_mem (mem_univ _),card_univ,
    Fintype.card_units]

theorem sparse_label_count (S : EdgeSet) (hk : completePairs S ≤ 1) :
    splitLabels K S = tick (pathMask S) := by
  have he (z : MaskClasses K S) : splitLabel z.val ↔ pathMask S := by
    obtain ⟨z,hz⟩ := z
    induction z using Quotient.inductionOn with
    | _ q =>
      change positions q = S at hz
      change splitsOrbit (jointClass q) ↔ _
      rw [split_sparse q (by rw [hz]; exact hk),hz]
  have hc : Nat.card (MaskClasses K S) = 1 := by
    change orbitCount K S = 1
    rw [counts_on,orbitExponent,Nat.sub_eq_zero_of_le hk,pow_zero]
  rw [Nat.card_eq_fintype_card] at hc
  simp only [splitLabels,he,sum_const,card_univ,hc,one_smul]

#print axioms whole_bijective
#print axioms whole_split
#print axioms marked_split
#print axioms square_complement
#print axioms two_label_count
#print axioms full_label_count
#print axioms sparse_label_count

end ChebyshevLocal
