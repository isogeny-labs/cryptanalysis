import LiftJoins

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

variable {x y z : OrientedLift K h}

def axisValue (p : Kˣ × Kˣ) : Fin 3 → Kˣ := ![p.1,p.2,(p.1*p.2)⁻¹]

def weightAt (x : OrientedLift K h) := axisValue (liftPair x)

theorem weight_match (x y : OrientedLift K h) :
    (jointInverters x.val y.val).Nonempty ↔ ∃ i, weightAt x i = weightAt y i := by
  rw [lift_adjacency,shareCoord]
  constructor
  · rintro (ha|hb|hc)
    · exact ⟨0,ha⟩
    · exact ⟨1,hb⟩
    · exact ⟨2,congrArg Inv.inv hc⟩
  · rintro ⟨i,hi⟩
    fin_cases i
    · exact Or.inl hi
    · exact Or.inr (Or.inl hi)
    · exact Or.inr (Or.inr (inv_inj.mp hi))

theorem weight_unique (hne : x ≠ y) {i j : Fin 3} (hi : weightAt x i = weightAt y i)
    (hj : weightAt x j = weightAt y j) : i = j := by
  obtain ⟨ha,hb,hc⟩ := unique_match (lift_pair_injective.ne hne)
  fin_cases i <;> fin_cases j <;> try rfl
  · exact (ha ⟨hi,hj⟩).elim
  · exact (hb ⟨hi,inv_inj.mp hj⟩).elim
  · exact (ha ⟨hj,hi⟩).elim
  · exact (hc ⟨hi,inv_inj.mp hj⟩).elim
  · exact (hb ⟨hj,inv_inj.mp hi⟩).elim
  · exact (hc ⟨hj,inv_inj.mp hi⟩).elim

theorem weight_cross (x : OrientedLift K h) {i j : Fin 3} (hne : i ≠ j) (a b : Kˣ) :
    ∃! y : OrientedLift K h, weightAt y i = a ∧ weightAt y j = b := by
  have hp : ∃ p : Kˣ × Kˣ, axisValue p i = a ∧ axisValue p j = b := by
    fin_cases i <;> fin_cases j <;> try exact (hne rfl).elim
    · exact ⟨(a,b),rfl,rfl⟩
    · exact ⟨(a,a⁻¹*b⁻¹),rfl,by change (a*(a⁻¹*b⁻¹))⁻¹ = b; simp⟩
    · exact ⟨(b,a),rfl,rfl⟩
    · exact ⟨(b⁻¹*a⁻¹,a),rfl,by change (b⁻¹*a⁻¹*a)⁻¹ = b; simp⟩
    · exact ⟨(b,b⁻¹*a⁻¹),by change (b*(b⁻¹*a⁻¹))⁻¹ = a; simp,rfl⟩
    · exact ⟨(a⁻¹*b⁻¹,b),by change (a⁻¹*b⁻¹*b)⁻¹ = a; simp,rfl⟩
  obtain ⟨p,hp⟩ := hp
  obtain ⟨y,rfl⟩ := lift_pair_surjective ((six_exists x.val).mp x.property).1 p
  refine ⟨y,hp,?_⟩
  rintro z ⟨hz,hw⟩
  by_contra hn
  exact hne (weight_unique hn (hz.trans hp.1.symm) (hw.trans hp.2.symm))

theorem swap_axis (p : Kˣ × Kˣ) (i : Fin 3) :
    relabelDiag K (swapAt i) (tripleDiag p) = (tripleDiag p)⁻¹ ↔ axisValue p i = 1 := by
  obtain ⟨a,b⟩ := p
  obtain ⟨h0,h1,h2⟩ := swap_action a b (a*b)⁻¹
  change relabelDiag K (swapAt i) (1,a,b,(a*b)⁻¹) =
    ((1:Kˣ)⁻¹,a⁻¹,b⁻¹,((a*b)⁻¹)⁻¹) ↔ _
  fin_cases i
  · change _ ↔ a = 1
    constructor
    · intro hi
      have he : (a*b)⁻¹ = b⁻¹ := congrArg (fun d => d.2.2.1) (h0.symm.trans hi)
      exact mul_eq_right.mp (inv_inj.mp he)
    · rintro rfl
      simpa using h0
  · change _ ↔ b = 1
    constructor
    · intro hi
      have he : (a*b)⁻¹ = a⁻¹ := congrArg (fun d => d.2.1) (h1.symm.trans hi)
      exact mul_eq_left.mp (inv_inj.mp he)
    · rintro rfl
      simpa using h1
  · change _ ↔ (a*b)⁻¹ = 1
    rw [inv_eq_one]
    constructor
    · intro hi
      exact mul_eq_one_iff_eq_inv.mpr (congrArg (fun d => d.2.2.1) (h2.symm.trans hi))
    · intro he
      refine h2.trans ?_
      rw [he,mul_eq_one_iff_eq_inv.mp he]
      simp

theorem axis_ratio (p q : Kˣ × Kˣ) (i : Fin 3) :
    axisValue (q*p⁻¹) i = 1 ↔ axisValue p i = axisValue q i := by
  fin_cases i
  · exact mul_inv_eq_one.trans eq_comm
  · exact mul_inv_eq_one.trans eq_comm
  · change (q.1*p.1⁻¹*(q.2*p.2⁻¹))⁻¹ = 1 ↔ (p.1*p.2)⁻¹ = (q.1*q.2)⁻¹
    have he : q.1*p.1⁻¹*(q.2*p.2⁻¹) = q.1*q.2*(p.1*p.2)⁻¹ := by rw [mul_inv_rev]; ac_rfl
    rw [he,inv_eq_one,inv_inj,mul_inv_eq_one,eq_comm]

#print axioms weight_match
#print axioms weight_unique
#print axioms weight_cross
#print axioms swap_axis
#print axioms axis_ratio

end Effective
end ChebyshevLocal
