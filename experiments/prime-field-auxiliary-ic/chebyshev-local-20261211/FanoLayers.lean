import FiberInterval

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {u : CubeFiber K h} {S : ThroughSix u.val}
variable {A B L M : Subgroup (Effective H K)}

theorem point_iff (hc : ringChar K ≠ 2) :
    A ∈ sixLayer u S ↔ A ∈ joinInterval u S ∧ Nat.card ↥A = 6 := by
  refine ⟨fun ha => ⟨six_layer_bounds u S ha,six_layer_order u S ha⟩,?_⟩
  rintro ⟨ha,ho⟩
  rw [interval_classification u S hc] at ha
  rcases ha with rfl|rfl|hp|hl
  · rw [Nat.card_zpowers,cube_order] at ho; contradiction
  · rw [fiber_join_order u S,ite_eq_right hc] at ho; contradiction
  · exact hp
  · have := twelve_layer_order u S hc hl; omega

theorem line_iff (hc : ringChar K ≠ 2) :
    L ∈ twelveLayer u S ↔ L ∈ joinInterval u S ∧ Nat.card ↥L = 12 := by
  refine ⟨fun hl => ⟨twelve_layer_bounds u S hl,twelve_layer_order u S hc hl⟩,?_⟩
  rintro ⟨hl,ho⟩
  rw [interval_classification u S hc] at hl
  rcases hl with rfl|rfl|hp|hl
  · rw [Nat.card_zpowers,cube_order] at ho; contradiction
  · rw [fiber_join_order u S,ite_eq_right hc] at ho; contradiction
  · have := six_layer_order u S hp; omega
  · exact hl

theorem point_eq_of_le (ha : A ∈ sixLayer u S) (hb : B ∈ sixLayer u S) (he : A ≤ B) :
    A = B := by
  let _ : Finite ↥B := Nat.finite_of_card_ne_zero (by rw [six_layer_order u S hb]; decide)
  exact Subgroup.eq_of_le_of_card_ge he (by rw [six_layer_order u S ha,six_layer_order u S hb])

theorem line_eq_of_le (hc : ringChar K ≠ 2) (hl : L ∈ twelveLayer u S)
    (hm : M ∈ twelveLayer u S) (he : L ≤ M) : L = M := by
  let _ : Finite ↥M := Nat.finite_of_card_ne_zero (by rw [twelve_layer_order u S hc hm]; decide)
  exact Subgroup.eq_of_le_of_card_ge he (by
    rw [twelve_layer_order u S hc hl,twelve_layer_order u S hc hm])

def pointsOn (u : CubeFiber K h) (S : ThroughSix u.val) (L : Subgroup (Effective H K)) :=
  {A | A ∈ sixLayer u S ∧ A ≤ L}

def linesThrough (u : CubeFiber K h) (S : ThroughSix u.val) (A : Subgroup (Effective H K)) :=
  {L | L ∈ twelveLayer u S ∧ A ≤ L}

def abelianLine (u : CubeFiber K h) (S : ThroughSix u.val) := flatJoin u (centralTwos u S)

theorem abelian_line_mem (u : CubeFiber K h) (S : ThroughSix u.val) :
    abelianLine u S ∈ twelveLayer u S := Set.mem_insert _ _

theorem abelian_line_comm (u : CubeFiber K h) (S : ThroughSix u.val) :
    IsMulCommutative ↥(abelianLine u S) := flat_abelian u S le_rfl

theorem pair_line_mem (u : CubeFiber K h) (S : ThroughSix u.val) (P : FiberPair u.val) :
    pairBranch u P ∈ twelveLayer u S := Set.mem_insert_iff.mpr (Or.inr ⟨P,rfl⟩)

theorem pair_ne_abelian (u : CubeFiber K h) (S : ThroughSix u.val) (P : FiberPair u.val) :
    pairBranch u P ≠ abelianLine u S := by
  intro he
  apply pair_branch_nonabelian u P
  rw [he]
  exact abelian_line_comm u S

#print axioms point_iff
#print axioms line_iff
#print axioms point_eq_of_le
#print axioms line_eq_of_le
#print axioms abelian_line_mem
#print axioms abelian_line_comm
#print axioms pair_line_mem
#print axioms pair_ne_abelian

end Effective
end ChebyshevLocal
