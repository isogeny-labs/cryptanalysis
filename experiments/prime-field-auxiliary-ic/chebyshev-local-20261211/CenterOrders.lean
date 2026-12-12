import BinaryCenter

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev FixedScales (H : Subgroup FourPerm) (K : Type*) [Field K] :=
  {d : DiagCoords K // fixedDiag H d}

abbrev Signs (K : Type*) [Field K] := {x : Kˣ // x^2 = 1}

def fixedCenter (u : Kˣ) (hu : u ≠ 1) (H : Subgroup FourPerm) :
    FixedScales H K ≃ ↥(Subgroup.center (Effective H K)) where
  toFun d := ⟨diagonalMap H K d.val,(center_nonbinary u hu _).mpr
    ⟨projection_diagonal d.val,d.property⟩⟩
  invFun x := ⟨diagonalPart x.val,((center_nonbinary u hu _).mp x.property).2⟩
  left_inv _ := rfl
  right_inv x := by
    apply Subtype.ext
    have he := factorization x.val
    rw [((center_nonbinary u hu _).mp x.property).1,map_one,mul_one] at he
    exact he

def kleinParameters (K : Type*) [Field K] :
    Kˣ × Signs K × Signs K ≃ FixedScales kleinSubgroup K where
  toFun z := ⟨(z.1,z.2.1.val,z.2.2.val,z.2.1.val*z.2.2.val),
    (klein_scales _ _ _ _).mpr ⟨z.2.1.property,z.2.2.property,rfl⟩⟩
  invFun z := (z.val.1,
    ⟨z.val.2.1,((klein_scales _ _ _ _).mp z.property).1⟩,
    ⟨z.val.2.2.1,((klein_scales _ _ _ _).mp z.property).2.1⟩)
  left_inv _ := rfl
  right_inv z := by
    obtain ⟨⟨u,a,b,c⟩,hz⟩ := z
    obtain ⟨_,_,rfl⟩ := (klein_scales u a b c).mp hz
    rfl

def matchingParameters (K : Type*) [Field K] :
    Kˣ × Signs K ≃ FixedScales matchingSubgroup K where
  toFun z := ⟨(z.1,1,z.2.val,z.2.val),(matching_scales _ _ _ _).mpr ⟨rfl,z.2.property,rfl⟩⟩
  invFun z := (z.val.1,⟨z.val.2.2.1,((matching_scales _ _ _ _).mp z.property).2.1⟩)
  left_inv _ := rfl
  right_inv z := by
    obtain ⟨⟨u,a,b,c⟩,hz⟩ := z
    obtain ⟨rfl,_,rfl⟩ := (matching_scales u a b c).mp hz
    rfl

def fullParameters (K : Type*) [Field K] : Kˣ ≃ FixedScales ⊤ K where
  toFun u := ⟨(u,1,1,1),(full_scales _ _ _ _).mpr ⟨rfl,rfl,rfl⟩⟩
  invFun z := z.val.1
  left_inv _ := rfl
  right_inv z := by
    obtain ⟨⟨u,a,b,c⟩,hz⟩ := z
    obtain ⟨rfl,rfl,rfl⟩ := (full_scales u a b c).mp hz
    rfl

variable [Fintype K]

theorem signs_card : Nat.card (Signs K) = Nat.gcd 2 (Fintype.card K-1) := by
  have h := IsCyclic.card_powMonoidHom_ker (G := Kˣ) 2
  rw [Nat.card_eq_fintype_card (α := Kˣ),Fintype.card_units,Nat.gcd_comm] at h
  exact h

theorem nonbinary_unit (h : Fintype.card K ≠ 2) : ∃ u : Kˣ, u ≠ 1 := by
  have hc : 1 < Fintype.card Kˣ := by
    have hp : 1 < Fintype.card K := Fintype.one_lt_card
    rw [Fintype.card_units]
    omega
  let _ := Fintype.one_lt_card_iff_nontrivial.mp hc
  exact exists_ne (1 : Kˣ)

theorem klein_center_order :
    Nat.card ↥(Subgroup.center (Effective kleinSubgroup K)) =
      if Fintype.card K = 2 then 4 else (Fintype.card K-1) * Nat.gcd 2 (Fintype.card K-1)^2 := by
  split
  · rename_i h
    exact (binary_center_count h _).trans klein_vertex_count
  · rename_i h
    obtain ⟨u,hu⟩ := nonbinary_unit h
    rw [← Nat.card_congr (fixedCenter u hu kleinSubgroup),← Nat.card_congr (kleinParameters K),
      Nat.card_prod,Nat.card_prod,signs_card,Nat.card_units,Nat.card_eq_fintype_card,pow_two]

theorem matching_center_order :
    Nat.card ↥(Subgroup.center (Effective matchingSubgroup K)) =
      if Fintype.card K = 2 then 2 else (Fintype.card K-1) * Nat.gcd 2 (Fintype.card K-1) := by
  split
  · rename_i h
    exact (binary_center_count h _).trans matching_vertex_count
  · rename_i h
    obtain ⟨u,hu⟩ := nonbinary_unit h
    rw [← Nat.card_congr (fixedCenter u hu matchingSubgroup),← Nat.card_congr (matchingParameters K),
      Nat.card_prod,signs_card,Nat.card_units,Nat.card_eq_fintype_card]

theorem full_center_order :
    Nat.card ↥(Subgroup.center (Effective ⊤ K)) = Fintype.card K-1 := by
  by_cases h : Fintype.card K = 2
  · rw [binary_center_count h,full_vertex_count,h]
  · obtain ⟨u,hu⟩ := nonbinary_unit h
    rw [← Nat.card_congr (fixedCenter u hu ⊤),← Nat.card_congr (fullParameters K),
      Nat.card_units,Nat.card_eq_fintype_card]

#print axioms fixedCenter
#print axioms kleinParameters
#print axioms matchingParameters
#print axioms fullParameters
#print axioms signs_card
#print axioms nonbinary_unit
#print axioms klein_center_order
#print axioms matching_center_order
#print axioms full_center_order

end Effective
end ChebyshevLocal
