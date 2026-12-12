import TransferFamilies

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

theorem second_pinned_solution {ι : Type*} [Fintype ι] [DecidableEq ι]
    {A : Matrix ι ι ℚ} {x y : ι → ℚ} {i j : ι} (hij : i ≠ j)
    (hx : A.mulVec x = Pi.single i 1) (hy : A.mulVec y = Pi.single j 1)
    (hp : x i ≠ 0) :
    (A.updateRow i (Pi.single i 1)).mulVec (y - (y i / x i) • x) = Pi.single j 1 := by
  rw [Matrix.updateRow_mulVec,Matrix.mulVec_sub,Matrix.mulVec_smul,hx,hy]
  funext t
  by_cases ht : t = i
  · subst t
    simp [hij,div_mul_cancel₀ _ hp]
  · simp [ht]

theorem two_response_det {ι : Type*} [Fintype ι] [DecidableEq ι]
    {A : Matrix ι ι ℚ} {x y : ι → ℚ} {i j : ι} (hij : i ≠ j)
    (hx : A.mulVec x = Pi.single i 1) (hy : A.mulVec y = Pi.single j 1)
    (hp : x i ≠ 0) :
    ((A.updateRow i (Pi.single i 1)).updateRow j (Pi.single j 1)).det =
      A.det * (x i * y j - y i * x j) := by
  rw [row_det_from_solution (second_pinned_solution hij hx hy hp),
    row_det_from_solution hx]
  simp [Pi.single_apply]
  field_simp

def responseDet (a b c : TargetBlock h U) : ℚ :=
  pinnedVoltage a c a * pinnedVoltage b c b -
    pinnedVoltage b c a * pinnedVoltage a c b

def tripleDeletion (a b c : TargetBlock h U) : ℚ :=
  (principalDeletion (quotientLap h U) (fun i => i = a ∨ i = b ∨ i = c)).det

include hc hr hu in
theorem triple_response (hab : a ≠ b) (hac : a ≠ c) (hbc : b ≠ c) :
    tripleDeletion a b c = lapCofactor K (D.index / g) g * responseDet a b c := by
  have hp : pinnedVoltage a c a ≠ 0 := by
    rw [pinnedVoltage,Pi.sub_apply,green_drop hc hr hu hac]
    exact (resistance_positive hc hr hac).ne'
  have he := two_response_det hab (pin_solves hc hr hu hac) (pin_solves hc hr hu hbc) hp
  rw [pinLap,laplacian_signed_cofactor hc hr hu] at he
  rw [responseDet,← he,tripleDeletion]
  symm
  apply det_pinned_rows
  · intro i hi
    rcases hi with rfl | rfl | rfl
    · rw [Matrix.updateRow_ne hab,Matrix.updateRow_self]
    · rw [Matrix.updateRow_self]
    · rw [Matrix.updateRow_ne hbc.symm,Matrix.updateRow_ne hac.symm,Matrix.updateRow_self]
  · intro i hi
    simp only [not_or] at hi
    rw [Matrix.updateRow_ne hi.2.1,Matrix.updateRow_ne hi.1,Matrix.updateRow_ne hi.2.2]

#print axioms second_pinned_solution
#print axioms two_response_det
#print axioms triple_response

end Effective
end ChebyshevLocal
