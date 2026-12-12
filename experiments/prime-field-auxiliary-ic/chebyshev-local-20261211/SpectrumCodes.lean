import ClassDistributions

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

-- A row records weight, the coefficient of the size and the exponent of t.
abbrev SizeCode := ℕ × ℕ × ℕ

def kleinRows : List SizeCode :=
  [(0,1,0),(1,2,1),(2,1,2),(2,4,2),(3,2,3),(3,4,3),
   (4,1,3),(4,4,4),(5,2,4),(6,1,4)]

def matchingRows (fullSplit : Bool) : List SizeCode :=
  [(0,1,0),(1,2,1),(1,4,1),(2,1,2),(2,2,2),(2,4,2),(2,8,2),(3,4,3),
   (4,1,3),(4,2,3),(4,4,4),(4,8,4),(5,2,4),(5,4,4),(6,1,4)] ++
    if fullSplit then [(6,2,4)] else []

def maskRow (S : EdgeSet) (m : ℕ) : SizeCode :=
  (S.card,kleinWidth S * m,S.card - orbitExponent S)

def permitsDouble (two three : Bool) (S : EdgeSet) :=
  ¬ balancedEdges S ∨ (completePairs S = 2 ∧ two = true) ∨ (completePairs S = 3 ∧ three = true)

instance (two three : Bool) (S : EdgeSet) : Decidable (permitsDouble two three S) := by
  unfold permitsDouble
  infer_instance

def matchingRowsAt (two three : Bool) (S : EdgeSet) : Finset SizeCode :=
  (if balancedEdges S then {maskRow S 1} else ∅) ∪
    (if permitsDouble two three S then {maskRow S 2} else ∅)

set_option maxHeartbeats 4000000 in
theorem klein_codes :
    univ.image (fun w : Pattern6 => maskRow (bitSet w) 1) = kleinRows.toFinset := by
  decide +kernel

-- The union is independent of the two-complete-pair flag.
set_option maxHeartbeats 8000000 in
theorem matching_codes (two three : Bool) :
    univ.biUnion (fun w : Pattern6 => matchingRowsAt two three (bitSet w)) =
      (matchingRows three).toFinset := by
  cases two <;> cases three <;> decide +kernel

theorem complete_bounds (S : EdgeSet) :
    completePairs S ≤ 3 ∧ completePairs S ≤ S.card := by
  obtain ⟨w,rfl⟩ := maskEquiv.surjective S
  change completePairs (bitSet w) ≤ 3 ∧ completePairs (bitSet w) ≤ (bitSet w).card
  revert w
  decide +kernel

#print axioms klein_codes
#print axioms matching_codes
#print axioms complete_bounds

end ChebyshevLocal
