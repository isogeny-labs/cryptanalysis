import SingleRank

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

variable {q : TargetBlock h U → Prop} [DecidablePred q]

variable (hb : p b) (hpq : ∀ i, p i → q i) (ha : q a) (hn : ¬ p a)
variable (hadd : ∀ i, q i → ¬ p i → i = a)

include hc hr hu hb hpq ha hn hadd in
theorem flux_single_energy (f : QuotientVector h U) :
    dotProduct f ((boundaryFlux q).mulVec f) - dotProduct f ((boundaryFlux p).mulVec f) =
      ((boundaryFlux q).mulVec f a)^2 / boundaryFlux q a a := by
  have hs (i : TargetBlock h U) : boundaryFlux q i a = boundaryFlux q a i :=
    congrArg (fun A => A a i) (flux_symmetric hc hr hu ha)
  rw [← dotProduct_sub,← Matrix.sub_mulVec,flux_single_update hc hr hu hb hpq ha hn hadd,
    Matrix.vecMulVec_mulVec,dotProduct_smul]
  change dotProduct f (fun i => boundaryFlux q i a) *
    dotProduct (fun k => boundaryFlux q k a / boundaryFlux q a a) f = _
  rw [dotProduct_comm f]
  simp only [dotProduct,Matrix.mulVec,hs,div_mul_eq_mul_div,← Finset.sum_div]
  ring

#print axioms flux_single_energy

end Effective
end ChebyshevLocal
