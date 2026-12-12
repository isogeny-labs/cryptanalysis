import InversionClasses

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def doubleTag (b : Bool) : Fin 11 := if b then 9 else 8

def doubleVec (b : Bool) (x : Kˣ) : Six K := ![1,1,if b then 1 else 0,0,1,↑x]

theorem double_opps (b : Bool) (x : Kˣ) :
    opp (doubleVec b x) 0 = ↑x ∧ opp (doubleVec b x) 1 = 1 ∧ opp (doubleVec b x) 2 = 0 := by
  simp [opp,doubleVec,hi,lo]

theorem double_necessary (b : Bool) (x y : Kˣ)
    (h : jointOrbit (doubleVec b x) (doubleVec b y)) : inversePair x y := by
  obtain ⟨s,hs⟩ := h
  obtain ⟨_,t,ht⟩ := (orbit_iff _ _).mp hs
  obtain ⟨u,hu⟩ := induced_perm s
  have ha := (opp_iff _ _ _).mp ht 0
  have hb := (opp_iff _ _ _).mp ht 1
  obtain ⟨x0,x1,x2⟩ := double_opps b x
  obtain ⟨y0,y1,_⟩ := double_opps b y
  rw [opp_perm hu,y0] at ha
  rw [opp_perm hu,y1] at hb
  have hc : (u 0 = 0 ∧ u 1 = 1) ∨ (u 0 = 1 ∧ u 1 = 0) ∨ u 0 = 2 ∨ u 1 = 2 := by
    have hd := u.injective.ne (show (0 : Fin 3) ≠ 1 by decide)
    generalize u 0 = i, u 1 = j at hd ⊢
    revert i j; decide +kernel
  rcases hc with ⟨h0,h1⟩|⟨h0,h1⟩|h0|h1
  · rw [h1,x1,mul_one] at hb
    rw [h0,x0,← hb,one_mul] at ha
    exact Or.inl (Units.ext ha)
  · rw [h0,x1,mul_one] at ha
    rw [h1,x0,← ha] at hb
    exact Or.inr (eq_inv_iff_mul_eq_one.mpr (Units.ext hb.symm))
  · rw [h0,x2,mul_zero] at ha
    exact (y.ne_zero ha).elim
  · rw [h1,x2,mul_zero] at hb
    exact (one_ne_zero hb).elim

theorem double_invert (b : Bool) (x : Kˣ) :
    jointOrbit (doubleVec b x) (doubleVec b x⁻¹) := by
  let s : FourPerm := Equiv.swap 1 2
  have he : permSix s (doubleVec b x) = ![1,1,if b then 1 else 0,0,↑x,1] := by
    funext i; fin_cases i <;> rfl
  refine ⟨s,(orbit_iff _ _).mpr ?_⟩
  rw [he]
  refine ⟨?_,x⁻¹,?_⟩
  · intro i; fin_cases i <;> simp [doubleVec]
  · simp [proportional,doubleVec]

theorem double_eq (b : Bool) (x y : Kˣ) :
    jointClass (doubleVec b x) = jointClass (doubleVec b y) ↔ inversePair x y := by
  rw [joint_eq]
  refine ⟨double_necessary b x y,?_⟩
  rintro (rfl|rfl)
  · exact joint_equivalence.refl _
  · exact double_invert _ _

variable [DecidableEq K]

theorem double_bits (b : Bool) (x : Kˣ) :
    vectorBits (doubleVec b x) = graphBits (doubleTag b) := by
  rw [bits_iff]
  ext i
  rw [bitSet_mem]
  cases b <;> fin_cases i <;> simp [positions,doubleVec,edgeMask,graphBits,doubleTag]

theorem double_normal (b : Bool) (q : Six K)
    (hq : vectorBits q = graphBits (doubleTag b)) :
    ∃ x : Kˣ, related (doubleVec b x) q ∧ ↑x = opp q 0 / opp q 1 := by
  have hz (i : Fin 6) : q i ≠ 0 ↔ doubleVec b (1 : Kˣ) i ≠ 0 := by
    rw [← mask_value,← mask_value,hq,double_bits]
  have ha : q 5 * q 0 ≠ 0 := mul_ne_zero ((hz 5).mpr one_ne_zero) ((hz 0).mpr one_ne_zero)
  have hb : q 4 * q 1 ≠ 0 := mul_ne_zero ((hz 4).mpr one_ne_zero) ((hz 1).mpr one_ne_zero)
  have hc : q 3 = 0 := by simpa [doubleVec] using hz 3
  let x := Units.mk0 ((q 5*q 0)/(q 4*q 1)) (div_ne_zero ha hb)
  refine ⟨x,(orbit_iff _ _).mpr ⟨?_,Units.mk0 _ hb,?_⟩,rfl⟩
  · intro i
    apply not_iff_not.mp
    change q i ≠ 0 ↔ doubleVec b x i ≠ 0
    rw [← mask_value,← mask_value,hq,double_bits]
  · simp [proportional,doubleVec,hc,x]
    exact (mul_div_cancel₀ _ hb).symm

theorem double_criterion (b : Bool) (q r : Six K)
    (hq : vectorBits q = graphBits (doubleTag b)) (hr : vectorBits r = graphBits (doubleTag b)) :
    jointOrbit q r ↔ opp r 0 / opp r 1 = opp q 0 / opp q 1 ∨
      opp r 0 / opp r 1 = (opp q 0 / opp q 1)⁻¹ := by
  obtain ⟨x,hx,ex⟩ := double_normal b q hq
  obtain ⟨y,hy,ey⟩ := double_normal b r hr
  rw [← joint_eq,← related_class hx,← related_class hy,double_eq,← ex,← ey]
  have hv : (↑(x⁻¹) : K) = (↑x : K)⁻¹ := by simp
  rw [← hv]
  exact or_congr Units.ext_iff Units.ext_iff

#print axioms double_opps
#print axioms double_necessary
#print axioms double_invert
#print axioms double_eq
#print axioms double_bits
#print axioms double_normal
#print axioms double_criterion

end ChebyshevLocal
