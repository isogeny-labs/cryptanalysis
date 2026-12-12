import InversionAverage

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev RealProjected (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : ProjectedThrees H K // realClass C.val}

abbrev RealKernel (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : KernelThrees H K // realClass C.val.val}

def realUnit (H : Subgroup FourPerm) (K : Type*) [Field K] : RealCubes H K :=
  ⟨cubeIdentity H K,(real_mk _).mpr (by rw [inv_one])⟩

def realKernelEquiv (H : Subgroup FourPerm) (K : Type*) [Field K] :
    RealKernel H K ≃ {C : RealCubes H K // C ≠ realUnit H K} where
  toFun c := ⟨⟨c.val.val,c.property⟩,fun e => c.val.property (congrArg Subtype.val e)⟩
  invFun c := ⟨⟨c.val.val,fun e => c.property (Subtype.ext e)⟩,c.val.property⟩
  left_inv _ := rfl
  right_inv _ := rfl

theorem real_three_sum [Fintype K] (H : Subgroup FourPerm) :
    Nat.card (RealThrees H K) = Nat.card (RealCubes H K) - 1 + Nat.card (RealProjected H K) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ : Finite (ConjClasses (Effective H K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  let _ := Fintype.ofFinite (AllThrees H K)
  let _ := Fintype.ofFinite (KernelThrees H K)
  let _ := Fintype.ofFinite (ProjectedThrees H K)
  have he : Nat.card (RealKernel H K) = Nat.card (RealCubes H K) - 1 := by
    rw [Nat.card_congr (realKernelEquiv H K),remove_identity_card]
  rw [← he,predicate_card,predicate_card,predicate_card,
    ← Equiv.sum_comp (Equiv.ofBijective _ (threes_bijective H K)),Fintype.sum_sum_type]
  rfl

theorem no_real_klein : Nat.card (RealProjected kleinSubgroup K) = 0 := by
  have : IsEmpty (ProjectedThrees kleinSubgroup K) :=
    ⟨fun ⟨_,x,hx,hp,_⟩ => klein_no_three_elements.false ⟨x,hx,hp⟩⟩
  simp

theorem no_real_matching : Nat.card (RealProjected matchingSubgroup K) = 0 := by
  have : IsEmpty (ProjectedThrees matchingSubgroup K) :=
    ⟨fun ⟨_,x,hx,hp,_⟩ => matching_no_three_elements.false ⟨x,hx,hp⟩⟩
  simp

theorem full_real_projected : Nat.card (RealProjected ⊤ K) = 1 := by
  have hu := (Nat.card_eq_one_iff_unique.mp full_three_vertex_count).1
  have hi : IsConj standardThree.val standardThree.val⁻¹ :=
    ConjClasses.mk_eq_mk_iff_isConj.mp (congrArg Subtype.val
      (hu.elim (vertexThree standardThree) (vertexThree (invVertex standardThree))))
  let base : RealProjected ⊤ K :=
    ⟨(cubeClass standardThree (unitColor K)).val,(real_model _ _).mpr ⟨hi,rfl⟩⟩
  have he (C : RealProjected ⊤ K) : C = base := by
    let y : {D : ProjectedThrees ⊤ K // threeProjection D = vertexThree standardThree} :=
      ⟨C.val,hu.elim _ _⟩
    obtain ⟨r,hr⟩ := (cube_class_bijective standardThree).2 y
    have hc : (cubeClass standardThree r).val = C.val := congrArg Subtype.val hr
    have hp := C.property
    rw [← hc] at hp
    have ht := ((real_model standardThree r).mp hp).2
    rw [ht] at hc
    exact Subtype.ext hc.symm
  exact Nat.card_eq_one_iff_unique.mpr
    ⟨⟨fun a b => (he a).trans (he b).symm⟩,⟨base⟩⟩

#print axioms real_three_sum
#print axioms no_real_klein
#print axioms no_real_matching
#print axioms full_real_projected

end Effective
end ChebyshevLocal
