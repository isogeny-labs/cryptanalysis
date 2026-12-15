namespace Balance

-- The two values in a row are a low-degree flag and the charge.
def lowCount : List (Bool × Int) → Int
  | [] => 0
  | (b, _) :: rest => (if b then 1 else 0) + lowCount rest

def total : List (Bool × Int) → Int
  | [] => 0
  | (_, p) :: rest => p + total rest

theorem charge (rows : List (Bool × Int))
    (h : ∀ r ∈ rows, (if r.1 then (1000000 : Int) else 0) ≤ r.2) :
    1000000 * lowCount rows ≤ total rows := by
  induction rows with
  | nil => simp [lowCount, total]
  | cons r rest ih =>
    have hp := h r (by simp)
    have tail := ih (fun x hx => h x (by simp [hx]))
    rcases r with ⟨b,p⟩
    cases b <;> simp [lowCount, total] at hp ⊢ <;> omega

theorem forced (rows : List (Bool × Int))
    (h : ∀ r ∈ rows, (if r.1 then (1000000 : Int) else 0) ≤ r.2)
    (budget : total rows ≤ 21839935) :
    36 ≤ 57 - lowCount rows := by
  have := charge rows h
  omega

-- An exact-cover recursion can bound a path by checking each edge.
inductive PathCost {S : Type} (edge : S → S → Int → Prop)
    (terminal : S → Prop) : S → Int → Prop where
  | stop (s : S) (h : terminal s) : PathCost edge terminal s 0
  | step (s t : S) (v w : Int) (h : edge s t v) (p : PathCost edge terminal t w) :
      PathCost edge terminal s (v+w)

theorem lower {S : Type} {edge : S → S → Int → Prop} {terminal : S → Prop}
    (bound : S → Int)
    (done : ∀ s, terminal s → bound s ≤ 0)
    (localBound : ∀ s t v, edge s t v → bound s ≤ v + bound t)
    {s : S} {cost : Int} (path : PathCost edge terminal s cost) :
    bound s ≤ cost := by
  induction path with
  | stop s h => exact done s h
  | step s t v w h _ ih =>
    have := localBound s t v h
    omega

end Balance

#print axioms Balance.charge
#print axioms Balance.forced
#print axioms Balance.lower
