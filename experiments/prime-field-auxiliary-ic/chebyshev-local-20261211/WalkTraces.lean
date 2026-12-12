import TraceSizes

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

def traceValue (n k N q : ℤ) (t : ℕ) :=
  k^t + 3*(q-1)*(n-3)^t + (N-1-3*(q-1))*(-3)^t

theorem sum_diagonal_formula (n k N m d q : ℤ) (hm : N*m = n^2) (hd : N*d = n*q) (t : ℕ) :
    N * walkNumerator n k m (3*(d-1)) 1 t = n^2 * traceValue n k N q t := by
  calc
    _ = (N*m)*k^t + (n-3)^t * (3*n*(N*d)-3*(N*m)) +
        (-3)^t * (N*n^2-3*n*(N*d)+2*(N*m)) := by
          unfold walkNumerator
          ring
    _ = _ := by rw [hm,hd]; unfold traceValue; ring

include hc in
theorem walk_trace_formula (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) (t : ℕ) :
    walkTrace h U t = traceValue (unitNumber K) (joinValency K)
      (Fintype.card (TargetBlock h U)) (D.index / g : ℕ) t := by
  obtain ⟨hm,hd⟩ := trace_products hc hr hu
  have hp : 0 < (unitNumber K : ℤ) := by exact_mod_cast unitNumber_pos K
  apply mul_left_cancel₀ (pow_ne_zero 2 hp.ne')
  rw [scaled_trace hc hr]
  apply sum_diagonal_formula
  · exact_mod_cast hm
  · exact_mod_cast hd

def ClosedWalkFormulas (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (D : Subgroup Kˣ) (g : ℕ) :=
  (∀ (a b : TargetBlock h U) t,
    (unitNumber K : ℤ)^2 * walkPower U t a b =
      walkNumerator (unitNumber K) (joinValency K) (Nat.card U) (quotientWeight a b)
        (if a = b then 1 else 0) t) ∧
  (∀ t, walkTrace h U t = traceValue (unitNumber K) (joinValency K)
    (Fintype.card (TargetBlock h U)) (D.index / g : ℕ) t) ∧
  0 ≤ 3 * ((D.index / g : ℕ) - (1 : ℤ)) ∧
  0 ≤ (Fintype.card (TargetBlock h U) : ℤ) - 1 - 3 * ((D.index / g : ℕ) - (1 : ℤ))

include hc in
theorem closed_walk_formulas (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) : ClosedWalkFormulas h U D g :=
  ⟨entry_formula hc hr,walk_trace_formula hc hr hu,trace_nonnegative hc hr hu⟩

include hc in
theorem small_closed_formulas (D : Subgroup Kˣ) :
    ClosedWalkFormulas h (smallBlock D) D 1 :=
  closed_walk_formulas hc (small_rule D) (by rw [one_mul,small_order])

include hc in
theorem large_closed_formulas (D : Subgroup Kˣ) :
    ClosedWalkFormulas h (largeBlock D) D (Nat.gcd D.index 3) :=
  closed_walk_formulas hc (large_rule D) (large_order D)

#print axioms sum_diagonal_formula
#print axioms walk_trace_formula
#print axioms closed_walk_formulas
#print axioms small_closed_formulas
#print axioms large_closed_formulas

end Effective
end ChebyshevLocal
