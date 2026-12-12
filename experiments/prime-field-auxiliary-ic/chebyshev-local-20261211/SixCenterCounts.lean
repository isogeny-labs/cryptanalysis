import SixCenterStructure

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable [Fintype K] {h : ThreeVertex H}

theorem six_central_size (u : CubeFiber K h) (S : ThroughSix u.val) :
    Nat.card ↥(subCentral S.val) = (Fintype.card K-1)^2 := by
  rw [← Nat.card_congr (sixCentralUnits u S).toEquiv,Nat.card_prod,Nat.card_units,
    Nat.card_eq_fintype_card (α := K),pow_two]

theorem six_center_size (u : CubeFiber K h) (S : ThroughSix u.val) :
    Nat.card ↥(Subgroup.center ↥(subNormal S.val)) = (Fintype.card K-1)^2 := by
  let e := (Subgroup.center ↥(subNormal S.val)).equivMapOfInjective (subNormal S.val).subtype
    (Subgroup.subtype_injective _)
  rw [Nat.card_congr e.toEquiv,normal_center_map u S,six_central_size u S]

theorem six_binary_split (u : CubeFiber K h) (S : ThroughSix u.val)
    (hq : Fintype.card K = 2) : subCentral S.val = ⊥ ∧ subNormal S.val = S.val := by
  let _ : Finite (Effective H K) := Finite.of_equiv _ (splitCoords H K).symm
  constructor
  · symm
    apply Subgroup.eq_of_le_of_card_ge bot_le
    rw [six_central_size u S,hq,Subgroup.card_bot]
    decide
  · symm
    apply Subgroup.eq_of_le_of_card_ge Subgroup.le_normalizer
    rw [through_normalizer u S,hq,S.property.2.1]
    decide

theorem six_char_three_split (u : CubeFiber K h) (S : ThroughSix u.val) [CharP K 3] :
    ∃ n : ℕ, 0 < n ∧ Fintype.card K = 3^n ∧
      Nat.card ↥(Subgroup.center ↥(subNormal S.val)) = (3^n-1)^2 ∧
      Nat.card ↥(subNormal S.val) = 6*(3^n-1)^2 := by
  obtain ⟨n,_,hq⟩ := FiniteField.card K 3
  exact ⟨n,n.2,hq,by rw [six_center_size u S,hq],by rw [through_normalizer u S,hq]⟩

#print axioms six_central_size
#print axioms six_center_size
#print axioms six_binary_split
#print axioms six_char_three_split

end Effective
end ChebyshevLocal
