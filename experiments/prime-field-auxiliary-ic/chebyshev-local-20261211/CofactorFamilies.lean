import LaplacianAdjugate

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {D S : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable (hc : IsConj h.val h.val⁻¹) {g : ℕ} [Fintype K]

open WalkMode

variable (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
variable {i j : WalkMode}

variable (hq : 5 ≤ Fintype.card K)

open Polynomial

theorem lap_cofactor_positive {q : ℕ} (hq : 0 < q) (hg : 0 < g) :
    0 < lapCofactor K q g := by
  have hn := unitNumber_pos K
  unfold lapCofactor lapProduct
  positivity

omit [Field K] in
theorem one_block_cofactor {q : ℕ} (he : g * q ^ 2 = 1) :
    lapCofactor K q g = 1 := by
  have hg : g = 1 := Nat.dvd_one.mp ⟨q ^ 2,he.symm⟩
  rw [hg,one_mul] at he
  have h : q = 1 := by nlinarith
  simp [lapCofactor,lapProduct,h,hg]

include hc hr hu in
theorem laplacian_signed_cofactor (a b : TargetBlock h U) :
    ((quotientLap h U).updateRow a (Pi.single b 1)).det = lapCofactor K (D.index / g) g := by
  rw [← Matrix.adjugate_apply,laplacian_adjugate hc hr hu,
    Matrix.smul_apply,smul_eq_mul,allEntries,Matrix.of_apply,mul_one]

def LaplacianLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (D : Subgroup Kˣ) (g : ℕ) :=
  let L := quotientLap h U
  let t := lapCofactor K (D.index / g) g
  (∀ v : QuotientVector h U, L.mulVec v = 0 ↔ ∃ c : ℚ, ∀ a, v a = c) ∧
    L.det = 0 ∧ L.adjugate = t • allEntries h U ∧
    (∀ a b, (L.updateRow a (Pi.single b 1)).det = t) ∧
    0 < t ∧ (Fintype.card (TargetBlock h U) = 1 → t = 1)

include hc hr hu in
theorem laplacian_law : LaplacianLaw h U D g := by
  refine ⟨laplacian_kernel hc hr hu,laplacian_singular hc hr hu,laplacian_adjugate hc hr hu,
    laplacian_signed_cofactor hc hr hu,
    lap_cofactor_positive (quotient_index_positive hr hu) (rule_factorization hr hu).1,?_⟩
  intro he
  rw [target_factorization hc hr hu,← (rule_factorization hr hu).2.2,mul_comm _ g] at he
  exact one_block_cofactor he

include hc in
theorem small_laplacian_law (D : Subgroup Kˣ) : LaplacianLaw h (smallBlock D) D 1 :=
  laplacian_law hc (small_rule D) (by rw [one_mul,small_order])

include hc in
theorem large_laplacian_law (D : Subgroup Kˣ) :
    LaplacianLaw h (largeBlock D) D (Nat.gcd D.index 3) :=
  laplacian_law hc (large_rule D) (large_order D)

#print axioms lap_cofactor_positive
#print axioms one_block_cofactor
#print axioms laplacian_signed_cofactor
#print axioms laplacian_law
#print axioms small_laplacian_law
#print axioms large_laplacian_law

end Effective
end ChebyshevLocal
