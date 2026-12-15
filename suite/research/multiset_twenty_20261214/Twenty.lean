namespace Twenty

structure Entry where
  low : Bool
  misses : Nat
  full : Bool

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

def allFibers (r : Entry) : Nat := if r.full then 1 else 0

-- f is the charge before the signed term for serving all thirteen fibers.
def Schedule (rows : List Entry) (unit bonus budget : Int) : Prop :=
  ∃ f : Entry → Int, (rows.map f).sum ≤ budget ∧
    ∀ r ∈ rows, unit * count r ≤ f r + bonus * allFibers r

theorem sum_bound (rows : List Entry) (u b cap : Int) (cert : Schedule rows u b cap) :
    u * ((rows.map count).sum : Int) ≤ cap + b * ((rows.map allFibers).sum : Int) := by
  obtain ⟨f, bound, paid⟩ := cert
  suffices h : u * ((rows.map count).sum : Int) ≤
      (rows.map f).sum + b * ((rows.map allFibers).sum : Int) by omega
  clear bound
  induction rows with
  | nil => simp
  | cons r rs ih =>
    have a := paid r (by simp)
    have h := ih (fun x hx => paid x (by simp [hx]))
    simp only [List.map_cons, List.sum_cons, Int.natCast_add, Int.mul_add]
    omega

theorem bounds (rows : List Entry)
    (low : (rows.map count).sum = 20)
    (miss : (rows.map Entry.misses).sum = 18)
    (packing : (rows.map common).sum ≤ 5)
    (two : (rows.map common).sum = 2 → Schedule rows 1000000 0 18095574)
    (three : (rows.map common).sum = 3 →
      Schedule rows 13988806 1000000 274840214 ∧ Schedule rows 3122477 (-1000000) 75691094)
    (four : (rows.map common).sum = 4 →
      Schedule rows 12556216 1000000 248664423 ∧ Schedule rows 2389844 (-1000000) 61626546)
    (five : (rows.map common).sum = 5 →
      Schedule rows 12328358 1000000 244524161 ∧ Schedule rows 2443348 (-1000000) 61973622) :
    3 ≤ (rows.map common).sum ∧ 3 ≤ (rows.map allFibers).sum ∧
    (rows.map allFibers).sum ≤ 13 ∧
    ((rows.map common).sum = 3 → 5 ≤ (rows.map allFibers).sum) := by
  have := split rows
  have h : (rows.map common).sum ≠ 2 := by
    intro eq
    have := sum_bound _ _ _ _ (two eq)
    omega
  by_cases a : (rows.map common).sum = 3
  · have x := sum_bound _ _ _ _ (three a).1
    have y := sum_bound _ _ _ _ (three a).2
    omega
  by_cases b : (rows.map common).sum = 4
  · have x := sum_bound _ _ _ _ (four b).1
    have y := sum_bound _ _ _ _ (four b).2
    omega
  have c : (rows.map common).sum = 5 := by omega
  have x := sum_bound _ _ _ _ (five c).1
  have y := sum_bound _ _ _ _ (five c).2
  omega

#print axioms split
#print axioms sum_bound
#print axioms bounds

end Twenty
