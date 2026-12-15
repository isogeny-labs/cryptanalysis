namespace Nineteen

structure Charge where
  low : Int
  full : Int
  cost : Int

-- The common block has been removed. The remaining rows pay these prices.
theorem remaining (rows : List Charge) (u b : Int)
    (paid : ∀ r ∈ rows, u * r.low ≤ r.cost + b * r.full) :
    u * (rows.map Charge.low).sum ≤
      (rows.map Charge.cost).sum + b * (rows.map Charge.full).sum := by
  induction rows with
  | nil => simp
  | cons r rs ih =>
    have a := paid r (by simp)
    have h := ih (fun x hx => paid x (by simp [hx]))
    simp only [List.map_cons, List.sum_cons, Int.mul_add]
    omega

theorem residual (rows : List Charge) (u b budget spent n k : Int)
    (paid : ∀ r ∈ rows, u * r.low ≤ r.cost + b * r.full)
    (budgeted : (rows.map Charge.cost).sum + spent ≤ budget)
    (counted : (rows.map Charge.low).sum = n - k) :
    0 ≤ budget - spent - (n - k) * u + b * (rows.map Charge.full).sum := by
  have h := remaining rows u b paid
  rw [counted, Int.mul_comm u] at h
  omega

theorem exclude (rows : List Charge) (u budget spent n k : Int)
    (paid : ∀ r ∈ rows, u * r.low ≤ r.cost)
    (budgeted : (rows.map Charge.cost).sum + spent ≤ budget)
    (deficit : budget - spent < (n - k) * u) :
    (rows.map Charge.low).sum ≠ n - k := by
  intro h
  have bound := residual rows u 0 budget spent n k (by simpa using paid) budgeted h
  simp at bound
  omega

theorem interval (f lower upper : Int)
    (lo : 0 ≤ lower + 1000000 * f)
    (hi : 0 ≤ upper + -1000000 * f) :
    -(lower / 1000000) ≤ f ∧ f ≤ upper / 1000000 := by
  omega

#print axioms remaining
#print axioms residual
#print axioms exclude
#print axioms interval
end Nineteen
