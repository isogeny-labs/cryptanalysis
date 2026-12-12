import FixedDiagonals

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def conjToOrbit (x : Effective H K) (e : DiagCoords K) : ↥(diagOrbit x) :=
  ⟨diagConj e x,e,rfl⟩

theorem conj_fiber_size (x : Effective H K) (y : ↥(diagOrbit x)) :
    Nat.card {e // conjToOrbit x e = y} =
      Nat.card (fixedDiagonal K (projection H K x).val) := by
  obtain ⟨y,f,rfl⟩ := y
  symm
  apply Nat.card_congr
  refine Equiv.subtypeEquiv (Equiv.mulLeft f) ?_
  intro e
  rw [Subtype.ext_iff]
  change e ∈ fixedDiagonal K (projection H K x).val ↔ diagConj (f*e) x = diagConj f x
  rw [← conj_stabilizer,conj_mul_diag]
  refine ⟨fun he => by rw [he],fun he => ?_⟩
  have hh := congrArg (diagConj f⁻¹) he
  simpa only [← conj_mul_diag,inv_mul_cancel,inv_mul_cancel_left,conj_one_diag] using hh

variable [Fintype K]

local instance finiteEffective : Finite (Effective H K) :=
  Finite.of_equiv _ (splitCoords H K).symm

theorem conj_orbit_stabilizer (x : Effective H K) :
    Nat.card (diagOrbit x) * Nat.card (fixedDiagonal K (projection H K x).val) =
      (Fintype.card K-1)^4 := by
  rw [← card_fibers (conjToOrbit x) _ (conj_fiber_size x),diag_card]

def orbitTable (t : ℕ) : Fin 5 → ℕ := ![1,t,t^2 / Nat.gcd 2 t,0,0]

theorem size_times_fixed (j : Fin 5) (hj : 0 < liftTable (Fintype.card K-1) j) :
    orbitTable (Fintype.card K-1) j * Nat.card (fixedDiagonal K (cycleRep j)) =
      (Fintype.card K-1)^4 := by
  let t := Fintype.card K-1
  fin_cases j
  · change 1 * Nat.card (fixedDiagonal K (cycleRep 0)) = _
    rw [one_mul,fixed_identity_card]
  · change t * Nat.card (fixedDiagonal K (cycleRep 1)) = t^4
    rw [fixed_single_card]
    change t*t^3 = t^4
    ring
  · change t^2 / Nat.gcd 2 t * Nat.card (fixedDiagonal K (cycleRep 2)) = t^4
    rw [fixed_double_card]
    have hd : Nat.gcd 2 t ∣ t^2 := dvd_pow (Nat.gcd_dvd_right 2 t) (by decide)
    change t^2 / Nat.gcd 2 t * (t^2 * Nat.gcd 2 t) = t^4
    rw [mul_left_comm,Nat.div_mul_cancel hd]
    ring
  · exact (Nat.lt_irrefl 0 hj).elim
  · exact (Nat.lt_irrefl 0 hj).elim

theorem diag_orbit_size {h : H} (x : SquareFiber K h) :
    Nat.card (diagOrbit x.val) = orbitTable (Fintype.card K-1) (vertexRow h.val) := by
  have he := conj_orbit_stabilizer x.val
  rw [x.property.1,fixed_row] at he
  have hp : 0 < liftTable (Fintype.card K-1) (vertexRow h.val) := by
    rw [← square_fiber_count (K := K)]
    exact Nat.card_pos_iff.mpr ⟨⟨x⟩,inferInstance⟩
  apply Nat.eq_of_mul_eq_mul_right (Nat.card_pos (α := ↥(fixedDiagonal K
    (cycleRep (vertexRow h.val)))))
  exact he.trans (size_times_fixed _ hp).symm

#print axioms conj_fiber_size
#print axioms conj_orbit_stabilizer
#print axioms size_times_fixed
#print axioms diag_orbit_size

end Effective
end ChebyshevLocal
