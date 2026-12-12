import DiagonalClassCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev AllTwos (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {C : ConjClasses (Effective H K) // ∃ x : Effective H K, orderOf x = 2 ∧ ConjClasses.mk x = C}

def fromKernelTwo (C : KernelTwos H K) : AllTwos H K :=
  ⟨C.val.val,by
    obtain ⟨x,hs,_,he⟩ := C.val.property
    refine ⟨x,(order_two_iff x).mpr ⟨hs,?_⟩,he⟩
    intro hx
    exact C.property (Subtype.ext (he.symm.trans (congrArg ConjClasses.mk hx)))⟩

def fromProjectedTwo (C : ProjectedTwos H K) : AllTwos H K :=
  ⟨C.val,by
    obtain ⟨x,hs,hp,he⟩ := C.property
    refine ⟨x,(order_two_iff x).mpr ⟨hs,?_⟩,he⟩
    rintro rfl
    exact hp (map_one _)⟩

theorem disjoint_twos (A : KernelTwos H K) (B : ProjectedTwos H K) :
    fromKernelTwo A ≠ fromProjectedTwo B := by
  intro he
  have hc : A.val.val = B.val := congrArg Subtype.val he
  obtain ⟨x,_,hp,hx⟩ := A.val.property
  obtain ⟨y,_,hn,hy⟩ := B.property
  have hxy := ConjClasses.mk_eq_mk_iff_isConj.mp (hx.trans (hc.trans hy.symm))
  have ht := conjugate_projection hxy
  rw [hp,isConj_one_right] at ht
  exact hn ht

theorem twos_bijective (H : Subgroup FourPerm) (K : Type*) [Field K] :
    Function.Bijective (Sum.elim (fromKernelTwo (H := H) (K := K)) fromProjectedTwo) := by
  constructor
  · rintro (a|a) (b|b) he
    · exact congrArg Sum.inl (Subtype.ext (Subtype.ext (congrArg (fun z : AllTwos H K => z.val) he)))
    · exact (disjoint_twos a b he).elim
    · exact (disjoint_twos b a he.symm).elim
    · exact congrArg Sum.inr (Subtype.ext (congrArg (fun z : AllTwos H K => z.val) he))
  · rintro ⟨_,x,hx,rfl⟩
    obtain ⟨hs,hn⟩ := (order_two_iff x).mp hx
    by_cases hp : projection H K x = 1
    · let C : KernelSquares H K := ⟨ConjClasses.mk x,x,hs,hp,rfl⟩
      have he : C ≠ kernelIdentity H K := by
        intro he
        have hc : ConjClasses.mk x = ConjClasses.mk 1 := congrArg Subtype.val he
        exact hn (isConj_one_left.mp (ConjClasses.mk_eq_mk_iff_isConj.mp hc))
      exact ⟨Sum.inl ⟨C,he⟩,rfl⟩
    · exact ⟨Sum.inr ⟨ConjClasses.mk x,x,hs,hp,rfl⟩,rfl⟩

def twosEquiv (H : Subgroup FourPerm) (K : Type*) [Field K] :
    (KernelTwos H K ⊕ ProjectedTwos H K) ≃ AllTwos H K :=
  Equiv.ofBijective _ (twos_bijective H K)

theorem all_twos_total [Fintype K] (H : Subgroup FourPerm) :
    Nat.card (AllTwos H K) = Nat.card (KernelTwos H K) + Nat.card (ProjectedTwos H K) := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  let _ : Finite (ConjClasses (Effective H K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  rw [← Nat.card_congr (twosEquiv H K),Nat.card_sum]

#print axioms twosEquiv

#print axioms disjoint_twos
#print axioms twos_bijective
#print axioms all_twos_total

end Effective
end ChebyshevLocal
