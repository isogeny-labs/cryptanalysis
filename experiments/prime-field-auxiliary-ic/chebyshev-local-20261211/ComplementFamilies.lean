import GroundIndependence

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

def ComplementLaw (h : ThreeVertex H) (U : Subgroup ↥(productTriples K))
    (D : Subgroup Kˣ) (g : ℕ) :=
  let τ := lapCofactor K (D.index / g) g
  ∀ (p : TargetBlock h U → Prop) [DecidablePred p] (b : TargetBlock h U), p b →
    let m := (principalDeletion (quotientLap h U) p).det
    m = τ * responseMinor p b ∧
    (∀ a, p a → responseMinor p a = responseMinor p b) ∧
    ((∀ i, p i → i = b) → m = τ ∧ responseMinor p b = 1) ∧
    ((∀ i, p i) → m = 1 ∧ responseMinor p b = τ⁻¹) ∧
    (Fintype.card (TargetBlock h U) = 1 → m = 1 ∧ responseMinor p b = 1)

include hc hr hu in
theorem quotient_complements : ComplementLaw h U D g := by
  intro p _ b hb
  exact ⟨principal_response hc hr hu hb,fun _ ha => response_independent hc hr hu ha hb,
    fun hs => ⟨singleton_deletion hc hr hu hb hs,singleton_response hs⟩,
    fun hp => ⟨full_deletion hp,full_response hc hr hu hp b⟩,
    fun hn => one_block_deletion hn hb⟩

include hc in
theorem small_complements (D : Subgroup Kˣ) : ComplementLaw h (smallBlock D) D 1 :=
  quotient_complements hc (small_rule D) (by rw [one_mul,small_order])

include hc in
theorem large_complements (D : Subgroup Kˣ) :
    ComplementLaw h (largeBlock D) D (Nat.gcd D.index 3) :=
  quotient_complements hc (large_rule D) (large_order D)

#print axioms quotient_complements
#print axioms small_complements
#print axioms large_complements

end Effective
end ChebyshevLocal
