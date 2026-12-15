/-!
# QrsNorm: the monic Riemann-Roch norm quotient and the tower split identity

Core Lean 4 only (no Mathlib, no lake dependencies); commutative-ring reasoning is done with the
built-in `grind` ring solver over `Lean.Grind.CommRing`.

A univariate polynomial identity "N(x) = (x - X) * C(x) for every x" over an arbitrary commutative ring
with explicit coefficients for C is exactly divisibility with that quotient, because the identity is
proved for a variable `x` of the ring (no evaluation point is special): it is the identity of the formal
polynomials. (Mathlib's `Polynomial` type is not used; this is the gap recorded in REPORT.md.)

Notation, as in `PROTOCOL.md` section 2: curve `y^2 = f(x) = x^3 + a x + b`, `R = (X, Y)` a point
(`Y^2 = f(X)`), section `g = u + v y` vanishing at `-R`, `d = x - X`.
-/

namespace QrsNorm

variable {α : Type} [Lean.Grind.CommRing α]

/-- The curve cubic. -/
def f (a b x : α) : α := x ^ 3 + a * x + b

/-- Generic reason the norm is divisible by `x - X`: if `u(X) = v(X) * Y` and `f(X) = Y^2`, then
`N(X) = u(X)^2 - v(X)^2 f(X) = 0`. -/
theorem norm_vanishes_at_xR (a b X Y U V : α) (hcurve : Y * Y = f a b X) (hsec : U - V * Y = 0) :
    U * U - V * V * f a b X = 0 := by
  have hU : U = V * Y := by grind
  subst hU
  rw [← hcurve]
  grind

/-! ### m = 2: `u = Y + u0 (x - X)`, `v = 1`, `C = (f - u^2)/(x - X)` -/

/-- Explicit quotient coefficients for `m = 2`. -/
def C2 (a X Y u0 x : α) : α :=
  x ^ 2 + (X - u0 ^ 2) * x + (X ^ 2 + a - 2 * Y * u0 + u0 ^ 2 * X)

theorem m2_divides (a b X Y u0 : α) (h : Y * Y = f a b X) (x : α) :
    f a b x - (Y + u0 * (x - X)) ^ 2 = (x - X) * C2 a X Y u0 x := by
  unfold f C2 at *
  grind

/-- `C2` is monic of degree 2: the coefficient list is `[X^2+a-2Yu0+u0^2X, X-u0^2, 1]`. -/
theorem m2_monic (a X Y u0 x : α) :
    C2 a X Y u0 x = 1 * x ^ 2 + (X - u0 ^ 2) * x + (X ^ 2 + a - 2 * Y * u0 + u0 ^ 2 * X) := by
  unfold C2
  grind

/-! ### m = 3: `u = d^2 + u1 d + v0 Y`, `v = v0`, `C = (u^2 - v0^2 f)/(x - X)` -/

def C3 (a X Y u1 v0 x : α) : α :=
  x ^ 3 + (-3 * X + 2 * u1 - v0 ^ 2) * x ^ 2
    + (3 * X ^ 2 - 4 * u1 * X + (u1 ^ 2 + 2 * (v0 * Y)) - v0 ^ 2 * X) * x
    + (-(X ^ 3) + 2 * u1 * X ^ 2 - (u1 ^ 2 + 2 * (v0 * Y)) * X + 2 * u1 * (v0 * Y) - v0 ^ 2 * (X ^ 2 + a))

theorem m3_divides (a b X Y u1 v0 : α) (h : Y * Y = f a b X) (x : α) :
    ((x - X) ^ 2 + u1 * (x - X) + v0 * Y) ^ 2 - v0 ^ 2 * f a b x = (x - X) * C3 a X Y u1 v0 x := by
  unfold f C3 at *
  grind

/-! ### m = 4: `u = u2 d^2 + u1 d + v0 Y`, `v = d + v0`, `C = (v^2 f - u^2)/(x - X)` -/

def C4 (a X Y u1 u2 v0 x : α) : α :=
  x ^ 4 + (X + 2 * (v0 - X) - u2 ^ 2) * x ^ 3
    + (X ^ 2 + a + 2 * (v0 - X) * X + (v0 - X) ^ 2 + 3 * X * u2 ^ 2 - 2 * u1 * u2) * x ^ 2
    + (2 * (v0 - X) * (X ^ 2 + a) + (v0 - X) ^ 2 * X + Y ^ 2 - 3 * X ^ 2 * u2 ^ 2 + 4 * X * u1 * u2
        - (u1 ^ 2 + 2 * u2 * (v0 * Y))) * x
    + ((v0 - X) ^ 2 * (X ^ 2 + a) - X * Y ^ 2 + 2 * v0 * Y ^ 2 + X ^ 3 * u2 ^ 2 - 2 * u1 * u2 * X ^ 2
        + X * (u1 ^ 2 + 2 * u2 * (v0 * Y)) - 2 * u1 * (v0 * Y))

theorem m4_divides (a b X Y u1 u2 v0 : α) (h : Y * Y = f a b X) (x : α) :
    ((x - X) + v0) ^ 2 * f a b x - (u2 * (x - X) ^ 2 + u1 * (x - X) + v0 * Y) ^ 2
      = (x - X) * C4 a X Y u1 u2 v0 x := by
  unfold f C4 at *
  grind

/-! ### Tower split: `M_t - c = (M_{t-1} - gamma)(M_{t-1} + gamma)` -/

/-- Kummer chain `M_t(x) = x^(2^t)` by iterated squaring. -/
def kum (x : α) : Nat → α
  | 0 => x
  | t + 1 => kum x t * kum x t

/-- Dickson chain `D_(2^t)`: `z -> z^2 - 2` iterated. -/
def dick (x : α) : Nat → α
  | 0 => x
  | t + 1 => dick x t * dick x t - 2

theorem kum_split (x γ c : α) (hc : γ * γ = c) (t : Nat) :
    kum x (t + 1) - c = (kum x t - γ) * (kum x t + γ) := by
  simp only [kum]
  rw [← hc]
  grind

theorem dick_split (x γ c : α) (hc : γ * γ = c + 2) (t : Nat) :
    dick x (t + 1) - c = (dick x t - γ) * (dick x t + γ) := by
  simp only [dick]
  grind

/-- Coprimality of the two split factors when `2 γ` is a unit: the cofactors differ by the constant `2 γ`,
so a common root of both would give `2 γ = 0`. Stated as the Bezout identity. -/
theorem split_factors_bezout (A γ : α) : (A + γ) - (A - γ) = 2 * γ := by grind

end QrsNorm

#print axioms QrsNorm.norm_vanishes_at_xR
#print axioms QrsNorm.m2_divides
#print axioms QrsNorm.m3_divides
#print axioms QrsNorm.m4_divides
#print axioms QrsNorm.kum_split
#print axioms QrsNorm.dick_split
