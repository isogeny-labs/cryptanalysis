import Init.Data.Nat.Basic

/-!
# YieldModel: the counting behind the trials-to-solve model at lab sizes

Core Lean 4 only. The number of 3-subsets of a set of `k` elements is `k (k - 1) (k - 2) / 6`
(`choose_three`; `choose` is defined by Pascal's rule because core Lean has no `Nat.choose`), and the model used in `REPORT.md` — trials ≈ (rows needed) / yield with
yield ≈ C(4d, 3) / n — is an application of it. The identity is the counting content; the
statistical reading (relations per trial ≈ number of signed triples over the group order) is a
heuristic validated against measurement, not a theorem.
-/

namespace YieldModel

/-- Binomial coefficients by Pascal's rule (core Lean 4.35 has no `Nat.choose`). -/
def choose : Nat → Nat → Nat
  | _, 0 => 1
  | 0, _ + 1 => 0
  | n + 1, k + 1 => choose n k + choose n (k + 1)

theorem choose_one_right (n : Nat) : choose (n + 1) 1 = n + 1 := by
  induction n with
  | zero => rfl
  | succ n ih => rw [choose, choose, ih]; omega

theorem choose_one (k : Nat) : choose k 1 = k := by
  cases k with
  | zero => rfl
  | succ k => exact choose_one_right k

/-- 2-subsets of an `(m + 2)`-set, without subtraction. -/
theorem choose_two_add (m : Nat) : 2 * choose (m + 2) 2 = (m + 2) * (m + 1) := by
  induction m with
  | zero => rfl
  | succ m ih =>
      show 2 * (choose (m + 2) 1 + choose (m + 2) 2) = _
      rw [choose_one]
      grind

/-- 3-subsets of an `(m + 3)`-set, without subtraction. -/
theorem choose_three_add (m : Nat) : 6 * choose (m + 3) 3 = (m + 3) * (m + 2) * (m + 1) := by
  induction m with
  | zero => rfl
  | succ m ih =>
      have ih2 := choose_two_add (m + 1)
      have h6 : 6 * choose (m + 3) 2 = 3 * ((m + 3) * (m + 2)) := by grind
      show 6 * (choose (m + 3) 2 + choose (m + 3) 3) = _
      grind

theorem choose_two (k : Nat) : 2 * choose k 2 = k * (k - 1) := by
  by_cases h : 2 ≤ k
  · obtain ⟨m, hm⟩ : ∃ m, k = m + 2 := by
      refine ⟨k - 2, ?_⟩; omega
    subst hm
    have e : m + 2 - 1 = m + 1 := by omega
    rw [e]
    exact choose_two_add m
  · have h0 : choose k 2 = 0 := by
      match k with
      | 0 => rfl
      | 1 => rfl
      | n + 2 => exact absurd (Nat.le_add_left 2 n) h
    have h1 : k * (k - 1) = 0 := by
      match k with
      | 0 => rfl
      | 1 => rfl
      | n + 2 => exact absurd (Nat.le_add_left 2 n) h
    rw [h0, h1]

theorem choose_three (k : Nat) : 6 * choose k 3 = k * (k - 1) * (k - 2) := by
  by_cases h : 3 ≤ k
  · obtain ⟨m, hm⟩ : ∃ m, k = m + 3 := by
      refine ⟨k - 3, ?_⟩; omega
    subst hm
    have e1 : m + 3 - 1 = m + 2 := by omega
    have e2 : m + 3 - 2 = m + 1 := by omega
    rw [e1, e2]
    exact choose_three_add m
  · have h0 : choose k 3 = 0 := by
      match k with
      | 0 => rfl
      | 1 => rfl
      | 2 => rfl
      | n + 3 => exact absurd (Nat.le_add_left 3 n) h
    have h1 : k * (k - 1) * (k - 2) = 0 := by
      match k with
      | 0 => rfl
      | 1 => rfl
      | 2 => rfl
      | n + 3 => exact absurd (Nat.le_add_left 3 n) h
    rw [h0, h1]

end YieldModel
