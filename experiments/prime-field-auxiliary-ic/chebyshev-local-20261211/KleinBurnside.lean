import KleinGroup

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- Follow EvenClasses and EvenBurnside for the matching kernel.
def kleinRelated (x y : Classes K) : Prop := ∃ s : KleinPerm, moveClass s.val x = y

theorem klein_equivalence : Equivalence (kleinRelated (K := K)) := by
  refine ⟨fun z => ⟨1,move_one z⟩,?_,?_⟩
  · rintro x _ ⟨s,rfl⟩
    exact ⟨s⁻¹,move_inv s.val x⟩
  · rintro x _ _ ⟨s,rfl⟩ ⟨u,rfl⟩
    exact ⟨s*u,(move_mul s.val u.val x).symm⟩

def kleinSetoid (K : Type*) [Field K] : Setoid (Classes K) :=
  ⟨kleinRelated,klein_equivalence⟩

abbrev KleinClasses (K : Type*) [Field K] := Quotient (kleinSetoid K)

def kleinClass (x : Classes K) : KleinClasses K := Quotient.mk _ x

theorem klein_eq (x y : Classes K) : kleinClass x = kleinClass y ↔ kleinRelated x y :=
  Quotient.eq

theorem klein_vector_iff (q r : Six K) :
    kleinClass (diagClass q) = kleinClass (diagClass r) ↔
      ∃ s : FourPerm, keepsPairs s ∧ ∃ g : Scales K, rescale g (permSix s q) = r := by
  rw [klein_eq]
  constructor
  · rintro ⟨s,hs⟩
    rw [move_mk,diag_eq] at hs
    exact ⟨s.val,s.property,hs⟩
  · rintro ⟨s,h,g,hg⟩
    exact ⟨⟨s,h⟩,(diag_eq _ _).mpr ⟨g,hg⟩⟩

theorem klein_invariant (s : KleinPerm) (x : Classes K) :
    kleinClass (moveClass s.val x) = kleinClass x := ((klein_eq _ _).mpr ⟨s,rfl⟩).symm

def kleinWeight : KleinClasses K → ℕ :=
  Quotient.lift (fun x => (classSupport x).card) (by
    rintro x _ ⟨s,rfl⟩
    exact (move_size s.val x).symm)

theorem klein_weight_mk (x : Classes K) :
    kleinWeight (kleinClass x) = (classSupport x).card := rfl

abbrev KleinFiber (a : KleinClasses K) := {x : Classes K // kleinClass x = a}

def kleinStabilizer (x : Classes K) :=
  Nat.card {s : KleinPerm // moveClass s.val x = x}

def kleinImage (x : Classes K) (s : KleinPerm) : KleinFiber (kleinClass x) :=
  ⟨moveClass s.val x,klein_invariant s x⟩

-- Translate the stabilizer of y onto the set of permutations taking x to y.
theorem klein_image_fiber (x : Classes K) (y : KleinFiber (kleinClass x)) :
    Nat.card {s : KleinPerm // kleinImage x s = y} = kleinStabilizer y.val := by
  obtain ⟨u,hu⟩ := (klein_eq x y.val).mp y.property.symm
  symm
  apply Nat.card_congr
  apply Equiv.subtypeEquiv (Equiv.mulLeft u)
  intro s
  rw [Subtype.ext_iff]
  change moveClass s.val y.val = y.val ↔ moveClass (u.val * s.val) x = y.val
  rw [← move_mul,hu]

variable [Fintype K]

theorem klein_mass (a : KleinClasses K) :
    ∑ y : KleinFiber a, kleinStabilizer y.val = 4 := by
  induction a using Quotient.inductionOn with
  | _ x =>
    change ∑ y : KleinFiber (kleinClass x), kleinStabilizer y.val = 4
    have h := Fintype.sum_fiberwise (kleinImage x) (fun _ => (1 : ℕ))
    simp only [sum_const,card_univ,smul_eq_mul,mul_one,klein_card] at h
    simp only [← klein_image_fiber,Nat.card_eq_fintype_card]
    exact h

variable {M : Type*} [AddCommMonoid M]

theorem klein_swap (f : KleinClasses K → M) :
    ∑ s : KleinPerm, ∑ z : InvariantClasses K s.val, f (kleinClass z.val) =
      ∑ x : Classes K, kleinStabilizer x • f (kleinClass x) := by
  have he (s : KleinPerm) :
      ∑ z : InvariantClasses K s.val, f (kleinClass z.val) =
      ∑ x : Classes K, if moveClass s.val x = x then f (kleinClass x) else 0 := by
    rw [← sum_filter]
    exact (sum_subtype _ (by simp) (fun x => f (kleinClass x))).symm
  simp_rw [he]
  rw [sum_comm]
  apply sum_congr rfl
  intro x _
  rw [← sum_filter,sum_const,kleinStabilizer,Nat.card_eq_fintype_card,Fintype.card_subtype]

theorem klein_burnside (f : KleinClasses K → M) :
    ∑ s : KleinPerm, ∑ z : InvariantClasses K s.val, f (kleinClass z.val) =
      4 • ∑ a : KleinClasses K, f a := by
  rw [klein_swap,← Fintype.sum_fiberwise (kleinClass (K := K)),smul_sum]
  apply sum_congr rfl
  intro a _
  have he (y : KleinFiber a) :
      kleinStabilizer y.val • f (kleinClass y.val) = kleinStabilizer y.val • f a := by
    rw [y.property]
  simp only [he,← sum_smul,klein_mass]

theorem klein_vector_burnside (f : KleinClasses K → M) :
    ∑ s : KleinPerm, ∑ g : Scales K, ∑ q : TupleFixed (s.val,g),
      f (kleinClass (diagClass q.val)) =
      (4 * (Fintype.card K-1)^5) • ∑ a : KleinClasses K, f a := by
  have h (s : KleinPerm) := scale_burnside s.val (fun x => f (kleinClass x))
  simp only [h,← smul_sum,klein_burnside,smul_smul]
  rw [mul_comm]

#print axioms klein_equivalence
#print axioms klein_eq
#print axioms klein_vector_iff
#print axioms klein_invariant
#print axioms klein_weight_mk
#print axioms klein_image_fiber
#print axioms klein_mass
#print axioms klein_swap
#print axioms klein_burnside
#print axioms klein_vector_burnside

end ChebyshevLocal
