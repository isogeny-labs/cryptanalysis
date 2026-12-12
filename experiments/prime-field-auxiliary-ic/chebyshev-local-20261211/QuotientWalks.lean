import QuotientSupport

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
universe u
variable {K : Type u} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H} {R : OrientedLift K h → OrientedLift K h → Prop}
variable {D S : Subgroup Kˣ} {U V : Subgroup ↥(productTriples K)}
variable {x x' y y' : OrientedLift K h} {i : Fin 3}
variable (hc : IsConj h.val h.val⁻¹)

variable {g : ℕ}

variable [Fintype K]

def walkPower (U : Subgroup ↥(productTriples K)) :
    ℕ → TargetBlock h U → TargetBlock h U → ℕ
  | 0, a, b => if a = b then 1 else 0
  | t+1, a, b => ∑ c, quotientWeight a c * walkPower U t c b

def EndingWalk (b : TargetBlock h U) : ℕ → OrientedLift K h → Type u
  | 0, x => { _w : PUnit.{u+1} // targetOf U x = b }
  | t+1, x => Σ z : {y // JoinEdge x y}, EndingWalk b t z.val

instance finiteEndingWalk (b : TargetBlock h U) (t : ℕ) (x : OrientedLift K h) :
    Finite (EndingWalk b t x) := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  induction t generalizing x with
  | zero => rw [EndingWalk]; infer_instance
  | succ t ih =>
    rw [EndingWalk]
    let _ : ∀ z : {y // JoinEdge x y}, Finite (EndingWalk b t z.val) := fun z => ih _
    infer_instance

theorem walkPower_one (a b : TargetBlock h U) :
    walkPower U 1 a b = quotientWeight a b := by
  simp [walkPower]

theorem sum_by_block (x : OrientedLift K h) [Fintype {y // JoinEdge x y}]
    (f : TargetBlock h U → ℕ) :
    ∑ z : {y // JoinEdge x y}, f (targetOf U z.val) = ∑ b, rowDegree x b * f b := by
  let p := fun z : {y // JoinEdge x y} => targetOf U z.val
  rw [← Fintype.sum_fiberwise p]
  apply sum_congr rfl
  intro b _
  have he : Nat.card {z // p z = b} = rowDegree x b :=
    Nat.card_congr (targetFiber b (JoinEdge x))
  rw [← he,Nat.card_eq_fintype_card,← card_univ,← smul_eq_mul,← sum_const]
  exact sum_congr rfl (fun z _ => congrArg f z.property)

include hc in
theorem walk_count (hr : CoordinateRule U D S) (b : TargetBlock h U)
    (t : ℕ) (x : OrientedLift K h) :
    Nat.card (EndingWalk b t x) = walkPower U t (targetOf U x) b := by
  let _ : Finite (OrientedLift K h) := Finite.of_injective liftPair lift_pair_injective
  induction t generalizing x with
  | zero =>
    rw [EndingWalk,walkPower,Nat.card_eq_fintype_card,Fintype.card_subtype]
    split <;> simp_all
  | succ t ih =>
    let _ := Fintype.ofFinite {y // JoinEdge x y}
    rw [EndingWalk,Nat.card_sigma,walkPower]
    simp only [ih]
    rw [sum_by_block x (fun c => walkPower U t c b)]
    apply sum_congr rfl
    intro c _
    have he := weight_representatives hc hr x c.out
    rw [show targetOf U c.out = c from Quotient.out_eq c] at he
    rw [he]
    rfl

#print axioms walkPower_one
#print axioms sum_by_block
#print axioms walk_count

end Effective
end ChebyshevLocal
