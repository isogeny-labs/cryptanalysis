import ProjectionCounts

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

def bitSign (K : Type*) [Field K] (b : Bool) : Kˣ := if b then -1 else 1

theorem bitSign_square (K : Type*) [Field K] (b : Bool) : bitSign K b ^ 2 = 1 := by
  cases b <;> apply Units.ext <;> simp [bitSign]

theorem bitSign_ratio (K : Type*) [Field K] (a b : Bool) :
    bitSign K a * (bitSign K b)⁻¹ = bitSign K (a ^^ b) := by
  have he : (bitSign K b)⁻¹ = bitSign K b :=
    inv_eq_iff_mul_eq_one.mpr (by simpa only [pow_two] using bitSign_square K b)
  rw [he]
  cases a <;> cases b <;> apply Units.ext <;> simp [bitSign]

theorem bitSign_surj (u : Kˣ) (h : u^2 = 1) : ∃ b, bitSign K b = u := by
  have hs : (u : K)^2 = 1 := by
    simpa using congrArg Units.val h
  rcases sq_eq_one_iff.mp hs with he|he
  · exact ⟨false,Units.ext he.symm⟩
  · exact ⟨true,Units.ext he.symm⟩

theorem bitSign_inj (hc : ringChar K ≠ 2) : Function.Injective (bitSign K) := by
  have hn : (-1 : K) ≠ 1 := by
    intro he
    apply hc
    apply CharP.ringChar_of_prime_eq_zero Nat.prime_two
    simpa [one_add_one_eq_two] using neg_eq_iff_add_eq_zero.mp he
  intro a b he
  have h := congrArg Units.val he
  cases a <;> cases b <;> simp [bitSign,hn,Ne.symm hn] at h ⊢

theorem bitSign_two (hc : ringChar K = 2) (b : Bool) : bitSign K b = 1 := by
  have : CharP K 2 := ringChar.eq_iff.mp hc
  cases b <;> apply Units.ext <;> simp [bitSign,CharTwo.neg_eq]

theorem diagonal_square (u a b c : Kˣ) :
    (diagonalMap H K (u,a,b,c))^2 = 1 ↔
    u^2 = 1 ∧ a^2 = 1 ∧ b^2 = 1 ∧ c^2 = 1 := by
  rw [square_iff,projection_diagonal]
  exact square_identity u a b c

theorem diagonal_conjugate_all (z : Effective H K) (d : DiagCoords K) :
    z * diagonalMap H K d * z⁻¹ =
      diagonalMap H K (transportDiag (projection H K z) d) := by
  let a := diagonalPart z
  let w := projection H K z
  have he : diagonalMap H K a * sectionMap H K w = z := factorization z
  change z * _ * z⁻¹ = diagonalMap H K (transportDiag w d)
  rw [← he,mul_assoc (diagonalMap _ _ a),section_diagonal,← mul_assoc,
    ← map_mul,mul_comm a,map_mul,mul_assoc _ _ (sectionMap H K w),he,mul_inv_cancel_right]

theorem diagonal_conj_iff (d e : DiagCoords K) :
    IsConj (diagonalMap H K d) (diagonalMap H K e) ↔
      ∃ w : H, relabelDiag K w.val⁻¹ d = e := by
  rw [isConj_iff]
  constructor
  · rintro ⟨z,hz⟩
    rw [diagonal_conjugate_all,diagonal_injective.eq_iff] at hz
    refine ⟨(projection H K z)⁻¹,?_⟩
    rw [Subgroup.coe_inv,inv_inv]
    exact hz
  · rintro ⟨w,hw⟩
    refine ⟨sectionMap H K w⁻¹,?_⟩
    rw [diagonal_conjugate_all,projection_section,diagonal_injective.eq_iff]
    exact hw

#print axioms bitSign_square
#print axioms bitSign_ratio
#print axioms bitSign_surj
#print axioms bitSign_inj
#print axioms bitSign_two
#print axioms diagonal_square
#print axioms diagonal_conjugate_all
#print axioms diagonal_conj_iff

end Effective
end ChebyshevLocal
