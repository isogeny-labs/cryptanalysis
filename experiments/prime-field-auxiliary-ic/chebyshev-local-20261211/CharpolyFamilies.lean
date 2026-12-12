import DeterminantParity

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

variable (hq : 5 ≤ Fintype.card K)


open Polynomial

def CharpolyLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (D : Subgroup Kˣ) (g : ℕ) :=
  let q := D.index / g
  let r := 3 * (q - 1)
  let s := g * q ^ 2 - 1 - r
  let W := quotientOp h U
  let k : ℚ := joinValency K
  let a := (unitNumber K : ℚ) - 3
  W.charpoly = (X - C k) * (X - C a) ^ r * (X + 3) ^ s ∧
    LinearMap.det W = k * a ^ r * (-3) ^ s ∧
    Even s ∧ LinearMap.det W = k * a ^ r * 3 ^ s ∧ 0 < LinearMap.det W

include hc hr hu hq in
theorem quotient_charpoly_law (hg : Odd g) : CharpolyLaw h U D g :=
  ⟨quotient_charpoly hc hr hu,quotient_determinant hc hr hu,
    minus_multiplicity_even _ hg,determinant_unsigned hc hr hu hg,
    quotient_det_positive hc hr hu hq hg⟩

include hc hq in
theorem small_charpoly_law (D : Subgroup Kˣ) : CharpolyLaw h (smallBlock D) D 1 :=
  quotient_charpoly_law hc (small_rule D) (by rw [one_mul,small_order]) hq odd_one

include hc hq in
theorem large_charpoly_law (D : Subgroup Kˣ) :
    CharpolyLaw h (largeBlock D) D (Nat.gcd D.index 3) :=
  quotient_charpoly_law hc (large_rule D) (large_order D) hq
    (Odd.of_dvd_nat (by decide : Odd (3 : ℕ)) (Nat.gcd_dvd_right _ _))

#print axioms quotient_charpoly_law
#print axioms small_charpoly_law
#print axioms large_charpoly_law

end Effective
end ChebyshevLocal
