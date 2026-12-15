namespace Rewrites

def low (k : Nat) (ws : List Nat) : Nat :=
  (ws.filter (fun w => decide (w ≤ k))).length

def cap (k : Nat) (ws : List Nat) : Nat :=
  (ws.map (fun w => min k w)).sum

theorem step (ws : List Nat) (k : Nat) :
    cap (k+1) ws + low k ws = cap k ws + ws.length := by
  induction ws with
  | nil => simp [cap, low]
  | cons w ws ih =>
    by_cases h : w ≤ k
    · simp [cap, low, h] at ih ⊢
      omega
    · simp [cap, low, h] at ih ⊢
      omega

theorem initial (ws : List Nat) : cap 0 ws = 0 := by
  induction ws with
  | nil => rfl
  | cons w ws ih => simp [cap] at ih ⊢; exact ih

theorem capped (x y : List Nat) (equal : x.length = y.length)
    (dom : ∀ k, low k y ≤ low k x) (k : Nat) : cap k x ≤ cap k y := by
  induction k with
  | zero => simp only [initial, Nat.le_refl]
  | succ k ih =>
    have a := step x k
    have b := step y k
    have h := dom k
    omega

theorem finish (xs : List Nat) (K : Nat) (bound : ∀ w ∈ xs, w ≤ K) :
    cap K xs = xs.sum := by
  induction xs with
  | nil => rfl
  | cons w ws ih =>
    have h := ih (fun v hv => bound v (List.mem_cons_of_mem w hv))
    have hw := bound w (by simp)
    simp [cap, Nat.min_eq_right hw] at h ⊢
    exact h

theorem optimal (x y : List Nat) (equal : x.length = y.length)
    (dom : ∀ k, low k y ≤ low k x) (K : Nat)
    (bx : ∀ w ∈ x, w ≤ K) (by' : ∀ w ∈ y, w ≤ K) : x.sum ≤ y.sum := by
  have h := capped x y equal dom K
  rw [finish x K bx, finish y K by'] at h
  exact h

end Rewrites

#print axioms Rewrites.step
#print axioms Rewrites.optimal
