/-!
# Multiplicative energy of a log image: representation-function identity and coset invariance

Core Lean 4 only (`leanprover/lean4:v4.35.0`), no Mathlib, zero sorries, no custom axioms.
Finite sets are `List Nat` (residues modulo `N`), sums are `List.sum` of maps.

1. `Ex_eq_sum_rep_sq`:  `E^x(A) = ∑_{r<N} r_A(r)^2` where `E^x(A) = #{(a,b,c,d) ∈ A^4 : ab ≡ cd (mod N)}`
   and `r_A(r) = #{(a,b) ∈ A^2 : ab ≡ r (mod N)}`; with `ab ≢ 0` the `r = 0` term vanishes, so the sum runs over `F_N^*`
   (`rep_zero_of_units`).
2. `prod_orbit_invariant`: if `λ^3 ≡ 1 (mod N)` and `A` is closed under multiplication by `λ` (a union of cosets of the
   order-3 subgroup `H = {1, λ, λ^2}`), then the product set `A·A` is `H`-invariant: `x ∈ A·A ↔ λ x ∈ A·A`.

Recorded gap (not formalised): the cardinality consequence `3 ∣ |A·A ∖ {0}|` and the multiplicity statement `r_A(λ r) = r_A(r)`
need `Finset` bijections (Mathlib); here they are measured exactly by the Rust crate (product set 432 vs 1024 on the
`j = 0` control), not proved.
-/
namespace LogImageEnergy

/-- Sum of `g` over a list. -/
def S {α : Type} (L : List α) (g : α → Nat) : Nat := (L.map g).sum

theorem S_nil {α : Type} (g : α → Nat) : S ([] : List α) g = 0 := rfl

theorem S_cons {α : Type} (x : α) (L : List α) (g : α → Nat) : S (x :: L) g = g x + S L g := by
  simp [S]

theorem S_append {α : Type} (L M : List α) (g : α → Nat) : S (L ++ M) g = S L g + S M g := by
  simp [S, List.sum_append]

theorem S_add {α : Type} (L : List α) (g h : α → Nat) : S L (fun x => g x + h x) = S L g + S L h := by
  induction L with
  | nil => rfl
  | cons x L ih => rw [S_cons, S_cons, S_cons, ih]; omega

theorem S_congr {α : Type} (L : List α) (g h : α → Nat) (H : ∀ x ∈ L, g x = h x) : S L g = S L h := by
  induction L with
  | nil => rfl
  | cons x L ih =>
    rw [S_cons, S_cons, H x (by simp), ih (fun y hy => H y (by simp [hy]))]

theorem S_const_zero {α : Type} (L : List α) : S L (fun _ => 0) = 0 := by
  induction L with
  | nil => rfl
  | cons x L ih => rw [S_cons]; simpa using ih

theorem S_zero {α : Type} (L : List α) (g : α → Nat) (H : ∀ x ∈ L, g x = 0) : S L g = 0 := by
  rw [S_congr L g (fun _ => 0) H]
  exact S_const_zero L

/-- Number of `x ∈ L` with `f x = r`. -/
def cnt {α : Type} (L : List α) (f : α → Nat) (r : Nat) : Nat := S L (fun x => if f x = r then 1 else 0)

theorem cnt_cons {α : Type} (x : α) (L : List α) (f : α → Nat) (r : Nat) :
    cnt (x :: L) f r = (if f x = r then 1 else 0) + cnt L f r := by
  simp [cnt, S_cons]

/-- Picking one residue out of `range N`. -/
theorem S_pick (g : Nat → Nat) (k : Nat) : ∀ N : Nat,
    S (List.range N) (fun r => if k = r then g r else 0) = if k < N then g k else 0 := by
  intro N
  induction N with
  | zero => simp [S]
  | succ n ih =>
    rw [List.range_succ, S_append, ih]
    simp only [S, List.map, List.sum_cons, List.sum_nil]
    by_cases h1 : k < n
    · have : k ≠ n := by omega
      simp [h1, this]
      omega
    · by_cases h2 : k = n
      · subst h2; simp
      · have : ¬ k < n + 1 := by omega
        simp [h1, h2, this]

/-- Grouping a sum over the value of `f` (all values `< N`). -/
theorem S_group {α : Type} (N : Nat) (f : α → Nat) (g : Nat → Nat) :
    ∀ L : List α, (∀ x ∈ L, f x < N) →
      S L (fun x => g (f x)) = S (List.range N) (fun r => cnt L f r * g r) := by
  intro L
  induction L with
  | nil =>
    intro _
    have : S (List.range N) (fun r => cnt ([] : List α) f r * g r) = S (List.range N) (fun _ => 0) :=
      S_congr _ _ _ (fun r _ => by simp [cnt, S_nil])
    rw [this, S_nil]
    exact (S_const_zero _).symm
  | cons x L ih =>
    intro hf
    have hx : f x < N := hf x (by simp)
    have hL : ∀ y ∈ L, f y < N := fun y hy => hf y (by simp [hy])
    rw [S_cons, ih hL]
    have step : S (List.range N) (fun r => cnt (x :: L) f r * g r)
        = S (List.range N) (fun r => (if f x = r then g r else 0) + cnt L f r * g r) := by
      apply S_congr
      intro r _
      rw [cnt_cons]
      by_cases h : f x = r <;> simp [h, Nat.add_mul]
    rw [step, S_add, S_pick g (f x) N]
    simp [hx]

/-- Ordered pairs of `A × A`. -/
def pairs (A : List Nat) : List (Nat × Nat) := A.flatMap (fun a => A.map (fun b => (a, b)))

theorem mem_pairs (A : List Nat) (p : Nat × Nat) : p ∈ pairs A ↔ p.1 ∈ A ∧ p.2 ∈ A := by
  obtain ⟨a, b⟩ := p
  simp [pairs, List.mem_flatMap, List.mem_map]

/-- Product of a pair modulo `N`. -/
def pm (N : Nat) (p : Nat × Nat) : Nat := p.1 * p.2 % N

/-- Multiplicative energy: number of `(a,b,c,d) ∈ A^4` with `ab ≡ cd (mod N)`, as a double sum over pairs. -/
def Ex (A : List Nat) (N : Nat) : Nat :=
  S (pairs A) (fun p => S (pairs A) (fun q => if pm N p = pm N q then 1 else 0))

/-- Representation function `r_A(r) = #{(a,b) ∈ A^2 : ab ≡ r (mod N)}`. -/
def rep (A : List Nat) (N r : Nat) : Nat := cnt (pairs A) (pm N) r

theorem Ex_eq_sum_rep_sq (A : List Nat) (N : Nat) (hN : 0 < N) :
    Ex A N = S (List.range N) (fun r => rep A N r * rep A N r) := by
  have h1 : Ex A N = S (pairs A) (fun p => rep A N (pm N p)) := by
    unfold Ex rep cnt
    apply S_congr
    intro p _
    apply S_congr
    intro q _
    by_cases h : pm N p = pm N q <;> simp [h, eq_comm]
  rw [h1]
  exact S_group N (pm N) (rep A N) (pairs A) (fun p _ => Nat.mod_lt _ hN)

/-- If no product of two elements vanishes mod `N` (e.g. `N` prime and `A ⊆ F_N^*`), the `r = 0` term is empty,
so the energy is a sum over the nonzero residues. -/
theorem rep_zero_of_units (A : List Nat) (N : Nat) (H : ∀ a ∈ A, ∀ b ∈ A, a * b % N ≠ 0) :
    rep A N 0 = 0 := by
  unfold rep cnt
  apply S_zero
  intro p hp
  have := (mem_pairs A p).1 hp
  have h := H p.1 this.1 p.2 this.2
  simp [pm, h]

/-- `x` is a product `a * b mod N` with `a, b ∈ A`. -/
def inProd (A : List Nat) (N x : Nat) : Prop := ∃ a ∈ A, ∃ b ∈ A, a * b % N = x

theorem prod_closed (A : List Nat) (N h : Nat) (hA : ∀ a ∈ A, h * a % N ∈ A) (x : Nat)
    (hx : inProd A N x) : inProd A N (h * x % N) := by
  obtain ⟨a, ha, b, hb, rfl⟩ := hx
  refine ⟨h * a % N, hA a ha, b, hb, ?_⟩
  rw [Nat.mul_mod_mod, Nat.mod_mul_mod, Nat.mul_assoc]

/-- The product set of a union of cosets of the order-3 subgroup `{1, λ, λ^2}` is invariant under `λ`:
`x ∈ A·A ↔ λ x ∈ A·A` (for `x < N`, `λ^3 ≡ 1`). -/
theorem prod_orbit_invariant (A : List Nat) (N l : Nat) (_hN : 1 < N) (hl : l * l * l % N = 1)
    (hA : ∀ a ∈ A, l * a % N ∈ A) (x : Nat) (hxN : x < N) :
    inProd A N x ↔ inProd A N (l * x % N) := by
  constructor
  · exact prod_closed A N l hA x
  · intro h
    have h2 := prod_closed A N l hA _ h
    have h3 := prod_closed A N l hA _ h2
    have e : l * (l * (l * x % N) % N) % N = x := by
      have : l * (l * (l * x % N) % N) % N = (l * l * l % N) * x % N := by
        rw [Nat.mul_mod_mod, ← Nat.mul_assoc, Nat.mul_mod_mod, Nat.mod_mul_mod, Nat.mul_assoc (l * l) l x]
      rw [this, hl, Nat.one_mul, Nat.mod_eq_of_lt hxN]
    rwa [e] at h3

end LogImageEnergy
