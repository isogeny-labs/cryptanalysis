import Init

namespace Fields

-- A central sign and an arbitrary curve component. Multiplication is
-- written in the order in which factors occur, without commutativity.
abbrev Signed (H : Type) := Bool × H
variable {H : Type}

def mul (m : H → H → H) (x y : Signed H) : Signed H :=
  (x.1 ^^ y.1, m x.2 y.2)

def change (m : H → H → H) (inv σ : H → H) (b c : Signed H) :=
  mul m (b.1, inv b.2) (mul m c (b.1, σ b.2))

theorem invariant (m : H → H → H) (inv σ : H → H) (b c : Signed H) :
    (change m inv σ b c).1 = c.1 := by
  simp only [change, mul]
  cases b.1 <;> cases c.1 <;> rfl

def step (s : Bool) (f : H → H) (x : Signed H) : Signed H :=
  (s ^^ x.1, f x.2)

def iterate {X : Type} (f : X → X) : Nat → X → X
  | 0, x => x
  | n+1, x => f (iterate f n x)

theorem splitAction (s : Bool) (f : H → H) (x : Signed H) (n : Nat) :
    iterate (step s f) n x =
      (if n % 2 = 0 then x.1 else s ^^ x.1, iterate f n x.2) := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [iterate, ih, step, iterate]
    split <;> split <;> first | omega | (cases s <;> cases x.1 <;> rfl)

theorem fixed (s : Bool) (f : H → H) (x : Signed H) (n : Nat) :
    iterate (step s f) n x = x ↔
    (s = false ∨ n % 2 = 0) ∧ iterate f n x.2 = x.2 := by
  rw [splitAction, Prod.ext_iff]
  cases x with
  | mk b h =>
    by_cases e : n % 2 = 0 <;> cases s <;> cases b <;> simp [e]

theorem prescribed (s : Bool) (f : H → H) (n : Nat) :
    (∃ x, iterate (step s f) n x = x) ↔
    (s = false ∨ n % 2 = 0) ∧ ∃ y, iterate f n y = y := by
  constructor
  · rintro ⟨x,h⟩
    obtain ⟨a,b⟩ := (fixed s f x n).mp h
    exact ⟨a,x.2,b⟩
  · rintro ⟨a,y,b⟩
    exact ⟨(false,y),(fixed s f (false,y) n).mpr ⟨a,b⟩⟩

abbrev G := Fin 3 × Fin 5
def affine (x : G) : G := (x.1 + 1, 2 * x.2)
def chosen : Signed G := (false, 0, 1)

theorem movedComponent :
    change (fun a b : G => (a.1+b.1,a.2+b.2)) (fun a => (-a.1,-a.2))
      (fun a => (a.1,2*a.2)) chosen (true,1,0) = (true,1,1) := by
  decide

theorem signPeriod (n : Nat) :
    iterate (step true (fun a : Unit => a)) n (false,()) = (false,()) ↔
      n % 2 = 0 := by
  rw [fixed]
  simp

-- One full period suffices. The second projection can be zero.
theorem distinctDegrees :
    (∀ n : Fin 12, (∃ i : Fin 3, ∃ j : Fin 5, ∃ b : Bool,
      iterate (step true affine) (n.val + 1) (b,i,j) = (b,i,j)) ↔
      (n.val + 1) % 6 = 0) ∧
    (∀ n : Fin 12, iterate (step true affine) (n.val + 1) chosen = chosen ↔
      n.val + 1 = 12) ∧
    (∀ i : Fin 3, ∀ j : Fin 5, ∀ b : Bool,
      iterate (step true affine) 12 (b,i,j) = (b,i,j)) := by
  set_option maxRecDepth 4096 in
    set_option maxHeartbeats 3000000 in
      decide +kernel

-- Diagonal representation of central and auxiliary signs.
def diag (s h : Bool) : Int × Int × Int :=
  let z : Int := if s then -1 else 1
  (z,z,if h then -z else z)

def tr (a : Int × Int × Int) := a.1 - a.2.1 + a.2.2

theorem oppositeLabels :
    tr (diag false true) = tr (diag true false) ∧
    tr (diag false true) = -tr (diag false false) ∧
    tr (diag false false) ≠ 0 ∧ diag false true ≠ diag true false := by
  decide

-- Two blocks have traces 0 and t. Flipping just the second has
-- the same trace as central inversion.
theorem traceCollision (t : Int) (nz : t ≠ 0) :
    (0 + -t = -(0 + t)) ∧ (0 + -t ≠ 0 + t) ∧
    ((1, -1) : Int × Int) ≠ (-1, -1) := by
  refine ⟨by omega, by omega, by decide⟩

#print axioms invariant
#print axioms splitAction
#print axioms fixed
#print axioms prescribed
#print axioms movedComponent
#print axioms signPeriod
#print axioms distinctDegrees
#print axioms traceCollision
#print axioms oppositeLabels
end Fields
