namespace MultisetArity

variable {X K : Type} (z : K) (add mul : K → K → K)

-- Membership in a finite sum of principal images in a function algebra.
def generated : List (X → K) → (X → K) → Prop
  | [], f => ∀ x, f x = z
  | g :: gs, f => ∃ a r : X → K, (∀ x, f x = add (mul (g x) (a x)) (r x)) ∧
      generated gs r

theorem simultaneous
    (az : ∀ b, add b z = b) (za : ∀ b, add z b = b)
    (zm : ∀ b, mul z b = z)
    (solve : ∀ b, b ≠ z → ∀ c, ∃ a, mul b a = c)
    (gs : List (X → K)) (f : X → K) :
    generated z add mul gs f ↔ ∀ x, (∀ g ∈ gs, g x = z) → f x = z := by
  classical
  induction gs generalizing f with
  | nil => simp [generated]
  | cons g gs ih =>
    rw [generated]
    constructor
    · rintro ⟨a,r,h,hr⟩ x hx
      have h₁ := hx g (by simp)
      have h₂ := (ih r).mp hr x (fun u hu => hx u (List.mem_cons_of_mem _ hu))
      rw [h, h₁, zm, h₂, az]
    · intro h
      let r := fun x => if g x = z then f x else z
      have parts : ∀ x, ∃ a, f x = add (mul (g x) a) (r x) := by
        intro x
        by_cases e : g x = z
        · exact ⟨z, by simp [r, e, zm, za]⟩
        · obtain ⟨a, ha⟩ := solve (g x) e (f x)
          exact ⟨a, by simp [r, e, ha, az]⟩
      refine ⟨fun x => Classical.choose (parts x), r,
        fun x => Classical.choose_spec (parts x), (ih r).mpr ?_⟩
      intro x hx
      by_cases e : g x = z
      · have hf := h x (by simpa using And.intro e hx)
        simp [r, hf]
      · simp [r, e]

-- Associativity in any quotient forces 1 = 0 for the binary unit rows.
theorem binaryUnit (one x y : K)
    (assoc : ∀ a b c, mul (mul a b) c = mul a (mul b c))
    (zero : mul x z = z)
    (xx : mul x x = y) (xy : mul x y = z) (yy : mul y y = one) :
    one = z := by
  have h := assoc x x y
  rwa [xx, yy, xy, zero] at h

theorem unarySingleton (x : K) (xx : mul x x = x) (xz : mul x x = z) :
    x = z := xx.symm.trans xz

theorem slots (d n k a : Nat) (rank : n ≤ k + a)
    (hk : k ≤ n) (cap : k ≤ d+1) :
    d+1+n-k ≤ d+1+a ∧
    (d+1+n-k)*(d+n-k)/2 ≤ (d+1+a)*(d+a)/2 ∧
    (d+1+n-k = n ↔ k = d+1) := by
  have b : d+1+n-k ≤ d+1+a := by omega
  have c : d+n-k ≤ d+a := by omega
  exact ⟨b, Nat.div_le_div_right (Nat.mul_le_mul b c), by omega⟩

-- Three rows and their two first multiples cannot fill ten columns.
theorem obstruction (rank rows : Nat) (cap : rank ≤ 3*rows)
    (full : 10 ≤ rank) : 4 ≤ rows := by omega

end MultisetArity
#print axioms MultisetArity.simultaneous
#print axioms MultisetArity.binaryUnit
#print axioms MultisetArity.unarySingleton
#print axioms MultisetArity.slots
#print axioms MultisetArity.obstruction
