import CentralTwos

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {h : ThreeVertex H}

def twistInverter (u : CubeFiber K h) (S : ThroughSix u.val)
    (z : Inverters u.val) (hz : z.val ∈ S.val) (c : centralTwos u S) : Inverters u.val := by
  have hx := Subgroup.mem_centralizer_iff.mp c.property.1 _ S.property.1
  have hc : Commute z.val c.val := Subgroup.mem_centralizer_iff.mp c.property.1 _ hz
  have hi : z.val*c.val*u.val*(z.val*c.val)⁻¹ = u.val⁻¹ := by
    rw [mul_assoc z.val c.val,← hx,← mul_assoc,mul_inv_rev,← mul_assoc,mul_inv_cancel_right,z.property.2]
  refine ⟨z.val*c.val,orderOf_eq_prime ?_ ?_,hi⟩
  · rw [hc.mul_pow,c.property.2,mul_one]
    simpa only [z.property.1] using pow_orderOf_eq_one z.val
  · intro he
    rw [he,one_mul,inv_one,mul_one] at hi
    exact three_not_self (cube_order u) hi

def twistSix (u : CubeFiber K h) (S : ThroughSix u.val)
    (z : Inverters u.val) (hz : z.val ∈ S.val) (c : centralTwos u S) : ThroughSix u.val :=
  generatedSix (cube_order u) (twistInverter u S z hz c)

theorem twist_generator (u : CubeFiber K h) (S : ThroughSix u.val)
    (z : Inverters u.val) (hz : z.val ∈ S.val) (c : centralTwos u S) :
    z.val*c.val ∈ (twistSix u S z hz c).val := (six_members u.val (z.val*c.val)).2

theorem twist_injective (u : CubeFiber K h) (S : ThroughSix u.val)
    (z : Inverters u.val) (hz : z.val ∈ S.val) :
    Function.Injective (twistSix u S z hz) := by
  intro c d he
  let T := twistSix u S z hz d
  have hc := twist_generator u S z hz c
  rw [he] at hc
  have hm : c.val⁻¹*d.val ∈ T.val := by
    simpa using T.val.mul_mem (T.val.inv_mem hc) (twist_generator u S z hz d)
  have ht : c.val⁻¹*d.val ∈ subCentral T.val := by
    rw [six_central_map u T,← six_central_map u S]
    exact Subgroup.mul_mem _ (Subgroup.inv_mem _ c.property.1) d.property.1
  exact Subtype.ext (inv_mul_eq_one.mp (six_intersection (cube_order u) T _ hm ht))

theorem twist_bijective (u : CubeFiber K h) (S : ThroughSix u.val)
    (z : Inverters u.val) (hz : z.val ∈ S.val) :
    Function.Bijective (twistSix u S z hz) := by
  obtain ⟨hc,hr⟩ := (six_exists u).mp ⟨S⟩
  obtain ⟨a,ha⟩ := isConj_iff.mp hc
  let w : VertexReversers h := ⟨a,ha⟩
  have he : Nat.card (ThroughSix u.val) = Nat.card ↥(centralTwos u S) :=
    (Nat.card_congr (Equiv.ofBijective _ (sign_six_bijective u hr w))).symm.trans
      (Nat.card_congr (centralSigns u S)).symm
  let _ : Finite (ThroughSix u.val) := Nat.finite_of_card_ne_zero (by
    rw [he,central_twos_card u S]; split <;> decide)
  exact (Nat.bijective_iff_injective_and_card _).mpr ⟨twist_injective u S z hz,he.symm⟩

#print axioms twistInverter
#print axioms twistSix

#print axioms twist_generator
#print axioms twist_injective
#print axioms twist_bijective

end Effective
end ChebyshevLocal
