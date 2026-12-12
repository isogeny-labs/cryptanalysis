import WalkEntries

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

theorem rule_factorization (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) :
    0 < g ∧ D.index = S.index * g ∧ D.index / g = S.index := by
  have hp : 0 < Nat.card U := Nat.card_pos
  rw [hu] at hp
  have hg : 0 < g := Nat.pos_of_mul_pos_right hp
  have he : D.index = S.index * g := by
    apply Nat.eq_of_mul_eq_mul_right (Nat.card_pos (α := ↥D))
    rw [unit_index,mul_assoc,← projection_order hr hu,unit_index]
  exact ⟨hg,he,by rw [he,Nat.mul_div_cancel _ hg]⟩

include hc in
theorem target_factorization (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) :
    Fintype.card (TargetBlock h U) = S.index^2 * g := by
  obtain ⟨hg,he,_⟩ := rule_factorization hr hu
  rw [target_order hc hu,he,mul_pow,show g^2 = g*g by ring,← mul_assoc,
    Nat.mul_div_cancel _ hg]

include hc in
theorem trace_products (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2) :
    Fintype.card (TargetBlock h U) * Nat.card U = (unitNumber K)^2 ∧
    Fintype.card (TargetBlock h U) * Nat.card D = unitNumber K * (D.index / g) := by
  obtain ⟨_,he,hq⟩ := rule_factorization hr hu
  have hn : unitNumber K = S.index * g * Nat.card D := by
    rw [← he,unit_index,unitNumber]
  rw [target_factorization hc hr hu,hu,hn,hq]
  constructor <;> ring

include hc in
theorem trace_parameters (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) :
    Fintype.card (TargetBlock h U) = (unitNumber K)^2 / Nat.card U ∧
    D.index = unitNumber K / Nat.card D := by
  rw [← (trace_products hc hr hu).1,Nat.mul_div_cancel _ Nat.card_pos,
    unitNumber,← unit_index D,Nat.mul_div_cancel _ Nat.card_pos]
  exact ⟨rfl,rfl⟩

theorem square_lower (q : ℕ) (hp : 0 < q) : 1 + 3 * (q-1) ≤ q^2 := by
  by_cases h1 : q = 1
  · simp [h1]
  obtain ⟨a,ha⟩ := Nat.exists_eq_add_of_le (show 2 ≤ q by omega)
  rw [ha,show 2 + a - 1 = 1 + a by omega,show (2+a)^2 = 4+4*a+a^2 by ring]
  omega

include hc in
theorem trace_nonnegative (hr : CoordinateRule U D S)
    (hu : Nat.card U = g * (Nat.card D)^2) :
    0 ≤ 3 * ((D.index / g : ℕ) - (1 : ℤ)) ∧
    0 ≤ (Fintype.card (TargetBlock h U) : ℤ) - 1 - 3 * ((D.index / g : ℕ) - (1 : ℤ)) := by
  obtain ⟨hg,_,hq⟩ := rule_factorization hr hu
  have hp : 0 < S.index := by
    rw [Subgroup.index_eq_card]
    exact Nat.card_pos
  have hs := (square_lower S.index hp).trans (Nat.le_mul_of_pos_right _ hg)
  rw [hq,target_factorization hc hr hu]
  omega

#print axioms rule_factorization
#print axioms target_factorization
#print axioms trace_products
#print axioms trace_parameters
#print axioms square_lower
#print axioms trace_nonnegative

end Effective
end ChebyshevLocal
