namespace Lift

variable {K : Type}
section
variable [Sub K] [Mul K]

def pivot (row : Nat → Nat → K) (i : Nat) (v : Nat → K) : Nat → K :=
  fun j => v j - v i * row i j

def eliminate (row : Nat → Nat → K) : List Nat → (Nat → K) → (Nat → K)
  | [], v => v
  | i :: is, v => eliminate row is (pivot row i v)

-- The kept suffix is independent of all discarded input and row entries.
theorem suffix (cut : Nat) (a b : Nat → Nat → K) (indices : List Nat)
    (kept : ∀ i ∈ indices, cut ≤ i)
    (rows : ∀ i ∈ indices, ∀ j, cut ≤ j → a i j = b i j)
    (v w : Nat → K) (same : ∀ j, cut ≤ j → v j = w j) :
    ∀ j, cut ≤ j → eliminate a indices v j = eliminate b indices w j := by
  induction indices generalizing v w with
  | nil => exact same
  | cons i tail ih =>
    apply ih (fun k hk => kept k (by simp [hk])) (fun k hk => rows k (by simp [hk]))
    intro j hj
    simp only [pivot, same j hj, same i (kept i (by simp)), rows i (by simp) j hj]

end

-- An affine row is a finite linear combination of shifted parents.
-- A fixed reduction that commutes with scaled addition can be applied once.
variable {V : Type} [Zero V]

def mix (axpy : K → V → V → V) : List (K × V) → V
  | [] => 0
  | (c,v) :: xs => axpy c v (mix axpy xs)

theorem combine (r : V → V) (axpy : K → V → V → V)
    (hz : r 0 = 0)
    (linear : ∀ c x y, r (axpy c x y) = axpy c (r x) (r y))
    (xs : List (K × V)) :
    r (mix axpy xs) = mix axpy (xs.map (fun z => (z.1, r z.2))) := by
  induction xs with
  | nil => exact hz
  | cons p xs ih =>
    obtain ⟨c,v⟩ := p
    simp only [mix, List.map_cons, linear, ih]
end Lift
#print axioms Lift.suffix
#print axioms Lift.combine
