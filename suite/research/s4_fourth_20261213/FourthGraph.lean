namespace FourthGraph

-- Any number of quadratic graph coordinates substitutes into degree 2j.
theorem floorBound (plain graph : Nat → Prop) (d g : Nat)
    (old : ∀ i, plain i ↔ d ≤ i) (new : ∀ i, graph i ↔ g ≤ i)
    (substitute : ∀ i, graph i → plain (2*i)) :
    (d+1)/2 + 1 ≤ g+1 := by
  have h := (old _).mp (substitute g ((new g).mpr (Nat.le_refl g)))
  omega

-- Through degree two there are 28 columns for six variables.
theorem obstruction (rank nullity n : Nat) (rn : rank+nullity = 28)
    (graphRelations : 3 ≤ nullity) (size : 26 ≤ n) : rank < n := by omega

-- Modulo the three squares, the fourth head for uv in coordinates
-- (u,s,r) is us - 3ur. Multiplication by a u + b s + c r gives
-- (c - 3b) usr, surjectively and with two free parameters.
theorem fiber (b t : Int) :
    ∃ c : Int, (c - 3*b) % 13 = t % 13 ∧ 0 ≤ c ∧ c < 13 ∧
      ∀ z : Int, (z - 3*b) % 13 = t % 13 → 0 ≤ z → z < 13 → z = c := by
  refine ⟨(t+3*b)%13, ?_, ?_, ?_, ?_⟩
  all_goals omega
end FourthGraph
#print axioms FourthGraph.floorBound
#print axioms FourthGraph.obstruction
#print axioms FourthGraph.fiber
