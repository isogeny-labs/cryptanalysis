import ResidueMatching

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

variable {g : ℕ}

def LatinEdge (a b : ResidueTriple S) := a ≠ b ∧ SharesPosition a b

def CopyEdge (p q : TripleCopy S g) :=
  (p.1 = q.1 ∧ p.2 ≠ q.2) ∨ LatinEdge p.1 q.1

theorem copy_edge_iff (p q : TripleCopy S g) :
    CopyEdge p q ↔ p ≠ q ∧ SharesPosition p.1 q.1 := by
  constructor
  · rintro (⟨he,hn⟩|⟨hn,hs⟩)
    · exact ⟨fun e => hn (congrArg Prod.snd e),0,congrArg (fun t : ResidueTriple S => t.val 0) he⟩
    · exact ⟨fun e => hn (congrArg Prod.fst e),hs⟩
  · rintro ⟨hn,hs⟩
    by_cases he : p.1 = q.1
    · exact Or.inl ⟨he,fun h2 => hn (Prod.ext he h2)⟩
    · exact Or.inr ⟨he,hs⟩

theorem model_edge {d : ℕ} (hd : 0 < d) (p q : TripleCopy S g) :
    (p ≠ q ∧ 0 < modelWeight d p q) ↔ CopyEdge p q := by
  rw [copy_edge_iff]
  by_cases hn : p = q
  · simp [hn]
  rw [modelWeight,ite_eq_right hn]
  by_cases he : p.1 = q.1
  · have hs : SharesPosition p.1 q.1 := ⟨0,congrArg (fun t : ResidueTriple S => t.val 0) he⟩
    rw [ite_eq_left he]
    exact iff_of_true ⟨hn,by omega⟩ ⟨hn,hs⟩
  rw [ite_eq_right he]
  by_cases hs : SharesPosition p.1 q.1 <;> simp [hs,hd]

def SupportEdge (a b : TargetBlock h U) := a ≠ b ∧ 0 < quotientWeight a b

def WeightedModel (h : ThreeVertex H) (U : Subgroup ↥(productTriples K)) (d : ℕ)
    (S : Subgroup Kˣ) (g : ℕ) :=
  ∃ f : TargetBlock h U ≃ TripleCopy S g,
    (∀ a, (f a).1 = residueWeights S a.out) ∧
    (∀ a b, quotientWeight a b = modelWeight d (f a) (f b)) ∧
    ∀ a b, SupportEdge a b ↔ CopyEdge (f a) (f b)

variable [Fintype K]

theorem support_chart (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2)
    (a b : TargetBlock h U) :
    SupportEdge a b ↔ CopyEdge (copyChart hc hr hu a) (copyChart hc hr hu b) := by
  rw [SupportEdge,copy_weight hc hr hu,← model_edge (Nat.card_pos (α := ↥D))]
  exact and_congr (not_congr (Equiv.apply_eq_iff_eq _).symm) Iff.rfl

include hc in
theorem quotient_model (hr : CoordinateRule U D S) (hu : Nat.card U = g * (Nat.card D)^2) :
    WeightedModel h U (Nat.card D) S g :=
  ⟨copyChart hc hr hu,projection_out hr,copy_weight hc hr hu,support_chart hc hr hu⟩

include hc in
theorem small_model (D : Subgroup Kˣ) :
    WeightedModel h (smallBlock D) (Nat.card D) D 1 :=
  quotient_model hc (small_rule D) (by rw [one_mul,small_order])

include hc in
theorem large_model (D : Subgroup Kˣ) :
    WeightedModel h (largeBlock D) (Nat.card D) (cubePreimage D) (Nat.gcd D.index 3) :=
  quotient_model hc (large_rule D) (large_order D)

#print axioms copy_edge_iff
#print axioms model_edge
#print axioms support_chart
#print axioms quotient_model
#print axioms small_model
#print axioms large_model

end Effective
end ChebyshevLocal
