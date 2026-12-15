import GroundedResponse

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

variable {a b : TargetBlock h U}

variable {p : TargetBlock h U → Prop} [DecidablePred p]

include hc hr hu in
theorem response_independent (ha : p a) (hb : p b) :
    responseMinor p a = responseMinor p b := by
  have ht := (lap_cofactor_positive (K := K) (quotient_index_positive hr hu)
    (rule_factorization hr hu).1).ne'
  exact mul_left_cancel₀ ht ((principal_response hc hr hu ha).symm.trans
    (principal_response hc hr hu hb))

theorem singleton_response (hb : ∀ i, p i → i = b) :
    responseMinor p b = 1 := by
  let : IsEmpty {i // p i ∧ i ≠ b} :=
    ⟨fun i => i.property.2 (hb i.val i.property.1)⟩
  exact Matrix.det_isEmpty

include hc hr hu in
theorem singleton_deletion (hb : p b) (hs : ∀ i, p i → i = b) :
    (principalDeletion (quotientLap h U) p).det = lapCofactor K (D.index / g) g := by
  rw [principal_response hc hr hu hb,singleton_response hs,mul_one]

theorem full_deletion (hp : ∀ i, p i) :
    (principalDeletion (quotientLap h U) p).det = 1 := by
  let : IsEmpty {i // ¬ p i} := ⟨fun i => i.property (hp i.val)⟩
  exact Matrix.det_isEmpty

include hc hr hu in
theorem full_response (hp : ∀ i, p i) (b : TargetBlock h U) :
    responseMinor p b = (lapCofactor K (D.index / g) g)⁻¹ := by
  have ht := (lap_cofactor_positive (K := K) (quotient_index_positive hr hu)
    (rule_factorization hr hu).1).ne'
  apply mul_left_cancel₀ ht
  rw [← principal_response hc hr hu (hp b),full_deletion hp,mul_inv_cancel₀ ht]

theorem one_block_deletion (hn : Fintype.card (TargetBlock h U) = 1) (hb : p b) :
    (principalDeletion (quotientLap h U) p).det = 1 ∧ responseMinor p b = 1 := by
  obtain ⟨a,ha⟩ := Fintype.card_eq_one_iff.mp hn
  have he (i : TargetBlock h U) : i = b := (ha i).trans (ha b).symm
  exact ⟨full_deletion (fun i => (he i).symm ▸ hb),singleton_response (fun i _ => he i)⟩

#print axioms response_independent
#print axioms singleton_response
#print axioms singleton_deletion
#print axioms full_deletion
#print axioms full_response
#print axioms one_block_deletion

end Effective
end ChebyshevLocal
