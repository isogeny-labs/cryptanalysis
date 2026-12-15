import TripleResistance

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

variable {a b : TargetBlock h U}

variable {c : TargetBlock h U}

def resistanceFloor (K : Type*) [Fintype K] : ℚ :=
  2 * (unitNumber K : ℚ) / (3 * (unitNumber K : ℚ)^2)

theorem resistance_floor_pos : 0 < resistanceFloor K := by
  have hn := unitNumber_pos K
  unfold resistanceFloor
  positivity

include hc hr in
theorem pair_resistance_bounds (hne : a ≠ b) :
    resistanceFloor K ≤ pairResistance D a b ∧
    2 * pairResistance D a b ≤ 5 * resistanceFloor K := by
  have hn := unitNumber_pos K
  have hd : Nat.card D ≤ unitNumber K :=
    Nat.le_of_dvd hn ⟨D.index, by rw [mul_comm,unit_index]; rfl⟩
  have hw : quotientWeight a b ≤ 3 * Nat.card D := by
    rcases external_weight_cases hc hr hne with hz | hs | ht <;> omega
  have hp : (0 : ℚ) < 3 * (unitNumber K : ℚ)^2 := by positivity
  unfold resistanceFloor pairResistance weightMatrix
  rw [Matrix.of_apply,div_le_div_iff_of_pos_right hp,← mul_div_assoc,← mul_div_assoc,
    div_le_div_iff_of_pos_right hp]
  have hd' : (Nat.card D : ℚ) ≤ unitNumber K := by exact_mod_cast hd
  have hw' : (quotientWeight a b : ℚ) ≤ 3 * Nat.card D := by exact_mod_cast hw
  constructor <;> linarith [Nat.cast_nonneg (α := ℚ) (quotientWeight a b)]

theorem resistance_area_bound {m x y z : ℚ} (hm : 0 ≤ m)
    (hx : m ≤ x ∧ 2*x ≤ 5*m) (hy : m ≤ y ∧ 2*y ≤ 5*m)
    (hz : m ≤ z ∧ 2*z ≤ 5*m) :
    3*m^2/4 ≤ resistanceArea x y z := by
  have h (t : ℚ) (ht : m ≤ t ∧ 2*t ≤ 5*m) : 0 ≤ (t-m)*(6*m-2*t) :=
    mul_nonneg (sub_nonneg.mpr ht.1) (by linarith [ht.2])
  have hxy := mul_nonneg (sub_nonneg.mpr hx.1) (sub_nonneg.mpr hy.1)
  have hyz := mul_nonneg (sub_nonneg.mpr hy.1) (sub_nonneg.mpr hz.1)
  have hzx := mul_nonneg (sub_nonneg.mpr hz.1) (sub_nonneg.mpr hx.1)
  unfold resistanceArea
  linarith only [h x hx,h y hy,h z hz,hxy,hyz,hzx]

include hc hr hu in
theorem triple_positive (hab : a ≠ b) (hac : a ≠ c) (hbc : b ≠ c) :
    0 < tripleDeletion a b c := by
  rw [triple_resistance hc hr hu hab hac hbc]
  apply mul_pos (lap_cofactor_positive (quotient_index_positive hr hu)
    (rule_factorization hr hu).1)
  have hm := resistance_floor_pos (K := K)
  exact lt_of_lt_of_le (by positivity) (resistance_area_bound hm.le
    (pair_resistance_bounds hc hr hac) (pair_resistance_bounds hc hr hbc)
    (pair_resistance_bounds hc hr hab))

#print axioms resistance_floor_pos
#print axioms pair_resistance_bounds
#print axioms resistance_area_bound
#print axioms triple_positive

end Effective
end ChebyshevLocal
