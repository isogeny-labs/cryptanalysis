import SignTransversals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def kernelIdentity (H : Subgroup FourPerm) (K : Type*) [Field K] : KernelSquares H K :=
  ⟨ConjClasses.mk 1,1,one_pow _,map_one _,rfl⟩

abbrev KernelTwos (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : KernelSquares H K // C ≠ kernelIdentity H K}

instance finiteKernelSquares (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Finite (KernelSquares H K) :=
  Finite.of_surjective _ (kernel_surjection H K)

theorem kernel_remove_one (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Nat.card (KernelTwos H K) = Nat.card (KernelSquares H K) - 1 := by
  let _ := Fintype.ofFinite (KernelSquares H K)
  rw [Nat.card_eq_fintype_card,Nat.card_eq_fintype_card]
  exact Fintype.card_subtype_compl (fun C => C = kernelIdentity H K) |>.trans (by simp)

theorem kernel_class_char_two (hc : ringChar K = 2) (H : Subgroup FourPerm) :
    Nat.card (KernelTwos H K) = 0 := by
  have he (C : KernelSquares H K) : C = kernelIdentity H K := by
    obtain ⟨_,x,hs,hp,rfl⟩ := C
    exact Subtype.ext (congrArg ConjClasses.mk (kernel_char_two hc x hs hp))
  have hu : Nat.card (KernelSquares H K) = 1 := Nat.card_eq_one_iff_unique.mpr
    ⟨⟨fun C D => (he C).trans (he D).symm⟩,⟨kernelIdentity H K⟩⟩
  rw [kernel_remove_one,hu]

theorem klein_kernel_classes (hc : ringChar K ≠ 2) :
    Nat.card (KernelTwos kleinSubgroup K) = 9 := by
  rw [kernel_remove_one,sign_transversal_count hc keepsPairs klein_mem _ klein_signs]

theorem matching_kernel_classes (hc : ringChar K ≠ 2) :
    Nat.card (KernelTwos matchingSubgroup K) = 7 := by
  rw [kernel_remove_one,sign_transversal_count hc preservesFirst matching_mem _ matching_signs]

theorem full_kernel_classes (hc : ringChar K ≠ 2) :
    Nat.card (KernelTwos ⊤ K) = 5 := by
  rw [kernel_remove_one,sign_transversal_count hc (fun _ => True)
    (fun _ => iff_of_true (Subgroup.mem_top _) trivial) _ full_signs]

#print axioms kernel_remove_one
#print axioms kernel_class_char_two
#print axioms klein_kernel_classes
#print axioms matching_kernel_classes
#print axioms full_kernel_classes

end Effective
end ChebyshevLocal
