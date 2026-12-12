import EvenClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

abbrev EvenFiber (a : EvenClasses K) := {x : Classes K // evenClass x = a}

def evenStabilizer (x : Classes K) :=
  Nat.card {s : EvenPerm // moveClass s.val x = x}

def evenImage (x : Classes K) (s : EvenPerm) : EvenFiber (evenClass x) :=
  ⟨moveClass s.val x,even_invariant s x⟩

-- Translate the stabilizer of y onto the set of permutations taking x to y.
theorem even_image_fiber (x : Classes K) (y : EvenFiber (evenClass x)) :
    Nat.card {s : EvenPerm // evenImage x s = y} = evenStabilizer y.val := by
  obtain ⟨u,hu⟩ := (even_eq x y.val).mp y.property.symm
  symm
  apply Nat.card_congr
  apply Equiv.subtypeEquiv (Equiv.mulLeft u)
  intro s
  rw [Subtype.ext_iff]
  change moveClass s.val y.val = y.val ↔ moveClass (u.val * s.val) x = y.val
  rw [← move_mul,hu]

variable [Fintype K]

theorem even_mass (a : EvenClasses K) :
    ∑ y : EvenFiber a, evenStabilizer y.val = 12 := by
  induction a using Quotient.inductionOn with
  | _ x =>
    change ∑ y : EvenFiber (evenClass x), evenStabilizer y.val = 12
    have h := Fintype.sum_fiberwise (evenImage x) (fun _ => (1 : ℕ))
    simp only [sum_const,card_univ,smul_eq_mul,mul_one,even_card] at h
    simp only [← even_image_fiber,Nat.card_eq_fintype_card]
    exact h

variable {M : Type*} [AddCommMonoid M]

theorem even_swap (f : EvenClasses K → M) :
    ∑ s : EvenPerm, ∑ z : InvariantClasses K s.val, f (evenClass z.val) =
      ∑ x : Classes K, evenStabilizer x • f (evenClass x) := by
  have he (s : EvenPerm) :
      ∑ z : InvariantClasses K s.val, f (evenClass z.val) =
      ∑ x : Classes K, if moveClass s.val x = x then f (evenClass x) else 0 := by
    rw [← sum_filter]
    exact (sum_subtype _ (by simp) (fun x => f (evenClass x))).symm
  simp_rw [he]
  rw [sum_comm]
  apply sum_congr rfl
  intro x _
  rw [← sum_filter,sum_const,evenStabilizer,Nat.card_eq_fintype_card,Fintype.card_subtype]

theorem even_burnside (f : EvenClasses K → M) :
    ∑ s : EvenPerm, ∑ z : InvariantClasses K s.val, f (evenClass z.val) =
      12 • ∑ a : EvenClasses K, f a := by
  rw [even_swap,← Fintype.sum_fiberwise (evenClass (K := K)),smul_sum]
  apply sum_congr rfl
  intro a _
  have he (y : EvenFiber a) :
      evenStabilizer y.val • f (evenClass y.val) = evenStabilizer y.val • f a := by
    rw [y.property]
  simp only [he,← sum_smul,even_mass]

theorem even_vector_burnside (f : EvenClasses K → M) :
    ∑ s : EvenPerm, ∑ g : Scales K, ∑ q : TupleFixed (s.val,g),
      f (evenClass (diagClass q.val)) =
      (12 * (Fintype.card K-1)^5) • ∑ a : EvenClasses K, f a := by
  have h (s : EvenPerm) := scale_burnside s.val (fun x => f (evenClass x))
  simp only [h,← smul_sum,even_burnside,smul_smul]
  rw [mul_comm]

#print axioms even_image_fiber
#print axioms even_mass
#print axioms even_swap
#print axioms even_burnside
#print axioms even_vector_burnside

end ChebyshevLocal
