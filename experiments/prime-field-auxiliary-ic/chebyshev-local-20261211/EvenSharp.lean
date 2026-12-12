import EvenSizeLaw

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

theorem sparse_extreme_split (q : Six K)
    (hn : vectorShape q = 2 ∨ vectorShape q = 6 ∨ vectorShape q = 7) :
    splitsOrbit (jointClass q) ↔ vectorShape q = 6 := by
  obtain ⟨s,hs⟩ := canonical_vector q
  have hk : completePairs (positions (permSix s q)) ≤ 1 := by
    rw [(bits_iff _ _).mp hs]
    rcases hn with h|h|h <;> rw [h] <;> decide +kernel
  rw [perm_class s q,split_sparse _ hk,path_shape,vector_shape_perm]

theorem diamond_split_ratio (r : Six K) (hr : vectorBits r = graphBits 9) :
    splitsOrbit (jointClass r) ↔ (opp r 0 / opp r 1)^2 ≠ 1 := by
  have hp : livePairs (positions r) = {0,1} := by
    rw [(bits_iff _ _).mp hr]
    decide +kernel
  have hb := (product_live r 1).mp (by rw [hp]; simp)
  rw [split_two_products r (by decide : (0 : Fin 3) ≠ 1) hp, div_pow, ne_eq, ne_eq,
    div_eq_one_iff_eq (pow_ne_zero 2 hb)]

variable [Fintype K]

theorem even_sharp (q : Six K) :
    let m := 12*(Fintype.card K-1)^4
    evenVectorSize q ≤ m ∧
    (evenVectorSize q = m ↔ jointSize q = m ∧ ¬ splitsOrbit (jointClass q)) := by
  dsimp only
  obtain ⟨s,hs⟩ := canonical_vector q
  have hu := (sharp_orbits q s hs).1
  have hp : 0 < evenVectorSize q := by
    have : Nonempty (EvenVectors (evenOf q)) := ⟨q,rfl⟩
    exact Nat.card_pos
  by_cases h : splitsOrbit (jointClass q)
  · rw [split_vector_size q h] at hu
    exact ⟨by omega,fun he => by omega,fun he => (he.2 h).elim⟩
  · rw [unsplit_vector_size q h] at hu ⊢
    exact ⟨hu,fun he => ⟨he,h⟩,And.left⟩

theorem even_extreme_cases [inst : DecidableEq K] (q : Six K) :
    evenVectorSize q = 12*(Fintype.card K-1)^4 ↔
      vectorShape q = 7 ∨ (Fintype.card K = 2 ∧ vectorShape q = 2) := by
  have hi : inst = Classical.typeDecidableEq K := Subsingleton.elim _ _
  subst inst
  obtain ⟨s,hs⟩ := canonical_vector q
  rw [(even_sharp q).2,← (fixing_sharp q).2,extremal_cases q s hs]
  constructor
  · rintro ⟨h,hn⟩
    rcases h with h|⟨hd,hx⟩|⟨ht,h|h⟩
    · exact Or.inl h
    · rw [hd] at hs
      rw [perm_class s q,diamond_split_ratio _ hs] at hn
      exact (hn hx).elim
    · exact Or.inr ⟨ht,h⟩
    · exact (hn ((sparse_extreme_split q (by simp [h])).mpr h)).elim
  · intro h
    have he := sparse_extreme_split q (by tauto)
    rw [he]
    rcases h with h|⟨ht,h⟩
    · exact ⟨Or.inl h,fun hh => (by decide : (7 : Fin 11) ≠ 6) (h.symm.trans hh)⟩
    · exact ⟨Or.inr (Or.inr ⟨ht,Or.inl h⟩),fun hh =>
        (by decide : (2 : Fin 11) ≠ 6) (h.symm.trans hh)⟩

#print axioms sparse_extreme_split
#print axioms diamond_split_ratio
#print axioms even_sharp
#print axioms even_extreme_cases

end ChebyshevLocal
