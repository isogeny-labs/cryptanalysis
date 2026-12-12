import JoinStabilizer

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

variable {D : Subgroup Kˣ} {U : Subgroup ↥(productTriples K)}
variable {a b : ↥(productTriples K)}

def StableBlock (U : Subgroup ↥(productTriples K)) :=
  ∀ (g : JoinLinear K) (a : ↥(productTriples K)), a ∈ U → tripleAction K g a ∈ U

def smallBlock (D : Subgroup Kˣ) : Subgroup ↥(productTriples K) where
  carrier := {a | ∀ i, a.val i ∈ D}
  one_mem' := fun _ => D.one_mem
  mul_mem' := fun ha hb i => D.mul_mem (ha i) (hb i)
  inv_mem' := fun ha i => D.inv_mem (ha i)

def largeBlock (D : Subgroup Kˣ) : Subgroup ↥(productTriples K) where
  carrier := {a | ∀ i j, QuotientGroup.mk' D (a.val i) = QuotientGroup.mk' D (a.val j)}
  one_mem' := fun _ _ => rfl
  mul_mem' := by
    intro a b ha hb i j
    change QuotientGroup.mk' D (a.val i * b.val i) = QuotientGroup.mk' D (a.val j * b.val j)
    rw [map_mul,map_mul,ha i j,hb i j]
  inv_mem' := by
    intro a ha i j
    change QuotientGroup.mk' D (a.val i)⁻¹ = QuotientGroup.mk' D (a.val j)⁻¹
    rw [map_inv,map_inv,ha i j]

theorem small_block_iff : a ∈ smallBlock D ↔ ∀ i, a.val i ∈ D := Iff.rfl

theorem large_block_iff : a ∈ largeBlock D ↔ ∀ i j, a.val i / a.val j ∈ D := by
  exact ⟨fun ha i j => QuotientGroup.eq_iff_div_mem.mp (ha i j),
    fun ha i j => QuotientGroup.eq_iff_div_mem.mpr (ha i j)⟩

theorem small_le_large (D : Subgroup Kˣ) : smallBlock D ≤ largeBlock D :=
  fun _ ha => large_block_iff.mpr fun i j => D.div_mem (ha i) (ha j)

theorem units_preserve [Fintype K] (ψ : MulAut Kˣ) {d : Kˣ} (hd : d ∈ D) : ψ d ∈ D := by
  have he : D.map ψ.toMonoidHom = D := IsCyclic.subgroup_eq_iff_card_eq.mpr
    (Nat.card_congr (D.equivMapOfInjective ψ.toMonoidHom ψ.injective).toEquiv).symm
  rw [← he]
  exact ⟨d,hd,rfl⟩

theorem small_stable [Fintype K] (D : Subgroup Kˣ) : StableBlock (smallBlock D) :=
  fun g _ ha i => units_preserve g.2 (ha (g.1.symm i))

theorem large_stable [Fintype K] (D : Subgroup Kˣ) : StableBlock (largeBlock D) := by
  intro g a ha
  apply large_block_iff.mpr
  intro i j
  rw [triple_action_apply,triple_action_apply,← map_div]
  exact units_preserve g.2 (large_block_iff.mp ha _ _)

def elementaryTriple (K : Type*) [Field K] : Kˣ →* ↥(productTriples K) where
  toFun d := ⟨![d,d⁻¹,1],(product_triple_iff _).mpr (by
    change d * d⁻¹ * 1 = 1
    simp)⟩
  map_one' := by
    apply Subtype.ext
    funext i
    change (![1,(1 : Kˣ)⁻¹,1] : Fin 3 → Kˣ) i = 1
    fin_cases i <;> simp
  map_mul' := by
    intro x y
    apply Subtype.ext
    funext i
    change ![x*y,(x*y)⁻¹,1] i = ![x,x⁻¹,1] i * ![y,y⁻¹,1] i
    fin_cases i <;> simp [mul_comm]

def blockUnits (U : Subgroup ↥(productTriples K)) := U.comap (elementaryTriple K)

theorem small_units (D : Subgroup Kˣ) : blockUnits (smallBlock D) = D := by
  apply SetLike.ext
  intro d
  change (∀ i : Fin 3, ![d,d⁻¹,1] i ∈ D) ↔ d ∈ D
  refine ⟨fun he => he 0,fun hd i => ?_⟩
  fin_cases i
  · exact hd
  · exact D.inv_mem hd
  · exact D.one_mem

theorem large_units (D : Subgroup Kˣ) : blockUnits (largeBlock D) = D := by
  apply SetLike.ext
  intro d
  change elementaryTriple K d ∈ largeBlock D ↔ d ∈ D
  constructor
  · intro hd
    have ht : d / 1 ∈ D := large_block_iff.mp hd 0 2
    simpa using ht
  · intro hd
    apply small_le_large
    exact show d ∈ blockUnits (smallBlock D) from (small_units D).symm ▸ hd

#print axioms small_block_iff
#print axioms large_block_iff
#print axioms small_le_large
#print axioms units_preserve
#print axioms small_stable
#print axioms large_stable
#print axioms small_units
#print axioms large_units

end Effective
end ChebyshevLocal
