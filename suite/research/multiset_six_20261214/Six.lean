namespace Six

-- Each possible extra selection replaces one miss by one membership.
def charge (base : Int) (miss site : Nat → Int) : Option Nat → Int
  | none => base
  | some i => base - miss i + site i

theorem projection (base unit delta : Int) (miss site : Nat → Int)
    (nonpos : delta ≤ 0) (discount : ∀ i, delta ≤ site i - miss i)
    (checked : unit ≤ base + delta) (choice : Option Nat) :
    unit ≤ charge base miss site choice := by
  cases choice with
  | none => simp only [charge]; omega
  | some i =>
    have h := discount i
    simp only [charge]
    omega

-- With no selection of fiber 7, any selection from both small pairs
-- is mixed. Otherwise only a singleton or one entire pair can occur.
theorem small (a b c d : Nat) (ha : a ≤ 1) (hb : b ≤ 1)
    (hc : c ≤ 1) (hd : d ≤ 1) :
    a + b + c + d ≤ 1 ∨ (a+b > 0 ∧ c+d > 0) ∨
    (a = 1 ∧ b = 1 ∧ c+d = 0) ∨ (c = 1 ∧ d = 1 ∧ a+b = 0) := by
  omega

-- All common lows miss the five small fibers. On the large fibers the
-- noncommon lows cost one miss each, and at least two unless they serve seven.
theorem seven (k n : Nat) (parent : 3 ≤ k ∧ k ≤ 5) (noTriple : k ≠ 3)
    (lows : n + k ≤ 20) (misses : n + 2 * (20 - k - n) ≤ 18) :
    (k = 4 ∧ 14 ≤ n ∧ n ≤ 16) ∨ (k = 5 ∧ 12 ≤ n ∧ n ≤ 15) := by
  omega

#print axioms projection
#print axioms small
#print axioms seven
end Six
