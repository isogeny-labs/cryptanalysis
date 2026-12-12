import LiftSwaps

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

theorem swap_action (a b c : Kˣ) :
    relabelDiag K (swapAt 0) (1,a,b,c) = (1,a,c,b) ∧
    relabelDiag K (swapAt 1) (1,a,b,c) = (1,c,b,a) ∧
    relabelDiag K (swapAt 2) (1,a,b,c) = (1,b,a,c) := by
  change ((1:Kˣ)*1^2,a*1⁻¹,c*1⁻¹,b*1⁻¹) = _ ∧
    ((1:Kˣ)*1^2,c*1⁻¹,b*1⁻¹,a*1⁻¹) = _ ∧ ((1:Kˣ)*1^2,b*1⁻¹,a*1⁻¹,c*1⁻¹) = _
  simp

theorem swap_inverse_iff (p : Kˣ × Kˣ) :
    (∃ i, relabelDiag K (swapAt i) (tripleDiag p) = (tripleDiag p)⁻¹) ↔
      p.1 = 1 ∨ p.2 = 1 ∨ p.1*p.2 = 1 := by
  obtain ⟨a,b⟩ := p
  obtain ⟨h0,h1,h2⟩ := swap_action a b (a*b)⁻¹
  change (∃ i, relabelDiag K (swapAt i) (1,a,b,(a*b)⁻¹) =
    ((1:Kˣ)⁻¹,a⁻¹,b⁻¹,((a*b)⁻¹)⁻¹)) ↔ a = 1 ∨ b = 1 ∨ a*b = 1
  constructor
  · rintro ⟨i,hi⟩
    fin_cases i
    · have hh := h0.symm.trans hi
      have he : (a*b)⁻¹ = b⁻¹ := congrArg (fun d => d.2.2.1) hh
      exact Or.inl (mul_eq_right.mp (inv_inj.mp he))
    · have hh := h1.symm.trans hi
      have he : (a*b)⁻¹ = a⁻¹ := congrArg (fun d => d.2.1) hh
      exact Or.inr (Or.inl (mul_eq_left.mp (inv_inj.mp he)))
    · have hh := h2.symm.trans hi
      exact Or.inr (Or.inr (mul_eq_one_iff_eq_inv.mpr (congrArg (fun d => d.2.2.1) hh)))
  · rintro (rfl|rfl|he)
    · exact ⟨0,by simpa using h0⟩
    · exact ⟨1,by simpa using h1⟩
    · refine ⟨2,?_⟩
      rw [h2,he,mul_eq_one_iff_eq_inv.mp he]
      simp

def shareCoord (p q : Kˣ × Kˣ) := p.1 = q.1 ∨ p.2 = q.2 ∨ p.1*p.2 = q.1*q.2

theorem triple_ratio (p q : Kˣ × Kˣ) :
    tripleDiag q * (tripleDiag p)⁻¹ = tripleDiag (q*p⁻¹) := by
  simp [tripleDiag,mul_comm,mul_left_comm,mul_assoc]

theorem lift_adjacency (x y : OrientedLift K h) :
    (jointInverters x.val y.val).Nonempty ↔ shareCoord (liftPair x) (liftPair y) := by
  rw [joint_swap_iff,lift_tuple,lift_tuple,triple_ratio,swap_inverse_iff]
  let p := liftPair x
  let q := liftPair y
  have he : q.1*p.1⁻¹*(q.2*p.2⁻¹) = q.1*q.2*(p.1*p.2)⁻¹ := by rw [mul_inv_rev]; ac_rfl
  change q.1*p.1⁻¹ = 1 ∨ q.2*p.2⁻¹ = 1 ∨ q.1*p.1⁻¹*(q.2*p.2⁻¹) = 1 ↔ shareCoord p q
  rw [he,mul_inv_eq_one,mul_inv_eq_one,mul_inv_eq_one,shareCoord]
  exact or_congr eq_comm (or_congr eq_comm eq_comm)

theorem unique_match {p q : Kˣ × Kˣ} (hne : p ≠ q) :
    ¬ (p.1 = q.1 ∧ p.2 = q.2) ∧ ¬ (p.1 = q.1 ∧ p.1*p.2 = q.1*q.2) ∧
    ¬ (p.2 = q.2 ∧ p.1*p.2 = q.1*q.2) := by
  refine ⟨fun h => hne (Prod.ext h.1 h.2),?_,?_⟩
  · rintro ⟨he,hm⟩
    rw [he,mul_right_inj] at hm
    exact hne (Prod.ext he hm)
  · rintro ⟨he,hm⟩
    rw [he,mul_left_inj] at hm
    exact hne (Prod.ext hm he)

#print axioms swap_action
#print axioms swap_inverse_iff
#print axioms triple_ratio
#print axioms lift_adjacency
#print axioms unique_match

end Effective
end ChebyshevLocal
