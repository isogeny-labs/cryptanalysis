import DiagonalOrbitCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def IsSquareClass (C : Set (Effective H K)) := ∃ x, x^2 = 1 ∧ diagOrbit x = C

def IsTwoClass (C : Set (Effective H K)) := ∃ x, orderOf x = 2 ∧ diagOrbit x = C

theorem orbit_one_iff (x : Effective H K) :
    diagOrbit x = diagOrbit 1 ↔ x = 1 := by
  rw [diagOrbit_eq]
  constructor
  · rintro ⟨e,rfl⟩
    simp [diagConj]
  · rintro rfl
    exact ⟨1,conj_one_diag _⟩

theorem square_class_iff (C : Set (Effective H K)) :
    IsSquareClass C ↔ C = diagOrbit 1 ∨ IsTwoClass C := by
  constructor
  · rintro ⟨x,hx,rfl⟩
    by_cases he : x = 1
    · exact Or.inl ((orbit_one_iff x).mpr he)
    · exact Or.inr ⟨x,(order_two_iff x).mpr ⟨hx,he⟩,rfl⟩
  · rintro (rfl | ⟨x,hx,rfl⟩)
    · exact ⟨1,one_pow _,rfl⟩
    · exact ⟨x,((order_two_iff x).mp hx).1,rfl⟩

def forgetProjection (K : Type*) [Field K] (H : Subgroup FourPerm)
    (z : Σ h : H, ↥(fiberClasses K h)) :
    {C : Set (Effective H K) // IsSquareClass C} :=
  ⟨z.2.val,by
    obtain ⟨x,hx⟩ := z.2.property
    exact ⟨x.val,x.property.2,hx⟩⟩

theorem forget_bijective (K : Type*) [Field K] (H : Subgroup FourPerm) :
    Function.Bijective (forgetProjection K H) := by
  constructor
  · rintro ⟨h,C,hC⟩ ⟨k,D,hD⟩ he
    have hCD : C = D := congrArg Subtype.val he
    obtain ⟨x,hx⟩ := hC
    obtain ⟨y,hy⟩ := hD
    have hor : diagOrbit y.val = diagOrbit x.val := hy.trans (hCD.symm.trans hx.symm)
    have hk : k = h := y.property.1.symm.trans
      (orbit_preserves_fiber x (diagOrbit_eq.mp hor)).1
    subst k
    subst D
    rfl
  · rintro ⟨C,x,hx,rfl⟩
    exact ⟨⟨projection H K x,toFiberClass (K := K) (h := projection H K x) ⟨x,rfl,hx⟩⟩,rfl⟩

variable [Fintype K]

local instance finiteClassMaps : Fintype (Effective H K) :=
  Fintype.ofEquiv _ (splitCoords H K).symm

theorem square_class_total (H : Subgroup FourPerm) :
    Nat.card {C : Set (Effective H K) // IsSquareClass C} =
      ∑ j, vertexMultiplicity H j * classTable (Fintype.card K-1) j := by
  rw [Nat.card_congr (Equiv.ofBijective _ (forget_bijective K H)).symm,Nat.card_sigma]
  simp only [diagonal_class_count]
  rw [← Fintype.sum_fiberwise (fun h : H => vertexRow h.val)]
  apply sum_congr rfl
  intro i _
  have hr (h : {h : H // vertexRow h.val = i}) : vertexRow h.val.val = i := h.property
  simp only [hr,sum_const,card_univ,smul_eq_mul,vertexMultiplicity,Nat.card_eq_fintype_card]

theorem order_two_class_total (H : Subgroup FourPerm) :
    Nat.card {C : Set (Effective H K) // IsTwoClass C} =
      (∑ j, vertexMultiplicity H j * classTable (Fintype.card K-1) j) - 1 := by
  rw [← square_class_total (K := K)]
  have hd : Nat.card {C : Set (Effective H K) // IsSquareClass C} =
      Nat.card {C : Set (Effective H K) // C = diagOrbit 1} +
      Nat.card {C : Set (Effective H K) // IsTwoClass C} := by
    have hdis (C : Set (Effective H K)) (h : C = diagOrbit 1) (ht : IsTwoClass C) : False := by
      obtain ⟨x,hx,hC⟩ := ht
      exact ((order_two_iff x).mp hx).2 ((orbit_one_iff x).mp (hC.trans h))
    rw [← disjoint_count _ _ hdis]
    exact Nat.card_congr (Equiv.subtypeEquivRight square_class_iff)
  rw [hd]
  simp [Nat.card_eq_fintype_card]

#print axioms orbit_one_iff
#print axioms square_class_iff
#print axioms forget_bijective
#print axioms square_class_total
#print axioms order_two_class_total

end Effective
end ChebyshevLocal
