import VertexWords

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def wordMap (H : Subgroup FourPerm) (K : Type*) [Field K] (b : Bool) (p : Fin 8) :=
  diagonalMap H K (wordTuple K b p)

theorem word_kernel (b : Bool) (p : Fin 8) :
    (wordMap H K b p)^2 = 1 ∧ projection H K (wordMap H K b p) = 1 := by
  refine ⟨?_,projection_diagonal _⟩
  rw [wordMap,wordTuple,diagonal_square]
  simp only [bitSign_square,and_self]

theorem kernel_word (x : Effective H K) (hs : x^2 = 1) (hp : projection H K x = 1) :
    ∃ b p, wordMap H K b p = x := by
  obtain ⟨⟨u,a,b,c⟩,rfl⟩ := (kernel_image x).mp hp
  obtain ⟨hu,ha,hb,hc⟩ := (diagonal_square _ _ _ _).mp hs
  obtain ⟨i,rfl⟩ := bitSign_surj u hu
  obtain ⟨j,rfl⟩ := bitSign_surj a ha
  obtain ⟨k,rfl⟩ := bitSign_surj b hb
  obtain ⟨l,rfl⟩ := bitSign_surj c hc
  obtain ⟨p,rfl,rfl,rfl⟩ := word_coverage j k l
  exact ⟨i,p,rfl⟩

theorem word_relabel_iff (hc : ringChar K ≠ 2) (b c : Bool) (p q : Fin 8) (w : FourPerm) :
    relabelDiag K w⁻¹ (wordTuple K b p) = wordTuple K c q ↔ b = c ∧ wordAction p q w := by
  have hi : Function.Injective (expandDiag (K := K)) :=
    Function.LeftInverse.injective (show Function.LeftInverse readDiag expandDiag from fun _ => rfl)
  rw [← hi.eq_iff,word_transport,word_action_iff,Prod.ext_iff]
  change bitSign K b = bitSign K c ∧
    (fun i => bitSign K (normWord p (w i) ^^ normWord p (w 0))) =
      (expandDiag (wordTuple K c q)).2 ↔ _
  simp only [funext_iff,word_vertices,(bitSign_inj hc).eq_iff]

theorem kernel_word_iff (hc : ringChar K ≠ 2) (b c : Bool) (p q : Fin 8) :
    IsConj (wordMap H K b p) (wordMap H K c q) ↔
      b = c ∧ ∃ w : H, wordAction p q w.val := by
  rw [wordMap,wordMap,diagonal_conj_iff]
  simp only [word_relabel_iff hc,exists_and_left]

theorem kernel_char_two (hc : ringChar K = 2) (x : Effective H K)
    (hs : x^2 = 1) (hp : projection H K x = 1) : x = 1 := by
  obtain ⟨b,p,rfl⟩ := kernel_word x hs hp
  rw [wordMap,wordTuple,bitSign_two hc,bitSign_two hc,bitSign_two hc,bitSign_two hc]
  exact map_one (diagonalMap H K)

theorem kernel_all_fields (b c : Bool) (p q : Fin 8) :
    IsConj (wordMap H K b p) (wordMap H K c q) ↔
      ringChar K = 2 ∨ (b = c ∧ ∃ w : H, wordAction p q w.val) := by
  by_cases hc : ringChar K = 2
  · have he (d : Bool) (r : Fin 8) : wordMap H K d r = 1 :=
      kernel_char_two hc _ (word_kernel _ _).1 (word_kernel _ _).2
    simp [he,hc]
  · simp only [hc,false_or,kernel_word_iff hc]

abbrev KernelSquares (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : ConjClasses (Effective H K) // ∃ x : Effective H K,
    x^2 = 1 ∧ projection H K x = 1 ∧ ConjClasses.mk x = C}

def kernelLabel (H : Subgroup FourPerm) (K : Type*) [Field K] (b : Bool) (p : Fin 8) :
    KernelSquares H K :=
  ⟨ConjClasses.mk (wordMap H K b p),wordMap H K b p,
    (word_kernel b p).1,(word_kernel b p).2,rfl⟩

theorem kernel_surjection (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Function.Surjective (fun z : Bool × Fin 8 => kernelLabel H K z.1 z.2) := by
  rintro ⟨_,x,hs,hp,rfl⟩
  obtain ⟨b,p,rfl⟩ := kernel_word x hs hp
  exact ⟨(b,p),rfl⟩

#print axioms word_kernel
#print axioms kernel_word
#print axioms word_relabel_iff
#print axioms kernel_word_iff
#print axioms kernel_char_two
#print axioms kernel_all_fields
#print axioms kernel_surjection

end Effective
end ChebyshevLocal
