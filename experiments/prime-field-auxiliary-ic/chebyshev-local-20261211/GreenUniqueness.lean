import GreenAction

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

include hc hr hu in
theorem mean_normalization :
    projector h U constant =
      (Fintype.card (TargetBlock h U) : ℚ)⁻¹ • allEntries h U := by
  have hn : (unitNumber K : ℚ) ≠ 0 := by exact_mod_cast (unitNumber_pos K).ne'
  have he : (Fintype.card (TargetBlock h U) : ℚ) * Nat.card U = (unitNumber K : ℚ)^2 := by
    exact_mod_cast (trace_products hc hr hu).1
  have hnz : (Fintype.card (TargetBlock h U) : ℚ) ≠ 0 :=
    left_ne_zero_of_mul (he.symm ▸ pow_ne_zero 2 hn)
  rw [projector,meanProjector]
  congr 1
  field_simp
  linear_combination he

include hc hr hu in
theorem green_centered :
    greenMatrix h U * projector h U constant = 0 ∧
    projector h U constant * greenMatrix h U = 0 := by
  constructor
  · rw [greenMatrix,add_mul,Matrix.smul_mul,Matrix.smul_mul,
      projector_disjoint hc hr hu (show plus ≠ constant by decide),
      projector_disjoint hc hr hu (show minus ≠ constant by decide),
      smul_zero,smul_zero,add_zero]
  · rw [greenMatrix,mul_add,Matrix.mul_smul,Matrix.mul_smul,
      projector_disjoint hc hr hu (show constant ≠ plus by decide),
      projector_disjoint hc hr hu (show constant ≠ minus by decide),
      smul_zero,smul_zero,add_zero]

def CenteredInverse (L P B : QuotientMatrix h U) :=
  L * B = 1 - P ∧ B * L = 1 - P ∧ B * P = 0 ∧ P * B = 0

include hc hr hu in
theorem green_unique (B : QuotientMatrix h U) :
    CenteredInverse (quotientLap h U) (projector h U constant) B ↔
      B = greenMatrix h U := by
  constructor
  · rintro ⟨_,hbl,hbp,_⟩
    have he := Matrix.mul_assoc B (quotientLap h U) (greenMatrix h U)
    rw [hbl,lap_green hc hr,sub_mul,one_mul,(green_centered hc hr hu).2,
      mul_sub,mul_one,hbp,sub_zero,sub_zero] at he
    exact he.symm
  · rintro rfl
    exact ⟨lap_green hc hr,green_lap hc hr hu,green_centered hc hr hu⟩

def PenroseEquations (L G : QuotientMatrix h U) :=
  L * G * L = L ∧ G * L * G = G ∧ (L * G).transpose = L * G ∧ (G * L).transpose = G * L

include hc hr hu in
theorem green_penrose : PenroseEquations (quotientLap h U) (greenMatrix h U) := by
  have hp : quotientLap h U * projector h U constant = 0 := by
    rw [lap_mode hc hr,walkRoot,sub_self,zero_smul]
  unfold PenroseEquations
  rw [Matrix.mul_assoc,green_lap hc hr hu,mul_sub,mul_one,hp,sub_zero,
    sub_mul,one_mul,(green_centered hc hr hu).2,sub_zero,lap_green hc hr,
    Matrix.transpose_sub,Matrix.transpose_one,projector_symmetric hc hr hu]
  exact ⟨rfl,rfl,rfl,rfl⟩

include hc hr hu in
theorem green_singleton (ht : Fintype.card (TargetBlock h U) = 1) :
    greenMatrix h U = 0 := by
  have hp : projector h U constant = 1 := by
    rw [mean_normalization hc hr hu,ht,Nat.cast_one,inv_one,one_smul]
    obtain ⟨a,ha⟩ := Fintype.card_eq_one_iff.mp ht
    apply Matrix.ext
    intro b c
    rw [ha b,ha c,Matrix.one_apply_eq]
    rfl
  have he := (green_centered hc hr hu).1
  rwa [hp,mul_one] at he

#print axioms mean_normalization
#print axioms green_centered
#print axioms green_unique
#print axioms green_penrose
#print axioms green_singleton

end Effective
end ChebyshevLocal
