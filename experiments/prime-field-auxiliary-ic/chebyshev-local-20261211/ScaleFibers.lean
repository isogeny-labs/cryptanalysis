import DiagonalPermutations

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def returnCount (s : FourPerm) (q : Six K) :=
  Nat.card {g : Scales K // applyTuple (s,g) q = q}

theorem diag_fiber (q : Six K) :
    Nat.card {r : Six K // diagClass r = diagClass q} = orbitSize q := by
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro r
  rw [eq_comm,diag_eq]

theorem return_none (s : FourPerm) (q : Six K)
    (h : moveClass s (diagClass q) ≠ diagClass q) : returnCount s q = 0 := by
  let _ : IsEmpty {g : Scales K // applyTuple (s,g) q = q} :=
    ⟨fun g => h ((invariant_criterion s q).mpr ⟨g.val,g.property⟩)⟩
  simp [returnCount]

variable [Fintype K]

theorem same_stabilizer {q r : Six K} (h : diagClass q = diagClass r) :
    stabilizerSize q = stabilizerSize r := by
  rw [stabilizer_size,stabilizer_size,related_support ((diag_eq q r).mp h)]

theorem return_some (s : FourPerm) (q : Six K)
    (h : moveClass s (diagClass q) = diagClass q) : returnCount s q = stabilizerSize q := by
  rw [move_mk] at h
  have hr := (diag_eq _ _).mp h
  rw [← same_stabilizer h,← stabilizer_fiber _ ⟨q,hr⟩]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro g
  rw [Subtype.ext_iff]
  rfl

variable {M : Type*} [AddCommMonoid M]

theorem scale_swap (s : FourPerm) (f : Classes K → M) :
    ∑ g : Scales K, ∑ q : TupleFixed (s,g), f (diagClass q.val) =
      ∑ q : Six K, returnCount s q • f (diagClass q) := by
  have h (g : Scales K) :
      ∑ q : TupleFixed (s,g), f (diagClass q.val) =
      ∑ q : Six K, if applyTuple (s,g) q = q then f (diagClass q) else 0 := by
    rw [← sum_filter]
    exact (sum_subtype _ (by simp) (fun q => f (diagClass q))).symm
  simp_rw [h]
  rw [sum_comm]
  apply sum_congr rfl
  intro q _
  rw [← sum_filter,sum_const,returnCount,Nat.card_eq_fintype_card,Fintype.card_subtype]

theorem class_contribution (s : FourPerm) (f : Classes K → M) (z : Classes K) :
    ∑ q : {q : Six K // diagClass q = z}, returnCount s q.val • f (diagClass q.val) =
      if moveClass s z = z then (Fintype.card K-1)^5 • f z else 0 := by
  induction z using Quotient.inductionOn with
  | _ q =>
    change ∑ r : {r : Six K // diagClass r = diagClass q},
      returnCount s r.val • f (diagClass r.val) =
      if moveClass s (diagClass q) = diagClass q then (Fintype.card K-1)^5 • f (diagClass q) else 0
    split
    next h =>
      have he (r : {r : Six K // diagClass r = diagClass q}) :
          returnCount s r.val • f (diagClass r.val) = stabilizerSize q • f (diagClass q) := by
        rw [return_some s r.val (by rw [r.property]; exact h),same_stabilizer r.property,r.property]
      simp only [he,sum_const,card_univ,← Nat.card_eq_fintype_card,diag_fiber,
        smul_smul,← orbit_stabilizer]
    next h =>
      apply sum_eq_zero
      intro r _
      rw [return_none s r.val (by rw [r.property]; exact h),zero_smul]

theorem scale_burnside (s : FourPerm) (f : Classes K → M) :
    ∑ g : Scales K, ∑ q : TupleFixed (s,g), f (diagClass q.val) =
      (Fintype.card K-1)^5 • ∑ z : InvariantClasses K s, f z.val := by
  rw [scale_swap,← Fintype.sum_fiberwise (diagClass (K := K)),smul_sum]
  simp only [class_contribution]
  rw [← sum_filter]
  exact sum_subtype _ (by simp) (fun z => (Fintype.card K-1)^5 • f z)

theorem nat_scale_burnside (s : FourPerm) (f : Classes K → ℕ) :
    ∑ g : Scales K, ∑ q : TupleFixed (s,g), f (diagClass q.val) =
      (Fintype.card K-1)^5 * ∑ z : InvariantClasses K s, f z.val := by
  rw [scale_burnside,smul_eq_mul]

#print axioms diag_fiber
#print axioms return_none
#print axioms same_stabilizer
#print axioms return_some
#print axioms scale_swap
#print axioms class_contribution
#print axioms scale_burnside
#print axioms nat_scale_burnside

end ChebyshevLocal
