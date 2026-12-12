import ThreeDecomposition

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev KernelThreeElements (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {x : Effective H K // orderOf x = 3 ∧ projection H K x = 1}

def cubeUnit (H : Subgroup FourPerm) (K : Type*) [Field K] : KernelCubeElements H K :=
  ⟨1,one_pow _,map_one _⟩

def removeCubeUnit (H : Subgroup FourPerm) (K : Type*) [Field K] :
    {x : KernelCubeElements H K // x ≠ cubeUnit H K} ≃ KernelThreeElements H K := by
  let p := fun x : Effective H K => x^3 = 1 ∧ projection H K x = 1
  let q := fun x : Effective H K => x ≠ 1
  refine Equiv.trans ?_ ((Equiv.subtypeSubtypeEquivSubtypeInter p q).trans ?_)
  · apply Equiv.subtypeEquivRight
    intro x
    exact not_congr Subtype.ext_iff
  · apply Equiv.subtypeEquivRight
    intro x
    constructor
    · exact fun ⟨⟨hs,hp⟩,hn⟩ => ⟨orderOf_eq_prime hs hn,hp⟩
    · rintro ⟨ho,hp⟩
      exact ⟨⟨projected_cube ho,hp⟩,by intro he; simp [he] at ho⟩

def partitionThreeElements (H : Subgroup FourPerm) (K : Type*) [Field K] :
    (KernelThreeElements H K ⊕ ProjectedThreeElements H K) ≃ AllThreeElements H K := by
  let p := fun x : Effective H K => orderOf x = 3
  let q := fun x : Effective H K => projection H K x = 1
  exact (Equiv.sumCongr (Equiv.subtypeSubtypeEquivSubtypeInter p q).symm
    (Equiv.subtypeSubtypeEquivSubtypeInter p (fun x => ¬ q x)).symm).trans
      (Equiv.sumCompl (fun x : {x // p x} => q x.val))

variable [Fintype K]

theorem kernel_three_elements (H : Subgroup FourPerm) :
    Nat.card (KernelThreeElements H K) = Nat.gcd 3 (Fintype.card K-1)^4 - 1 := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  rw [← Nat.card_congr (removeCubeUnit H K),remove_identity_card,kernel_cube_count]

theorem all_three_elements (H : Subgroup FourPerm) :
    Nat.card (AllThreeElements H K) =
      Nat.gcd 3 (Fintype.card K-1)^4 - 1 + Nat.card (ProjectedThreeElements H K) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  rw [← Nat.card_congr (partitionThreeElements H K),Nat.card_sum,kernel_three_elements]

theorem klein_three_counts :
    let g := Nat.gcd 3 (Fintype.card K-1)
    Nat.card (AllThreeElements kleinSubgroup K) = g^4 - 1 ∧
    Nat.card (AllThrees kleinSubgroup K) = (g^4 + 3*g^2)/4 - 1 := by
  let _ : IsEmpty (ProjectedThreeElements kleinSubgroup K) := klein_no_three_elements
  dsimp only
  rw [all_three_elements,all_threes_total,kernel_three_total,klein_color_total,
    klein_three_classes]
  simp

theorem matching_three_counts :
    let g := Nat.gcd 3 (Fintype.card K-1)
    Nat.card (AllThreeElements matchingSubgroup K) = g^4 - 1 ∧
    Nat.card (AllThrees matchingSubgroup K) = (g^4 + 2*g^3 + 3*g^2 + 2*g)/8 - 1 := by
  let _ : IsEmpty (ProjectedThreeElements matchingSubgroup K) := matching_no_three_elements
  dsimp only
  rw [all_three_elements,all_threes_total,kernel_three_total,matching_color_total,
    matching_three_classes]
  simp

theorem full_three_counts :
    let g := Nat.gcd 3 (Fintype.card K-1)
    Nat.card (AllThreeElements ⊤ K) = g^4 - 1 + g*(8*(Fintype.card K-1)^2) ∧
    Nat.card (AllThrees ⊤ K) = Nat.choose (g+3) 4 - 1 + g := by
  dsimp only
  rw [all_three_elements,all_threes_total,kernel_three_total,full_color_total,
    full_three_classes,full_three_elements]
  exact ⟨rfl,rfl⟩

#print axioms kernel_three_elements
#print axioms all_three_elements
#print axioms klein_three_counts
#print axioms matching_three_counts
#print axioms full_three_counts

end Effective
end ChebyshevLocal
