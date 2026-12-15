namespace Indicators

variable {X K : Type} [DecidableEq X] [Zero K] [One K] [Mul K]

def indicator (p x : X) : K := if x = p then 1 else 0

theorem product (f : X → K) (p x : X) (mulZero : ∀ a : K, a * 0 = 0) :
    f x * indicator p x = f p * indicator p x := by
  by_cases h : x = p
  · rw [h]
  · simp [indicator, h, mulZero]

theorem disjoint (p q x : X) (hne : p ≠ q)
    (mulZero : ∀ a : K, a * 0 = 0) (zeroMul : ∀ a : K, 0 * a = 0) :
    (indicator p x : K) * indicator q x = 0 := by
  by_cases h : x = p
  · subst x
    simp [indicator, hne, mulZero]
  · simp [indicator, h, zeroMul]

def singles (ws : List Nat) : Nat := (ws.filter (· == 1)).length

theorem rowBound (ws : List Nat) (pos : ∀ w ∈ ws, 0 < w) :
    2 * ws.length ≤ ws.sum + singles ws := by
  induction ws with
  | nil => simp
  | cons w ws ih =>
    have hw := pos w (by simp)
    have h := ih (fun a ha => pos a (List.mem_cons_of_mem w ha))
    by_cases eq : w = 1
    · subst w
      simp [singles] at h ⊢
      omega
    · simp [singles, eq] at h ⊢
      omega

theorem lower (ws : List Nat) (pos : ∀ w ∈ ws, 0 < w)
    (a u v r : Nat) (capacity :
      singles ws + 6 + a + (a-u) + (a-v) + (a-r) ≤ ws.length) :
    ws.length + 6 + a + (a-u) + (a-v) + (a-r) ≤ ws.sum := by
  have h := rowBound ws pos
  omega

end Indicators

#print axioms Indicators.product
#print axioms Indicators.disjoint
#print axioms Indicators.lower
