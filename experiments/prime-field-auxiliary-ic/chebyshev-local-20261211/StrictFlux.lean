import NestedEnergy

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

include hc hr hu in
theorem flux_strict_coordinate (hb : p b) (hpq : ∀ i, p i → q i)
    (ha : q a) (hn : ¬ p a) :
    let f : QuotientVector h U := Pi.single a 1
    dotProduct f ((boundaryFlux p).mulVec f) < dotProduct f ((boundaryFlux q).mulVec f) := by
  let f : QuotientVector h U := Pi.single a 1
  have hs := measure_harmonic hc hr hu hb f
  have ht := measure_harmonic hc hr hu (hpq b hb) f
  have hz : (harmonicMeasure p).mulVec f a = 0 := by
    simp [f,Matrix.mulVec_single,measure_outside hn]
  have ho : (harmonicMeasure q).mulVec f a = 1 := by
    rw [ht.1 a ha]
    simp [f]
  dsimp only
  rw [flux_energy hc hr hu hb,flux_energy hc hr hu (hpq b hb)]
  apply dirichlet_strict hc hr hu hb hs (fun i hi => ht.1 i (hpq i hi))
  intro he
  exact one_ne_zero (ho.symm.trans ((congrFun he a).trans hz))

include hc hr hu in
theorem flux_strict_witness (hb : p b) (hpq : ∀ i, p i → q i)
    (hne : ∃ i, q i ∧ ¬ p i) :
    ∃ f, dotProduct f ((boundaryFlux p).mulVec f) <
      dotProduct f ((boundaryFlux q).mulVec f) := by
  obtain ⟨i,hi,hn⟩ := hne
  exact ⟨Pi.single i 1,flux_strict_coordinate hc hr hu hb hpq hi hn⟩

#print axioms flux_strict_coordinate
#print axioms flux_strict_witness

end Effective
end ChebyshevLocal
