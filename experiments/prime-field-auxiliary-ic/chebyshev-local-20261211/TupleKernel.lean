import JointSizeLaw

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

def trivialTuple (p : Transforms K) := ∀ q : Six K, applyTuple p q = q
def centralTuple (c : Kˣ) : Transforms K := (1,(c^2)⁻¹,fun _ => c)

theorem edge_faithful (s : FourPerm) (h : ∀ i, edgeIndex s i = i) : s = 1 := by
  have hd : ∀ a b c d : Idx, distinct4 a b c d →
      (∀ i, reindex a b c d i = i) → a=0 ∧ b=1 ∧ c=2 ∧ d=3 := by decide +kernel
  obtain ⟨h0,h1,h2,h3⟩ := hd _ _ _ _ (distinct_perm s) h
  apply Equiv.ext
  intro i
  fin_cases i
  · exact h0
  · exact h1
  · exact h2
  · exact h3

theorem trivial_indices {p : Transforms K} (hp : trivialTuple p) : p.1 = 1 := by
  apply edge_faithful
  intro i
  by_contra h
  have he := congrFun (hp (fun j => if j=i then 1 else 0)) i
  simp [applyTuple,rescale,permSix,h] at he

theorem trivial_scales {p : Transforms K} (hp : trivialTuple p) :
    ∀ i, edgeWeights p.2 i = 1 := by
  intro i
  have he := congrFun (hp (fun _ => 1)) i
  apply Units.ext
  simpa [applyTuple,rescale,permSix] using he

theorem constant_scales (g : Scales K) (hg : ∀ i, edgeWeights g i = 1) :
    g = (((g.2 0)^2)⁻¹,fun _ => g.2 0) := by
  have h (i j : Idx) (hne : i ≠ j) : g.1*g.2 i*g.2 j = 1 := by
    rw [← edge_weight_at g i j hne,hg]
  have hv : g.2 = fun _ => g.2 0 := by
    funext j
    obtain ⟨i,hi,h0⟩ : ∃ i : Idx, i ≠ j ∧ i ≠ 0 := by
      revert j; decide +kernel
    exact mul_left_cancel ((h i j hi).trans (h i 0 h0).symm)
  refine Prod.ext ?_ hv
  change g.1 = ((g.2 0)^2)⁻¹
  rw [eq_inv_iff_mul_eq_one,pow_two,← mul_assoc]
  exact (congrArg (fun a => g.1*g.2 0*a) (congrFun hv 1).symm).trans (h 0 1 (by decide))

theorem central_trivial (c : Kˣ) : trivialTuple (centralTuple c) := by
  intro q
  have hw (i : Fin 6) : edgeWeights (centralTuple c).2 i = 1 := by
    have he : (c^2)⁻¹*c*c = 1 := by rw [mul_assoc,← pow_two,inv_mul_cancel]
    fin_cases i <;> exact he
  change rescale _ (permSix 1 q) = q
  rw [permSix_one]
  funext i
  simp [rescale,hw]

theorem kernel_iff (p : Transforms K) :
    trivialTuple p ↔ ∃ c : Kˣ, p = centralTuple c := by
  constructor
  · intro hp
    exact ⟨p.2.2 0,Prod.ext (trivial_indices hp) (constant_scales p.2 (trivial_scales hp))⟩
  · rintro ⟨c,rfl⟩
    exact central_trivial c

def kernelEquiv (K : Type*) [Field K] : Kˣ ≃ {p : Transforms K // trivialTuple p} where
  toFun c := ⟨centralTuple c,central_trivial c⟩
  invFun p := p.val.2.2 0
  left_inv _ := rfl
  right_inv p := by
    obtain ⟨p,hp⟩ := p
    obtain ⟨c,rfl⟩ := (kernel_iff p).mp hp
    rfl

theorem kernel_count [Fintype K] :
    Nat.card {p : Transforms K // trivialTuple p} = Fintype.card K-1 := by
  rw [← Nat.card_congr (kernelEquiv K),Nat.card_eq_fintype_card,Fintype.card_units]

#print axioms edge_faithful
#print axioms trivial_indices
#print axioms trivial_scales
#print axioms constant_scales
#print axioms central_trivial
#print axioms kernel_iff
#print axioms kernel_count

end ChebyshevLocal
