import ColorCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev AllThrees (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : ConjClasses (Effective H K) // ∃ x : Effective H K, orderOf x = 3 ∧ ConjClasses.mk x = C}

abbrev AllThreeElements (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {x : Effective H K // orderOf x = 3}

def cubeIdentity (H : Subgroup FourPerm) (K : Type*) [Field K] : KernelCubes H K :=
  ⟨ConjClasses.mk 1,1,one_pow _,map_one _,rfl⟩

abbrev KernelThrees (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : KernelCubes H K // C ≠ cubeIdentity H K}

def fromKernelThree (C : KernelThrees H K) : AllThrees H K :=
  ⟨C.val.val,by
    obtain ⟨x,hs,_,he⟩ := C.val.property
    refine ⟨x,orderOf_eq_prime hs ?_,he⟩
    intro hx
    exact C.property (Subtype.ext (he.symm.trans (congrArg ConjClasses.mk hx)))⟩

def fromProjectedThree (C : ProjectedThrees H K) : AllThrees H K :=
  ⟨C.val,by
    obtain ⟨x,hs,_,he⟩ := C.property
    exact ⟨x,hs,he⟩⟩

theorem threes_disjoint (A : KernelThrees H K) (B : ProjectedThrees H K) :
    fromKernelThree A ≠ fromProjectedThree B := by
  intro he
  have hc : A.val.val = B.val := congrArg Subtype.val he
  obtain ⟨x,_,hp,hx⟩ := A.val.property
  obtain ⟨y,_,hn,hy⟩ := B.property
  have ht := conjugate_projection (ConjClasses.mk_eq_mk_iff_isConj.mp
    (hx.trans (hc.trans hy.symm)))
  rw [hp,isConj_one_right] at ht
  exact hn ht

theorem threes_bijective (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Function.Bijective (Sum.elim (fromKernelThree (H := H) (K := K)) fromProjectedThree) := by
  constructor
  · rintro (a|a) (b|b) he
    · exact congrArg Sum.inl (Subtype.ext (Subtype.ext (congrArg (fun z : AllThrees H K => z.val) he)))
    · exact (threes_disjoint a b he).elim
    · exact (threes_disjoint b a he.symm).elim
    · exact congrArg Sum.inr (Subtype.ext (congrArg (fun z : AllThrees H K => z.val) he))
  · rintro ⟨_,x,hx,rfl⟩
    by_cases hp : projection H K x = 1
    · let C : KernelCubes H K := ⟨ConjClasses.mk x,x,projected_cube hx,hp,rfl⟩
      have he : C ≠ cubeIdentity H K := by
        intro he
        have hc : ConjClasses.mk x = ConjClasses.mk 1 := congrArg Subtype.val he
        have ho := isConj_one_left.mp (ConjClasses.mk_eq_mk_iff_isConj.mp hc)
        simp [ho] at hx
      exact ⟨Sum.inl ⟨C,he⟩,rfl⟩
    · exact ⟨Sum.inr ⟨ConjClasses.mk x,x,hx,hp,rfl⟩,rfl⟩

theorem remove_identity_card {A : Type*} [Finite A] (a : A) :
    Nat.card {x // x ≠ a} = Nat.card A - 1 := by
  let _ := Fintype.ofFinite A
  rw [Nat.card_eq_fintype_card,Nat.card_eq_fintype_card]
  exact Fintype.card_subtype_compl (fun x => x = a) |>.trans (by simp)

variable [Fintype K]

theorem kernel_three_total (H : Subgroup FourPerm) :
    Nat.card (KernelThrees H K) = Nat.card (KernelCubes H K) - 1 := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ : Finite (ConjClasses (Effective H K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  exact remove_identity_card (cubeIdentity H K)

theorem all_threes_total (H : Subgroup FourPerm) :
    Nat.card (AllThrees H K) = Nat.card (KernelThrees H K) + Nat.card (ProjectedThrees H K) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ : Finite (ConjClasses (Effective H K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  rw [← Nat.card_congr (Equiv.ofBijective _ (threes_bijective H K)),Nat.card_sum]

#print axioms threes_disjoint
#print axioms threes_bijective
#print axioms remove_identity_card
#print axioms kernel_three_total
#print axioms all_threes_total

end Effective
end ChebyshevLocal
