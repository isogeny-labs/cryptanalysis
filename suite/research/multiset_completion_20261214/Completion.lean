namespace Completion

-- None indexes the omitted site. At site some i the only nonzero
-- coordinate has height h i. The affine coefficient at i acts by shift i.
def affine {I K : Type} (shift : I → K → K → K) (c : K) (a : I → K) :
    Option I → K
  | none => c
  | some i => shift i c (a i)

theorem interpolate {I K : Type} (shift unshift : I → K → K → K)
    (undo : ∀ i c v, shift i c (unshift i c v) = v)
    (f : Option I → K) :
    affine shift (f none) (fun i => unshift i (f none) (f (some i))) = f := by
  funext site
  cases site with
  | none => rfl
  | some i => exact undo i _ _

theorem unique {I K : Type} (shift unshift : I → K → K → K)
    (recover : ∀ i c v, unshift i c (shift i c v) = v)
    (c d : K) (a b : I → K) (same : affine shift c a = affine shift d b) :
    c = d ∧ a = b := by
  have e : c = d := congrFun same none
  subst d
  refine ⟨rfl, ?_⟩
  funext i
  have v : shift i c (a i) = shift i c (b i) := congrFun same (some i)
  rw [← recover i c (a i), v, recover]

def coord {I K : Type} [DecidableEq I] (zero : K) (h : I → K)
    (i : I) (x : Option I) : K := if x = some i then h i else zero

theorem products {I K : Type} [DecidableEq I] (zero : K) (mul : K → K → K)
    (left : ∀ v, mul zero v = zero) (right : ∀ v, mul v zero = zero)
    (h : I → K) (i j : I) (x : Option I) :
    mul (coord zero h i x) (coord zero h j x) =
      if i = j then mul (h i) (coord zero h i x) else zero := by
  by_cases eq : i = j
  · subst j
    by_cases hx : x = some i <;> simp [coord, hx, left, right]
  · by_cases hx : x = some i
    · subst x
      simp [coord, eq, right]
    · simp [coord, hx, eq, left]

-- Exact degree tests give the split on the exported dictionary.
theorem split (degrees : List Nat)
    (cap : ∀ d ∈ degrees, d = 9 ∨ d = 10) :
    degrees.count 9 + degrees.count 10 = degrees.length := by
  induction degrees with
  | nil => rfl
  | cons d ds ih =>
    have h := ih (fun e he => cap e (List.mem_cons_of_mem d he))
    rcases cap d (by simp) with hd | hd <;> subst d <;>
      simp <;> omega

theorem upper (degrees : List Nat)
    (cap : ∀ d ∈ degrees, d = 9 ∨ d = 10) (total : degrees.length = 57)
    (low : degrees.count 9 = 18) : degrees.count 10 = 39 := by
  have := split degrees cap
  omega

#print axioms interpolate
#print axioms unique
#print axioms products
#print axioms split
#print axioms upper
end Completion
