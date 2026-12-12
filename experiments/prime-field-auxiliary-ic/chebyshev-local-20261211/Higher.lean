import Layers

/-! Rank of multiplication with vanishing constant and linear layers. -/
noncomputable section
namespace ChebyshevLocal
open MvPolynomial
open scoped Classical
variable {K : Type*} [Field K]

abbrev plane (q : Six K) := LinearMap.range (middle q)
abbrev imageData (q : Six K) := K × plane q × K

theorem middle_zero : middle (0 : Six K) = 0 := by
  ext x i
  fin_cases i <;> simp [middle]

/-- The constant multiplier, an attainable cubic, and the top coefficient. -/
def assemble (q : Six K) (c : Four K) : imageData q →ₗ[K] Layers K where
  toFun t := (0,0,t.1 • q,t.1 • c + t.2.1.val,t.2.2)
  map_add' x y := by
    simp [add_smul, add_assoc, add_left_comm, add_comm]
  map_smul' a x := by
    simp [mul_smul, smul_add]

theorem assemble_inj (q : Six K) (c : Four K) (h : q ≠ 0 ∨ c ≠ 0) :
    Function.Injective (assemble q c) := by
  apply LinearMap.ker_eq_bot.mp
  apply eq_bot_iff.mpr
  rintro ⟨a,y,b⟩ hx
  rw [Submodule.mem_bot]
  change (0,0,a • q,a • c + y.val,b) = (0 : Layers K) at hx
  have ha : a • q = 0 := congrArg (fun z => z.2.2.1) hx
  have hb : a • c + y.val = 0 := congrArg (fun z => z.2.2.2.1) hx
  have hd : b = 0 := congrArg (fun z => z.2.2.2.2) hx
  have hz : a = 0 := by
    by_cases hq : q = 0
    · subst q
      have hy := y.property
      change y.val ∈ LinearMap.range (middle (0 : Six K)) at hy
      rw [middle_zero, LinearMap.range_zero, Submodule.mem_bot] at hy
      rw [hy, add_zero] at hb
      exact (smul_eq_zero.mp hb).resolve_right (h.resolve_left (by simp))
    · exact (smul_eq_zero.mp ha).resolve_right hq
  rw [hz,zero_smul,zero_add] at hb
  have hy : y = 0 := Subtype.ext hb
  rw [hz,hy,hd]
  rfl

def observed (w : Box4 K) := layers.comp (LinearMap.mulLeft K w)

theorem produced (w : Box4 K) (q : Six K) (c : Four K) (d : K)
    (hw : layers w = (0,0,q,c,d)) (a : K) (b : Four K) (r : Six K) :
    (0,0,a • q, a • c + middle q b, lastTerm q c d a b r) ∈
      LinearMap.range (observed w) := by
  obtain ⟨x,hx⟩ := layers_surj (a,b,r,0,0)
  refine ⟨x, ?_⟩
  rw [observed, LinearMap.comp_apply, product_layers w x q c d hw, hx]

theorem top_available (w : Box4 K) (q : Six K) (c : Four K) (d : K)
    (hw : layers w = (0,0,q,c,d)) (h : q ≠ 0 ∨ c ≠ 0) (t : K) :
    (0,0,0,0,t) ∈ LinearMap.range (observed w) := by
  have cancel (x : K) (hx : x ≠ 0) : x * (t / x) = t := by field_simp
  by_cases hq : q = 0
  · subst q
    obtain ⟨i,hi⟩ := Function.ne_iff.mp (h.resolve_left (by simp))
    change c i ≠ 0 at hi
    have ht := produced w 0 c d hw 0 (Pi.single i (t / c i)) 0
    have he : lastTerm 0 c d 0 (Pi.single i (t / c i)) 0 = t := by
      fin_cases i <;> simp [lastTerm] <;> exact cancel _ hi
    simpa [he,middle_zero] using ht
  · obtain ⟨i,hi⟩ := Function.ne_iff.mp hq
    change q i ≠ 0 at hi
    have ht := produced w q c d hw 0 0 (Pi.single (Fin.rev i) (t / q i))
    have he : lastTerm q c d 0 0 (Pi.single (Fin.rev i) (t / q i)) = t := by
      fin_cases i <;> simp [lastTerm,Fin.rev] <;> exact cancel _ hi
    simpa [he] using ht

theorem image_eq (w : Box4 K) (q : Six K) (c : Four K) (d : K)
    (hw : layers w = (0,0,q,c,d)) (h : q ≠ 0 ∨ c ≠ 0) :
    LinearMap.range (observed w) = LinearMap.range (assemble q c) := by
  apply le_antisymm
  · rintro _ ⟨x,rfl⟩
    let t := layers x
    refine ⟨(t.1, ⟨middle q t.2.1, LinearMap.mem_range_self _ _⟩,
      lastTerm q c d t.1 t.2.1 t.2.2.1), ?_⟩
    exact (product_layers w x q c d hw).symm
  · rintro _ ⟨⟨a,⟨u,hu⟩,b⟩,rfl⟩
    obtain ⟨v,rfl⟩ := hu
    have h1 := produced w q c d hw a v 0
    have h2 := top_available w q c d hw h (b - lastTerm q c d a v 0)
    simpa [assemble] using Submodule.add_mem _ h1 h2

theorem main_rank (w : Box4 K) (q : Six K) (c : Four K) (d : K)
    (hw : layers w = (0,0,q,c,d)) (h : q ≠ 0 ∨ c ≠ 0) :
    Module.finrank K (LinearMap.range (observed w)) =
      2 + Module.finrank K (plane q) := by
  rw [image_eq w q c d hw h, LinearMap.finrank_range_of_inj (assemble_inj q c h)]
  simp [imageData, Module.finrank_prod]
  omega

def topLine (K : Type*) [Field K] : K →ₗ[K] Layers K where
  toFun a := (0,0,0,0,a)
  map_add' _ _ := by simp
  map_smul' _ _ := by simp

theorem residual_rank (w : Box4 K) (d : K) (hw : layers w = (0,0,0,0,d)) :
    Module.finrank K (LinearMap.range (observed w)) = if d = 0 then 0 else 1 := by
  have he (x : Box4 K) : observed w x = topLine K (d * (layers x).1) := by
    rw [observed, LinearMap.comp_apply, product_layers w x 0 0 d hw]
    simp [middle_zero, lastTerm, topLine]
  split
  · rename_i hd
    have hz : observed w = 0 := by
      apply LinearMap.ext
      intro x
      rw [he,hd,zero_mul,map_zero]
      rfl
    simp [hz]
  · rename_i hd
    have hi : Function.Injective (topLine K) := by
      intro x y h
      exact congrArg (fun z => z.2.2.2.2) h
    have hr : LinearMap.range (observed w) = LinearMap.range (topLine K) := by
      apply le_antisymm
      · rintro _ ⟨x,rfl⟩
        exact ⟨_,(he x).symm⟩
      · rintro _ ⟨a,rfl⟩
        obtain ⟨x,hx⟩ := layers_surj (a/d,0,0,0,0)
        refine ⟨x,?_⟩
        rw [he,hx]
        congr 1
        change d * (a / d) = a
        field_simp
    rw [hr, LinearMap.finrank_range_of_inj hi, Module.finrank_self]

theorem nullity_sum (w : Box4 K) :
    Module.finrank K (LinearMap.ker (LinearMap.mulLeft K w)) +
    Module.finrank K (LinearMap.range (observed w)) = 16 := by
  have hk : LinearMap.ker (observed w) = LinearMap.ker (LinearMap.mulLeft K w) := by
    ext x
    rw [LinearMap.mem_ker,LinearMap.mem_ker,observed,LinearMap.comp_apply]
    have hz : layers (0 : Box4 K) = 0 := by
      refine Prod.ext rfl (Prod.ext ?_ (Prod.ext ?_ (Prod.ext ?_ rfl))) <;>
        funext i <;> fin_cases i <;> rfl
    constructor
    · intro he
      apply layers_inj
      rw [he,hz]
    · intro he
      rw [he,hz]
  rw [← hk, add_comm, LinearMap.finrank_range_add_finrank_ker, box_dim]

def higherDim (q : Six K) (c : Four K) (d : K) : ℕ :=
  if q ≠ 0 then 14 - Module.finrank K (plane q)
  else if c ≠ 0 then 14 else if d ≠ 0 then 15 else 16

theorem higher_nullity (w : Box4 K) (q : Six K) (c : Four K) (d : K)
    (hw : layers w = (0,0,q,c,d)) :
    Module.finrank K (LinearMap.ker (LinearMap.mulLeft K w)) = higherDim q c d := by
  have h := nullity_sum w
  unfold higherDim
  split
  · rename_i hq
    rw [main_rank w q c d hw (.inl hq)] at h
    omega
  · rename_i hq
    push Not at hq
    subst q
    split
    · rename_i hc
      rw [main_rank w _ c d hw (.inr hc)] at h
      have hp : Module.finrank K (plane (0 : Six K)) = 0 := by
        apply Submodule.finrank_eq_zero.mpr
        unfold plane
        rw [middle_zero, LinearMap.range_zero]
      rw [hp] at h
      omega
    · rename_i hc
      push Not at hc
      subst c
      rw [residual_rank w d hw] at h
      split_ifs at * <;> first | contradiction | omega

theorem zero_linear_classification (h₂ : (2 : K) ≠ 0) (s : ℕ) (x : Idx → K)
    (ht : ∀ i, towerValue s (x i) = 1) (hx : ∀ i, x i ^ 2 ≠ 1)
    (g : Pol K) (hg : constantCoeff g = 0) (hl : ∀ i, lin g i = 0) :
    Module.rank K (LocalQuot (membership s x) g) =
      ↑(higherDim (quadPart g) (cubicPart g) (quarticPart g)) := by
  unfold LocalQuot
  rw [local_squares _ g (translated_factor h₂ s x ht hx)]
  exact (box_rank g (Equiv.refl Idx)).trans
    (congrArg Nat.cast (higher_nullity _ _ _ _ (layer_coefficients g hg hl)))

#print axioms middle_zero
#print axioms assemble_inj
#print axioms produced
#print axioms top_available
#print axioms image_eq
#print axioms main_rank
#print axioms residual_rank
#print axioms nullity_sum
#print axioms higher_nullity
#print axioms zero_linear_classification

end ChebyshevLocal
