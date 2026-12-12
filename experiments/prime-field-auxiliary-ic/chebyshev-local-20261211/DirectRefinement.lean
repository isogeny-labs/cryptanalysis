import KleinReflection

namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def directRefinement [DecidableEq K] (q : Six K) : ℕ :=
  (if directSplit q then 2 else 1) * directKlein q

def refinesTo (m : ℕ) (q : Six K) := jointMultiplicity (jointClass q) = m

variable [Fintype K]

theorem refinement_vector (q : Six K) :
    jointMultiplicity (jointClass q) = parityCount (jointClass q) * kleinMultiplicity (evenOf q) :=
  refinement_product (evenOf q)

theorem direct_refinement [DecidableEq K] (q : Six K) :
    directRefinement q = jointMultiplicity (jointClass q) := by
  rw [directRefinement,refinement_vector,direct_klein]
  congr 1
  split
  next h => exact ((direct_split_iff q).mp h).symm
  next h => exact ((parity_cases _).resolve_right (mt (direct_split_iff q).mpr h)).symm

theorem refinement_two (q : Six K) :
    refinesTo 2 q ↔ inSplit q ∧ staysKlein q := by
  rw [refinesTo,refinement_vector,inSplit,splitsOrbit,staysKlein]
  rcases parity_cases (jointClass q) with h|h <;>
    rcases klein_one_or_three (evenOf q) with g|g <;> simp [h,g]

theorem refinement_stays (q : Six K) :
    staysKlein q ↔ refinesTo 1 q ∨ refinesTo 2 q := by
  simp only [staysKlein,refinesTo,refinement_vector]
  rcases parity_cases (jointClass q) with h|h <;>
    rcases klein_one_or_three (evenOf q) with g|g <;> simp [h,g]

theorem refinement_splits (q : Six K) :
    inSplit q ↔ refinesTo 2 q ∨ refinesTo 6 q := by
  simp only [inSplit,splitsOrbit,refinesTo,refinement_vector]
  rcases parity_cases (jointClass q) with h|h <;>
    rcases klein_one_or_three (evenOf q) with g|g <;> simp [h,g]

theorem refinement_triples (q : Six K) :
    triplesKlein q ↔ refinesTo 3 q ∨ refinesTo 6 q := by
  simp only [triplesKlein,refinesTo,refinement_vector]
  rcases parity_cases (jointClass q) with h|h <;>
    rcases klein_one_or_three (evenOf q) with g|g <;> simp [h,g]

#print axioms refinement_vector
#print axioms direct_refinement
#print axioms refinement_two
#print axioms refinement_stays
#print axioms refinement_splits
#print axioms refinement_triples

end ChebyshevLocal
