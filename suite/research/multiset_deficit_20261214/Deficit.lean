namespace Deficit

structure Entry where
  low : Bool
  misses : Nat
  charge : Int

def common (r : Entry) : Nat := if r.low && r.misses == 0 then 1 else 0
def count (r : Entry) : Nat := if r.low then 1 else 0

-- Excess misses are the ones beyond the first miss of each non-common low.
def excess (r : Entry) : Nat := if r.low then r.misses - 1 else r.misses

theorem split (rows : List Entry) :
    (rows.map count).sum + (rows.map excess).sum =
      (rows.map common).sum + (rows.map Entry.misses).sum := by
  induction rows with
  | nil => rfl
  | cons r rs ih =>
    have h : count r + excess r = common r + r.misses := by
      rcases r with ⟨b,m,c⟩
      cases b <;> cases m <;> simp [count, excess, common, Nat.add_comm]
    simp only [List.map_cons, List.sum_cons]
    omega

-- A charge at least one unit per low entry gives a bound on their count.
theorem sum_bound (rows : List Entry) (f : Entry → Int)
    (paid : ∀ r ∈ rows, 1000000 * (count r : Int) ≤ f r) :
    1000000 * ((rows.map count).sum : Int) ≤ (rows.map f).sum := by
  induction rows with
  | nil => simp
  | cons r rs ih =>
    have a := paid r (by simp)
    have b := ih (fun x hx => paid x (by simp [hx]))
    simp only [List.map_cons, List.sum_cons]
    omega

def Certificate (rows : List Entry) (budget : Int) : Prop :=
  ∃ f : Entry → Int, (∀ r ∈ rows, 1000000 * (count r : Int) ≤ f r) ∧
    (rows.map f).sum ≤ budget

theorem forced (rows : List Entry)
    (width : rows.length = 57)
    (miss : (rows.map Entry.misses).sum = 18)
    (packing : (rows.map common).sum ≤ 5)
    (three : 21 ≤ (rows.map count).sum → (rows.map common).sum = 3 →
      Certificate rows (-20708429))
    (four : 21 ≤ (rows.map count).sum → (rows.map common).sum = 4 →
      Certificate rows 20993163)
    (five : 21 ≤ (rows.map count).sum → (rows.map common).sum = 5 →
      Certificate rows 20999999) :
    37 ≤ rows.length - (rows.map count).sum := by
  have h := split rows
  by_cases low : 21 ≤ (rows.map count).sum
  · have pay : ∀ b, Certificate rows b → 21000000 ≤ b := by
      rintro b ⟨f, paid, budget⟩
      have := sum_bound rows f paid
      omega
    have a : (rows.map common).sum ≠ 3 := by
      intro eq
      have := pay _ (three low eq)
      omega
    have b : (rows.map common).sum ≠ 4 := by
      intro eq
      have := pay _ (four low eq)
      omega
    have := pay _ (five low (by omega))
    omega
  · omega

#print axioms split
#print axioms sum_bound
#print axioms forced

end Deficit
