import Lean

/-!
# Formal Algebraic Identities for Complete 8-Sign `cq-horner-m3-all8`, Boolean-Offset Pencil `pencil-qq-horner`, and Gray-Barycentric Nodal Split-Graph Construction

Verified in core Lean 4 (`leanprover/lean4:v4.35.0-rc4`) with zero external dependencies,
zero `sorry`, and zero custom axioms:

1. Complete 8-sign arity-3 cubic-quotient mixed-sign `(ε, ε, -ε)` orbit reduction:
   - Unconditional non-vanishing `E_2 ≠ 0` at every non-2-torsion mixed-sign triple.
   - Exact quadratic-divisor cubic division identity `E_2^2 Q(T) = (E_2 T + c_2 E_2 - E_1) D_ε(T) + (M_1 T + M_0)`.
   - Exact `M_1 = 0 ∧ M_0 = 0` characterization of two distinct common roots `x_1 ≠ x_2`.
   - Vieta rational third-root recovery `E_2 x_3 = E_1 - c_2 E_2` and opposite-sign `M_2 = 0` equivalence.
   - Universal degree-independent leading-coefficient identity `((d-1)α)^2 - ((d-2)α)(2(d-1)α - (d-2)α) = α^2`.
   - All-8-sign split-graph norm divisibility `h(x_i)^2 - f(x_i) = 0`.
2. Boolean-offset ordinate pencil Quotient-Horner invariance and 1-bit-per-slot quartic projection:
   - Constant-offset Horner shift invariance `(h_0(T) + t) mod Q_m(T) = A_0(m) T + (B_0(m) + t)`.
   - Exact same-sign and opposite-sign sum/difference polynomial reductions eliminating Boolean selector variables.
   - Exact 1-bit-per-slot Boolean elimination `∃ u, (u^2 - u = 0 ∧ dx + w2 * u = 0) ↔ dx * (dx + w2) = 0`.
3. Sublinear-`p` Gray-code barycentric single-node sign flip and nodal quotient root validity.
-/

namespace PrimeM3PencilRatchet

open Lean.Grind

/-- At any mixed-sign triple `(x_1, x_2, x_3)` with `x_1 ≠ x_2` and non-zero third ordinate `p_3 ≠ 0`
    over a field of characteristic `≠ 2`, if `D_+(x_1) = 0`, `D_+(x_2) = 0`, `D_-(x_3) = 0`, and
    `D_+(x_3) + D_-(x_3) = -2 * p_3`, then the quadratic leading coefficient `e2` of
    `D_+(T) = e2 * T^2 + e1 * T + e0` is strictly non-zero (`e2 ≠ 0`). -/
theorem mixed_sign_e2_nonzero {K : Type} [Field K]
    (e2 e1 e0 x1 x2 x3 dm3 p3 : K)
    (htwo : (2 : K) ≠ 0)
    (hneq : x1 ≠ x2)
    (hp3 : p3 ≠ 0)
    (hx1 : e2 * x1 ^ 2 + e1 * x1 + e0 = 0)
    (hx2 : e2 * x2 ^ 2 + e1 * x2 + e0 = 0)
    (hdm3 : dm3 = 0)
    (hsum3 : (e2 * x3 ^ 2 + e1 * x3 + e0) + dm3 = -(2 * p3)) :
    e2 ≠ 0 := by
  intro he2
  have hl1 : e1 * x1 + e0 = 0 := by grind
  have hl2 : e1 * x2 + e0 = 0 := by grind
  have he1 : e1 * (x1 - x2) = 0 := by grind
  have he1_zero : e1 = 0 := by grind
  have he0_zero : e0 = 0 := by grind
  have h2p3 : 2 * p3 = 0 := by grind
  have hp3_zero : p3 = 0 := by grind
  exact hp3 hp3_zero

/-- Exact quadratic-divisor cubic division identity for mixed-sign `(ε, ε, -ε)` elimination:
    `e2^2 * (T^3 + c2*T^2 + c1*T + c0) = (e2*T + (c2*e2 - e1))*(e2*T^2 + e1*T + e0) + (m1*T + m0)`
    where `m1 = e2^2*c1 - e2*e0 - e1*(c2*e2 - e1)` and `m0 = e2^2*c0 - e0*(c2*e2 - e1)`. -/
theorem cubic_mixed_sign_division_identity {K : Type} [CommRing K]
    (t c2 c1 c0 e2 e1 e0 : K) :
    e2 ^ 2 * (t ^ 3 + c2 * t ^ 2 + c1 * t + c0) =
      (e2 * t + (c2 * e2 - e1)) * (e2 * t ^ 2 + e1 * t + e0) +
      ((e2 ^ 2 * c1 - e2 * e0 - e1 * (c2 * e2 - e1)) * t +
       (e2 ^ 2 * c0 - e0 * (c2 * e2 - e1))) := by
  grind

/-- Over any field `K`, when `x_1 ≠ x_2` are roots of `D_ε(T) = e2*T^2 + e1*T + e0` with `e2 ≠ 0`,
    both `x_1` and `x_2` are roots of `Q(T) = T^3 + c2*T^2 + c1*T + c0` iff `m1 = 0 ∧ m0 = 0`. -/
theorem cubic_mixed_sign_remainder_zero_iff {K : Type} [Field K]
    (x1 x2 c2 c1 c0 e2 e1 e0 m1 m0 : K)
    (he2 : e2 ≠ 0)
    (hneq : x1 ≠ x2)
    (hd1 : e2 * x1 ^ 2 + e1 * x1 + e0 = 0)
    (hd2 : e2 * x2 ^ 2 + e1 * x2 + e0 = 0)
    (hm1 : m1 = e2 ^ 2 * c1 - e2 * e0 - e1 * (c2 * e2 - e1))
    (hm0 : m0 = e2 ^ 2 * c0 - e0 * (c2 * e2 - e1)) :
    (x1 ^ 3 + c2 * x1 ^ 2 + c1 * x1 + c0 = 0 ∧ x2 ^ 3 + c2 * x2 ^ 2 + c1 * x2 + c0 = 0) ↔
    (m1 = 0 ∧ m0 = 0) := by
  have hdiv1 := cubic_mixed_sign_division_identity x1 c2 c1 c0 e2 e1 e0
  have hdiv2 := cubic_mixed_sign_division_identity x2 c2 c1 c0 e2 e1 e0
  constructor
  · intro ⟨hq1, hq2⟩
    have hr1 : m1 * x1 + m0 = 0 := by grind
    have hr2 : m1 * x2 + m0 = 0 := by grind
    have hm1_diff : m1 * (x1 - x2) = 0 := by grind
    have hm1_zero : m1 = 0 := by grind
    exact ⟨hm1_zero, by grind⟩
  · intro ⟨hm1z, hm0z⟩
    have he2sq : e2 ^ 2 ≠ 0 := by grind
    have hq1 : e2 ^ 2 * (x1 ^ 3 + c2 * x1 ^ 2 + c1 * x1 + c0) = 0 := by grind
    have hq2 : e2 ^ 2 * (x2 ^ 3 + c2 * x2 ^ 2 + c1 * x2 + c0) = 0 := by grind
    exact ⟨by grind, by grind⟩

/-- Vieta linear quotient factor characterization: the linear quotient `e2 * T + (c2 * e2 - e1)`
    vanishes at `x_3` iff `e2 * x_3 = e1 - c2 * e2`. -/
theorem cubic_mixed_sign_vieta_third_root {K : Type} [CommRing K]
    (e2 e1 c2 x3 : K) :
    e2 * x3 + (c2 * e2 - e1) = 0 ↔ e2 * x3 = e1 - c2 * e2 := by
  grind

/-- Clearing `e2^2 ≠ 0` in the opposite-sign third-root equation `D_{-ε}(x_3) = 0` where
    `e2 * x_3 = e1 - c2 * e2` yields the exact polynomial condition `M_2(u, w) = 0`. -/
theorem cubic_mixed_sign_m2_third_root_iff {K : Type} [Field K]
    (e2 e1 c2 x3 e2m e1m e0m : K)
    (he2 : e2 ≠ 0)
    (hx3 : e2 * x3 = e1 - c2 * e2) :
    (e2m * x3 ^ 2 + e1m * x3 + e0m = 0) ↔
    (e2m * (e1 - c2 * e2) ^ 2 + e1m * e2 * (e1 - c2 * e2) + e0m * e2 ^ 2 = 0) := by
  have hid :
      e2 ^ 2 * (e2m * x3 ^ 2 + e1m * x3 + e0m) =
      e2m * (e1 - c2 * e2) ^ 2 + e1m * e2 * (e1 - c2 * e2) + e0m * e2 ^ 2 := by
    grind
  have he2sq : e2 ^ 2 ≠ 0 := by grind
  constructor
  · intro h
    grind
  · intro h
    grind

/-- Universal degree-independent pure-monomial leading coefficient cancellation in `M_1(u, w)`:
    for every degree `d` and non-zero monomial `α = (-1)^{d-2} * ε * h_d * u`, the `w^{2d-2}`
    leading coefficient `((d-1)*α)^2 - ((d-2)*α)*(2*(d-1)*α - (d-2)*α)` equals `α^2` identically,
    with zero characteristic or degree restrictions. -/
theorem mixed_sign_m1_leading_coeff_identity {K : Type} [CommRing K]
    (d alpha : K) :
    ((d - 1) * alpha) ^ 2 - ((d - 2) * alpha) * (2 * (d - 1) * alpha - (d - 2) * alpha) =
      alpha ^ 2 := by
  grind

/-- All-8-sign split-graph norm vanishing: at any root `x_i` of `Q_{u,w}(T)` where `u ≠ 0`,
    `p_i^2 = u^2 * f_i`, and `p_i = u * eps_i * h_i` with `eps_i^2 = 1` (covering both `+1` and `-1`
    ordinals simultaneously), `h_i^2 - f_i = 0` holds unconditionally. -/
theorem mixed_sign_sign_square_split_norm {K : Type} [Field K]
    (u pi eps hi fi : K)
    (hu : u ≠ 0)
    (heps : eps ^ 2 = 1)
    (hcurve : pi ^ 2 = u ^ 2 * fi)
    (hord : pi = u * eps * hi) :
    hi ^ 2 - fi = 0 := by
  have husq : u ^ 2 ≠ 0 := by grind
  have hdiff : u ^ 2 * (hi ^ 2 - fi) = 0 := by grind
  grind

/-- Boolean-offset pencil Quotient-Horner shift invariance: adding any constant offset `t` to `h_0(T)`
    leaves the quadratic-quotient Horner quotient `q(T)` and linear remainder slope `a_0(m)` completely
    unchanged and shifts only the constant term `b_0(m)` by `+t`. -/
theorem pencil_horner_shift_invariance {K : Type} [CommRing K]
    (T u v qT a0 b0 t : K) :
    (qT * (T ^ 2 - u * T + v) + (a0 * T + b0)) + t =
      qT * (T ^ 2 - u * T + v) + (a0 * T + (b0 + t)) := by
  grind

/-- Exact same-sign sum/difference reduction on an offset pencil `y = ±(h_0(x) + t)`:
    over any field `K` with `2 ≠ 0`, when `x + z = u` and `x - z = δ`, the shifted same-sign
    secant equations hold iff the shifted shared sum polynomial and difference equation vanish. -/
theorem pencil_same_sign_sum_diff_iff {K : Type} [Field K]
    (x z u delta eps a0 b0 t1 t2 m r s : K)
    (htwo : (2 : K) ≠ 0)
    (hsum : x + z = u)
    (hdiff : x - z = delta) :
    ((eps * a0 - m) * x + (eps * (b0 + t1) + m * r + s) = 0 ∧
     (eps * a0 - m) * z + (eps * (b0 + t2) + m * r + s) = 0) ↔
    (((eps * a0 - m) * u + 2 * (eps * b0 + m * r + s)) + eps * (t1 + t2) = 0 ∧
     (eps * a0 - m) * delta + eps * (t1 - t2) = 0) := by
  grind

/-- Univariate GCD generator necessity for same-sign offset-pencil pairs `(t_1, t_2)`:
    eliminating `δ` via `δ^2 = disc` and `eps^2 = 1` gives the univariate polynomial pair
    `S_ε(m) + ε*(t_1 + t_2) = 0` and `(ε*a_0(m) - m)^2 * disc(m) - (t_1 - t_2)^2 = 0`. -/
theorem pencil_same_sign_univariate_necessity {K : Type} [CommRing K]
    (s_eps c_eps eps t1 t2 delta disc : K)
    (heps : eps ^ 2 = 1)
    (h1 : s_eps + eps * (t1 + t2) = 0)
    (h2 : c_eps * delta + eps * (t1 - t2) = 0)
    (hdisc : delta ^ 2 = disc) :
    s_eps + eps * (t1 + t2) = 0 ∧ c_eps ^ 2 * disc - (t1 - t2) ^ 2 = 0 := by
  grind

/-- Exact opposite-sign `(+, -)` sum/difference reduction on an offset pencil `y = ±(h_0(x) + t)`:
    over any field `K` with `2 ≠ 0`, when `x + z = u` and `x - z = δ`, the shifted opposite-sign
    secant equations are equivalent to `m * δ = (a_0 * u + 2 * b_0) + (t_1 + t_2)` and
    `a_0 * δ = (m * (u - 2 * r) - 2 * s) - (t_1 - t_2)`. -/
theorem pencil_opposite_sign_shift_iff {K : Type} [Field K]
    (x z u delta a0 b0 t1 t2 m r s : K)
    (htwo : (2 : K) ≠ 0)
    (hsum : x + z = u)
    (hdiff : x - z = delta) :
    ((a0 - m) * x + (b0 + t1 + m * r + s) = 0 ∧
     (-a0 - m) * z + (-b0 - t2 + m * r + s) = 0) ↔
    (m * delta = (a0 * u + 2 * b0) + (t1 + t2) ∧
     a0 * delta = (m * (u - 2 * r) - 2 * s) - (t1 - t2)) := by
  grind

/-- Exact 1-bit-per-slot Boolean selector elimination (`LEAD-ICP-split-graph-secant-presentation`):
    over any field `K`, a Boolean bit `u` (`u^2 - u = 0`) satisfies `dx + w2 * u = 0` iff the
    quartic-projected residual `dx * (dx + w2) = 0` holds, with zero lost or spurious roots. -/
theorem pencil_one_bit_quartic_projection_iff {K : Type} [Field K]
    (dx w2 : K) :
    (∃ u : K, u ^ 2 - u = 0 ∧ dx + w2 * u = 0) ↔ dx * (dx + w2) = 0 := by
  constructor
  · rintro ⟨u, hbool, hlin⟩
    have hu : u = 0 ∨ u = 1 := by
      have hfac : u * (u - 1) = 0 := by grind
      by_cases h0 : u = 0
      · exact Or.inl h0
      · exact Or.inr (by grind)
    cases hu with
    | inl h0 => grind
    | inr h1 => grind
  · intro hprod
    by_cases h0 : dx = 0
    · exact ⟨0, by grind, by grind⟩
    · exact ⟨1, by grind, by grind⟩

/-- Gray-code single-node sign flip correctness: flipping sign `σ_j ↦ -σ_j` by updating
    `h_new(x) = h_old(x) - 2 * σ_j * w_j * L_j(x)` preserves `h_new(x_k) = h_old(x_k)` at every
    other node `x_k` (`L_j(x_k) = 0`) and flips `h_new(x_j) = -σ_j * y_j` at node `x_j`
    (`h_old(x_j) = σ_j * y_j` and `w_j * L_j(x_j) = y_j`). -/
theorem gray_flip_single_node_update {K : Type} [CommRing K]
    (hold_j hold_k sigma_j w_j lj_j lj_k y_j : K)
    (hat_j : hold_j = sigma_j * y_j)
    (hwl_j : w_j * lj_j = y_j)
    (hlk_zero : lj_k = 0) :
    (hold_j - 2 * sigma_j * w_j * lj_j = -(sigma_j * y_j)) ∧
    (hold_k - 2 * sigma_j * w_j * lj_k = hold_k) := by
  grind

/-- Nodal quotient root validity: whenever `h(α)^2 - f(α) = N(α) * R(α)` and `R(α) = 0`,
    `h(α)^2 = f(α)` holds unconditionally (so `(α, ±h(α))` lies on the curve `Y^2 = f(X)`). -/
theorem nodal_quotient_evaluates_norm {K : Type} [CommRing K]
    (h_a f_a n_a r_a : K)
    (hdiv : h_a ^ 2 - f_a = n_a * r_a)
    (hroot : r_a = 0) :
    h_a ^ 2 = f_a := by
  grind

#print axioms mixed_sign_e2_nonzero
#print axioms cubic_mixed_sign_division_identity
#print axioms cubic_mixed_sign_remainder_zero_iff
#print axioms cubic_mixed_sign_vieta_third_root
#print axioms cubic_mixed_sign_m2_third_root_iff
#print axioms mixed_sign_m1_leading_coeff_identity
#print axioms mixed_sign_sign_square_split_norm
#print axioms pencil_horner_shift_invariance
#print axioms pencil_same_sign_sum_diff_iff
#print axioms pencil_same_sign_univariate_necessity
#print axioms pencil_opposite_sign_shift_iff
#print axioms pencil_one_bit_quartic_projection_iff
#print axioms gray_flip_single_node_update
#print axioms nodal_quotient_evaluates_norm

end PrimeM3PencilRatchet
