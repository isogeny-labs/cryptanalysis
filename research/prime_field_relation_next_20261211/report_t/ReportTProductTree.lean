import Mathlib

/-!
Lane 3 successor: abstract algebraic core of the resultant/product-tree
certificate. These results concern polynomials over a field and lists of
scalar evaluations. They do not formalize the concrete bivariate quotient
recurrence, the elliptic-curve instantiation, Rust equivalence or cost.
-/

namespace ReportTProductTree

open scoped BigOperators
open Polynomial

/-- A common root forces the ordinary polynomial resultant to vanish. -/
theorem resultant_eq_zero_of_common_root {K : Type*} [Field K]
    {D q : K[X]} (hD0 : D ≠ 0) (hq0 : q ≠ 0)
    {z : K} (hD : D.eval z = 0) (hq : q.eval z = 0) :
    D.resultant q = 0 := by
  rw [Polynomial.resultant_eq_zero_iff]
  have hnonzero : D ≠ 0 ∧ q ≠ 0 := ⟨hD0, hq0⟩
  refine ⟨Or.inl hnonzero.1, ?_⟩
  intro hcop
  have h := Polynomial.aeval_ne_zero_of_isCoprime hcop z
  have h' : D.eval z ≠ 0 ∨ q.eval z ≠ 0 := by simpa using h
  exact h'.elim (fun hne => hne hD) (fun hne => hne hq)

/-- A nonzero resultant rules out a common root, with no splitting assumption. -/
theorem no_common_root_of_resultant_ne_zero {K : Type*} [Field K]
    {D q : K[X]} (hD0 : D ≠ 0) (hq0 : q ≠ 0)
    (hres : D.resultant q ≠ 0) (z : K) :
    D.eval z ≠ 0 ∨ q.eval z ≠ 0 := by
  by_contra! h
  exact hres (resultant_eq_zero_of_common_root hD0 hq0 h.1 h.2)

/-- A zero product over a field contains a zero factor. -/
theorem exists_zero_of_prod_eq_zero {K : Type*} [Field K]
    {values : List K} (h : values.prod = 0) : ∃ v ∈ values, v = 0 := by
  exact ⟨0, List.prod_eq_zero_iff.mp h, rfl⟩

/-- If every factor is nonzero, the product is nonzero. -/
theorem prod_ne_zero_of_all_ne_zero {K : Type*} [Field K]
    {values : List K} (h : ∀ v ∈ values, v ≠ 0) : values.prod ≠ 0 := by
  apply List.prod_ne_zero
  intro hz
  exact h 0 hz rfl

/-- A zero parent product selects at least one of its two child products. -/
theorem child_zero_of_append_prod_eq_zero {K : Type*} [Field K]
    {left right : List K} (h : (left ++ right).prod = 0) :
    left.prod = 0 ∨ right.prod = 0 := by
  simpa only [List.prod_append, mul_eq_zero] using h

/-- Recover an actual zero scalar from the selected left or right child. -/
theorem child_selector_of_append_prod_eq_zero {K : Type*} [Field K]
    {left right : List K} (h : (left ++ right).prod = 0) :
    (∃ v ∈ left, v = 0) ∨ (∃ v ∈ right, v = 0) := by
  rcases child_zero_of_append_prod_eq_zero h with hleft | hright
  · exact Or.inl (exists_zero_of_prod_eq_zero hleft)
  · exact Or.inr (exists_zero_of_prod_eq_zero hright)

/-- A nonzero product of row-resultant evaluations certifies that every listed
right coordinate has nonzero resultant. -/
theorem resultant_ne_zero_of_prod_ne_zero {K : Type*} [Field K]
    (D : K[X]) (q : K → K[X]) (xs : List K)
    (h : (xs.map fun x => D.resultant (q x)).prod ≠ 0) :
    ∀ x ∈ xs, D.resultant (q x) ≠ 0 := by
  intro x hx hres
  apply h
  apply List.prod_eq_zero
  simp only [List.mem_map]
  exact ⟨x, hx, hres⟩

/-- Coprimality to the actual product-tree polynomial rules out a resultant
root at every stored leaf, including when leaf coordinates repeat. -/
theorem resultant_ne_zero_of_isCoprime_product_tree {K : Type*} [Field K]
    (R : K[X]) (xs : List K)
    (hcop : IsCoprime R ((xs.map fun x => (X : K[X]) - C x).prod)) :
    ∀ x ∈ xs, R.eval x ≠ 0 := by
  intro x hx
  have hdvd : X - C x ∣ (xs.map fun x => (X : K[X]) - C x).prod := by
    apply List.dvd_prod
    exact List.mem_map.mpr ⟨x, hx, rfl⟩
  have hcop' := hcop.of_isCoprime_of_dvd_right hdvd
  have h := Polynomial.aeval_ne_zero_of_isCoprime hcop' x
  have h' : R.eval x ≠ 0 ∨ (X - C x).eval x ≠ 0 := by simpa using h
  simpa using h'

/-- The actual root-coprime RPT miss certificate. The hypothesis
`hspecialize` is the deliberately exposed bivariate-resultant specialization
bridge; it is not proved for the concrete Dickson--Semaev recurrence here. -/
theorem gcd_resultant_miss_certificate {K : Type*} [Field K]
    (D : K[X]) (q : K → K[X]) (R : K[X]) (xs : List K)
    (hD0 : D ≠ 0) (hq0 : ∀ x, q x ≠ 0)
    (hspecialize : ∀ x ∈ xs, R.eval x = D.resultant (q x))
    (hcop : IsCoprime R ((xs.map fun x => (X : K[X]) - C x).prod)) :
    ∀ x ∈ xs, ∀ z : K, D.eval z ≠ 0 ∨ (q x).eval z ≠ 0 := by
  intro x hx z
  apply no_common_root_of_resultant_ne_zero hD0 (hq0 x) (z := z)
  rw [← hspecialize x hx]
  exact resultant_ne_zero_of_isCoprime_product_tree R xs hcop x hx

/-- The combined RPT miss certificate: a nonzero resultant product leaves no
listed right coordinate with a common root of `D` and its specialized `q`. -/
theorem resultant_product_miss_certificate {K : Type*} [Field K]
    (D : K[X]) (q : K → K[X]) (xs : List K) (hD0 : D ≠ 0)
    (hq0 : ∀ x, q x ≠ 0)
    (h : (xs.map fun x => D.resultant (q x)).prod ≠ 0) :
    ∀ x ∈ xs, ∀ z : K, D.eval z ≠ 0 ∨ (q x).eval z ≠ 0 := by
  intro x hx z
  exact no_common_root_of_resultant_ne_zero hD0 (hq0 x)
    (resultant_ne_zero_of_prod_ne_zero D q xs h x hx) z

#print axioms ReportTProductTree.resultant_eq_zero_of_common_root
#print axioms ReportTProductTree.no_common_root_of_resultant_ne_zero
#print axioms ReportTProductTree.exists_zero_of_prod_eq_zero
#print axioms ReportTProductTree.prod_ne_zero_of_all_ne_zero
#print axioms ReportTProductTree.child_zero_of_append_prod_eq_zero
#print axioms ReportTProductTree.child_selector_of_append_prod_eq_zero
#print axioms ReportTProductTree.resultant_ne_zero_of_prod_ne_zero
#print axioms ReportTProductTree.resultant_ne_zero_of_isCoprime_product_tree
#print axioms ReportTProductTree.gcd_resultant_miss_certificate
#print axioms ReportTProductTree.resultant_product_miss_certificate

end ReportTProductTree
