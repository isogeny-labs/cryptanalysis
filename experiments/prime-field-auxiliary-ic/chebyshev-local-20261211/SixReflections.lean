import SixStructure

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {G : Type*} [Group G] {x : G}

def reflectionSet (x z : G) : Set G := {z,z*x,z*x⁻¹}

theorem reflect_turn (hx : orderOf x = 3) (z : Inverters x) :
    x*z.val*x⁻¹ = z.val*x ∧ x⁻¹*z.val*x = z.val*x⁻¹ := by
  have hp : x*x = x⁻¹ := mul_eq_one_iff_eq_inv.mp
    (by rw [← pow_two,← pow_succ]; exact (congrArg (fun k : ℕ => x^k) hx.symm).trans (pow_orderOf_eq_one x))
  have he := mul_inv_eq_iff_eq_mul.mp z.property.2
  have hi : z.val*x⁻¹ = x*z.val := by
    apply mul_inv_eq_iff_eq_mul.mp
    simpa only [mul_inv_rev,inv_inv,mul_assoc] using congrArg Inv.inv z.property.2
  constructor
  · rw [← hi,mul_assoc,← mul_inv_rev,hp,inv_inv]
  · rw [← he,mul_assoc,hp]

theorem reflection_conjugator (hx : orderOf x = 3) (z : Inverters x) {y : G}
    (hy : y ∈ reflectionSet x z.val) :
    ∃ a : G, a*x*a⁻¹ = x ∧ a*z.val*a⁻¹ = y := by
  rcases (show y = z.val ∨ y = z.val*x ∨ y = z.val*x⁻¹ from hy) with rfl|rfl|rfl
  · exact ⟨1,by simp,by simp⟩
  · exact ⟨x,by simp,(reflect_turn hx z).1⟩
  · exact ⟨x⁻¹,by simp,by rw [inv_inv]; exact (reflect_turn hx z).2⟩

theorem reflection_inverts (hx : orderOf x = 3) (z : Inverters x) {y : G}
    (hy : y ∈ reflectionSet x z.val) :
    orderOf y = 2 ∧ y*x*y⁻¹ = x⁻¹ := by
  obtain ⟨a,ha,rfl⟩ := reflection_conjugator hx z hy
  have ht := move_inverter a z.property.1 z.property.2
  rw [ha] at ht
  exact ht

theorem six_twos (hx : orderOf x = 3) (z : Inverters x) (y : G) :
    y ∈ sixGroup x z.val ∧ orderOf y = 2 ↔ y ∈ reflectionSet x z.val := by
  rw [six_elements hx z]
  constructor
  · rintro ⟨h,ho⟩
    rcases h with rfl|rfl|rfl|h
    · simp at ho
    · omega
    · rw [orderOf_inv,hx] at ho; contradiction
    · exact h
  · exact fun h => ⟨Or.inr (Or.inr (Or.inr h)),(reflection_inverts hx z h).1⟩

theorem six_threes (hx : orderOf x = 3) (z : Inverters x) (y : G) :
    y ∈ sixGroup x z.val ∧ orderOf y = 3 ↔ y = x ∨ y = x⁻¹ := by
  rw [six_elements hx z]
  constructor
  · rintro ⟨h,ho⟩
    rcases h with rfl|rfl|rfl|h
    · simp at ho
    · exact Or.inl rfl
    · exact Or.inr rfl
    · have he := (reflection_inverts hx z (y := y) h).1
      omega
  · rintro (rfl|rfl) <;> simp [hx]

theorem reflection_count (hx : orderOf x = 3) (z : Inverters x) :
    (reflectionSet x z.val).ncard = 3 := by
  have hn : x ≠ 1 := by intro h; simp [h] at hx
  have ha : z.val ≠ z.val*x := by simp [hn]
  have hb : z.val ≠ z.val*x⁻¹ := by simp [hn]
  have hc : z.val*x ≠ z.val*x⁻¹ := by simp [three_not_self hx]
  rw [reflectionSet,Set.ncard_insert_of_notMem (by simp [ha,hb]),
    Set.ncard_insert_of_notMem (by simp [hc]),Set.ncard_singleton]

#print axioms reflect_turn
#print axioms reflection_conjugator
#print axioms reflection_inverts
#print axioms six_twos
#print axioms six_threes
#print axioms reflection_count

end Effective
end ChebyshevLocal
