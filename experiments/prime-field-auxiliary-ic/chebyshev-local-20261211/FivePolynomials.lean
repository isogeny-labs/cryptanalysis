import CycleRows

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Polynomial

def vertexRow (s : FourPerm) : Fin 5 :=
  let a := cycleSignature s
  if a = (4,4) then 0 else if a = (2,4) then 1 else if a = (0,4) then 2
  else if a = (1,1) then 3 else 4

-- Choose the image of zero, then permute the other three vertices.
def vertexIndex (u : Fin 4 × Fin 6) : FourPerm :=
  Equiv.swap 0 u.1 * liftsList u.2

set_option maxHeartbeats 3000000 in
theorem vertex_bijective : Function.Bijective vertexIndex := by
  rw [Fintype.bijective_iff_injective_and_card,Fintype.card_perm]
  have h : ∀ i j, (∀ k, vertexIndex i k = vertexIndex j k) → i = j := by decide +kernel
  exact ⟨fun i j he => h i j (by rw [he]; intro; rfl),by simp [Idx]; decide⟩

set_option maxHeartbeats 6000000 in
theorem row_conjugate (s : FourPerm) :
    ∃ u : FourPerm, s = u⁻¹ * cycleRep (vertexRow s) * u := by
  have h : ∀ i, ∃ j, ∀ k, vertexIndex i k =
      ((vertexIndex j)⁻¹ * cycleRep (vertexRow (vertexIndex i)) * vertexIndex j) k := by
    decide +kernel
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  obtain ⟨j,hj⟩ := h i
  exact ⟨vertexIndex j,Equiv.ext hj⟩

theorem row_signature (s : FourPerm) :
    cycleSignature s = (![(4,4),(2,4),(0,4),(1,1),(0,0)] : Fin 5 → ℕ × ℕ) (vertexRow s) := by
  have h : ∀ i, cycleSignature (vertexIndex i) =
      (![(4,4),(2,4),(0,4),(1,1),(0,0)] : Fin 5 → ℕ × ℕ) (vertexRow (vertexIndex i)) := by
    decide +kernel
  obtain ⟨i,rfl⟩ := vertex_bijective.2 s
  exact h i

theorem row_multiplicities (f : Fin 5 → ℕ[X]) :
    ∑ s : FourPerm, f (vertexRow s) = f 0 + 6*f 1 + 3*f 2 + 8*f 3 + 6*f 4 := by
  let e := Equiv.ofBijective _ vertex_bijective
  have hr : ∀ i j, vertexRow (vertexIndex (i,j)) =
      (![![0,1,1,1,3,3], ![1,3,2,3,4,4], ![1,3,3,2,4,4], ![1,2,3,3,4,4]] :
        Fin 4 → Fin 6 → Fin 5) i j := by decide +kernel
  rw [← Equiv.sum_comp e (fun s => f (vertexRow s)),Fintype.sum_prod_type]
  change ∑ i, ∑ j, f (vertexRow (vertexIndex (i,j))) = _
  simp only [hr,Fin.sum_univ_succ,Finset.univ_eq_empty,Finset.sum_empty,add_zero]
  simp
  ring

variable [Fintype K]

theorem five_polynomials (s : FourPerm) :
    invariantPolynomial K s = polynomialRow (Fintype.card K-1) (vertexRow s) := by
  obtain ⟨u,hu⟩ := row_conjugate s
  calc
    _ = invariantPolynomial K (u⁻¹ * cycleRep (vertexRow s) * u) :=
      congrArg (invariantPolynomial K) hu
    _ = _ := (invariant_conjugacy _ _).trans (representative_row _)

theorem five_scale_polynomials (s : FourPerm) :
    scaleSum K s = C ((Fintype.card K-1)^5) * polynomialRow (Fintype.card K-1) (vertexRow s) := by
  rw [scale_polynomial,five_polynomials]

theorem weighted_rows :
    let t := Fintype.card K-1
    diagonalPolynomial t + 6*transpositionPolynomial t + 3*doubleSwapPolynomial t +
      8*threeCyclePolynomial t + 6*fourCyclePolynomial t = 24*orbitPolynomial t := by
  have h := all_invariants (K := K)
  simp only [five_polynomials] at h
  rw [row_multiplicities] at h
  exact h

def rowCounts (t : ℕ) : Fin 5 → Fin 7 → ℕ :=
  let h := Nat.gcd 2 t
  let d := Nat.gcd 3 t
  ![![1,6,15,20,12+3*t,6*t,t^2],
    ![1,2,3,4,2+h,2*h,t],
    ![1,2,3,4,3*t,2*t,t^2],
    ![1,0,0,2,0,0,d],
    ![1,0,1,0,h,0,t]]

theorem row_expansion (t : ℕ) (r : Fin 5) :
    polynomialRow t r = ∑ j : Fin 7, C (rowCounts t r j) * X^j.val := by
  fin_cases r <;>
    simp [Fin.sum_univ_succ,rowCounts,polynomialRow,diagonalPolynomial,transpositionPolynomial,
      doubleSwapPolynomial,threeCyclePolynomial,fourCyclePolynomial] <;> ring

theorem row_coefficient (t : ℕ) (r : Fin 5) (n : ℕ) :
    (polynomialRow t r).coeff n = if h : n < 7 then rowCounts t r ⟨n,h⟩ else 0 := by
  rw [row_expansion,finsetSum_coeff]
  simp only [coeff_C_mul,coeff_X_pow]
  split
  next h =>
    rw [sum_eq_single_of_mem (⟨n,h⟩ : Fin 7) (mem_univ _)]
    · simp
    · intro j _ hj
      have hn : n ≠ j.val := fun he => hj (Fin.ext he.symm)
      simp [hn]
  next h =>
    apply sum_eq_zero
    intro j _
    have hn : n ≠ j.val := by omega
    simp [hn]

theorem fixed_class_entry (s : FourPerm) (j : Fin 7) :
    Nat.card {z : InvariantClasses K s // (classSupport z.val).card = j.val} =
      rowCounts (Fintype.card K-1) (vertexRow s) j := by
  rw [← invariant_coeff,five_polynomials,row_coefficient]
  simp [j.isLt]

#print axioms vertex_bijective
#print axioms row_conjugate
#print axioms row_signature
#print axioms row_multiplicities
#print axioms five_polynomials
#print axioms five_scale_polynomials
#print axioms weighted_rows
#print axioms row_expansion
#print axioms row_coefficient
#print axioms fixed_class_entry

end ChebyshevLocal
