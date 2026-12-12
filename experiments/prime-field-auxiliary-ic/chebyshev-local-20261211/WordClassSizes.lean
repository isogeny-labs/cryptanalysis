import VertexClassSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev PatternOrbit (H : Subgroup FourPerm) (p : Fin 8) :=
  {q : Fin 8 // ∃ w : H, wordAction p q w.val}

theorem word_injective (hc : ringChar K ≠ 2) (b : Bool) :
    Function.Injective (wordMap H K b) := by
  intro p q he
  have ht : relabelDiag K (1 : FourPerm)⁻¹ (wordTuple K b p) = wordTuple K b q := by
    rw [inv_one,relabel_one]
    exact diagonal_injective (H := H) he
  obtain ⟨t,ht⟩ := ((word_relabel_iff hc _ _ _ _ _).mp ht).2
  apply (word_unique (signWord q)).unique
  · exact ⟨t,ht⟩
  · exact ⟨false,by simp⟩

def patternToClass (hc : ringChar K ≠ 2) (b : Bool) (p : Fin 8) (q : PatternOrbit H p) :
    {y // IsConj (wordMap H K b p) y} :=
  ⟨wordMap H K b q.val,(kernel_word_iff hc _ _ _ _).mpr ⟨rfl,q.property⟩⟩

theorem pattern_bijective (hc : ringChar K ≠ 2) (b : Bool) (p : Fin 8) :
    Function.Bijective (patternToClass (H := H) hc b p) := by
  constructor
  · intro r s he
    exact Subtype.ext (word_injective (H := H) hc b
      (congrArg (fun z : {y // IsConj (wordMap H K b p) y} => z.val) he))
  · rintro ⟨y,hy⟩
    have hs := hy.pow 2
    rw [(word_kernel b p).1,isConj_one_right] at hs
    have hp := conjugate_projection hy
    rw [(word_kernel b p).2,isConj_one_right] at hp
    obtain ⟨c,q,rfl⟩ := kernel_word y hs hp
    obtain ⟨rfl,hq⟩ := (kernel_word_iff hc _ _ _ _).mp hy
    exact ⟨⟨q,hq⟩,rfl⟩

theorem word_class_size (hc : ringChar K ≠ 2) (b : Bool) (p : Fin 8) :
    conjSize (wordMap H K b p) = Nat.card (PatternOrbit H p) :=
  (Nat.card_congr (Equiv.ofBijective _ (pattern_bijective hc b p))).symm

theorem word_central_order [Fintype K] (hc : ringChar K ≠ 2) (b : Bool) (p : Fin 8) :
    centralOrder (wordMap H K b p) =
      Nat.card H * (Fintype.card K-1)^4 / Nat.card (PatternOrbit H p) := by
  rw [effective_central,word_class_size hc]

theorem diagonal_class_orders [Fintype K] (x : Effective H K)
    (ho : orderOf x = 2) (hp : projection H K x = 1) :
    ∃ (b : Bool) (p : Fin 8), wordMap H K b p = x ∧
      conjSize x = Nat.card (PatternOrbit H p) ∧
      centralOrder x = Nat.card H * (Fintype.card K-1)^4 / Nat.card (PatternOrbit H p) := by
  obtain ⟨hs,hn⟩ := (order_two_iff x).mp ho
  have hc : ringChar K ≠ 2 := fun h => hn (kernel_char_two h x hs hp)
  obtain ⟨b,p,rfl⟩ := kernel_word x hs hp
  exact ⟨b,p,rfl,word_class_size hc b p,word_central_order hc b p⟩

def patternTally (P : FourPerm → Prop) [DecidablePred P] (p : Fin 8) :=
  (univ.filter fun q => ∃ i, P (vertexIndex i) ∧ wordAction p q (vertexIndex i)).card

theorem pattern_tally (P : FourPerm → Prop) [DecidablePred P]
    (hm : ∀ s, s ∈ H ↔ P s) (p : Fin 8) :
    Nat.card (PatternOrbit H p) = patternTally P p := by
  have he : PatternOrbit H p ≃ {q // ∃ i, P (vertexIndex i) ∧ wordAction p q (vertexIndex i)} := by
    apply Equiv.subtypeEquivRight
    intro q
    constructor
    · rintro ⟨w,hw⟩
      obtain ⟨i,hi⟩ := vertex_bijective.2 w.val
      exact ⟨i,by rw [hi]; exact ⟨(hm _).mp w.property,hw⟩⟩
    · rintro ⟨i,hi,he⟩
      exact ⟨⟨_,(hm _).mpr hi⟩,he⟩
  rw [Nat.card_congr he,Nat.card_eq_fintype_card,Fintype.card_subtype]
  rfl

theorem klein_pattern_size (p : Fin 8) :
    Nat.card (PatternOrbit kleinSubgroup p) = ![1,4,4,4,4,1,1,1] p := by
  rw [pattern_tally keepsPairs klein_mem]
  revert p
  decide +kernel

theorem matching_pattern_size (p : Fin 8) :
    Nat.card (PatternOrbit matchingSubgroup p) = ![1,4,4,4,4,1,2,2] p := by
  rw [pattern_tally preservesFirst matching_mem]
  revert p
  decide +kernel

theorem full_pattern_size (p : Fin 8) :
    Nat.card (PatternOrbit ⊤ p) = ![1,4,4,4,4,3,3,3] p := by
  rw [pattern_tally (fun _ => True) (fun _ => iff_of_true (Subgroup.mem_top _) trivial)]
  revert p
  decide +kernel

#print axioms word_injective
#print axioms pattern_bijective
#print axioms word_class_size
#print axioms word_central_order
#print axioms diagonal_class_orders
#print axioms pattern_tally
#print axioms klein_pattern_size
#print axioms matching_pattern_size
#print axioms full_pattern_size

end Effective
end ChebyshevLocal
