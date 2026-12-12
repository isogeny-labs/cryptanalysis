import BurnsidePolynomial

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def diagClass (q : Six K) : Classes K := Quotient.mk _ q

theorem diag_eq (q r : Six K) : diagClass q = diagClass r ↔ related q r := Quotient.eq

def moveClass (s : FourPerm) : Classes K → Classes K :=
  Quotient.map (permSix s) (fun _ _ h => related_perm s h)

theorem move_mk (s : FourPerm) (q : Six K) :
    moveClass s (diagClass q) = diagClass (permSix s q) := rfl

theorem move_one (z : Classes K) : moveClass 1 z = z := by
  induction z using Quotient.inductionOn with
  | _ q => exact congrArg diagClass (permSix_one q)

-- Relabelling reads the old entries at the images of the indices.
theorem move_mul (s u : FourPerm) (z : Classes K) :
    moveClass u (moveClass s z) = moveClass (s*u) z := by
  induction z using Quotient.inductionOn with
  | _ q => exact congrArg diagClass (permSix_mul s u q)

theorem move_inv (s : FourPerm) (z : Classes K) :
    moveClass s⁻¹ (moveClass s z) = z := by rw [move_mul,mul_inv_cancel,move_one]

def diagPerm (s : FourPerm) : Equiv.Perm (Classes K) where
  toFun := moveClass s
  invFun := moveClass s⁻¹
  left_inv := move_inv s
  right_inv z := by rw [move_mul,inv_mul_cancel,move_one]

theorem move_bijective (s : FourPerm) : Function.Bijective (moveClass (K := K) s) :=
  (diagPerm s).bijective

abbrev InvariantClasses (K : Type*) [Field K] (s : FourPerm) :=
  {z : Classes K // moveClass s z = z}

theorem invariant_conjugate (s u : FourPerm) (z : Classes K) :
    moveClass s z = z ↔ moveClass (u⁻¹*s*u) (moveClass u z) = moveClass u z := by
  rw [move_mul,← mul_assoc,mul_inv_cancel_left,← move_mul,(move_bijective u).1.eq_iff]

def transportFixed (s u : FourPerm) :
    InvariantClasses K s ≃ InvariantClasses K (u⁻¹*s*u) :=
  Equiv.subtypeEquiv (diagPerm u) (invariant_conjugate s u)

theorem move_size (s : FourPerm) (z : Classes K) :
    (classSupport (moveClass s z)).card = (classSupport z).card := by
  induction z using Quotient.inductionOn with
  | _ q =>
    change (positions (permSix s q)).card = (positions q).card
    rw [← weight_mk,← weight_mk,← perm_class]

theorem invariant_criterion (s : FourPerm) (q : Six K) :
    moveClass s (diagClass q) = diagClass q ↔ ∃ g : Scales K, applyTuple (s,g) q = q :=
  diag_eq _ _

#print axioms diag_eq
#print axioms move_mk
#print axioms move_one
#print axioms move_mul
#print axioms move_inv
#print axioms move_bijective
#print axioms invariant_conjugate
#print axioms move_size
#print axioms invariant_criterion

end ChebyshevLocal
