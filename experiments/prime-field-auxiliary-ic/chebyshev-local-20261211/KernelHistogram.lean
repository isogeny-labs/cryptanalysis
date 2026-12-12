import InvolutionHistogram

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

theorem sign_bijective (hc : ringChar K ≠ 2) {m : ℕ} (P : FourPerm → Prop)
    (hm : ∀ s, s ∈ H ↔ P s) (r : Fin m → Fin 8) (hr : signTransversal P r) :
    Function.Bijective (fun z : Bool × Fin m => kernelLabel H K z.1 (r z.2)) := by
  rw [Nat.bijective_iff_surjective_and_card,sign_transversal_count hc P hm r hr]
  refine ⟨?_,by simp⟩
  intro C
  obtain ⟨⟨b,p⟩,rfl⟩ := kernel_surjection H K C
  obtain ⟨i,k,hk,hw⟩ := hr.2 p
  refine ⟨(b,i),Subtype.ext ?_⟩
  change ConjClasses.mk (wordMap H K b (r i)) = ConjClasses.mk (wordMap H K b p)
  rw [ConjClasses.mk_eq_mk_iff_isConj,kernel_word_iff hc]
  exact ⟨rfl,⟨vertexIndex k,(hm _).mpr hk⟩,hw⟩

theorem one_carrier_size (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Nat.card (kernelIdentity H K).val.carrier = 1 := by
  change Nat.card (ConjClasses.mk (1 : Effective H K)).carrier = 1
  rw [carrier_size,conjSize]
  simp only [isConj_one_right]
  simp

theorem kernel_add_one (H : Subgroup FourPerm) (K : Type*) [Field K] (n : ℕ) :
    kernelHistogram H K n + sizeHit n 1 =
      classTally (fun C : KernelSquares H K => C.val) n := by
  let _ := Fintype.ofFinite (KernelSquares H K)
  let I := kernelIdentity H K
  let f := fun C : KernelSquares H K => sizeHit n (Nat.card C.val.carrier)
  have ht : (∑ c : {C : KernelSquares H K // C = I}, f c.val) = sizeHit n 1 := by
    have he (c : {C : KernelSquares H K // C = I}) : f c.val = sizeHit n 1 := by
      rw [c.property]
      exact congrArg (sizeHit n) (one_carrier_size H K)
    simp [he]
  have he := Fintype.sum_subtype_add_sum_subtype (fun C => C = I) f
  rw [kernelHistogram,tally_sum,tally_sum,add_comm]
  refine Eq.trans ?_ he
  congr 1
  rw [Subsingleton.elim (Fintype.subtypeEq I) (Subtype.fintype (fun C => C = I))] at ht
  exact ht.symm

theorem kernel_hist_rows (hc : ringChar K ≠ 2) {m : ℕ} (P : FourPerm → Prop)
    (hm : ∀ s, s ∈ H ↔ P s) (r : Fin m → Fin 8) (hr : signTransversal P r) (n : ℕ) :
    kernelHistogram H K n + sizeHit n 1 =
      2 * ∑ i, sizeHit n (Nat.card (PatternOrbit H (r i))) := by
  rw [kernel_add_one,tally_bijective _ n _ (sign_bijective hc P hm r hr),
    Fintype.sum_prod_type,Fintype.sum_bool,two_mul]
  simp only [kernelLabel,carrier_size,word_class_size hc]

theorem kernel_hist_two (hc : ringChar K = 2) (H : Subgroup FourPerm) (n : ℕ) :
    kernelHistogram H K n = 0 := by
  let _ := Fintype.ofFinite (KernelTwos H K)
  have he := kernel_class_char_two hc H
  rw [Nat.card_eq_fintype_card,Fintype.card_eq_zero_iff] at he
  unfold kernelHistogram classTally
  simp

theorem klein_kernel_hist (hc : ringChar K ≠ 2) (n : ℕ) :
    kernelHistogram kleinSubgroup K n = 7 * sizeHit n 1 + 2 * sizeHit n 4 := by
  have he := kernel_hist_rows hc keepsPairs klein_mem _ klein_signs n
  simp only [klein_pattern_size] at he
  simp [Fin.sum_univ_succ] at he
  omega

theorem matching_kernel_hist (hc : ringChar K ≠ 2) (n : ℕ) :
    kernelHistogram matchingSubgroup K n =
      3 * sizeHit n 1 + 2 * sizeHit n 2 + 2 * sizeHit n 4 := by
  have he := kernel_hist_rows hc preservesFirst matching_mem _ matching_signs n
  simp only [matching_pattern_size] at he
  simp [Fin.sum_univ_succ] at he
  omega

theorem full_kernel_hist (hc : ringChar K ≠ 2) (n : ℕ) :
    kernelHistogram ⊤ K n = sizeHit n 1 + 2 * sizeHit n 3 + 2 * sizeHit n 4 := by
  have he := kernel_hist_rows (H := ⊤) hc (fun _ => True)
    (fun _ => iff_of_true (Subgroup.mem_top _) trivial) _ full_signs n
  simp only [full_pattern_size] at he
  simp [Fin.sum_univ_succ] at he
  omega

#print axioms sign_bijective
#print axioms one_carrier_size
#print axioms kernel_add_one
#print axioms kernel_hist_rows
#print axioms kernel_hist_two
#print axioms klein_kernel_hist
#print axioms matching_kernel_hist
#print axioms full_kernel_hist

end Effective
end ChebyshevLocal
