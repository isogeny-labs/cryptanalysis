import Std

namespace Filtered
open Lean.Grind
variable {K : Type} [CommRing K]

-- A row is stored with its greatest nonzero column. The list used in an
-- actual combination contains only the selected, nonzero scaled rows.
structure Row (K : Type) where
  pivot : Nat
  val : Nat → K

def total (xs : List (Row K)) (j : Nat) : K := (xs.map (fun r => r.val j)).sum

def valid (r : Row K) : Prop :=
  r.val r.pivot ≠ 0 ∧ ∀ j, r.pivot < j → r.val j = 0

theorem above (xs : List (Row K)) (j : Nat)
    (ok : ∀ r ∈ xs, valid r) (h : ∀ r ∈ xs, r.pivot < j) :
    total xs j = 0 := by
  induction xs with
  | nil => rfl
  | cons x xs ih =>
    simp only [List.forall_mem_cons] at ok h
    change x.val j + total xs j = 0
    rw [ok.1.2 j h.1, ih ok.2 h.2]
    grind

theorem leading (x : Row K) (xs : List (Row K))
    (ok : ∀ r ∈ x::xs, valid r) (h : ∀ r ∈ xs, r.pivot < x.pivot) :
    total (x::xs) x.pivot ≠ 0 := by
  simp only [List.forall_mem_cons] at ok
  change x.val x.pivot + total xs x.pivot ≠ 0
  rw [above xs _ ok.2 h]
  have := ok.1.1
  grind

-- If the combination is supported through degree d, every selected row
-- already lies in that filtration step, including in a block of equal degrees.
theorem bounded (weight : Nat → Nat) (mono : ∀ i j, i ≤ j → weight i ≤ weight j)
    (x : Row K) (xs : List (Row K))
    (ok : ∀ r ∈ x::xs, valid r) (h : ∀ r ∈ xs, r.pivot < x.pivot)
    (d : Nat) (cut : ∀ j, d < weight j → total (x::xs) j = 0) :
    ∀ r ∈ x::xs, weight r.pivot ≤ d := by
  have top : weight x.pivot ≤ d :=
    Nat.le_of_not_gt (fun gt => leading x xs ok h (cut _ gt))
  simp only [List.forall_mem_cons]
  exact ⟨top, fun r hr => Nat.le_trans (mono _ _ (Nat.le_of_lt (h r hr))) top⟩

end Filtered
#print axioms Filtered.above
#print axioms Filtered.leading
#print axioms Filtered.bounded
