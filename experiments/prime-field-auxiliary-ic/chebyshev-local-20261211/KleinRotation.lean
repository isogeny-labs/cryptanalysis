import KleinPolynomial

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- The vertex cycle (1 2 3) fixes zero.
def turn : FourPerm := Equiv.swap 1 2 * Equiv.swap 2 3

theorem turn_even : turn ∈ evenSubgroup := by
  rw [even_row_iff]
  exact Or.inr (Or.inr (by decide +kernel))

theorem turn_cube : turn * turn * turn = 1 := by
  rw [Equiv.ext_iff]
  decide +kernel

theorem turn_normalizes (s : FourPerm) (h : keepsPairs s) :
    keepsPairs (turn⁻¹ * (s * turn)) := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  have key : ∀ i, keepsPairs (vertexIndex i) →
      keepsPairs (turn⁻¹ * (vertexIndex i * turn)) := by decide +kernel
  exact key i h

theorem turn_cosets (s : FourPerm) (h : s ∈ evenSubgroup) :
    keepsPairs s ∨ keepsPairs (turn⁻¹ * s) ∨ keepsPairs ((turn*turn)⁻¹ * s) := by
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  rw [even_row_iff,evenRow] at h
  have key : ∀ i, (vertexRow (vertexIndex i) = 0 ∨ vertexRow (vertexIndex i) = 2 ∨
      vertexRow (vertexIndex i) = 3) →
      keepsPairs (vertexIndex i) ∨ keepsPairs (turn⁻¹ * vertexIndex i) ∨
        keepsPairs ((turn*turn)⁻¹ * vertexIndex i) := by decide +kernel
  exact key i h

def forgetKlein : KleinClasses K → EvenClasses K :=
  Quotient.lift evenClass (by
    rintro x _ ⟨s,rfl⟩
    exact (even_invariant ⟨s.val,klein_even s.property⟩ x).symm)

theorem forget_klein_surjective : Function.Surjective (forgetKlein (K := K)) := by
  intro a
  induction a using Quotient.inductionOn with
  | _ x => exact ⟨kleinClass x,rfl⟩

theorem forget_klein_weight (a : KleinClasses K) :
    evenWeight (forgetKlein a) = kleinWeight a := by
  induction a using Quotient.inductionOn with
  | _ x => rfl

theorem klein_coset_move {s u : FourPerm} (h : keepsPairs (s⁻¹*u)) (x : Classes K) :
    kleinClass (moveClass s x) = kleinClass (moveClass u x) := by
  apply (klein_eq _ _).mpr
  refine ⟨⟨s⁻¹*u,h⟩,?_⟩
  change moveClass (s⁻¹*u) (moveClass s x) = _
  rw [move_mul,mul_inv_cancel_left]

def rotateKlein : KleinClasses K → KleinClasses K :=
  Quotient.lift (fun x => kleinClass (moveClass turn x)) (by
    rintro x _ ⟨s,rfl⟩
    rw [move_mul]
    exact klein_coset_move (turn_normalizes s.val s.property) x)

theorem rotate_klein_cube (a : KleinClasses K) :
    rotateKlein (rotateKlein (rotateKlein a)) = a := by
  induction a using Quotient.inductionOn with
  | _ x =>
    change kleinClass (moveClass turn (moveClass turn (moveClass turn x))) = kleinClass x
    rw [move_mul turn turn,move_mul,← mul_assoc,turn_cube,move_one]

theorem rotate_klein_forget (a : KleinClasses K) :
    forgetKlein (rotateKlein a) = forgetKlein a := by
  induction a using Quotient.inductionOn with
  | _ x => exact even_invariant ⟨turn,turn_even⟩ x

theorem klein_fiber_iff (a b : KleinClasses K) :
    forgetKlein b = forgetKlein a ↔
      b = a ∨ b = rotateKlein a ∨ b = rotateKlein (rotateKlein a) := by
  constructor
  · induction a using Quotient.inductionOn with
    | _ x =>
      induction b using Quotient.inductionOn with
      | _ y =>
        intro h
        obtain ⟨s,rfl⟩ := (even_eq x y).mp h.symm
        rcases turn_cosets s.val s.property with he|he|he
        · exact Or.inl (klein_invariant ⟨s.val,he⟩ x)
        · exact Or.inr (Or.inl (klein_coset_move he x).symm)
        · right; right
          change kleinClass (moveClass s.val x) = kleinClass (moveClass turn (moveClass turn x))
          rw [move_mul]
          exact (klein_coset_move he x).symm
  · rintro (rfl|rfl|rfl) <;> simp only [rotate_klein_forget]

def kleinMultiplicity (a : EvenClasses K) := Nat.card {b // forgetKlein b = a}

theorem rotate_distinct (a : KleinClasses K) (h : rotateKlein a ≠ a) :
    rotateKlein (rotateKlein a) ≠ a ∧ rotateKlein (rotateKlein a) ≠ rotateKlein a := by
  have hn : rotateKlein (rotateKlein a) ≠ a := by
    intro he
    exact h ((congrArg rotateKlein he).symm.trans (rotate_klein_cube a))
  refine ⟨hn,fun he => ?_⟩
  exact hn ((congrArg rotateKlein he).symm.trans (rotate_klein_cube a))

theorem klein_multiplicity (a : KleinClasses K) :
    kleinMultiplicity (forgetKlein a) = if rotateKlein a = a then 1 else 3 := by
  let S : Finset (KleinClasses K) := {a,rotateKlein a,rotateKlein (rotateKlein a)}
  have he : {b // forgetKlein b = forgetKlein a} ≃ ↥S := by
    apply Equiv.subtypeEquivRight
    intro b
    simp only [S,klein_fiber_iff,mem_insert,mem_singleton]
  rw [kleinMultiplicity,Nat.card_congr he,Nat.card_eq_fintype_card,Fintype.card_coe]
  by_cases h : rotateKlein a = a
  · simp [S,h]
  · obtain ⟨hi,hj⟩ := rotate_distinct a h
    simp [S,h,Ne.symm h,Ne.symm hi,Ne.symm hj]

theorem klein_one_or_three (a : EvenClasses K) :
    kleinMultiplicity a = 1 ∨ kleinMultiplicity a = 3 := by
  obtain ⟨b,rfl⟩ := forget_klein_surjective a
  rw [klein_multiplicity]
  split <;> simp

#print axioms turn_even
#print axioms turn_cube
#print axioms turn_normalizes
#print axioms turn_cosets
#print axioms forget_klein_surjective
#print axioms forget_klein_weight
#print axioms klein_coset_move
#print axioms rotate_klein_cube
#print axioms rotate_klein_forget
#print axioms klein_fiber_iff
#print axioms rotate_distinct
#print axioms klein_multiplicity
#print axioms klein_one_or_three

end ChebyshevLocal
