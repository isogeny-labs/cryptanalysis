import InverseRowCounts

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

abbrev quotientOp (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) :
    Module.End ℚ (QuotientVector h U) := (weightMatrix h U).toLin'

theorem polynomial_on_mode (p : ℚ[X]) {v : QuotientVector h U} (hv : InWalkSpace i v) :
    aeval (quotientOp h U) p v = p.eval (walkRoot K i) • v := by
  have he : quotientOp h U v = walkRoot K i • v := hv
  induction p using Polynomial.induction_on with
  | C a => rw [aeval_C,Algebra.algebraMap_eq_smul_one,LinearMap.smul_apply,
      Module.End.one_apply,eval_C]
  | add a b ha hb => rw [map_add,LinearMap.add_apply,ha,hb,eval_add,add_smul]
  | monomial n a ih =>
    rw [pow_succ,← mul_assoc,map_mul,aeval_X,Module.End.mul_apply,he,map_smul,ih,
      ← mul_smul,mul_comm]
    rw [eval_mul (p := C a * X ^ n) (q := X),eval_X]

include hc hr in
theorem quotient_annihilator (p : ℚ[X]) :
    aeval (quotientOp h U) p = 0 ↔
      ∀ i, walkSpace h U i ≠ ⊥ → p.eval (walkRoot K i) = 0 := by
  constructor
  · intro hp i hi
    obtain ⟨v,hv,hn⟩ := Submodule.exists_mem_ne_zero_of_ne_bot hi
    have he := polynomial_on_mode p ((walkSpace_mem i v).mp hv)
    rw [hp,LinearMap.zero_apply] at he
    exact (smul_eq_zero.mp he.symm).resolve_right hn
  · intro hp
    apply LinearMap.ext
    intro v
    have kill (i : WalkMode) :
        aeval (quotientOp h U) p ((projector h U i).mulVec v) = 0 := by
      have hv := into_walk_space hc hr i v
      by_cases hi : walkSpace h U i = ⊥
      · have hm := (walkSpace_mem i _).mpr hv
        rw [hi,Submodule.mem_bot] at hm
        rw [hm,map_zero]
      · rw [polynomial_on_mode p hv,hp i hi,zero_smul]
    rw [← split_vector v,map_add,map_add,kill,kill,kill,zero_add,zero_add,LinearMap.zero_apply]

#print axioms polynomial_on_mode
#print axioms quotient_annihilator

end Effective
end ChebyshevLocal
