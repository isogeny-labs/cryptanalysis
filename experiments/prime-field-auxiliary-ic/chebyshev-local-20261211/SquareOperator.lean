import DimensionCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

set_option synthInstance.maxHeartbeats 160000
set_option maxHeartbeats 1000000

def crossSum (q : Six K) := q 5*q 0 + q 4*q 1 + q 3*q 2

def multOp (w : Box4 K) : Module.End K (Box4 K) := LinearMap.mulLeft K w

theorem square_layers (w : Box4 K) (q : Six K) (c : Four K) (d : K)
    (hw : layers w = (0,0,q,c,d)) :
    layers (w*w) = (0,0,0,0,2*crossSum q) := by
  have he := product_layers w w q c d hw
  rw [LinearMap.mulLeft_apply, hw] at he
  rw [he]
  simp [lastTerm, crossSum]
  ring

theorem op_apply (w y : Box4 K) :
    (multOp w ^ 2) y = (w*w)*y := by
  rw [pow_two, Module.End.mul_apply]
  exact (mul_assoc _ _ _).symm

theorem layers_empty : layers (0 : Box4 K) = (0,0,0,0,0) := by
  refine Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ rfl))) <;>
    funext i <;> fin_cases i <;> rfl

theorem square_test (h₂ : (2 : K) ≠ 0) (w : Box4 K) (q : Six K) (c : Four K) (d : K)
    (hw : layers w = (0,0,q,c,d)) :
    multOp w ^ 2 = 0 ↔ crossSum q = 0 := by
  have h : w*w = 0 ↔ crossSum q = 0 := by
    rw [← layers_inj.eq_iff, square_layers w q c d hw, layers_empty]
    simp [h₂]
  constructor
  · intro he
    apply h.mp
    have hz := DFunLike.congr_fun he (1 : Box4 K)
    rwa [op_apply, mul_one, LinearMap.zero_apply] at hz
  · intro he
    apply LinearMap.ext
    intro y
    rw [op_apply, h.mpr he, zero_mul, LinearMap.zero_apply]

theorem cube_zero (w : Box4 K) (q : Six K) (c : Four K) (d : K)
    (hw : layers w = (0,0,q,c,d)) : multOp w ^ 3 = 0 := by
  have hz : w*w*w = 0 := by
    have he := product_layers (w*w) w 0 0 (2*crossSum q) (square_layers w q c d hw)
    rw [LinearMap.mulLeft_apply, hw] at he
    apply layers_inj
    rw [he, layers_empty]
    simp [lastTerm]
  apply LinearMap.ext
  intro y
  rw [pow_succ, Module.End.mul_apply, op_apply]
  change (w*w)*(w*y) = 0
  rw [← mul_assoc, hz, zero_mul]

def couplingOp (q : Six K) (c : Four K) (d : K) :=
  multOp (ev K (Equiv.refl Idx) (coupling (0,q,c,d)))

theorem coupling_powers (h₂ : (2 : K) ≠ 0) (q : Six K) (c : Four K) (d : K) :
    (couplingOp q c d ^ 2 = 0 ↔ crossSum q = 0) ∧ couplingOp q c d ^ 3 = 0 := by
  let v : CoeffData K := (0,q,c,d)
  have hw := layer_coefficients (coupling v) (coupling_zero v)
    (fun i => by rw [coupling_lin]; rfl)
  rw [coupling_layers] at hw
  exact ⟨square_test h₂ _ q c d hw, cube_zero _ q c d hw⟩

theorem cross_pack (w : Edges K) : crossSum (packEdges w) =
    ep w.1 + ep w.2.1 + ep w.2.2 := rfl

#print axioms square_layers
#print axioms op_apply
#print axioms layers_empty
#print axioms square_test
#print axioms cube_zero
#print axioms coupling_powers
#print axioms cross_pack

end ChebyshevLocal
