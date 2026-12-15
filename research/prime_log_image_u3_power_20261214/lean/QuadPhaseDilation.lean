/-!
# Quadratic-phase histograms of a subset of `Z/N`: dilation and negation-closure

Core Lean 4 only (`leanprover/lean4:v4.35.0`), no Mathlib, zero sorries, no custom axioms.
Finite sets are `List Nat` (residues modulo `N`), sums are `List.sum` of maps, in the style of
`research/prime_log_image_u3_ex_20261213/lean/LogImageEnergy.lean`.

The study `research/prime_log_image_u3_power_20261214` measures the quadratic-phase correlation

  `S_a(A) = ∑_{x ∈ A} e(a x² / N) − α g_a`,   `Γ_a(A) = |S_a(A)| / |A|`,   `Γ*(A) = max_a Γ_a(A)`

of a factor-base log image `A ⊆ Z/N`. Because `A = log_G(V)` depends on the generator `G`, and changing `G` replaces `A` by
`cA` for a unit `c`, the threshold reported by that study is only well defined if `Γ*` is generator independent.
`S_a` is determined by the **quadratic-phase histogram**

  `hist N A a v = #{x ∈ A : a x² ≡ v (mod N)}`,

since `∑_{x ∈ A} e(a x²/N) = ∑_{v < N} hist N A a v · e(v/N)`. This file proves the combinatorial core:

* `hist_dilation` : `hist N (A.map (c * · % N)) a v = hist N A (a * c * c % N) v` — dilating the set by `c` is exactly
  reindexing the frequency by `c²`. Hence `{Γ_a(cA)}_a` is a permutation of `{Γ_a(A)}_a` and `Γ*(cA) = Γ*(A)`.
* `hist_negPairs_even` : a negation-closed set built as `pairs.flatMap (fun k => [k, N - k])` — exactly how the Rust
  harness builds every set — has `hist N A a v = 2 * hist N pairs a v`, so every histogram bin is even.
* `hist_total` : `∑_{v < N} hist N A a v = |A|` when `N > 0` (the histogram really is a partition of `A`).

## Recorded gap (not formalised here)
The step from the histogram identity to the complex statement `Γ_a(cA) = Γ_{a c²}(A)`, and the invariance of the Gauss-sum
term `g_a` under `a ↦ a c²` (a reindexing of `∑_{x ∈ Z/N}` by the bijection `x ↦ c x`, needing `Complex` and `Finset`
reindexing from Mathlib), are **not** proved here. They are checked numerically instead by the unit tests
`phase::tests::gauss_sum_magnitude_and_multiplicativity` and `phase::tests::gamma_star_dilation_invariant`
of `native/u3-power`, which is recorded as a measured-not-proved gap in `REPORT.md`.
-/
namespace QuadPhaseDilation

/-- Sum of `g` over a list. -/
def S {α : Type} (L : List α) (g : α → Nat) : Nat := (L.map g).sum

theorem S_nil {α : Type} (g : α → Nat) : S ([] : List α) g = 0 := rfl

theorem S_cons {α : Type} (x : α) (L : List α) (g : α → Nat) : S (x :: L) g = g x + S L g := by
  simp [S]

theorem S_append {α : Type} (L M : List α) (g : α → Nat) : S (L ++ M) g = S L g + S M g := by
  simp [S, List.sum_append]

theorem S_congr {α : Type} (L : List α) (g h : α → Nat) (H : ∀ x ∈ L, g x = h x) : S L g = S L h := by
  induction L with
  | nil => rfl
  | cons x L ih =>
    rw [S_cons, S_cons, H x (by simp), ih (fun y hy => H y (by simp [hy]))]

theorem S_const_zero {α : Type} (L : List α) : S L (fun _ => 0) = 0 := by
  induction L with
  | nil => rfl
  | cons x L ih => rw [S_cons]; simpa using ih

theorem S_add {α : Type} (L : List α) (g h : α → Nat) : S L (fun x => g x + h x) = S L g + S L h := by
  induction L with
  | nil => rfl
  | cons x L ih => rw [S_cons, S_cons, S_cons, ih]; omega

/-- Reindexing a sum along a map: this is the only "change of variables" the file needs. -/
theorem S_map {α β : Type} (L : List α) (g : α → β) (f : β → Nat) : S (L.map g) f = S L (fun x => f (g x)) := by
  simp [S, List.map_map, Function.comp_def]

/-- The quadratic-phase histogram: how many elements of `A` have `a x² ≡ v (mod N)`. -/
def hist (N : Nat) (A : List Nat) (a v : Nat) : Nat :=
  S A (fun x => if a * x * x % N = v then 1 else 0)

theorem hist_nil (N a v : Nat) : hist N [] a v = 0 := rfl

theorem hist_cons (N : Nat) (x : Nat) (A : List Nat) (a v : Nat) :
    hist N (x :: A) a v = (if a * x * x % N = v then 1 else 0) + hist N A a v := by
  simp [hist, S_cons]

/-! ### Modular arithmetic lemmas (core `Nat` only) -/

/-- Reducing twice is reducing once. -/
theorem mod_twice (a N : Nat) : a % N % N = a % N := Nat.mod_mod_of_dvd a (Nat.dvd_refl N)

/-- Congruence of products: the only modular tool the file needs. -/
theorem mul_congr {N a b c d : Nat} (h1 : a % N = b % N) (h2 : c % N = d % N) :
    a * c % N = b * d % N := by
  rw [Nat.mul_mod, h1, h2, ← Nat.mul_mod]

/-- The frequency moves by `c²` when the set is dilated by `c`. -/
theorem quad_dilate (a c x N : Nat) :
    a * (c * x % N) * (c * x % N) % N = a * c * c % N * x * x % N := by
  have hl : a * (c * x % N) * (c * x % N) % N = a * (c * x) * (c * x) % N :=
    mul_congr (mul_congr rfl (mod_twice (c * x) N)) (mod_twice (c * x) N)
  have hr : a * c * c % N * x * x % N = a * c * c * x * x % N :=
    mul_congr (mul_congr (mod_twice (a * c * c) N) rfl) rfl
  have hac : a * (c * x) * (c * x) = a * c * c * x * x := by
    simp [Nat.mul_comm, Nat.mul_left_comm]
  rw [hl, hr, hac]

/-- **Dilation.** Dilating the set by `c` is the same as moving the frequency `a` to `a c²`. -/
theorem hist_dilation (N : Nat) (A : List Nat) (a c v : Nat) :
    hist N (A.map (fun x => c * x % N)) a v = hist N A (a * c * c % N) v := by
  rw [hist, S_map, hist]
  exact S_congr A _ _ (fun x _ => by rw [quad_dilate])

/-! ### Negation closure -/

/-- `(N - k)² ≡ k² (mod N)` for `k ≤ N`, from `m² + 2kN = N² + k²` with `m = N - k`. -/
theorem sq_neg_mod (N k : Nat) (hk : k ≤ N) : (N - k) * (N - k) % N = k * k % N := by
  obtain ⟨m, hm⟩ : ∃ m, N = m + k := ⟨N - k, by omega⟩
  subst hm
  have hsub : m + k - k = m := by omega
  rw [hsub]
  have hc : k * m = m * k := Nat.mul_comm k m
  have key : m * m + 2 * k * (m + k) = (m + k) * (m + k) + k * k := by
    simp only [Nat.mul_add, Nat.add_mul, Nat.mul_assoc]
    omega
  calc m * m % (m + k)
      = (m * m + 2 * k * (m + k)) % (m + k) := by rw [Nat.add_mul_mod_self_right]
    _ = ((m + k) * (m + k) + k * k) % (m + k) := by rw [key]
    _ = (k * k + (m + k) * (m + k)) % (m + k) := by rw [Nat.add_comm]
    _ = k * k % (m + k) := by rw [Nat.add_mul_mod_self_left]

/-- `a (N-k)² ≡ a k² (mod N)` for `k ≤ N`. -/
theorem quad_neg (N a k : Nat) (hk : k ≤ N) : a * (N - k) * (N - k) % N = a * k * k % N := by
  have e : ∀ t : Nat, a * t * t % N = a * (t * t) % N := by
    intro t; rw [Nat.mul_assoc]
  rw [e, e]
  exact mul_congr rfl (sq_neg_mod N k hk)

/-- A set built as `pairs.flatMap (fun k => [k, N - k])` — the exact construction of the Rust harness — has every
histogram bin even, because `k` and `N - k` always land in the same bin. -/
theorem hist_negPairs_even (N : Nat) (pairs : List Nat) (a v : Nat) (hk : ∀ k ∈ pairs, k ≤ N) :
    hist N (pairs.flatMap (fun k => [k, N - k])) a v = 2 * hist N pairs a v := by
  induction pairs with
  | nil => simp [hist, S]
  | cons k ks ih =>
    have hkN : k ≤ N := hk k (by simp)
    have hks : ∀ j ∈ ks, j ≤ N := fun j hj => hk j (by simp [hj])
    have hflat : (k :: ks).flatMap (fun k => [k, N - k])
        = k :: (N - k) :: ks.flatMap (fun k => [k, N - k]) := by simp
    rw [hflat, hist_cons, hist_cons, ih hks, hist_cons, quad_neg N a k hkN]
    by_cases h : a * k * k % N = v <;> simp [h] <;> omega

/-! ### The histogram is a partition of the set -/

theorem S_pick (g : Nat → Nat) (k : Nat) : ∀ N : Nat,
    S (List.range N) (fun r => if k = r then g r else 0) = if k < N then g k else 0 := by
  intro N
  induction N with
  | zero => simp [S]
  | succ n ih =>
    rw [List.range_succ, S_append, ih]
    by_cases h : k = n
    · subst h; simp [S]
    · have hlt : (k < n + 1) = (k < n) := by
        apply propext; constructor <;> intro <;> omega
      simp [S, h, hlt]

/-- `∑_{v < N} hist N A a v = |A|`: every element of `A` is counted in exactly one bin. -/
theorem hist_total (N : Nat) (A : List Nat) (a : Nat) (hN : 0 < N) :
    S (List.range N) (fun v => hist N A a v) = A.length := by
  induction A with
  | nil =>
    have h : S (List.range N) (fun v => hist N ([] : List Nat) a v) = 0 := S_const_zero _
    simpa using h
  | cons x A ih =>
    have e : (fun v => hist N (x :: A) a v)
        = (fun v => (if a * x * x % N = v then 1 else 0) + hist N A a v) := by
      funext v; rw [hist_cons]
    rw [e, S_add, ih, S_pick (fun _ => 1) (a * x * x % N) N]
    have hlt : a * x * x % N < N := Nat.mod_lt _ hN
    simp [hlt]
    omega

end QuadPhaseDilation
