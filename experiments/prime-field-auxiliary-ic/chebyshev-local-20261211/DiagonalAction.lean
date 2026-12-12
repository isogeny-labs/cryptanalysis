import SupportCounts

namespace ChebyshevLocal
variable {K : Type*} [Field K]

abbrev Scales (K : Type*) [Field K] := Kˣ × Four Kˣ

def edgeWeights (g : Scales K) : Six Kˣ :=
  let u := g.1
  let v := g.2
  ![u*v 0*v 1, u*v 0*v 2, u*v 0*v 3, u*v 1*v 2, u*v 1*v 3, u*v 2*v 3]

def common (g : Scales K) := g.1^2*g.2 0*g.2 1*g.2 2*g.2 3
def rescale (g : Scales K) (q : Six K) : Six K := fun i => ↑(edgeWeights g i)*q i
def related (q r : Six K) := ∃ g : Scales K, rescale g q = r
def sameZeros (q r : Six K) := ∀ i, r i = 0 ↔ q i = 0
def proportional (q r : Six K) (t : Kˣ) :=
  r 5*r 0 = ↑t*(q 5*q 0) ∧ r 4*r 1 = ↑t*(q 4*q 1) ∧ r 3*r 2 = ↑t*(q 3*q 2)

theorem rescale_one (q : Six K) : rescale 1 q = q := by
  funext i; fin_cases i <;> simp [rescale,edgeWeights]

theorem rescale_mul (g h : Scales K) (q : Six K) :
    rescale (g*h) q = rescale g (rescale h q) := by
  funext i
  fin_cases i <;> simp [rescale,edgeWeights] <;> ring

theorem related_equivalence : Equivalence (related (K := K)) := by
  refine ⟨fun q => ⟨1,rescale_one q⟩,?_,?_⟩
  · rintro q _ ⟨g,rfl⟩
    exact ⟨g⁻¹, by rw [← rescale_mul,inv_mul_cancel,rescale_one]⟩
  · rintro q _ _ ⟨g,rfl⟩ ⟨h,rfl⟩
    exact ⟨h*g,rescale_mul h g q⟩

theorem rescale_zeros (g : Scales K) (q : Six K) : sameZeros q (rescale g q) := by
  intro i
  simp [rescale]

theorem rescale_prods (g : Scales K) (q : Six K) :
    proportional q (rescale g q) (common g) := by
  simp [proportional,rescale,edgeWeights,common]
  constructor
  · ring
  · constructor <;> ring

-- Complete an opposite pair of multipliers with prescribed product t.
theorem pair_fill (t : Kˣ) (x y x' y' : K) (hx : x' = 0 ↔ x = 0)
    (hy : y' = 0 ↔ y = 0) (hp : y'*x' = ↑t*(y*x)) :
    ∃ a : Kˣ, ↑a*x = x' ∧ ↑(t/a)*y = y' := by
  by_cases h : x = 0
  · have hz := hx.mpr h
    by_cases k : y = 0
    · exact ⟨1,by simp [h,hz],by simp [k,hy.mpr k]⟩
    let b := Units.mk0 (y'/y) (div_ne_zero (mt hy.mp k) k)
    refine ⟨t/b,by simp [h,hz],?_⟩
    rw [div_div_cancel]
    exact div_mul_cancel₀ y' k
  · have hk := mt hx.mp h
    let a := Units.mk0 (x'/x) (div_ne_zero hk h)
    refine ⟨a,div_mul_cancel₀ x' h,?_⟩
    rw [Units.val_div_eq_div_val]
    change (↑t/(x'/x))*y = y'
    field_simp
    linear_combination -hp

def starScales (t a b c : Kˣ) : Scales K :=
  let u := a*b*c/t
  (u, ![1,a/u,b/u,c/u])

theorem star_weights (t a b c : Kˣ) :
    edgeWeights (starScales t a b c) = ![a,b,c,t/c,t/b,t/a] := by
  funext i
  fin_cases i <;> apply Units.ext <;> simp [edgeWeights,starScales,Units.val_div_eq_div_val] <;> field_simp

theorem orbit_iff (q r : Six K) :
    related q r ↔ sameZeros q r ∧ ∃ t : Kˣ, proportional q r t := by
  constructor
  · rintro ⟨g,rfl⟩
    exact ⟨rescale_zeros g q, common g, rescale_prods g q⟩
  · rintro ⟨hz,t,ha,hb,hc⟩
    obtain ⟨a,ha0,ha5⟩ := pair_fill t _ _ _ _ (hz 0) (hz 5) ha
    obtain ⟨b,hb1,hb4⟩ := pair_fill t _ _ _ _ (hz 1) (hz 4) hb
    obtain ⟨c,hc2,hc3⟩ := pair_fill t _ _ _ _ (hz 2) (hz 3) hc
    refine ⟨starScales t a b c,?_⟩
    unfold rescale
    rw [star_weights]
    funext i
    fin_cases i
    · exact ha0
    · exact hb1
    · exact hc2
    · exact hc3
    · exact hb4
    · exact ha5

#print axioms rescale_one
#print axioms rescale_mul
#print axioms related_equivalence
#print axioms rescale_zeros
#print axioms rescale_prods
#print axioms pair_fill
#print axioms star_weights
#print axioms orbit_iff

end ChebyshevLocal
