import KleinSplitting

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def turnLift (i : Fin 4) : FourPerm :=
  turn * (![1,Equiv.swap 0 1 * Equiv.swap 2 3, Equiv.swap 0 2 * Equiv.swap 1 3,
    Equiv.swap 0 3 * Equiv.swap 1 2] : Fin 4 → FourPerm) i

theorem turn_lifts (s : FourPerm) : keepsPairs s ↔ ∃ i, turn * s = turnLift i := by
  rw [keeps_cases]
  constructor
  · rintro (rfl|rfl|rfl|rfl)
    · exact ⟨0,rfl⟩
    · exact ⟨1,rfl⟩
    · exact ⟨2,rfl⟩
    · exact ⟨3,rfl⟩
  · rintro ⟨i,hi⟩
    unfold turnLift at hi
    have he := mul_left_cancel hi
    subst s
    fin_cases i <;> simp

theorem turn_matching (i : Fin 4) : realizes (edgeIndex (turnLift i)) (permList 4) := by
  fin_cases i <;> decide +kernel

local instance (s : FourPerm) (S : EdgeSet) : Decidable (maskStable s S) := by
  unfold maskStable; infer_instance

def shortTurnMask (S : EdgeSet) := S.card = 0 ∨ (S.card = 3 ∧ completePairs S = 0)

set_option maxHeartbeats 4000000 in
theorem turn_masks (S : EdgeSet) :
    (∃ i, maskStable (turnLift i) S) ↔ shortTurnMask S ∨ S.card = 6 := by
  have h : ∀ w : Pattern6, (∃ i, maskStable (turnLift i) (bitSet w)) ↔
      (bitSet w).card = 0 ∨ ((bitSet w).card = 3 ∧ completePairs (bitSet w) = 0) ∨
        (bitSet w).card = 6 := by decide +kernel
  obtain ⟨w,rfl⟩ := maskEquiv.surjective S
  rw [shortTurnMask,or_assoc]
  exact h w

theorem short_turn_shapes (q : Six K) :
    shortTurnMask (positions q) ↔ q = 0 ∨ vectorShape q = 4 ∨ vectorShape q = 5 := by
  have h : ∀ w : Pattern6, ((bitSet w).card = 3 ∧ completePairs (bitSet w) = 0) ↔
      shape w = 4 ∨ shape w = 5 := by decide +kernel
  have he : (positions q).card = 0 ↔ q = 0 := by
    simp [positions,Finset.ext_iff,funext_iff]
  rw [shortTurnMask,he]
  simpa only [bits_set,vectorShape] using or_congr Iff.rfl (h (vectorBits q))

def turnProducts (q : Six K) : Prop :=
  ∃ c : Kˣ, ∀ i, opp q (permList 4 i) = ↑c * opp q i

def staysKlein (q : Six K) := kleinMultiplicity (evenOf q) = 1

theorem stays_lift (q : Six K) :
    staysKlein q ↔ ∃ i, moveClass (turnLift i) (diagClass q) = diagClass q := by
  let x := diagClass q
  change kleinMultiplicity (forgetKlein (kleinClass x)) = 1 ↔ _
  rw [klein_multiplicity]
  have h : (if rotateKlein (kleinClass x) = kleinClass x then (1 : ℕ) else 3) = 1 ↔
      kleinClass (moveClass turn x) = kleinClass x := by
    change _ ↔ rotateKlein (kleinClass x) = kleinClass x
    split <;> simp_all
  rw [h,klein_eq]
  constructor
  · rintro ⟨s,hs⟩
    obtain ⟨i,hi⟩ := (turn_lifts s.val).mp s.property
    rw [move_mul,hi] at hs
    exact ⟨i,hs⟩
  · rintro ⟨i,hi⟩
    let s := turn⁻¹ * turnLift i
    have he : turn * s = turnLift i := mul_inv_cancel_left _ _
    refine ⟨⟨s,(turn_lifts _).mpr ⟨i,he⟩⟩,?_⟩
    change moveClass s (moveClass turn x) = x
    rw [move_mul,he]
    exact hi

theorem stays_products (q : Six K) :
    staysKlein q ↔ (shortTurnMask (positions q) ∨ (positions q).card = 6) ∧ turnProducts q := by
  rw [stays_lift,← turn_masks,← exists_and_right]
  exact exists_congr fun i => fixed_products q (turn_matching i)

#print axioms turn_lifts
#print axioms turn_matching
#print axioms turn_masks
#print axioms short_turn_shapes
#print axioms stays_lift
#print axioms stays_products

end ChebyshevLocal
