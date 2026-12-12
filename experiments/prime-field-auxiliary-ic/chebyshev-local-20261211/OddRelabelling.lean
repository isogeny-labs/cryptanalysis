import EvenPolynomial

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Equiv.Perm

def forgetLabels : Classes K → JointClasses K :=
  Quotient.lift jointClass (fun _ _ h => related_class h)

theorem forget_move (s : FourPerm) (x : Classes K) :
    forgetLabels (moveClass s x) = forgetLabels x := by
  induction x using Quotient.inductionOn with
  | _ q => exact (perm_class s q).symm

def forgetEven : EvenClasses K → JointClasses K :=
  Quotient.lift forgetLabels (by
    rintro x _ ⟨s,rfl⟩
    exact (forget_move s.val x).symm)

theorem forget_vector (q : Six K) :
    forgetEven (evenClass (diagClass q)) = jointClass q := rfl

theorem forget_surjective : Function.Surjective (forgetEven (K := K)) := by
  intro z
  induction z using Quotient.inductionOn with
  | _ q => exact ⟨evenClass (diagClass q),rfl⟩

theorem forget_weight (a : EvenClasses K) : classWeight (forgetEven a) = evenWeight a := by
  induction a using Quotient.inductionOn with
  | _ x =>
    induction x using Quotient.inductionOn with
    | _ q => exact weight_mk q

theorem forget_eq (x y : Classes K) :
    forgetLabels x = forgetLabels y ↔ ∃ s : FourPerm, moveClass s x = y := by
  induction x using Quotient.inductionOn with
  | _ q =>
    induction y using Quotient.inductionOn with
    | _ r =>
      change jointClass q = jointClass r ↔ ∃ s, moveClass s (diagClass q) = diagClass r
      simp only [joint_eq,jointOrbit,move_mk,diag_eq]

-- The image in the even quotient depends only on the sign of the relabelling.
theorem equal_sign_move {s u : FourPerm} (h : sign s = sign u) (x : Classes K) :
    evenClass (moveClass s x) = evenClass (moveClass u x) := by
  have he : s⁻¹ * u ∈ evenSubgroup := by
    rw [even_mem,map_mul,map_inv,h,inv_mul_cancel]
  rw [even_eq]
  refine ⟨⟨s⁻¹*u,he⟩,?_⟩
  change moveClass (s⁻¹*u) (moveClass s x) = _
  rw [move_mul,mul_inv_cancel_left]

def oddSwap : FourPerm := Equiv.swap 0 1

theorem odd_sign : sign oddSwap = -1 := sign_swap (by decide : (0 : Idx) ≠ 1)

def oddFlip : EvenClasses K → EvenClasses K :=
  Quotient.lift (fun x => evenClass (moveClass oddSwap x)) (by
    rintro x _ ⟨s,rfl⟩
    rw [move_mul]
    apply equal_sign_move
    rw [map_mul,(even_mem _).mp s.property,one_mul])

theorem odd_action {s : FourPerm} (h : sign s = -1) (x : Classes K) :
    evenClass (moveClass s x) = oddFlip (evenClass x) :=
  equal_sign_move (h.trans odd_sign.symm) x

theorem odd_involution (a : EvenClasses K) : oddFlip (oddFlip a) = a := by
  induction a using Quotient.inductionOn with
  | _ x =>
    change evenClass (moveClass oddSwap (moveClass oddSwap x)) = evenClass x
    rw [move_mul]
    exact even_invariant ⟨oddSwap * oddSwap,by rw [even_mem,map_mul,odd_sign,neg_mul_neg,one_mul]⟩ x

theorem odd_forget (a : EvenClasses K) : forgetEven (oddFlip a) = forgetEven a := by
  induction a using Quotient.inductionOn with
  | _ x => exact forget_move oddSwap x

theorem forget_fiber_iff (a b : EvenClasses K) :
    forgetEven b = forgetEven a ↔ b = a ∨ b = oddFlip a := by
  constructor
  · induction a using Quotient.inductionOn with
    | _ x =>
      induction b using Quotient.inductionOn with
      | _ y =>
        intro h
        obtain ⟨s,rfl⟩ := (forget_eq x y).mp h.symm
        rcases Int.units_eq_one_or (sign s) with he | ho
        · exact Or.inl (even_invariant ⟨s,he⟩ x)
        · exact Or.inr (odd_action ho x)
  · rintro (rfl|rfl)
    · rfl
    · exact odd_forget _

def oddFixes (x : Classes K) : Prop := ∃ s : FourPerm, sign s = -1 ∧ moveClass s x = x

theorem odd_fixed_iff (x : Classes K) : oddFlip (evenClass x) = evenClass x ↔ oddFixes x := by
  constructor
  · intro h
    obtain ⟨u,hu⟩ := (even_eq (moveClass oddSwap x) x).mp h
    exact ⟨oddSwap*u.val,by rw [map_mul,odd_sign,(even_mem _).mp u.property,mul_one],
      (move_mul _ _ _).symm.trans hu⟩
  · rintro ⟨s,hs,hx⟩
    rw [← odd_action hs,hx]

theorem odd_vector_iff (q : Six K) :
    oddFixes (diagClass q) ↔
      ∃ s : FourPerm, sign s = -1 ∧ ∃ g : Scales K, rescale g (permSix s q) = q := by
  simp only [oddFixes,move_mk,diag_eq,related]

#print axioms forget_move
#print axioms forget_vector
#print axioms forget_surjective
#print axioms forget_weight
#print axioms forget_eq
#print axioms equal_sign_move
#print axioms odd_sign
#print axioms odd_action
#print axioms odd_involution
#print axioms odd_forget
#print axioms forget_fiber_iff
#print axioms odd_fixed_iff
#print axioms odd_vector_iff

end ChebyshevLocal
