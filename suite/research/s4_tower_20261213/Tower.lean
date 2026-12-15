import Std

namespace Tower

-- Ordinary degree after replacing the lower l digits by graph variables.
def cost (b : Nat) : Nat → Nat → Nat
  | 0, n => n
  | l+1, n => n%b + cost b l (n/b)

theorem digits (b l n : Nat) (hb : 2 ≤ b) :
    cost b l n ≤ l*(b-1) + n/(b^l) := by
  induction l generalizing n with
  | zero => simp [cost]
  | succ l ih =>
    have h := ih (n/b)
    rw [Nat.div_div_eq_div_mul, ← Nat.pow_succ'] at h
    rw [cost, Nat.succ_mul]
    change cost b l (n/b) ≤ l*(b-1) + n/(b^(l+1)) at h
    have := Nat.mod_lt n (by omega : 0 < b)
    omega

theorem tail (b l w i j k : Nat) (hb : 2 ≤ b) (hk : k < 4)
    (hw : i+j+k < w) :
    cost b l i + cost b l j + k <
      2*(l*(b-1)) + 4 + (w-1)/(b^l) := by
  have hi := digits b l i hb
  have hj := digits b l j hb
  have hp : 0 < b^l := Nat.pow_pos (by omega)
  have h : i/(b^l) + j/(b^l) ≤ (w-1)/(b^l) := by
    apply (Nat.le_div_iff_mul_le hp).mpr
    rw [Nat.add_mul]
    have := Nat.div_mul_le_self i (b^l)
    have := Nat.div_mul_le_self j (b^l)
    omega
  omega

theorem capped (xs : List Nat) (b : Nat) (h : ∀ x ∈ xs, x < b) :
    xs.sum ≤ xs.length*(b-1) := by
  induction xs with
  | nil => simp
  | cons x xs ih =>
    simp only [List.forall_mem_cons] at h
    have := ih h.2
    rw [List.sum_cons, List.length_cons, Nat.succ_mul]
    omega

-- xs contains all exponents except the two terminal ones and the quartic variable.
theorem cover (b L n : Nat) (P : List Nat → Nat → Nat → Nat → Prop)
    (graph : ∀ xs a c k, (∃ x ∈ xs, b ≤ x) → P xs a c k)
    (terminal : ∀ xs a c k, L ≤ a ∨ L ≤ c → P xs a c k)
    (monic : ∀ xs a c k, 4 ≤ k →
      (∀ ys z, ys.length = xs.length → z < k → ys.sum+z = xs.sum+k →
        P ys a c z) → P xs a c k)
    (xs : List Nat) (a c k : Nat) (len : xs.length = n)
    (deg : n*(b-1)+2*L+2 ≤ xs.sum+a+c+k) : P xs a c k := by
  induction k using Nat.strongRecOn generalizing xs with
  | ind k ih =>
    by_cases large : ∃ x ∈ xs, b ≤ x
    · exact graph xs a c k large
    by_cases high : 4 ≤ k
    · apply monic xs a c k high
      intro ys z hlen hz hsum
      exact ih z hz ys (hlen.trans len) (by omega)
    have hs := capped xs b (by
      intro x hx
      exact Nat.lt_of_not_ge (fun h => large ⟨x,hx,h⟩))
    rw [len] at hs
    exact terminal xs a c k (by omega)

end Tower

#print axioms Tower.digits
#print axioms Tower.tail
#print axioms Tower.capped
#print axioms Tower.cover
