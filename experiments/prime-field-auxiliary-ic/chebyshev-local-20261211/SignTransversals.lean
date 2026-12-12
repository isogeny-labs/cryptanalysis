import KernelWords

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def signTransversal {n : ℕ} (P : FourPerm → Prop) (r : Fin n → Fin 8) :=
  (∀ i j k, P (vertexIndex k) → wordAction (r i) (r j) (vertexIndex k) → i = j) ∧
  (∀ p, ∃ i k, P (vertexIndex k) ∧ wordAction (r i) p (vertexIndex k))

theorem sign_transversal_count (hc : ringChar K ≠ 2) {n : ℕ}
    (P : FourPerm → Prop) (hm : ∀ s, s ∈ H ↔ P s)
    (r : Fin n → Fin 8) (hr : signTransversal P r) :
    Nat.card (KernelSquares H K) = 2*n := by
  let f := fun z : Bool × Fin n => kernelLabel H K z.1 (r z.2)
  have hb : Function.Bijective f := by
    constructor
    · rintro ⟨a,i⟩ ⟨b,j⟩ he
      have he' : ConjClasses.mk (wordMap H K a (r i)) =
          ConjClasses.mk (wordMap H K b (r j)) := congrArg Subtype.val he
      rw [ConjClasses.mk_eq_mk_iff_isConj,kernel_word_iff hc] at he'
      obtain ⟨rfl,w,hw⟩ := he'
      obtain ⟨k,hk⟩ := vertex_bijective.2 w.val
      have hij := hr.1 i j k
      rw [hk] at hij
      exact Prod.ext rfl (hij ((hm _).mp w.property) hw)
    · intro C
      obtain ⟨⟨b,p⟩,rfl⟩ := kernel_surjection H K C
      obtain ⟨i,k,hk,hw⟩ := hr.2 p
      refine ⟨(b,i),Subtype.ext ?_⟩
      change ConjClasses.mk (wordMap H K b (r i)) = ConjClasses.mk (wordMap H K b p)
      rw [ConjClasses.mk_eq_mk_iff_isConj,kernel_word_iff hc]
      exact ⟨rfl,⟨vertexIndex k,(hm _).mpr hk⟩,hw⟩
  rw [← Nat.card_congr (Equiv.ofBijective f hb),Nat.card_prod,Nat.card_fin]
  simp

set_option maxHeartbeats 3000000 in
theorem klein_signs : signTransversal keepsPairs ![0,1,5,6,7] := by
  constructor <;> decide +kernel

set_option maxHeartbeats 3000000 in
theorem matching_signs : signTransversal preservesFirst ![0,1,5,6] := by
  constructor <;> decide +kernel

set_option maxHeartbeats 3000000 in
theorem full_signs : signTransversal (fun _ => True) ![0,1,5] := by
  constructor <;> decide +kernel

#print axioms sign_transversal_count
#print axioms klein_signs
#print axioms matching_signs
#print axioms full_signs

end Effective
end ChebyshevLocal
