import LiftAdjacency

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

abbrev PairNeighbors (p : Kˣ × Kˣ) := {q // q ≠ p ∧ shareCoord p q}

abbrev OtherUnit (a : Kˣ) := {b : Kˣ // b ≠ a}

def keepFirst (p : Kˣ × Kˣ) (b : OtherUnit p.2) : PairNeighbors p :=
  ⟨(p.1,b.val),fun he => b.property (congrArg Prod.snd he),Or.inl rfl⟩

def keepSecond (p : Kˣ × Kˣ) (a : OtherUnit p.1) : PairNeighbors p :=
  ⟨(a.val,p.2),fun he => a.property (congrArg Prod.fst he),Or.inr (Or.inl rfl)⟩

def keepProduct (p : Kˣ × Kˣ) (a : OtherUnit p.1) : PairNeighbors p :=
  ⟨(a.val,a.val⁻¹*(p.1*p.2)),fun he => a.property (congrArg Prod.fst he),
    Or.inr (Or.inr (mul_inv_cancel_left _ _).symm)⟩

def neighborMap (p : Kˣ × Kˣ) :
    OtherUnit p.2 ⊕ OtherUnit p.1 ⊕ OtherUnit p.1 → PairNeighbors p :=
  Sum.elim (keepFirst p) (Sum.elim (keepSecond p) (keepProduct p))

theorem neighbor_bijective (p : Kˣ × Kˣ) : Function.Bijective (neighborMap p) := by
  have hs (a : OtherUnit p.1) : a.val⁻¹*(p.1*p.2) ≠ p.2 := by
    intro he
    have ht := congrArg (fun b => a.val*b) he
    dsimp at ht
    rw [mul_inv_cancel_left,mul_left_inj] at ht
    exact a.property ht.symm
  constructor
  · rintro (a|a|a) (b|b|b) he
    all_goals
      have hx := congrArg (fun u : PairNeighbors p => u.val.1) he
      have hy := congrArg (fun u : PairNeighbors p => u.val.2) he
      simp only [neighborMap,Sum.elim_inl,Sum.elim_inr,keepFirst,keepSecond,keepProduct] at hx hy
    · rw [show a = b from Subtype.ext hy]
    · exact (b.property hx.symm).elim
    · exact (b.property hx.symm).elim
    · exact (a.property hx).elim
    · rw [show a = b from Subtype.ext hx]
    · exact (hs b hy.symm).elim
    · exact (a.property hx).elim
    · exact (hs a hy).elim
    · rw [show a = b from Subtype.ext hx]
  · rintro ⟨q,hq,he⟩
    rcases he with ha|hb|hc
    · have hne : q.2 ≠ p.2 := fun e => hq (Prod.ext ha.symm e)
      exact ⟨.inl ⟨q.2,hne⟩,Subtype.ext (Prod.ext ha rfl)⟩
    · have hne : q.1 ≠ p.1 := fun e => hq (Prod.ext e hb.symm)
      exact ⟨.inr (.inl ⟨q.1,hne⟩),Subtype.ext (Prod.ext rfl hb)⟩
    · have hne : q.1 ≠ p.1 := fun e => (unique_match hq.symm).2.1 ⟨e.symm,hc⟩
      have heq : q.1⁻¹*(p.1*p.2) = q.2 := by rw [hc,inv_mul_cancel_left]
      exact ⟨.inr (.inr ⟨q.1,hne⟩),Subtype.ext (Prod.ext rfl heq)⟩

abbrev LiftNeighbors (x : OrientedLift K h) :=
  {y : OrientedLift K h // y ≠ x ∧ (jointInverters x.val y.val).Nonempty}

def neighborChart (x : OrientedLift K h) : LiftNeighbors x ≃ PairNeighbors (liftPair x) :=
  Equiv.subtypeEquiv (liftChart K ((six_exists x.val).mp x.property).1) fun y => by
    change y ≠ x ∧ _ ↔ liftPair y ≠ liftPair x ∧ _
    rw [lift_adjacency,ne_eq,ne_eq,lift_pair_injective.eq_iff]
    rfl

#print axioms neighbor_bijective

end Effective
end ChebyshevLocal
