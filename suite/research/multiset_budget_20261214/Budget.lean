namespace Budget

variable {K : Type}

-- Reduction of a power by X^q = X never increases its degree.
theorem reducePower (p : Nat → K) (q : Nat) (hq : 1 < q)
    (period : ∀ i, p (i+q) = p (i+1)) (n : Nat) :
    ∃ j, j < q ∧ j ≤ n ∧ p n = p j := by
  induction n using Nat.strongRecOn with
  | ind n ih =>
    by_cases small : n < q
    · exact ⟨n, small, Nat.le_refl _, rfl⟩
    · obtain ⟨j, hj, hle, he⟩ := ih (n-q+1) (by omega)
      refine ⟨j, hj, by omega, ?_⟩
      have h := period (n-q)
      rw [Nat.sub_add_cancel (by omega : q ≤ n)] at h
      exact h.trans he

def newton (one : K) (mul sub : K → K → K) (node : Nat → K) (x : K) : Nat → K
  | 0 => one
  | i+1 => mul (newton one mul sub node x i) (sub x (node i))

theorem nodeZero (zero one : K) (mul sub : K → K → K)
    (nontrivial : one ≠ zero)
    (product : ∀ x y, mul x y = zero ↔ x = zero ∨ y = zero)
    (difference : ∀ x y, sub x y = zero ↔ x = y)
    (node : Nat → K) (q : Nat)
    (distinct : ∀ j i, j < q → i < q → (node j = node i ↔ j = i))
    (j i : Nat) (hj : j < q) (hi : i ≤ q) :
    newton one mul sub node (node j) i = zero ↔ j < i := by
  induction i with
  | zero => simp [newton, nontrivial]
  | succ i ih =>
    rw [newton, product, difference, distinct j i hj (by omega), ih (by omega)]
    omega

-- One block at a time. P is the family of available evaluations.
theorem interpolate {X : Type} (P : (X → K) → Prop)
    (zero : K) (add sub : K → K → K)
    (az : ∀ x, add x zero = x) (cancel : ∀ x y, add x (sub y x) = y)
    (start : P (fun _ => zero))
    (closed : ∀ f g, P f → P g → P (fun x => add (f x) (g x)))
    (blocks : Nat) (label : X → Nat) (bound : ∀ x, label x < blocks)
    (correct : ∀ i, i < blocks → ∀ h : X → K, ∃ g, P g ∧
      (∀ x, label x < i → g x = zero) ∧ (∀ x, label x = i → g x = h x))
    (target : X → K) : P target := by
  have step : ∀ i, i ≤ blocks → ∃ f, P f ∧ ∀ x, label x < i → f x = target x := by
    intro i
    induction i with
    | zero => exact fun _ => ⟨_, start, fun x h => by omega⟩
    | succ i ih =>
      intro hi
      obtain ⟨f, hf, done⟩ := ih (by omega)
      obtain ⟨g, hg, vanish, fix⟩ :=
        correct i (by omega) (fun x => sub (target x) (f x))
      refine ⟨_, closed f g hf hg, ?_⟩
      intro x hx
      change add (f x) (g x) = target x
      by_cases h : label x < i
      · rw [vanish x h, az, done x h]
      · rw [fix x (by omega), cancel]
  obtain ⟨f, hf, he⟩ := step blocks (Nat.le_refl _)
  have eq : f = target := funext (fun x => he x (bound x))
  exact eq ▸ hf

-- A failed exchange search covers fewer rows than it reached.
theorem obstruction (free : Nat) (positive : 0 < free)
    (sizes ranks : List Nat) (equal : sizes = ranks) :
    ranks.sum < free + sizes.sum := by
  rw [equal]
  omega

end Budget
#print axioms Budget.reducePower
#print axioms Budget.nodeZero
#print axioms Budget.interpolate
#print axioms Budget.obstruction
