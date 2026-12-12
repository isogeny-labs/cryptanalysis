import SplitAction

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} [Fintype K]
variable (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K)

def shiftRangeEquiv : ↥(productTriples K) ≃ ↥(joinShift hc hq).range :=
  Equiv.ofBijective _ ⟨fun _ _ he => join_shift_injective hc hq (congrArg Subtype.val he),
    (joinShift hc hq).rangeRestrict_surjective⟩

def fixRangeEquiv : JoinLinear K ≃ ↥(joinFix hc hq).range :=
  Equiv.ofBijective _ ⟨fun _ _ he => join_fix_injective hc hq (congrArg Subtype.val he),
    (joinFix hc hq).rangeRestrict_surjective⟩

theorem join_factorization (z : JoinSplit K) :
    joinShift hc hq z.left * joinFix hc hq z.right = joinSplitEquiv hc hq z := by
  have ht := congrArg (joinSplitEquiv hc hq) (SemidirectProduct.inl_left_mul_inr_right z)
  rw [map_mul] at ht
  exact ht

theorem join_complement : (joinShift hc hq).range.IsComplement' (joinFix hc hq).range := by
  let f : JoinSplit K ≃ ↥(joinShift hc hq).range × ↥(joinFix hc hq).range :=
    SemidirectProduct.equivProd.trans
      (Equiv.prodCongr (shiftRangeEquiv hc hq) (fixRangeEquiv hc hq))
  rw [Subgroup.isComplement'_def,Subgroup.isComplement_iff_bijective,← Equiv.bijective_comp f]
  change Function.Bijective (fun z : JoinSplit K => joinShift hc hq z.left * joinFix hc hq z.right)
  rw [funext (join_factorization hc hq)]
  exact (joinSplitEquiv hc hq).bijective

theorem join_shift_order : Nat.card ↥(joinShift hc hq).range = (Fintype.card K - 1)^2 := by
  rw [← Nat.card_congr (shiftRangeEquiv hc hq),product_triples_card K hc]

theorem join_fix_order :
    Nat.card ↥(joinFix hc hq).range = 6 * (Fintype.card K - 1).totient := by
  have hs : Nat.card (Equiv.Perm (Fin 3)) = 6 := by
    rw [Nat.card_eq_fintype_card,Fintype.card_perm,Fintype.card_fin]
    decide
  rw [← Nat.card_congr (fixRangeEquiv hc hq),JoinLinear,Nat.card_prod,hs,
    IsCyclic.card_mulAut,Nat.card_eq_fintype_card (α := Kˣ),Fintype.card_units]

#print axioms join_factorization
#print axioms join_complement
#print axioms join_shift_order
#print axioms join_fix_order

end Effective
end ChebyshevLocal
