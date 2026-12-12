import QuotientAnnihilator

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

open Polynomial

def activeModes (q g : ℕ) : Finset WalkMode :=
  insert constant ((if q = 1 then ∅ else {plus}) ∪
    (if g = 1 ∧ (q = 1 ∨ q = 2) then ∅ else {minus}))

include hc hr hu in
theorem active_mode_iff (i : WalkMode) :
    i ∈ activeModes (D.index / g) g ↔ walkSpace h U i ≠ ⊥ := by
  cases i with
  | constant =>
    rw [Ne,← Submodule.finrank_eq_zero,constant_dimension hc hr hu]
    simp [activeModes]
  | plus =>
    rw [Ne,plus_space_zero hc hr hu]
    unfold activeModes
    split_ifs <;> simp only [mem_insert,mem_union,notMem_empty,mem_singleton] <;> grind
  | minus =>
    rw [Ne,minus_space_zero hc hr hu]
    unfold activeModes
    split_ifs <;> simp only [mem_insert,mem_union,notMem_empty,mem_singleton] <;> grind

include hc hr hu in
theorem active_annihilator (p : ℚ[X]) :
    aeval (quotientOp h U) p = 0 ↔
      ∀ i ∈ activeModes (D.index / g) g, p.eval (walkRoot K i) = 0 := by
  simp only [quotient_annihilator hc hr,active_mode_iff hc hr hu]

def modeProduct (K : Type*) [Fintype K] (s : Finset WalkMode) : ℚ[X] :=
  ∏ i ∈ s, (X - C (walkRoot K i))

omit [Field K] in
theorem mode_product_monic (s : Finset WalkMode) : (modeProduct K s).Monic :=
  monic_prod_X_sub_C (walkRoot K) s

omit [Field K] in
theorem mode_product_degree (s : Finset WalkMode) :
    (modeProduct K s).natDegree = s.card := by
  unfold modeProduct
  rw [natDegree_prod_of_monic _ _ (fun i _ => monic_X_sub_C _)]
  simp

omit [Field K] in
theorem mode_product_root {s : Finset WalkMode} (hi : i ∈ s) :
    (modeProduct K s).eval (walkRoot K i) = 0 := by
  rw [modeProduct,eval_prod]
  exact Finset.prod_eq_zero hi (by simp)

theorem mode_degree_bound (s : Finset WalkMode) {p : ℚ[X]} (hp : p ≠ 0)
    (hz : ∀ i ∈ s, p.eval (walkRoot K i) = 0) : s.card ≤ p.natDegree := by
  rw [← Finset.card_image_of_injective s (root_injective K)]
  apply Polynomial.card_le_degree_of_subset_roots
  intro a ha
  rw [Finset.mem_val] at ha
  obtain ⟨i,hi,rfl⟩ := Finset.mem_image.mp ha
  exact (Polynomial.mem_roots hp).mpr (hz i hi)

#print axioms active_mode_iff
#print axioms active_annihilator
#print axioms mode_product_monic
#print axioms mode_product_degree
#print axioms mode_product_root
#print axioms mode_degree_bound

end Effective
end ChebyshevLocal
