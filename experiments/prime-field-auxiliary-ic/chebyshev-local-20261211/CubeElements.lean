import CubeTotals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev ProjectedThreeElements (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {x : Effective H K // orderOf x = 3 ∧ projection H K x ≠ 1}

def asThreeVertex (x : ProjectedThreeElements H K) : ThreeVertex H :=
  ⟨projection H K x.val,by rw [← map_pow,projected_cube x.property.1,map_one],x.property.2⟩

def asThreeClass (x : ProjectedThreeElements H K) : ProjectedThrees H K :=
  ⟨ConjClasses.mk x.val,x.val,x.property.1,x.property.2,rfl⟩

theorem three_element_fiber (C : ProjectedThrees H K) :
    Nat.card {x // asThreeClass x = C} = Nat.card C.val.carrier := by
  apply Nat.card_congr
  let p := fun x : Effective H K => orderOf x = 3 ∧ projection H K x ≠ 1
  let q := fun x : Effective H K => ConjClasses.mk x = C.val
  refine Equiv.trans ?_ ((Equiv.subtypeSubtypeEquivSubtypeInter p q).trans ?_)
  · apply Equiv.subtypeEquivRight
    intro x
    exact Subtype.ext_iff
  · apply Equiv.subtypeEquivRight
    intro x
    rw [ConjClasses.mem_carrier_iff_mk_eq]
    refine and_iff_right_of_imp ?_
    intro hx
    obtain ⟨y,hy,hp,he⟩ := C.property
    have hc := ConjClasses.mk_eq_mk_iff_isConj.mp (hx.trans he.symm)
    have hn : projection H K x ≠ 1 := by
      intro hu
      have hd := conjugate_projection hc
      rw [hu,isConj_one_right] at hd
      exact hp hd
    have hs := hc.pow 3
    rw [projected_cube hy,isConj_one_left] at hs
    exact ⟨orderOf_eq_prime hs (fun ha => hn (ha ▸ map_one _)),hn⟩

theorem klein_no_three_elements : IsEmpty (ProjectedThreeElements kleinSubgroup K) :=
  ⟨fun x => no_klein_three (asThreeVertex x)⟩

theorem matching_no_three_elements : IsEmpty (ProjectedThreeElements matchingSubgroup K) :=
  ⟨fun x => no_matching_three (asThreeVertex x)⟩

theorem full_three_elements [Fintype K] :
    Nat.card (ProjectedThreeElements ⊤ K) =
      Nat.gcd 3 (Fintype.card K-1) * (8*(Fintype.card K-1)^2) := by
  let _ : Finite (Effective ⊤ K) := Finite.of_equiv _ (splitCoords ⊤ K).symm
  let _ : Finite (ConjClasses (Effective ⊤ K)) := Finite.of_surjective _ ConjClasses.mk_surjective
  rw [← full_three_classes (K := K)]
  exact card_fibers asThreeClass _ (fun C => (three_element_fiber C).trans (full_three_size C))

#print axioms three_element_fiber
#print axioms klein_no_three_elements
#print axioms matching_no_three_elements
#print axioms full_three_elements

end Effective
end ChebyshevLocal
