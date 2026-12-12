import JoinAutomorphisms

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

abbrev JoinLinear (K : Type*) [Field K] := Equiv.Perm (Fin 3) × MulAut Kˣ

def tripleMap (g : JoinLinear K) (a : ↥(productTriples K)) : ↥(productTriples K) := by
  refine ⟨fun j => g.2 (a.val (g.1.symm j)),?_⟩
  change ∏ j, g.2 (a.val (g.1.symm j)) = 1
  rw [← map_prod,Equiv.prod_comp g.1.symm a.val,show ∏ i, a.val i = 1 from a.property,map_one]

theorem triple_map_one (a : ↥(productTriples K)) : tripleMap 1 a = a := rfl

theorem triple_map_comp (g f : JoinLinear K) (a : ↥(productTriples K)) :
    tripleMap (g * f) a = tripleMap g (tripleMap f a) := rfl

theorem triple_map_mul (g : JoinLinear K) (a b : ↥(productTriples K)) :
    tripleMap g (a*b) = tripleMap g a * tripleMap g b := by
  apply Subtype.ext
  funext j
  exact map_mul g.2 (a.val (g.1.symm j)) (b.val (g.1.symm j))

def tripleAction (K : Type*) [Field K] : JoinLinear K →* MulAut ↥(productTriples K) where
  toFun g :=
    { toFun := tripleMap g
      invFun := tripleMap g⁻¹
      left_inv := fun a => by rw [← triple_map_comp,inv_mul_cancel,triple_map_one]
      right_inv := fun a => by rw [← triple_map_comp,mul_inv_cancel,triple_map_one]
      map_mul' := triple_map_mul g }
  map_one' := MulEquiv.ext triple_map_one
  map_mul' := fun g f => MulEquiv.ext (triple_map_comp g f)

theorem triple_action_apply (g : JoinLinear K) (a : ↥(productTriples K)) (j : Fin 3) :
    (tripleAction K g a).val j = g.2 (a.val (g.1.symm j)) := rfl

abbrev JoinSplit (K : Type*) [Field K] :=
  SemidirectProduct ↥(productTriples K) (JoinLinear K) (tripleAction K)

def reindexTriple (σ : Equiv.Perm (Fin 3)) (a : ↥(productTriples K)) :
    ↥(productTriples K) :=
  ⟨fun i => a.val (σ i),(Equiv.prod_comp σ a.val).trans a.property⟩

def splitParameters (K : Type*) [Field K] : JoinSplit K ≃ JoinParameters K where
  toFun z := (z.right.1,reindexTriple z.right.1 z.left,z.right.2)
  invFun p := ⟨reindexTriple p.1.symm p.2.1,(p.1,p.2.2)⟩
  left_inv := by
    intro z
    refine SemidirectProduct.ext (Subtype.ext (funext fun j => ?_)) rfl
    exact congrArg z.left.val (z.right.1.apply_symm_apply j)
  right_inv := by
    intro p
    refine Prod.ext rfl (Prod.ext (Subtype.ext (funext fun i => ?_)) rfl)
    exact congrArg p.2.1.val (p.1.symm_apply_apply i)

#print axioms triple_map_one
#print axioms triple_map_comp
#print axioms triple_map_mul
#print axioms triple_action_apply

end Effective
end ChebyshevLocal
