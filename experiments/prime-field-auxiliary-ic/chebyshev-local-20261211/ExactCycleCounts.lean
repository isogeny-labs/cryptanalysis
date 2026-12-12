import CycleSupport

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

variable {J : Type*} [Fintype J]

def seedFill (S : Finset J) (u : S → Kˣ) (j : J) : K :=
  if h : j ∈ S then ↑(u ⟨j,h⟩) else 0

theorem seedFill_support (S : Finset J) (u : S → Kˣ) : nonzeroSet (seedFill S u) = S := by
  ext j
  rw [mem_nonzeroSet]
  by_cases hj : j ∈ S <;> simp [seedFill,hj]

def seedParam (S : Finset J) : (S → Kˣ) ≃ {a : J → K // nonzeroSet a = S} where
  toFun u := ⟨seedFill S u,seedFill_support S u⟩
  invFun a j := Units.mk0 (a.val j.val) ((mem_nonzeroSet _ _).mp (a.property.symm ▸ j.property))
  left_inv u := by
    funext j
    apply Units.ext
    change seedFill S u j.val = ↑(u j)
    simp [seedFill,j.property]
  right_inv a := by
    apply Subtype.ext
    funext j
    by_cases hj : j ∈ S
    · simp [seedFill,hj]
    · have hz : a.val j = 0 := by
        by_contra h
        exact hj (a.property ▸ (mem_nonzeroSet _ _).mpr h)
      simp [seedFill,hj,hz]

open Function Equiv
variable {I : Type*} (σ : Perm I)
variable [Fintype I] (w : I → Kˣ)

theorem support_possible (M : Finset I) :
    (∃ v : FixedVectors σ w, nonzeroSet v.val = M) ↔
    ∃ S : Finset (GoodCycle σ w), occupied σ w S = M := by
  constructor
  · rintro ⟨v,rfl⟩
    exact ⟨selected σ w v,(fixed_support σ w v).symm⟩
  · rintro ⟨S,rfl⟩
    let u : S → Kˣ := fun _ => 1
    refine ⟨(fixedParameters σ w).symm (seedFill S u),?_⟩
    rw [fixed_support,selected,Equiv.apply_symm_apply,seedFill_support]

variable [Fintype K]

theorem selected_count (S : Finset (GoodCycle σ w)) :
    Nat.card {v : FixedVectors σ w // selected σ w v = S} = (Fintype.card K-1)^S.card := by
  let e := Equiv.subtypeEquiv (p := fun v => selected σ w v = S)
    (q := fun a => nonzeroSet a = S) (fixedParameters σ w) (fun _ => Iff.rfl)
  rw [Nat.card_congr e,← Nat.card_congr (seedParam S),Nat.card_fun,Nat.card_units,
    Nat.card_eq_fintype_card (α := K),Nat.card_eq_fintype_card (α := ↥S),Fintype.card_coe]

theorem exact_support_count (S : Finset (GoodCycle σ w)) :
    Nat.card {v : FixedVectors σ w // nonzeroSet v.val = occupied σ w S} =
      (Fintype.card K-1)^S.card := by
  rw [← selected_count σ w S]
  apply Nat.card_congr
  apply Equiv.subtypeEquivRight
  intro v
  rw [fixed_support,(occupied_injective σ w).eq_iff]

omit [Fintype K] in
theorem impossible_support (M : Finset I) (h : ∀ S, occupied σ w S ≠ M) :
    Nat.card {v : FixedVectors σ w // nonzeroSet v.val = M} = 0 := by
  let _ : IsEmpty {v : FixedVectors σ w // nonzeroSet v.val = M} :=
    ⟨fun v => h _ ((fixed_support σ w v.val).symm.trans v.property)⟩
  simp

#print axioms seedParam
#print axioms seedFill_support
#print axioms support_possible
#print axioms selected_count
#print axioms exact_support_count
#print axioms impossible_support

end ChebyshevLocal
