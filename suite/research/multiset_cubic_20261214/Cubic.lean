namespace CubicSpan

-- Evaluations on the quadratic block, the affine blocks and singleton slots.
-- Couplings from earlier blocks to later blocks can be arbitrary.
theorem interpolate {K X J Z U : Type} {Y : J → Type} {V : J → Type}
    (add sub mul : K → K → K)
    (cancel : ∀ a b, add a (sub b a) = b)
    (q : U → X → K) (l : ∀ j, V j → Y j → K)
    (cross : U → ∀ j, Y j → K) (before : U → ((j : J) → V j) → Z → K)
    (scale : Z → K)
    (hq : ∀ f : X → K, ∃ u, ∀ x, q u x = f x)
    (hl : ∀ j, ∀ f : Y j → K, ∃ v, ∀ y, l j v y = f y)
    (hs : ∀ z b, ∃ c, mul (scale z) c = b)
    (f : X → K) (g : ∀ j, Y j → K) (h : Z → K) :
    ∃ (u : U) (v : ∀ j, V j) (c : Z → K),
      (∀ x, q u x = f x) ∧
      (∀ j y, add (cross u j y) (l j (v j) y) = g j y) ∧
      (∀ z, add (before u v z) (mul (scale z) (c z)) = h z) := by
  obtain ⟨u, hu⟩ := hq f
  let lift := fun j => hl j (fun y => sub (g j y) (cross u j y))
  let v := fun j => Classical.choose (lift j)
  let last := fun z => hs z (sub (h z) (before u v z))
  refine ⟨u, v, fun z => Classical.choose (last z), hu, ?_, ?_⟩
  · intro j y
    change add _ (l j (Classical.choose (lift j)) y) = _
    rw [Classical.choose_spec (lift j) y, cancel]
  · intro z
    rw [Classical.choose_spec (last z), cancel]

-- A triangular set of replacements has no relation supported on its columns.
theorem triangular {K : Type} (zero : K) (c : Nat → K) (n : Nat)
    (pivot : ∀ i, i < n → (∀ j, i < j → j < n → c j = zero) → c i = zero) :
    ∀ i, i < n → c i = zero := by
  have go : ∀ b i : Nat, i < n → n - i ≤ b → c i = zero := by
    intro b
    induction b with
    | zero => intro i hi h; omega
    | succ b ih =>
      intro i hi h
      exact pivot i hi (fun j hij hj => ih j hj (by omega))
  exact fun i hi => go n i hi (by omega)

def capacity (boolean : Bool) (a : Nat) :=
  a * (a - 1) / 2 + (if boolean then 0 else a)

theorem monotone (boolean : Bool) (a b : Nat) (h : a ≤ b) :
    capacity boolean a ≤ capacity boolean b := by
  unfold capacity
  apply Nat.add_le_add
  · exact Nat.div_le_div_right (Nat.mul_le_mul h (Nat.sub_le_sub_right h 1))
  · cases boolean <;> simp [h]

-- At a failed search the reachable rows include every free row and the
-- reachable assigned rows account exactly for the two rank contributions.
theorem obstruction (boolean : Bool) (n free r k a : Nat)
    (covered : n = free + r + a*k) (stuck : capacity boolean a < free)
    (b : Nat) (possible : n ≤ r + b*k + capacity boolean b) : a < b := by
  by_cases h : b ≤ a
  · have hc := monotone boolean b a h
    have hm := Nat.mul_le_mul_right k h
    omega
  · omega

end CubicSpan
#print axioms CubicSpan.interpolate
#print axioms CubicSpan.triangular
#print axioms CubicSpan.monotone
#print axioms CubicSpan.obstruction
