import MinpolyFamilies
import Mathlib.LinearAlgebra.Charpoly.ToMatrix

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

open Polynomial

abbrev WalkProduct (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :=
  (walkSpace h U constant × walkSpace h U plus) × walkSpace h U minus

def assembleWalk (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    WalkProduct h U →ₗ[ℚ] QuotientVector h U where
  toFun x := x.1.1.val + x.1.2.val + x.2.val
  map_add' x y := by simp only [Prod.fst_add,Prod.snd_add,Submodule.coe_add]; abel
  map_smul' a x := by simp [smul_add]

include hc hr hu in
theorem assemble_bijective : Function.Bijective (assembleWalk h U) := by
  constructor
  · intro x y he
    let parts (u : WalkProduct h U) : WalkMode → QuotientVector h U
      | constant => u.1.1.val
      | plus => u.1.2.val
      | minus => u.2.val
    have hd (u : WalkProduct h U) : Decomposes (assembleWalk h U u) (parts u) := by
      refine ⟨fun i => (walkSpace_mem i _).mp ?_,rfl⟩
      cases i
      · exact u.1.1.property
      · exact u.1.2.property
      · exact u.2.property
    have hy := hd y
    rw [← he] at hy
    have eq := (unique_walk_split hc hr hu _).unique (hd x) hy
    exact Prod.ext (Prod.ext (Subtype.ext (congrFun eq constant))
      (Subtype.ext (congrFun eq plus))) (Subtype.ext (congrFun eq minus))
  · intro v
    let component (i : WalkMode) : walkSpace h U i :=
      ⟨_,(walkSpace_mem i _).mpr (into_walk_space hc hr i v)⟩
    exact ⟨((component constant,component plus),component minus),split_vector v⟩

def modeAction (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) (i : WalkMode) :
    Module.End ℚ (walkSpace h U i) := walkRoot K i • LinearMap.id

def productAction (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    Module.End ℚ (WalkProduct h U) :=
  ((modeAction h U constant).prodMap (modeAction h U plus)).prodMap (modeAction h U minus)

theorem assemble_action (x : WalkProduct h U) :
    assembleWalk h U (productAction h U x) = quotientOp h U (assembleWalk h U x) := by
  have he (i : WalkMode) (v : walkSpace h U i) :
      quotientOp h U v.val = walkRoot K i • v.val := (walkSpace_mem i _).mp v.property
  change _ = quotientOp h U (x.1.1.val + x.1.2.val + x.2.val)
  rw [map_add,map_add,he,he,he]
  rfl

include hc hr hu in
theorem quotient_conjugate :
    ∃ e : WalkProduct h U ≃ₗ[ℚ] QuotientVector h U,
      e.conj (productAction h U) = quotientOp h U := by
  let e := LinearEquiv.ofBijective (assembleWalk h U) (assemble_bijective hc hr hu)
  refine ⟨e,LinearMap.ext fun v => ?_⟩
  change assembleWalk h U (productAction h U (e.symm v)) = _
  rw [assemble_action]
  exact congrArg (quotientOp h U) (e.apply_symm_apply v)

#print axioms assemble_bijective
#print axioms assemble_action
#print axioms quotient_conjugate

end Effective
end ChebyshevLocal
