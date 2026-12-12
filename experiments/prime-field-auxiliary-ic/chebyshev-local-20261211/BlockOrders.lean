import InvariantPartitions

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {D E : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}

def smallPair (D : Subgroup Kˣ) : ↥(smallBlock D) ≃ D × D where
  toFun a := (⟨a.val.val 0,a.property 0⟩,⟨a.val.val 1,a.property 1⟩)
  invFun p := by
    let x := p.1.val
    let y := p.2.val
    refine ⟨⟨![x,y,(x*y)⁻¹],(product_triple_iff _).mpr (mul_inv_cancel _)⟩,?_⟩
    intro i
    fin_cases i
    · exact p.1.property
    · exact p.2.property
    · exact D.inv_mem (D.mul_mem p.1.property p.2.property)
  left_inv := fun _ => Subtype.ext (triple_coord_ext rfl rfl)
  right_inv := fun _ => rfl

theorem small_order (D : Subgroup Kˣ) :
    Nat.card ↥(smallBlock D) = (Nat.card D)^2 := by
  rw [Nat.card_congr (smallPair D),Nat.card_prod,sq]

def commonCoset (D : Subgroup Kˣ) : ↥(largeBlock D) →* (Kˣ ⧸ D) :=
  (blockResidue D).comp (largeBlock D).subtype

def cosetKernelEquiv (D : Subgroup Kˣ) : ↥(commonCoset D).ker ≃ ↥(smallBlock D) where
  toFun a := ⟨a.val.val,(small_iff_residue a.val.property).mpr a.property⟩
  invFun a := ⟨⟨a.val,small_le_large D a.property⟩,
    (small_iff_residue (small_le_large D a.property)).mp a.property⟩
  left_inv := fun _ => rfl
  right_inv := fun _ => rfl

theorem common_coset_range (D : Subgroup Kˣ) :
    (commonCoset D).range = (powMonoidHom (α := Kˣ ⧸ D) 3).ker := by
  apply SetLike.ext
  intro c
  constructor
  · rintro ⟨a,rfl⟩
    exact residue_cube a.property
  · intro hc
    obtain ⟨a,ha,he⟩ := realize_residue c hc
    exact ⟨⟨a,ha⟩,he⟩

variable [Fintype K]

theorem large_order (D : Subgroup Kˣ) :
    Nat.card ↥(largeBlock D) = Nat.gcd D.index 3 * (Nat.card D)^2 := by
  let _ : IsCyclic (Kˣ ⧸ D) := isCyclic_of_surjective _ (QuotientGroup.mk'_surjective D)
  have he := (commonCoset D).ker.card_mul_index
  rw [Nat.card_congr (cosetKernelEquiv D),small_order,Subgroup.index_ker,common_coset_range,
    IsCyclic.card_powMonoidHom_ker,← Subgroup.index_eq_card,mul_comm] at he
  exact he.symm

theorem large_order_three (hd : 3 ∣ D.index) :
    Nat.card ↥(largeBlock D) = 3 * (Nat.card D)^2 := by
  rw [large_order,Nat.gcd_eq_right hd]

theorem large_eq_small (hd : ¬ 3 ∣ D.index) : largeBlock D = smallBlock D := by
  have hc := (Nat.prime_three.coprime_iff_not_dvd.mpr hd).symm
  apply Eq.symm
  apply Subgroup.eq_of_le_of_card_ge (small_le_large D)
  rw [large_order,hc.gcd_eq_one,one_mul,small_order]

theorem stable_cases (hu : StableBlock U) :
    ∃ D : Subgroup Kˣ, U = smallBlock D ∨ (U = largeBlock D ∧ 3 ∣ D.index) := by
  refine ⟨blockUnits U,?_⟩
  rcases stable_classification hu with he|he
  · exact Or.inl he
  by_cases hd : 3 ∣ (blockUnits U).index
  · exact Or.inr ⟨he,hd⟩
  exact Or.inl (he.trans (large_eq_small hd))

#print axioms small_order
#print axioms common_coset_range
#print axioms large_order
#print axioms large_order_three
#print axioms large_eq_small
#print axioms stable_cases

end Effective
end ChebyshevLocal
