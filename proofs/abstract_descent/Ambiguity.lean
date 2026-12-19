import Init

namespace Ambiguity

def separate (S : Int → Prop) := ∀ a b, S a → S b → a ≠ -b

theorem smallVariation (S : Int → Prop) (t : Int)
    (bound : ∀ a, S a → -t < a - t ∧ a - t < t) : separate S := by
  intro a b ha hb
  have := bound a ha
  have := bound b hb
  omega

theorem twoBlocks (a b : Int) :
    separate (fun t => t = a+b ∨ t = a-b) ↔
    a ≠ 0 ∧ a ≠ b ∧ a ≠ -b := by
  constructor
  · intro h
    have u := h (a+b) (a+b) (.inl rfl) (.inl rfl)
    have v := h (a-b) (a-b) (.inr rfl) (.inr rfl)
    have w := h (a+b) (a-b) (.inl rfl) (.inr rfl)
    omega
  · intro h u v hu hv
    omega

def pts : List (Fin 3 × Fin 3) := [(1,0),(0,1),(1,1),(2,1)]
def count (s : Fin 3) : Nat :=
  (pts.flatMap fun (y,z) => ([0,1,2] : List (Fin 3)).filter fun x =>
    (s*x*x + z*z)^2 + z^4 == y^4).length

def base : Nat :=
  (pts.flatMap fun (y,z) => ([0,1,2] : List (Fin 3)).filter fun u =>
    u*u + z^4 == y^4).length

theorem counts : count 1 = 2 ∧ count 2 = 6 ∧ base = 4 := by decide

-- Equality of the two characteristic polynomials at every integer.
theorem evenFactor (x q : Int) (p : Int → Int) :
    (x*x + q) * p (-x) = ((-x)*(-x) + q) * p (-x) := by
  rw [Int.neg_mul_neg]

theorem higherTrace (t : Int → Int) (n : Nat) (odd : n % 2 = 1)
    (nz : t n ≠ 0) : t n ≠ (if n % 2 = 0 then t n else -t n) := by
  rw [ite_eq_right (by omega)]
  omega

abbrev Label := Bool × Fin 3 × Fin 5

def move (x : Label) : Label :=
  if x.1 then (true, x.2.1+2, x.2.2) else (false, x.2.1, x.2.2+2)

def mul (x y : Label) : Label :=
  (x.1 ^^ y.1, x.2.1 + (if x.1 then -y.2.1 else y.2.1),
    x.2.2 + (if x.1 then -y.2.2 else y.2.2))

theorem affine : ∀ b : Bool, ∀ i : Fin 3, ∀ j : Fin 5,
    move (b,i,j) = mul (mul (false,1,1) (b,i,j)) (false,2,1) := by
  decide +kernel

def run : Nat → Label → Label
  | 0, x => x
  | n+1, x => move (run n x)

theorem formula (n : Nat) (b : Bool) (i : Fin 3) (j : Fin 5) :
    run n (b,i,j) =
    if b then (true, i + (⟨(2*n)%3, by omega⟩ : Fin 3), j)
    else (false, i, j + (⟨(2*n)%5, by omega⟩ : Fin 5)) := by
  induction n with
  | zero => cases b <;> simp [run]
  | succ n ih =>
    rw [run, ih]
    cases b <;> simp [move, Fin.ext_iff, Fin.val_add] <;> omega

theorem orbit (n : Nat) (b : Bool) (i : Fin 3) (j : Fin 5) :
    run n (b,i,j) = (b,i,j) ↔ if b then 3 ∣ n else 5 ∣ n := by
  rw [formula]
  cases b <;> simp [Fin.ext_iff, Fin.val_add] <;> omega

theorem noLeast : ¬ ∃ d : Nat, (3 ∣ d ∨ 5 ∣ d) ∧ d ∣ 3 ∧ d ∣ 5 := by
  rintro ⟨d,h,a,b⟩
  rcases h with u|u
  · have := Nat.dvd_trans u b
    omega
  · have := Nat.dvd_trans u a
    omega

-- Branch Hessian and Frobenius multipliers for the trigonal pair.
theorem hessian :
    (30*29)*(15*14) % 151 = 141 ∧
    ((30*29)^2 + (15*14)^2 - (15*15)^2) % 151 = 56 ∧
    (56^2 - 4*10^2) % 151 = 18 := by decide +kernel

theorem multiplier :
    6^4 % 151 = 88 ∧ 6^10 % 151 = 38 ∧
    38^15 % 151 = 1 ∧ 38^3 % 151 = 59 ∧ 38^5 % 151 = 32 ∧
    59^5 % 151 = 1 ∧ 32^3 % 151 = 1 ∧
    59 % 151 ≠ 1 ∧ 32 % 151 ≠ 1 := by decide +kernel

def admissible (n : Nat) := 15 ∣ 3*n ∨ 15 ∣ 5*n

theorem exactDegrees (n : Nat) :
    admissible n ↔ 5 ∣ n ∨ 3 ∣ n := by
  unfold admissible
  omega

theorem incomparable :
    admissible 3 ∧ admissible 5 ∧
    ¬ ∃ n, admissible n ∧ n ∣ 3 ∧ n ∣ 5 := by
  refine ⟨by unfold admissible; decide, by unfold admissible; decide, ?_⟩
  rintro ⟨n,h,u,v⟩
  exact noLeast ⟨n, Or.symm ((exactDegrees n).mp h),u,v⟩

-- Degree-ten branch form with coefficients 1, -4, 3 over F31.
theorem tenBranch :
    (90*20*27) % 31 = 23 ∧
    (90*90*3 + 20*20*16 - 25*25*16) % 31 = 23 ∧
    (12*8^2 - 23^2) % 31 = 22 ∧
    3^6 % 31 = 16 ∧ 16^5 % 31 = 1 ∧ 16 ≠ (1 : Nat) ∧
    3^10 % 31 = 25 ∧ 25^3 % 31 = 1 ∧ 25 ≠ (1 : Nat) := by decide +kernel

-- The true branch models the cubic condition and false the quintic one.
theorem liftPeriods (n : Nat) (flip : Bool) :
    ((5 ∣ (if flip then 0 else n)) ∧ (3 ∣ (if flip then n else 0))) ↔
      (if flip then 3 ∣ n else 5 ∣ n) := by
  cases flip <;> simp

-- The cyclic order-five genus-three obstruction: different exponents
-- sum to four times d. A lone tame branch is separately excluded.
theorem genusThree (h d : Nat) (rh : 14 = 10*h + 4*d) :
    h = 1 ∧ d = 1 := by omega

theorem trigonalBound (g r : Nat) (rh : g + 2 = r) (small : g < 8)
    (orbits fixedPts : Nat) (branch : r = 5*orbits + fixedPts)
    (two : fixedPts ≤ 2) (positive : 3 ≤ r) :
    orbits = 1 ∧ g ≤ 5 := by omega

-- On a constant C3 component, trivial fifth power forces triviality.
theorem cubeComponent (s : Fin 3) :
    (5 : Fin 3) * s = 0 → s = 0 := by
  revert s
  decide

-- Half of the tame ramification budget in genus at most seven.
theorem tameBudget (a b c : Nat)
    (budget : 18 ≤ 5*a+6*b+7*c ∧ 5*a+6*b+7*c ≤ 21)
    (paired : (a+b+c)%2=0) (three : 2 ≤ a+c) (five : 2 ≤ b+c) :
    False := by omega

theorem wildBudget (t w u : Nat)
    (costs : (10 ≤ t ∧ 24 ≤ w) ∨ (12 ≤ t ∧ 20 ≤ w))
    (mixed : 24 ≤ u) : 42 < min (2*t+w) (2*u) := by omega

-- Split and inert divisors of degree two after removing repeated points.
theorem balance (q r split inert : Nat)
    (points : 2*split+r=q+1) (pencil : split+inert+r=q+1) :
    split = inert := by omega

-- Equal powers are closed under subtraction. Use after aligning the cubes.
theorem cubeDivides {A : Type} (x y : Nat → A) (m : Nat)
    (cube : x 3 = y 3) (atM : x m = y m)
    (subtract : ∀ a b, x a = y a → x b = y b → x (a-b) = y (a-b))
    (distinct : x 1 ≠ y 1) : 3 ∣ m := by
  have reduce : ∀ n, x n = y n → 3 ∣ n := by
    intro n
    induction n using Nat.strongRecOn with
    | ind n ih =>
      intro h
      by_cases le : 3 ≤ n
      · have := ih (n-3) (by omega) (subtract n 3 h cube)
        omega
      · have hn : n = 0 ∨ n = 1 ∨ n = 2 := by omega
        rcases hn with h0 | h1 | h2
        · omega
        · exact (distinct (h1 ▸ h)).elim
        · subst n
          exact (distinct (subtract 3 2 cube h)).elim
  exact reduce m atM

-- Orbit sizes after excluding a factor five from the normalizer.
theorem sevenOrbit (n : Nat) (five : 5 ∣ n) (sylow : n % 7 = 1) :
    n = 15 ∨ 50 ≤ n := by omega

-- For a jump of three every positive deficit is too large.
theorem sevenHighJump (e m : Nat) (_tame : 2 ≤ e)
    (orders : m = 1 ∨ m = 2 ∨ m = 3 ∨ m = 6 ∨ m = 9 ∨ m = 18)
    (pos : 7*m < 17*e) : 10*e < 15*(17*e-7*m) := by omega

-- For jump one, n >= 50 is impossible in either genus.
theorem sevenLowJump (e m : Nat) (_tame : 2 ≤ e)
    (orders : m = 1 ∨ m = 2 ∨ m = 3 ∨ m = 6)
    (pos : 7*m < 5*e) : 12*e < 50*(5*e-7*m) := by omega

theorem sevenFinal (e m : Nat) (_tame : 2 ≤ e)
    (orders : m = 1 ∨ m = 2 ∨ m = 3 ∨ m = 6)
    (budget : 75*e = 105*m + 12*e ∨ 150*e = 210*m + 10*e) :
    (m = 3 ∧ e = 5) ∨ (m = 6 ∧ e = 10) ∨
    (m = 2 ∧ e = 3) ∨ (m = 6 ∧ e = 9) := by omega

-- The different contributions of the four lines in a point stabilizer.
theorem threeLines (a b : Nat) (count : a+b=4)
    (budget : 10*a+4*b=28) : a=2 ∧ b=2 := by omega

theorem threeSeven (a b : Nat) (count : a+b=4)
    (budget : 12*a+6*b=30) : a=1 ∧ b=3 := by omega

-- In genus four the cyclic tame complement has size dividing sixteen.
theorem threeLarge (e m : Nat)
    (orders : m=1 ∨ m=2 ∨ m=4 ∨ m=8 ∨ m=16)
    (pos : 9*m < 15*e) (lower : 10*(15*e-9*m) ≤ 6*e) :
    (m=8 ∧ e=5) ∨ (m=16 ∧ e=10) := by omega

#print axioms threeLines
#print axioms threeSeven
#print axioms threeLarge
#print axioms sevenOrbit
#print axioms sevenHighJump
#print axioms sevenLowJump
#print axioms sevenFinal
#print axioms cubeDivides
#print axioms tameBudget
#print axioms wildBudget
#print axioms balance
#print axioms tenBranch
#print axioms liftPeriods
#print axioms genusThree
#print axioms trigonalBound
#print axioms cubeComponent
#print axioms hessian
#print axioms multiplier
#print axioms exactDegrees
#print axioms incomparable
#print axioms smallVariation
#print axioms twoBlocks
#print axioms counts
#print axioms evenFactor
#print axioms higherTrace
#print axioms affine
#print axioms formula
#print axioms orbit
#print axioms noLeast
end Ambiguity
