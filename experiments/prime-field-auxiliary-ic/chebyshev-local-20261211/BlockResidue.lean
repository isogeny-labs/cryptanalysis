import BlockBounds

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {D : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable {a b : ↥(productTriples K)}

def blockResidue (D : Subgroup Kˣ) : ↥(productTriples K) →* (Kˣ ⧸ D) where
  toFun a := QuotientGroup.mk' D (a.val 0)
  map_one' := map_one (QuotientGroup.mk' D)
  map_mul' a b := map_mul (QuotientGroup.mk' D) (a.val 0) (b.val 0)

theorem small_iff_residue (ha : a ∈ largeBlock D) :
    a ∈ smallBlock D ↔ blockResidue D a = 1 := by
  refine ⟨fun h => (QuotientGroup.eq_one_iff _).mpr (h 0),fun h i => ?_⟩
  exact (QuotientGroup.eq_one_iff _).mp ((ha i 0).trans h)

theorem residue_cube (ha : a ∈ largeBlock D) : blockResidue D a ^ 3 = 1 := by
  have ht := congrArg (QuotientGroup.mk' D) ((product_triple_iff _).mp a.property)
  rw [map_mul,map_mul,map_one,ha 1 0,ha 2 0] at ht
  rw [pow_succ,sq]
  exact ht

theorem realize_residue (c : Kˣ ⧸ D) (hc : c ^ 3 = 1) :
    ∃ a ∈ largeBlock D, blockResidue D a = c := by
  obtain ⟨d,rfl⟩ := QuotientGroup.mk'_surjective D c
  let a : ↥(productTriples K) := ⟨![d,d,(d*d)⁻¹],(product_triple_iff _).mpr (mul_inv_cancel _)⟩
  have ht (i : Fin 3) : QuotientGroup.mk' D (a.val i) = QuotientGroup.mk' D d := by
    fin_cases i
    · rfl
    · rfl
    · change QuotientGroup.mk' D (d*d)⁻¹ = _
      rw [map_inv,map_mul]
      rw [pow_succ,sq] at hc
      exact inv_eq_of_mul_eq_one_right hc
  exact ⟨a,fun i j => (ht i).trans (ht j).symm,rfl⟩

theorem blocks_equal_iff (D : Subgroup Kˣ) :
    smallBlock D = largeBlock D ↔ ∀ c : Kˣ ⧸ D, c ^ 3 = 1 → c = 1 := by
  constructor
  · intro he c hc
    obtain ⟨v,hv,rfl⟩ := realize_residue c hc
    exact (small_iff_residue hv).mp (he.symm ▸ hv)
  · intro ht
    exact le_antisymm (small_le_large D) fun _ ha =>
      (small_iff_residue ha).mpr (ht _ (residue_cube ha))

theorem cube_zpower [Fintype K] {c d : Kˣ ⧸ D} (h : c ^ 3 = 1) (hn : c ≠ 1)
    (hd : d ^ 3 = 1) : ∃ n : ℤ, c ^ n = d := by
  by_cases h1 : d = 1
  · exact ⟨0,by rw [zpow_zero,h1]⟩
  let _ : IsCyclic (Kˣ ⧸ D) := isCyclic_of_surjective _ (QuotientGroup.mk'_surjective D)
  have he : Subgroup.zpowers c = Subgroup.zpowers d := by
    apply IsCyclic.subgroup_eq_iff_card_eq.mpr
    rw [Nat.card_zpowers,Nat.card_zpowers,orderOf_eq_prime h hn,orderOf_eq_prime hd h1]
  exact Subgroup.mem_zpowers_iff.mp (he.symm ▸ Subgroup.mem_zpowers d : d ∈ Subgroup.zpowers c)

theorem block_dichotomy [Fintype K] (hl : smallBlock D ≤ U) (hr : U ≤ largeBlock D) :
    U = smallBlock D ∨ U = largeBlock D := by
  by_cases h : U ≤ smallBlock D
  · exact Or.inl (le_antisymm h hl)
  have hex : ∃ a ∈ U, a ∉ smallBlock D := by
    by_contra! hs
    exact h (fun a ha => hs a ha)
  obtain ⟨a,ha,hn⟩ := hex
  refine Or.inr (le_antisymm hr ?_)
  intro b hb
  have hne := mt (small_iff_residue (hr ha)).mpr hn
  obtain ⟨n,he⟩ := cube_zpower (residue_cube (hr ha)) hne (residue_cube hb)
  have hm : b / a ^ n ∈ smallBlock D := by
    apply (small_iff_residue ((largeBlock D).div_mem hb ((largeBlock D).zpow_mem (hr ha) n))).mpr
    rw [map_div,map_zpow,he,div_eq_mul_inv,mul_inv_cancel]
  have ht := U.mul_mem (hl hm) (U.zpow_mem ha n)
  rwa [div_mul_cancel] at ht

theorem stable_classification [Fintype K] (hu : StableBlock U) :
    U = smallBlock (blockUnits U) ∨ U = largeBlock (blockUnits U) :=
  block_dichotomy (small_le_stable hu) (stable_le_large hu)

#print axioms small_iff_residue
#print axioms residue_cube
#print axioms realize_residue
#print axioms blocks_equal_iff
#print axioms cube_zpower
#print axioms block_dichotomy
#print axioms stable_classification

end Effective
end ChebyshevLocal
