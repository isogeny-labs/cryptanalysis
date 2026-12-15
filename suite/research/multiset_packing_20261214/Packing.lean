namespace Packing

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
    (budget : total rows ≤ 22434813) :
    35 ≤ 57 - lowCount rows := by
  have := charge rows h
  omega

end Packing

#print axioms Packing.charge
#print axioms Packing.forced
