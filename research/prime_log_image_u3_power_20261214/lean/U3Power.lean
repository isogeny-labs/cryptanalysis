/-!
# The algebraic expansion behind the sparse `U^3` algorithm

Core Lean 4 only (`leanprover/lean4:v4.35.0`), no Mathlib, zero sorries, no custom axioms.

`native/u3-power/src/sparse.rs` evaluates `||f||_{U^3}^8 = N^{-1} ∑_h ||Δ_h f||_{U^2}^4` for
`f = 1_A - α` without any FFT, by expanding `Δ_h f(x) = f(x) f(x+h)` into convolutions of `1_A`.
Two facts carry that algorithm, and both are proved here.

1. `pointwise_expand` / `corr_expand` — **the expansion itself.** With `u x = 1_A(x) 1_A(x+h)`,
   `b x = 1_A(x) + 1_A(x+h)` we have `Δ_h f = u - α b + α²`, and the correlation
   `C_g(s) = ∑_x g(x) g(x+s)` of `g = u - α b + α²` splits into exactly the seven sums the Rust
   code accumulates:

   `C_g(s) = C_u(s) - α [X(s) + X'(s)] + α² [M + M'] + α² C_b(s) - α³ [B + B'] + α⁴ n`.

   It is stated over `Int` with `α`, `u`, `b` free. Since `ℤ[u₁,u₂,b₁,b₂,α]` is the free commutative
   ring on those generators, proving it over `Int` with free variables *is* the identity in every
   commutative ring, which is why no analysis is needed for this part.

2. `m_eq_ca` — **`m_h = C_a(h)` exactly.** The number of `x ∈ A` with `x + h ∈ A` equals the number
   of ordered pairs in `A²` whose difference is `h`. This is what lets the `h`-aggregate of the
   algorithm be closed-form (`∑_h m_h = |A|²`, `∑_h m_h² = ∑_s C_a(s)²`), so the implementation needs
   no table of `R(t) = ∑_s C_a(s) C_a(s+t)` and no second transform.

## Recorded gap (not formalised here)
The brief asks, ideally, for the full Gowers identity
`||f||_{U^3}^8 = N^{-1} ∑_h ||Δ_h f||_{U^2}^4` on `ZMod N`. Section 3 below proves that identity in un-normalised
form over the full index list of `Z/n` (`gowers_identity_unnormalised`: the cube average and the derivative form
are the same quadruple sum, pointwise and hence summed); the normalisation by `N^{-4}` is the same on both sides.
What is **not** proved here: (i) the statement over `ZMod N` itself and over `ℝ`/`ℂ` (core Lean 4.35 has neither
`ZMod`, `Finset` nor `Real`; they are Mathlib), (ii) the two Cauchy–Schwarz steps that make the *cube-average*
definition a norm (`||f||_{U^2} ≤ ||f||_{U^3}`, non-degeneracy for prime `N`), which need an ordered field and
`Finset` inequalities. Those are checked numerically instead: `sparse::tests::sparse_matches_brute_force_n31`
against the `O(N^4)` definition and `sparse::tests::dense_equals_sparse_n2027` against the independent dense FFT
implementation of `isogeny-labs/cryptanalysis#2796`. That numerical agreement is evidence, not proof.
-/
namespace U3Power

/-- Sum of an `Int`-valued function over a list. -/
def SZ (L : List Nat) (g : Nat → Int) : Int := (L.map g).sum

theorem SZ_nil (g : Nat → Int) : SZ [] g = 0 := rfl

theorem SZ_cons (x : Nat) (L : List Nat) (g : Nat → Int) : SZ (x :: L) g = g x + SZ L g := by
  simp [SZ]

theorem SZ_add (L : List Nat) (g h : Nat → Int) :
    SZ L (fun x => g x + h x) = SZ L g + SZ L h := by
  induction L with
  | nil => simp [SZ]
  | cons x L ih => rw [SZ_cons, SZ_cons, SZ_cons, ih]; grind

theorem SZ_sub (L : List Nat) (g h : Nat → Int) :
    SZ L (fun x => g x - h x) = SZ L g - SZ L h := by
  induction L with
  | nil => simp [SZ]
  | cons x L ih => rw [SZ_cons, SZ_cons, SZ_cons, ih]; grind

theorem SZ_smul (L : List Nat) (c : Int) (g : Nat → Int) :
    SZ L (fun x => c * g x) = c * SZ L g := by
  induction L with
  | nil => simp [SZ]
  | cons x L ih => rw [SZ_cons, SZ_cons, ih]; grind

theorem SZ_const (L : List Nat) (c : Int) : SZ L (fun _ => c) = c * (L.length : Int) := by
  induction L with
  | nil => simp [SZ]
  | cons x L ih => rw [SZ_cons, ih]; simp [List.length_cons]; grind

theorem SZ_congr (L : List Nat) (g h : Nat → Int) (H : ∀ x ∈ L, g x = h x) : SZ L g = SZ L h := by
  induction L with
  | nil => rfl
  | cons x L ih =>
    rw [SZ_cons, SZ_cons, H x (by simp), ih (fun y hy => H y (by simp [hy]))]

/-! ### 1. The expansion -/

/-- `Δ_h f = u - α b + α²` evaluated at one point. -/
def gval (u b : Nat → Int) (al : Int) (x : Nat) : Int := u x - al * b x + al * al

/-- The pointwise product identity: the whole expansion in five free variables. -/
theorem pointwise_expand (u1 u2 b1 b2 al : Int) :
    (u1 - al * b1 + al * al) * (u2 - al * b2 + al * al)
      = u1 * u2 - al * (u1 * b2 + b1 * u2) + al * al * (u1 + u2)
        + al * al * (b1 * b2) - al * al * al * (b1 + b2) + al * al * al * al := by
  grind

/-- **The correlation expansion used by `sparse.rs`.** For any shift map `sh` (in the harness
`sh x = (x + s) % N`), the correlation of `g = u - α b + α²` over an index list splits into exactly
the seven sums the implementation accumulates. -/
theorem corr_expand (L : List Nat) (sh : Nat → Nat) (u b : Nat → Int) (al : Int) :
    SZ L (fun x => gval u b al x * gval u b al (sh x))
      = SZ L (fun x => u x * u (sh x))
        - al * (SZ L (fun x => u x * b (sh x)) + SZ L (fun x => b x * u (sh x)))
        + al * al * (SZ L (fun x => u x) + SZ L (fun x => u (sh x)))
        + al * al * SZ L (fun x => b x * b (sh x))
        - al * al * al * (SZ L (fun x => b x) + SZ L (fun x => b (sh x)))
        + al * al * al * al * (L.length : Int) := by
  have step : SZ L (fun x => gval u b al x * gval u b al (sh x))
      = SZ L (fun x =>
          (u x * u (sh x)
            - al * (u x * b (sh x) + b x * u (sh x))
            + al * al * (u x + u (sh x))
            + al * al * (b x * b (sh x))
            - al * al * al * (b x + b (sh x))
            + al * al * al * al)) := by
    refine SZ_congr L _ _ (fun x _ => ?_)
    simp only [gval]
    exact pointwise_expand (u x) (u (sh x)) (b x) (b (sh x)) al
  rw [step]
  rw [SZ_add, SZ_sub, SZ_add, SZ_add, SZ_sub]
  rw [SZ_const]
  rw [SZ_smul L (al * al * al) (fun x => b x + b (sh x))]
  rw [SZ_smul L (al * al) (fun x => b x * b (sh x))]
  rw [SZ_smul L (al * al) (fun x => u x + u (sh x))]
  rw [SZ_smul L al (fun x => u x * b (sh x) + b x * u (sh x))]
  rw [SZ_add L (fun x => u x) (fun x => u (sh x))]
  rw [SZ_add L (fun x => b x) (fun x => b (sh x))]
  rw [SZ_add L (fun x => u x * b (sh x)) (fun x => b x * u (sh x))]

/-! ### 2. `m_h = C_a(h)` -/

/-- Number of elements of `L` equal to `v`. -/
def cnt (L : List Nat) (v : Nat) : Nat := (L.map (fun x => if x = v then 1 else 0)).sum

theorem cnt_nil (v : Nat) : cnt [] v = 0 := rfl

theorem cnt_cons (x : Nat) (L : List Nat) (v : Nat) :
    cnt (x :: L) v = (if x = v then 1 else 0) + cnt L v := by
  simp [cnt]

/-- On a duplicate-free list, the count of `v` is the membership indicator. -/
theorem cnt_of_nodup : ∀ (L : List Nat), L.Nodup → ∀ v : Nat,
    cnt L v = if v ∈ L then 1 else 0 := by
  intro L
  induction L with
  | nil => intro _ v; simp [cnt_nil]
  | cons x L ih =>
    intro hnd v
    have hx : x ∉ L := (List.nodup_cons.mp hnd).1
    have hL : L.Nodup := (List.nodup_cons.mp hnd).2
    rw [cnt_cons, ih hL v]
    by_cases h : x = v
    · subst h
      simp [hx]
    · simp [h, List.mem_cons, Ne.symm h]

/-- Sum over a list of `Nat`-valued `g`. -/
def SN (L : List Nat) (g : Nat → Nat) : Nat := (L.map g).sum

theorem SN_congr (L : List Nat) (g h : Nat → Nat) (H : ∀ x ∈ L, g x = h x) : SN L g = SN L h := by
  induction L with
  | nil => rfl
  | cons x L ih =>
    simp only [SN, List.map_cons, List.sum_cons] at *
    rw [H x (by simp), ih (fun y hy => H y (by simp [hy]))]

/-- `m_h := #{x ∈ A : x + h ∈ A}` (the set `S = A ∩ (A - h)` the algorithm builds). -/
def mh (A : List Nat) (n h : Nat) : Nat :=
  SN A (fun x => if (x + h) % n ∈ A then 1 else 0)

/-- `C_a(h) := ∑_{x ∈ A} #{y ∈ A : y = x + h}`, the autocorrelation the algorithm tabulates. -/
def ca (A : List Nat) (n h : Nat) : Nat := SN A (fun x => cnt A ((x + h) % n))

/-- **`m_h = C_a(h)`.** This is what makes `∑_h m_h = |A|²` and `∑_h m_h² = ∑_s C_a(s)²`, so the
sparse algorithm needs no `R(t)` table and no second transform. -/
theorem m_eq_ca (A : List Nat) (hnd : A.Nodup) (n h : Nat) : mh A n h = ca A n h := by
  rw [mh, ca]
  exact SN_congr A _ _ (fun x _ => (cnt_of_nodup A hnd ((x + h) % n)).symm)

/-! ### 3. The Gowers identity, un-normalised -/

/-- The `U^3` cube average at base `x` with edges `a, b, c`: the product of `f` over the eight vertices of the
cube, indices reduced modulo `n`. -/
def cube8 (f : Nat → Int) (n x a b c : Nat) : Int :=
  f (x % n) * f ((x + a) % n) * f ((x + b) % n) * f ((x + c) % n)
    * f ((x + a + b) % n) * f ((x + a + c) % n) * f ((x + b + c) % n) * f ((x + a + b + c) % n)

/-- `Δ_h f(y) = f(y) f(y + h)`, indices reduced modulo `n`. -/
def der (f : Nat → Int) (n h y : Nat) : Int := f (y % n) * f ((y + h) % n)

/-- `Δ_h f(x) · Δ_h f(x+a) · Δ_h f(x+b) · Δ_h f(x+a+b)`: the summand of `||Δ_h f||_{U^2}^4`. -/
def u2sq (f : Nat → Int) (n x h a b : Nat) : Int :=
  der f n h x * der f n h (x + a) * der f n h (x + b) * der f n h (x + a + b)

/-- **Pointwise Gowers identity.** The cube average with edges `a, b, h` is the `U^2`-summand of `Δ_h f`. -/
theorem cube8_eq_u2sq (f : Nat → Int) (n x a b h : Nat) : cube8 f n x a b h = u2sq f n x h a b := by
  simp only [cube8, der, u2sq]
  ac_rfl

/-- Quadruple sums agree when the summands agree pointwise. -/
theorem SZ4_congr (L : List Nat) (g h : Nat → Nat → Nat → Nat → Int)
    (H : ∀ x a b c, g x a b c = h x a b c) :
    SZ L (fun x => SZ L (fun a => SZ L (fun b => SZ L (fun c => g x a b c))))
      = SZ L (fun x => SZ L (fun a => SZ L (fun b => SZ L (fun c => h x a b c)))) := by
  refine SZ_congr L _ _ (fun x _ => SZ_congr L _ _ (fun a _ => SZ_congr L _ _ (fun b _ =>
    SZ_congr L _ _ (fun c _ => H x a b c))))

/-- **The Gowers identity, un-normalised, over the full index list of `Z/n`.**
`Σ_x Σ_a Σ_b Σ_h ∏_{vertices v of the cube (x; a, b, h)} f(v) = Σ_x Σ_a Σ_b Σ_h Δ_h f(x) Δ_h f(x+a) Δ_h f(x+b) Δ_h f(x+a+b)`,
that is `N^4 · ||f||_{U^3}^8 = Σ_h N^3 · ||Δ_h f||_{U^2}^4` for `f` on `Z/n` (every index reduced mod `n`).
Dividing by `N^4` gives the normalised form; the proof needs nothing about `n` (it is a finite rearrangement),
so the hypothesis "prime" of the brief is not used. See "Recorded gap" below for what is NOT proved. -/
theorem gowers_identity_unnormalised (f : Nat → Int) (n : Nat) :
    SZ (List.range n) (fun x => SZ (List.range n) (fun a => SZ (List.range n) (fun b =>
      SZ (List.range n) (fun h => cube8 f n x a b h))))
      = SZ (List.range n) (fun x => SZ (List.range n) (fun a => SZ (List.range n) (fun b =>
        SZ (List.range n) (fun h => u2sq f n x h a b)))) :=
  SZ4_congr _ _ _ (fun x a b h => cube8_eq_u2sq f n x a b h)

end U3Power
