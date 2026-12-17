import Init

namespace PairCover

-- Each guard fixes both values in a specified pair of slots.
inductive Slots where
  | left | outside | right
  deriving DecidableEq

structure Guard where
  slots : Slots
  a : Nat
  b : Nat

def hits (g : Guard) (i j k : Nat) : Prop :=
  match g.slots with
  | .left => g.a = i ∧ g.b = j
  | .outside => g.a = i ∧ g.b = k
  | .right => g.a = j ∧ g.b = k

def covers (B : Nat) (gs : List Guard) : Prop :=
  ∀ i j k : Nat, i < j → j < k → k < B → ∃ g ∈ gs, hits g i j k

-- Store one row for every possible second coordinate.
def grid (width : Nat → Nat) : Nat → List (Nat × Nat)
  | 0 => []
  | n+1 => grid width n ++ (List.range (width n)).map (fun i => (i,n))

theorem mem_grid (w : Nat → Nat) (n : Nat) (p : Nat × Nat) :
    p ∈ grid w n ↔ p.2 < n ∧ p.1 < w p.2 := by
  obtain ⟨a,b⟩ := p
  induction n with
  | zero => simp [grid]
  | succ n ih =>
    simp [grid, ih]
    by_cases h : b = n
    · subst b; simp
    · simp [Ne.symm h, h, Nat.lt_succ_iff, Nat.le_iff_lt_or_eq]

theorem distinct (w : Nat → Nat) (n : Nat) : (grid w n).Nodup := by
  induction n with
  | zero => simp [grid]
  | succ n ih =>
    rw [grid, List.nodup_append]
    refine ⟨ih, ?_, ?_⟩
    · apply List.pairwise_map.mpr
      exact List.nodup_range.imp (by simp)
    · intro p hp q hq e
      have lt := ((mem_grid w n p).mp hp).1
      obtain ⟨i, _, rfl⟩ := List.mem_map.mp hq
      subst p
      exact Nat.lt_irrefl n lt

theorem triangle (n : Nat) : 2 * (grid id n).length = n * (n-1) := by
  induction n with
  | zero => simp [grid]
  | succ n ih =>
    simp only [grid, List.length_append, List.length_map, List.length_range, id,
      Nat.mul_add, ih, Nat.add_sub_cancel, Nat.add_mul, Nat.one_mul]
    cases n <;> simp [Nat.mul_add, Nat.add_mul] <;> omega

-- All three fixed schedules have the same number of eligible pairs.
theorem fixed (B : Nat) (gs : List Guard) (s : Slots) (hc : covers B gs)
    (hs : ∀ g ∈ gs, g.slots = s) :
    (B-1) * (B-2) ≤ 2 * gs.length := by
  let decode (g : Guard) := match s with
    | .left => (g.a, g.b)
    | .outside => (g.a, g.b-1)
    | .right => (g.a-1, g.b-1)
  have sub : grid id (B-1) ⊆ gs.map decode := by
    intro p hp
    obtain ⟨a,b⟩ := p
    obtain ⟨hb,ha⟩ := (mem_grid _ _ _).mp hp
    simp only [id] at ha hb
    apply List.mem_map.mpr
    cases s with
    | left =>
      obtain ⟨g,hg,h⟩ := hc a b (b+1) ha (by omega) (by omega)
      simp [hits, hs g hg] at h
      exact ⟨g,hg,by simp [decode, h]⟩
    | outside =>
      obtain ⟨g,hg,h⟩ := hc a b (b+1) ha (by omega) (by omega)
      simp [hits, hs g hg] at h
      exact ⟨g,hg,by simp [decode, h]⟩
    | right =>
      obtain ⟨g,hg,h⟩ := hc 0 (a+1) (b+1) (by omega) (by omega) (by omega)
      simp [hits, hs g hg] at h
      exact ⟨g,hg,by simp [decode, h]⟩
  have bound := (distinct _ _).length_le_of_subset sub
  rw [List.length_map] at bound
  have t := triangle (B-1)
  rw [Nat.sub_sub] at t
  rw [← t]
  exact Nat.mul_le_mul_left 2 bound

-- A pair identifies at most one arithmetic progression i, i+d, i+2d.
def decodeAP (g : Guard) : Nat × Nat :=
  match g.slots with
  | .left => (g.a, g.b-g.a-1)
  | .outside => (g.a, (g.b-g.a)/2-1)
  | .right => (2*g.a-g.b, g.b-g.a-1)

def starts (B r : Nat) := B - 2*(r+1)

theorem progressions (B n : Nat) (h : 2*n ≤ B) :
    (grid (starts B) n).length + n*(n+1) = n*B := by
  induction n with
  | zero => simp [grid]
  | succ n ih =>
    specialize ih (by omega)
    simp only [grid, List.length_append, List.length_map, List.length_range, starts,
      Nat.add_mul, Nat.mul_add, Nat.one_mul, Nat.mul_one] at ih ⊢
    omega

theorem adaptive (B : Nat) (gs : List Guard) (hc : covers B gs) :
    (B/2) * (B - B/2 - 1) ≤ gs.length := by
  have sub : grid (starts B) (B/2) ⊆ gs.map decodeAP := by
    intro p hp
    obtain ⟨i,r⟩ := p
    obtain ⟨_,hi⟩ := (mem_grid _ _ _).mp hp
    simp only [starts] at hi
    obtain ⟨g,hg,h⟩ := hc i (i+r+1) (i+2*(r+1)) (by omega) (by omega) (by omega)
    refine List.mem_map.mpr ⟨g,hg,?_⟩
    cases e : g.slots <;> simp [hits, decodeAP, e] at h ⊢ <;> omega
  have bound := (distinct _ _).length_le_of_subset sub
  rw [List.length_map] at bound
  have t := progressions B (B/2) (by omega)
  rw [Nat.sub_sub, Nat.mul_sub]
  omega

#print axioms mem_grid
#print axioms distinct
#print axioms triangle
#print axioms fixed
#print axioms progressions
#print axioms adaptive
end PairCover
