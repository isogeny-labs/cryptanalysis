namespace Relations

def below (k : Nat) (ws : List Nat) : Nat :=
  (ws.filter (fun w => decide (w ≤ k))).length

-- One term of the rank bound for each weight from one to four.
theorem count (ws : List Nat) (pos : ∀ w ∈ ws, 0 < w) :
    5 * ws.length ≤ ws.sum + below 1 ws + below 2 ws + below 3 ws + below 4 ws := by
  induction ws with
  | nil => simp
  | cons w ws ih =>
    have p := pos w (by simp)
    have h := ih (fun a ha => pos a (List.mem_cons_of_mem _ ha))
    have alternatives : w = 1 ∨ w = 2 ∨ w = 3 ∨ w = 4 ∨ w > 4 := by omega
    rcases alternatives with rfl | rfl | rfl | rfl | large
    · simp [below] at h ⊢
      omega
    · simp [below] at h ⊢
      omega
    · simp [below] at h ⊢
      omega
    · simp [below] at h ⊢
      omega
    · have a : ¬ w ≤ 1 := by omega
      have b : ¬ w ≤ 2 := by omega
      have c : ¬ w ≤ 3 := by omega
      have d : ¬ w ≤ 4 := by omega
      simp [below,a,b,c,d] at h ⊢
      omega

theorem bound (ws : List Nat) (pos : ∀ w ∈ ws, 0 < w)
    (r₁ r₂ r₃ r₄ : Nat)
    (h₁ : below 1 ws ≤ r₁) (h₂ : below 2 ws ≤ r₂)
    (h₃ : below 3 ws ≤ r₃) (h₄ : below 4 ws ≤ r₄) :
    5 * ws.length - (r₁+r₂+r₃+r₄) ≤ ws.sum := by
  have h := count ws pos
  omega

-- The difference between any two records in one bucket is in the
-- span of differences to its representative. Each record has ≤2 terms.
theorem bucket {A : Type} (sub : A → A → A) (span : A → Prop)
    (law : ∀ x y z, sub (sub x z) (sub y z) = sub x y)
    (closed : ∀ x y, span x → span y → span (sub x y))
    (x y first : A) (hx : span (sub x first)) (hy : span (sub y first)) :
    span (sub x y) := by
  have h := closed _ _ hx hy
  rw [law] at h
  exact h

end Relations
#print axioms Relations.count
#print axioms Relations.bound
#print axioms Relations.bucket
