import JoinParameters

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {x y : OrientedLift K h}
variable {e : Equiv.Perm (OrientedLift K h)}

def joinAutomorphisms (K : Type*) [Field K] (h : ThreeVertex H) :
    Subgroup (Equiv.Perm (OrientedLift K h)) where
  carrier := {e | PreservesEdges e}
  one_mem' := fun _ _ => Iff.rfl
  inv_mem' := fun he => inverse_preserves he
  mul_mem' := by
    intro e d he hd x y
    exact (he (d x) (d y)).trans (hd x y)

variable [Fintype K]

def parameterPerm (hc : IsConj h.val h.val⁻¹) (p : JoinParameters K) :
    Equiv.Perm (OrientedLift K h) := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  let _ := Fintype.ofFinite (OrientedLift K h)
  exact Equiv.ofBijective (parameterVertex hc p)
    ((Fintype.bijective_iff_injective_and_card _).mpr ⟨parameter_vertex_injective hc p,rfl⟩)

theorem parameter_maps_weights (hc : IsConj h.val h.val⁻¹) (p : JoinParameters K) :
    MapsWeights (parameterPerm hc p) (parameterLines p) :=
  parameter_vertex_weight hc p

def parameterAction (hc : IsConj h.val h.val⁻¹) (p : JoinParameters K) :
    ↥(joinAutomorphisms K h) :=
  ⟨parameterPerm hc p,weight_action_preserves (parameter_maps_weights hc p)⟩

theorem parameter_bijective (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K) :
    Function.Bijective (parameterAction (K := K) hc) := by
  constructor
  · intro p q hpq
    have hu := intrinsic_permutations hc hq
      (show PreservesEdges (parameterPerm hc q) from (parameterAction hc q).property)
    have he : parameterPerm hc p = parameterPerm hc q := congrArg Subtype.val hpq
    have hp := parameter_maps_weights hc p
    rw [he] at hp
    exact parameter_lines_injective (hu.unique hp (parameter_maps_weights hc q))
  · intro d
    obtain ⟨p,hp,_⟩ := unique_join_parameters hc hq (show PreservesEdges d.val from d.property)
    exact ⟨p,Subtype.ext (weight_action_faithful (parameter_maps_weights hc p) hp)⟩

def joinAutEquiv (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K) :
    JoinParameters K ≃ ↥(joinAutomorphisms K h) :=
  Equiv.ofBijective _ (parameter_bijective hc hq)

theorem join_automorphism_order (hc : IsConj h.val h.val⁻¹) (hq : 5 ≤ Fintype.card K) :
    Nat.card ↥(joinAutomorphisms K h) =
      6 * (Fintype.card K - 1)^2 * (Fintype.card K - 1).totient := by
  have hs : Nat.card (Equiv.Perm (Fin 3)) = 6 := by
    rw [Nat.card_eq_fintype_card,Fintype.card_perm,Fintype.card_fin]
    decide
  rw [← Nat.card_congr (joinAutEquiv hc hq),JoinParameters,Nat.card_prod,Nat.card_prod,
    hs,product_triples_card K hc,IsCyclic.card_mulAut,Nat.card_eq_fintype_card (α := Kˣ),
    Fintype.card_units,mul_assoc]

#print axioms parameter_maps_weights
#print axioms parameter_bijective
#print axioms join_automorphism_order

end Effective
end ChebyshevLocal
