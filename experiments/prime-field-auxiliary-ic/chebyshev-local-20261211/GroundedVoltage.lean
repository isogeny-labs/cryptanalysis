import GreenFamilies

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

theorem row_det_from_solution {ι : Type*} [Fintype ι] [DecidableEq ι]
    {A : Matrix ι ι ℚ} {x : ι → ℚ} {i : ι} (hx : A.mulVec x = Pi.single i 1)
    (z : ι → ℚ) : (A.updateRow i z).det = A.det * ∑ j, z j * x j := by
  have he := congrArg A.adjugate.mulVec hx
  rw [Matrix.mulVec_mulVec,Matrix.adjugate_mul,Matrix.smul_mulVec,Matrix.one_mulVec] at he
  have hcol (j : ι) : A.adjugate j i = A.det * x j := by
    simpa [Matrix.mulVec_single] using (congrFun he j).symm
  rw [← Matrix.cramer_transpose_apply,Matrix.cramer_eq_adjugate_mulVec,
    ← Matrix.adjugate_transpose,Matrix.mulVec,dotProduct,Finset.mul_sum]
  apply Finset.sum_congr rfl
  intro j _
  rw [Matrix.transpose_apply,hcol]
  ring

def pinLap (b : TargetBlock h U) : QuotientMatrix h U :=
  (quotientLap h U).updateRow b (Pi.single b 1)

def pinnedVoltage (a b : TargetBlock h U) : QuotientVector h U :=
  greenPotential a b - fun _ => greenPotential a b b

include hc hr hu in
theorem pin_solves (hne : a ≠ b) :
    (pinLap b).mulVec (pinnedVoltage a b) = Pi.single a 1 := by
  have hz : (quotientLap h U).mulVec (fun _ => greenPotential a b b) = 0 :=
    (laplacian_kernel hc hr hu _).mpr ⟨_,fun _ => rfl⟩
  rw [pinLap,Matrix.updateRow_mulVec,pinnedVoltage,Matrix.mulVec_sub,
    green_solves hc hr,hz,sub_zero]
  funext i
  by_cases hi : i = b
  · subst i
    simp [hne.symm]
  · simp [hi,unitCurrent]

include hc hr hu in
theorem two_row_transfer (hne : a ≠ b) (z : QuotientVector h U) :
    ((pinLap b).updateRow a z).det = lapCofactor K (D.index / g) g *
      ∑ c, z c * (greenMatrix h U c a - greenMatrix h U c b -
        greenMatrix h U b a + greenMatrix h U b b) := by
  rw [row_det_from_solution (pin_solves hc hr hu hne),pinLap,
    laplacian_signed_cofactor hc hr hu]
  congr 1
  apply Finset.sum_congr rfl
  intro c _
  simp only [pinnedVoltage,Pi.sub_apply,greenPotential,current_action]
  ring

#print axioms row_det_from_solution
#print axioms pin_solves
#print axioms two_row_transfer

end Effective
end ChebyshevLocal
