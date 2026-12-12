import WeightActions

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y : OrientedLift K h}
variable {e : Equiv.Perm (OrientedLift K h)}

def productTriples (K : Type*) [Field K] : Subgroup (Fin 3 → Kˣ) where
  carrier := {a | ∏ i, a i = 1}
  one_mem' := by change ∏ _i : Fin 3, (1 : Kˣ) = 1; simp
  mul_mem' := by
    intro a b ha hb
    change ∏ i, a i * b i = 1
    rw [Finset.prod_mul_distrib,show ∏ i, a i = 1 from ha,show ∏ i, b i = 1 from hb,mul_one]
  inv_mem' := by
    intro a ha
    change ∏ i, (a i)⁻¹ = 1
    rw [Finset.prod_inv_distrib,show ∏ i, a i = 1 from ha,inv_one]

theorem product_triple_iff (a : Fin 3 → Kˣ) :
    a ∈ productTriples K ↔ a 0 * a 1 * a 2 = 1 := by
  change (∏ i, a i) = 1 ↔ _
  rw [Fin.prod_univ_three]

theorem weights_product (x : OrientedLift K h) : ∏ i, weightAt x i = 1 := by
  rw [Fin.prod_univ_three]
  exact weight_prod x (by decide) (by decide) (by decide)

def vertexWeights (x : OrientedLift K h) : ↥(productTriples K) :=
  ⟨weightAt x,weights_product x⟩

theorem vertex_weights_bijective (K : Type*) [Field K] (hc : IsConj h.val h.val⁻¹) :
    Function.Bijective (vertexWeights (K := K) (h := h)) := by
  constructor
  · intro x y he
    exact two_weights_determine (by decide : (0 : Fin 3) ≠ 1)
      (congrFun (congrArg Subtype.val he) 0) (congrFun (congrArg Subtype.val he) 1)
  · intro a
    obtain ⟨v,⟨h0,h1⟩,_⟩ := weight_cross ((liftChart K hc).symm (1,1))
      (by decide : (0 : Fin 3) ≠ 1) (a.val 0) (a.val 1)
    have hp := (product_triple_iff _).mp (vertexWeights v).property
    change weightAt v 0 * weightAt v 1 * weightAt v 2 = 1 at hp
    rw [h0,h1] at hp
    have h2 := mul_left_cancel (hp.trans ((product_triple_iff _).mp a.property).symm)
    refine ⟨v,Subtype.ext (funext fun i => ?_)⟩
    fin_cases i
    · exact h0
    · exact h1
    · exact h2

def weightChart (K : Type*) [Field K] (hc : IsConj h.val h.val⁻¹) :
    OrientedLift K h ≃ ↥(productTriples K) :=
  Equiv.ofBijective _ (vertex_weights_bijective K hc)

theorem weight_chart_inverse (hc : IsConj h.val h.val⁻¹) (a : ↥(productTriples K)) (i : Fin 3) :
    weightAt ((weightChart K hc).symm a) i = a.val i :=
  congrFun (congrArg Subtype.val ((weightChart K hc).apply_symm_apply a)) i

theorem product_triples_card (K : Type*) [Field K] [Fintype K] (hc : IsConj h.val h.val⁻¹) :
    Nat.card ↥(productTriples K) = (Fintype.card K - 1)^2 := by
  rw [← Nat.card_congr (weightChart K hc),lift_count K hc]

#print axioms product_triple_iff
#print axioms weights_product
#print axioms vertex_weights_bijective
#print axioms weight_chart_inverse
#print axioms product_triples_card

end Effective
end ChebyshevLocal
