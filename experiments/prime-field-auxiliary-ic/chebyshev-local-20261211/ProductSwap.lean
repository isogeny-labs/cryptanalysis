import JointRanks

namespace ChebyshevLocal
variable {K : Type*} [Field K] [DecidableEq K]

-- Fix the middle product b. The remaining products are the two coordinates of p.
def lineTest (b : K) (p : K × K) := p.1 + b + p.2 = 0
def detTest (b : K) (p : K × K) := conic p.1 b p.2 = 0

instance (b : K) (p : K × K) : Decidable (lineTest b p) := by
  unfold lineTest; infer_instance
instance (b : K) (p : K × K) : Decidable (detTest b p) := by
  unfold detTest; infer_instance

def toConic (b : K) (p : K × K) : K × K :=
  if b = 0 then (-p.1,p.2) else (p.1^2/b,p.2^2/b)

def toLine (b : K) (p : K × K) : K × K :=
  if b = 0 then (-p.1,p.2) else ((p.2-b-p.1)/2,(p.1-b-p.2)/2)

def switchProducts (b : K) (p : K × K) : K × K :=
  if lineTest b p then
    if detTest b p then p else toConic b p
  else if detTest b p then toLine b p else p

theorem forward_properties (h₂ : (2 : K) ≠ 0) (b : K) (p : K × K) (h : lineTest b p) :
    detTest b (toConic b p) ∧ toLine b (toConic b p) = p ∧
    (lineTest b (toConic b p) ↔ detTest b p) := by
  obtain ⟨a,c⟩ := p
  change a+b+c = 0 at h
  have hc : c = -a-b := by linear_combination h
  subst c
  by_cases hb : b = 0
  · subst b
    simp [toLine, toConic, detTest, lineTest, conic, sub_eq_add_neg, ← two_mul, h₂]
  simp only [toConic, toLine, ite_eq_right hb, detTest, lineTest, conic, Prod.mk.injEq]
  refine ⟨?_,⟨?_,?_⟩,?_⟩
  · field_simp; ring
  · field_simp; ring
  · field_simp; ring
  · have he : (a-b-(-a-b))^2 - 4*b*(-a-b) =
        2*b*(a^2/b+b+(-a-b)^2/b) := by field_simp; ring
    rw [he, mul_eq_zero, or_iff_right (mul_ne_zero h₂ hb)]

theorem reverse_properties (h₂ : (2 : K) ≠ 0) (b : K) (p : K × K) (h : detTest b p) :
    lineTest b (toLine b p) ∧ toConic b (toLine b p) = p := by
  obtain ⟨a,c⟩ := p
  change (a-b-c)^2 - 4*b*c = 0 at h
  by_cases hb : b = 0
  · subst b
    simp [sub_eq_zero] at h
    subst c
    simp [lineTest, toLine, toConic]
  simp only [toConic, toLine, ite_eq_right hb, lineTest, Prod.mk.injEq]
  refine ⟨?_,?_,?_⟩
  · field_simp; ring
  · field_simp
    linear_combination h
  · field_simp
    linear_combination h

theorem forward_zeros (b : K) (p : K × K) :
    ((toConic b p).1 = 0 ↔ p.1 = 0) ∧ ((toConic b p).2 = 0 ↔ p.2 = 0) := by
  by_cases hb : b = 0 <;> simp [toConic,hb,div_eq_zero_iff]

theorem switch_spec (h₂ : (2 : K) ≠ 0) (b : K) (p : K × K) :
    switchProducts b (switchProducts b p) = p ∧
    (lineTest b (switchProducts b p) ↔ detTest b p) ∧
    (detTest b (switchProducts b p) ↔ lineTest b p) ∧
    ((switchProducts b p).1 = 0 ↔ p.1 = 0) ∧
    ((switchProducts b p).2 = 0 ↔ p.2 = 0) := by
  by_cases hl : lineTest b p
  · by_cases hd : detTest b p
    · simp [switchProducts,hl,hd]
    obtain ⟨hf,hi,he⟩ := forward_properties h₂ b p hl
    have hn := mt he.mp hd
    simp only [switchProducts, ite_eq_left hl, ite_eq_right hd, ite_eq_right hn,
      ite_eq_left hf, hi]
    simp [hl,hd,hf,hn, (forward_zeros b p).1, (forward_zeros b p).2]
  · by_cases hd : detTest b p
    · obtain ⟨hg,hi⟩ := reverse_properties h₂ b p hd
      have he := (forward_properties h₂ b _ hg).2.2
      have hz := forward_zeros b (toLine b p)
      rw [hi] at he hz
      have hn := mt he.mpr hl
      simp [switchProducts,hl,hd,hg,hn,hi,hz.1.symm,hz.2.symm]
    · simp [switchProducts,hl,hd]

theorem switch_fixed (h₂ : (2 : K) ≠ 0) (b : K) (p : K × K) :
    switchProducts b p = p ↔ (lineTest b p ↔ detTest b p) := by
  constructor
  · intro h
    simpa only [h] using (switch_spec h₂ b p).2.1
  · intro h
    by_cases hd : detTest b p <;> simp [switchProducts,h,hd]

theorem switch_scale (u : K) (hu : u ≠ 0) (b : K) (p : K × K) :
    switchProducts (u*b) (u • p) = u • switchProducts b p := by
  have hl : lineTest (u*b) (u • p) ↔ lineTest b p := by
    change u*p.1+u*b+u*p.2 = 0 ↔ _
    rw [← mul_add, ← mul_add, mul_eq_zero, or_iff_right hu]
    rfl
  have hd : detTest (u*b) (u • p) ↔ detTest b p := by
    change conic (u*p.1) (u*b) (u*p.2) = 0 ↔ _
    rw [show conic (u*p.1) (u*b) (u*p.2) = u^2 * conic p.1 b p.2 by
      unfold conic; ring, mul_eq_zero, or_iff_right (pow_ne_zero _ hu)]
    rfl
  have hf : toConic (u*b) (u • p) = u • toConic b p := by
    by_cases hb : b = 0
    · simp [toConic,hb,Prod.smul_mk]
    · simp [toConic,hu,hb,Prod.smul_mk]
      constructor <;> field_simp
  have hg : toLine (u*b) (u • p) = u • toLine b p := by
    by_cases hb : b = 0
    · simp [toLine,hb,Prod.smul_mk]
    · simp [toLine,hu,hb,Prod.smul_mk]
      constructor <;> ring
  simp only [switchProducts,hl,hd,hf,hg]
  split_ifs <;> rfl

#print axioms forward_properties
#print axioms reverse_properties
#print axioms forward_zeros
#print axioms switch_spec
#print axioms switch_fixed
#print axioms switch_scale

end ChebyshevLocal
