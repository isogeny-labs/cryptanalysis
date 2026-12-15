import ZeroBoundary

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
theorem deletion_posdef (hb : p b) :
    (principalDeletion (quotientLap h U) p).PosDef := by
  rw [Matrix.posDef_iff_dotProduct_mulVec]
  refine ⟨(lap_hermitian hc hr hu).submatrix _,?_⟩
  intro x hx
  have he : 0 < lapEnergy (extendZero p x) := by
    apply lt_of_le_of_ne (lap_energy_nonneg hc hr hu _)
    intro hz
    exact extend_nonconstant hb hx ((lap_energy_zero hc hr hu _).mp hz.symm)
  rw [lapEnergy,principal_energy] at he
  simpa using he

include hc hr hu in
theorem deletion_det_positive (hb : p b) :
    0 < (principalDeletion (quotientLap h U) p).det :=
  (deletion_posdef hc hr hu hb).det_pos

include hc hr hu in
theorem response_det_positive (hb : p b) : 0 < responseMinor p b := by
  have ht := lap_cofactor_positive (K := K) (quotient_index_positive hr hu)
    (rule_factorization hr hu).1
  have hd := deletion_det_positive hc hr hu hb
  rw [principal_response hc hr hu hb] at hd
  exact pos_of_mul_pos_right hd ht.le

include hc hr hu in
theorem empty_complement_positive (hb : p b) (hall : ∀ i, p i) :
    (principalDeletion (quotientLap h U) p).PosDef ∧
      (principalDeletion (quotientLap h U) p).det = 1 ∧ 0 < responseMinor p b :=
  ⟨deletion_posdef hc hr hu hb,full_deletion hall,response_det_positive hc hr hu hb⟩

#print axioms deletion_posdef
#print axioms deletion_det_positive
#print axioms response_det_positive
#print axioms empty_complement_positive

end Effective
end ChebyshevLocal
