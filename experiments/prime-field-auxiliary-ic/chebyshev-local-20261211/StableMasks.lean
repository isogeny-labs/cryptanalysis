import VertexCycleTable

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def maskStable (s : FourPerm) (S : EdgeSet) : Prop :=
  ∀ i, edgeIndex s i ∈ S ↔ i ∈ S

def livePairs (S : EdgeSet) : Finset (Fin 3) :=
  univ.filter fun i => hi i ∈ S ∧ lo i ∈ S

theorem live_card (S : EdgeSet) : (livePairs S).card = completePairs S := by
  rw [livePairs,card_filter,Fin.sum_univ_succ,Fin.sum_univ_succ,Fin.sum_univ_succ]
  simp [completePairs,hi,lo,add_assoc]
  rfl

theorem live_stable {s : FourPerm} {p : ThreePerm} {S : EdgeSet}
    (h : realizes (edgeIndex s) p) (hs : maskStable s S) (i : Fin 3) :
    p i ∈ livePairs S ↔ i ∈ livePairs S := by
  simp only [livePairs,mem_filter,mem_univ,true_and]
  rw [← hs (hi i),← hs (lo i)]
  rcases h i with ⟨a,b⟩ | ⟨a,b⟩ <;> rw [a,b]
  exact and_comm

theorem all_pairs (S : EdgeSet) (h : 3 ≤ completePairs S) : S = univ := by
  rw [← live_card] at h
  have he : livePairs S = univ := eq_of_subset_of_card_le (subset_univ _) (by simpa using h)
  have hl (i : Fin 3) : hi i ∈ S ∧ lo i ∈ S := by
    have hm : i ∈ livePairs S := by rw [he]; exact mem_univ i
    exact (mem_filter.mp hm).2
  rw [eq_univ_iff_forall]
  intro i
  fin_cases i
  · exact (hl 0).2
  · exact (hl 1).2
  · exact (hl 2).2
  · exact (hl 2).1
  · exact (hl 1).1
  · exact (hl 0).1

abbrev MaskClasses (K : Type*) [Field K] (S : EdgeSet) :=
  {z : Classes K // classSupport z = S}

def maskCount (K : Type*) [Field K] (s : FourPerm) (S : EdgeSet) :=
  Nat.card {z : InvariantClasses K s // classSupport z.val = S}

theorem support_move (s : FourPerm) (z : Classes K) (i : Fin 6) :
    i ∈ classSupport (moveClass s z) ↔ edgeIndex s i ∈ classSupport z := by
  induction z using Quotient.inductionOn with
  | _ q =>
    change i ∈ positions (permSix s q) ↔ edgeIndex s i ∈ positions q
    rw [positions,positions,mem_filter,mem_filter]
    simp only [mem_univ,true_and,permSix,Function.comp_apply]

theorem stable_iff (s : FourPerm) (z : Classes K) :
    maskStable s (classSupport z) ↔ classSupport (moveClass s z) = classSupport z := by
  rw [Finset.ext_iff]
  simp only [maskStable,support_move]

theorem mask_unstable {s : FourPerm} {S : EdgeSet} (hs : ¬ maskStable s S) :
    maskCount K s S = 0 := by
  let _ : IsEmpty {z : InvariantClasses K s // classSupport z.val = S} := by
    constructor
    rintro ⟨⟨z,hz⟩,rfl⟩
    exact hs ((stable_iff s z).mpr (congrArg classSupport hz))
  simp [maskCount]

theorem mask_switch (s : FourPerm) (S : EdgeSet) :
    maskCount K s S = Nat.card {z : MaskClasses K S // moveClass s z.val = z.val} := by
  apply Nat.card_congr
  exact ⟨fun z => ⟨⟨z.val.val,z.property⟩,z.val.property⟩,
         fun z => ⟨⟨z.val.val,z.property⟩,z.val.property⟩,fun _ => rfl,fun _ => rfl⟩

variable [Fintype K]

theorem mask_small {s : FourPerm} {S : EdgeSet} (hs : maskStable s S)
    (hk : completePairs S ≤ 1) : maskCount K s S = 1 := by
  have hc : Fintype.card (MaskClasses K S) = 1 := by
    rw [← Nat.card_eq_fintype_card]
    change orbitCount K S = 1
    rw [counts_on,orbitExponent,Nat.sub_eq_zero_of_le hk,pow_zero]
  have hu := (Fintype.card_eq_one_iff.mp hc)
  obtain ⟨a,ha⟩ := hu
  have hf (z : MaskClasses K S) : moveClass s z.val = z.val := by
    have hm : classSupport (moveClass s z.val) = S := by
      exact ((stable_iff s z.val).mp (by rw [z.property]; exact hs)).trans z.property
    exact congrArg Subtype.val ((ha ⟨_,hm⟩).trans (ha z).symm)
  rw [mask_switch,Nat.card_eq_fintype_card,Fintype.card_subtype]
  simp [hf,hc]

theorem mask_full {s : FourPerm} {p : ThreePerm} {S : EdgeSet}
    (h : realizes (edgeIndex s) p) (hk : 3 ≤ completePairs S) :
    maskCount K s S = matchingNumber (Fintype.card K-1) (matchingFixes p) := by
  rw [all_pairs S hk,← full_coeff_matching s p h,invariant_coeff]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro z
  constructor
  · intro he; simp [he]
  · intro he
    exact eq_of_subset_of_card_le (subset_univ _) (by simp [he])

#print axioms live_card
#print axioms live_stable
#print axioms all_pairs
#print axioms support_move
#print axioms stable_iff
#print axioms mask_unstable
#print axioms mask_switch
#print axioms mask_small
#print axioms mask_full

end ChebyshevLocal
