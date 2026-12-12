import WalkRecurrence

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def walkNumerator (n k m w e : ℤ) (t : ℕ) : ℤ :=
  m * k^t + (n - 3)^t * (n * (w + 3 * e) - 3 * m) +
    (-3)^t * (n^2 * e - n * (w + 3 * e) + 2 * m)

theorem numerator_zero (n k m w e : ℤ) :
    walkNumerator n k m w e 0 = n^2 * e := by
  unfold walkNumerator
  ring

theorem numerator_one (n k m w e : ℤ) (hk : k = 3 * (n-1)) :
    walkNumerator n k m w e 1 = n^2 * w := by
  subst k
  unfold walkNumerator
  ring

theorem numerator_step (n k m w e : ℤ) (hk : k = 3 * (n-1)) (t : ℕ) :
    walkNumerator n k m w e (t+2) + 6 * walkNumerator n k m w e (t+1) +
        6 * walkNumerator n k m w e t =
      k * walkNumerator n k m w e t + n * walkNumerator n k m w e (t+1) +
        n^2 * (6 * m * k^t) := by
  unfold walkNumerator
  simp only [pow_succ]
  subst k
  ring

theorem solve_walk_sequence (n k m : ℤ) (hk : k = 3 * (n-1)) (p : ℕ → ℤ)
    (hr : ∀ t, p (t+2) + 6 * p (t+1) + 6 * p t =
      k * p t + n * p (t+1) + 6 * m * k^t) (t : ℕ) :
    n^2 * p t = walkNumerator n k m (p 1) (p 0) t := by
  induction t using Nat.twoStepInduction with
  | zero => exact (numerator_zero _ _ _ _ _).symm
  | one => exact (numerator_one _ _ _ _ _ hk).symm
  | more t ha hb =>
    have he := numerator_step n k m (p 1) (p 0) hk t
    rw [← ha,← hb] at he
    have hm := congrArg (n^2 * ·) (hr t)
    simp only [mul_add,mul_left_comm (n^2) 6,mul_left_comm (n^2) k,
      mul_left_comm (n^2) n] at hm
    exact add_right_cancel (add_right_cancel (hm.trans he.symm))

#print axioms numerator_zero
#print axioms numerator_one
#print axioms numerator_step
#print axioms solve_walk_sequence

end Effective
end ChebyshevLocal
