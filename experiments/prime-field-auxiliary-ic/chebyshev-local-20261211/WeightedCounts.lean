import WeightedSolutions

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Function Equiv
variable {I : Type*} (σ : Perm I)
variable [Fintype I] (w : I → Kˣ)

def allGood : Prop := ∀ c, cycleWeight σ w c = 1
def goodCount := Nat.card (GoodCycle σ w)
abbrev FullFixed := {v : I → K // weightedFixed σ w v ∧ ∀ i, v i ≠ 0}

theorem full_requires_good (v : FullFixed σ w) : allGood σ w := by
  intro c
  by_contra h
  exact v.property.2 c.out (bad_seed σ w v.property.1 c h)

theorem spread_nonzero (a : GoodCycle σ w → Kˣ) (h : allGood σ w) (i : I) :
    spread σ w (fun c => ↑(a c)) i ≠ 0 := by
  rw [spread,seed,dite_eq_left (h _)]
  exact div_ne_zero (Units.ne_zero _) (Units.ne_zero _)

def fullParameters (h : allGood σ w) : FullFixed σ w ≃ (GoodCycle σ w → Kˣ) where
  toFun v c := Units.mk0 (v.val c.val.out) (v.property.2 _)
  invFun a := ⟨spread σ w (fun c => ↑(a c)),spread_fixed _ _ _,spread_nonzero σ w a h⟩
  left_inv v := by
    apply Subtype.ext
    exact congrArg (fun b : FixedVectors σ w => b.val)
      ((fixedParameters σ w).left_inv ⟨v.val,v.property.1⟩)
  right_inv a := by
    funext c
    apply Units.ext
    change spread σ w (fun z => ↑(a z)) c.val.out = ↑(a c)
    rw [spread_out,seed,dite_eq_left c.property]

theorem bad_full_empty (h : ¬ allGood σ w) : Nat.card (FullFixed σ w) = 0 := by
  let _ : IsEmpty (FullFixed σ w) := ⟨fun v => h (full_requires_good σ w v)⟩
  simp

variable [Fintype K]

theorem weighted_count : Nat.card (FixedVectors σ w) = (Fintype.card K)^goodCount σ w := by
  rw [Nat.card_congr (fixedParameters σ w),Nat.card_fun,Nat.card_eq_fintype_card (α := K)]
  rfl

theorem weighted_full_count :
    Nat.card (FullFixed σ w) =
      if allGood σ w then (Fintype.card K-1)^goodCount σ w else 0 := by
  split
  next h =>
    rw [Nat.card_congr (fullParameters σ w h),Nat.card_fun,Nat.card_units,
      Nat.card_eq_fintype_card (α := K)]
    rfl
  next h => exact bad_full_empty σ w h

#print axioms fullParameters
#print axioms full_requires_good
#print axioms spread_nonzero
#print axioms bad_full_empty
#print axioms weighted_count
#print axioms weighted_full_count

end ChebyshevLocal
