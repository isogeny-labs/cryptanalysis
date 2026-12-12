import ScalarWalkFormula

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

variable {g : ℕ}

variable [Fintype K]

def unitNumber (K : Type*) [Fintype K] : ℕ := Fintype.card K - 1

theorem unitNumber_pos (K : Type*) [Field K] [Fintype K] : 0 < unitNumber K := by
  rw [unitNumber,← Fintype.card_units]
  exact Fintype.card_pos

theorem valency_int (K : Type*) [Field K] [Fintype K] :
    (joinValency K : ℤ) = 3 * ((unitNumber K : ℤ) - 1) := by
  change ((3 * (unitNumber K - 1) : ℕ) : ℤ) = _
  rw [Nat.cast_mul,Int.ofNat_sub (unitNumber_pos K)]
  norm_num

include hc in
theorem entry_formula (hr : CoordinateRule U D S) (a b : TargetBlock h U) (t : ℕ) :
    (unitNumber K : ℤ)^2 * walkPower U t a b =
    walkNumerator (unitNumber K) (joinValency K) (Nat.card U) (quotientWeight a b)
      (if a = b then 1 else 0) t := by
  let p : ℕ → ℤ := fun i => walkPower U i a b
  have hp (i : ℕ) : p (i+2) + 6 * p (i+1) + 6 * p i =
      (joinValency K : ℤ) * p i + unitNumber K * p (i+1) +
        6 * (Nat.card U : ℤ) * (joinValency K : ℤ)^i := by
    have hw := congrArg (Nat.cast : ℕ → ℤ) (walk_recurrence hc hr i a b)
    push_cast at hw
    exact hw
  have he := solve_walk_sequence _ _ _ (valency_int K) p hp t
  have h0 : p 0 = if a = b then 1 else 0 := by simp [p,walkPower,apply_ite]
  have h1 : p 1 = (quotientWeight a b : ℤ) := by simp only [p,walkPower_one]
  rw [h0,h1] at he
  exact he

def walkTrace (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) (t : ℕ) : ℤ :=
  ∑ a : TargetBlock h U, (walkPower U t a a : ℤ)

include hc in
theorem diagonal_int (hr : CoordinateRule U D S) (a : TargetBlock h U) :
    (quotientWeight a a : ℤ) = 3 * ((Nat.card D : ℤ) - 1) := by
  have he : quotientWeight a a = 3 * (Nat.card D - 1) :=
    internal_degree hc hr ((block_equivalence h U).refl a.out)
  rw [he,Nat.cast_mul,Int.ofNat_sub (Nat.card_pos (α := ↥D))]
  norm_num

include hc in
theorem scaled_trace (hr : CoordinateRule U D S) (t : ℕ) :
    (unitNumber K : ℤ)^2 * walkTrace h U t =
      (Fintype.card (TargetBlock h U) : ℤ) *
        walkNumerator (unitNumber K) (joinValency K) (Nat.card U)
          (3 * ((Nat.card D : ℤ) - 1)) 1 t := by
  rw [walkTrace,mul_sum]
  simp only [entry_formula hc hr,diagonal_int hc hr,ite_true,sum_const,card_univ,nsmul_eq_mul]

#print axioms unitNumber_pos
#print axioms valency_int
#print axioms entry_formula
#print axioms diagonal_int
#print axioms scaled_trace

end Effective
end ChebyshevLocal
