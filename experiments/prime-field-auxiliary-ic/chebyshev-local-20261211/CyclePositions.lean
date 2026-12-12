import ExtremalCounts
import Mathlib.GroupTheory.Perm.Cycle.Basic
import Mathlib.Dynamics.PeriodicPts.Defs

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Function Equiv
variable {I : Type*} (σ : Perm I)

-- SameCycle includes each fixed index as a singleton class.
abbrev CycleId := Quotient (Perm.SameCycle.setoid σ)
def cycleId (i : I) : CycleId σ := Quotient.mk _ i

theorem cycle_step (i : I) : cycleId σ (σ i) = cycleId σ i :=
  Quotient.sound (Perm.SameCycle.refl σ i).apply_right.symm

theorem cycle_out (c : CycleId σ) : cycleId σ c.out = c := Quotient.out_eq c

theorem cycle_iterate (c : CycleId σ) (n : ℕ) :
    cycleId σ (σ^[n] c.out) = c := by
  induction n with
  | zero => exact cycle_out σ c
  | succ n ih => rw [iterate_succ_apply',cycle_step,ih]

def cycleLength (c : CycleId σ) : ℕ := minimalPeriod σ c.out

theorem cycle_close (c : CycleId σ) : σ^[cycleLength σ c] c.out = c.out :=
  iterate_minimalPeriod

theorem cycle_unique (c : CycleId σ) {m n : ℕ}
    (hm : m < cycleLength σ c) (hn : n < cycleLength σ c)
    (h : σ^[m] c.out = σ^[n] c.out) : m = n :=
  (iterate_eq_iterate_iff_of_lt_minimalPeriod hm hn).mp h

variable [Fintype I]

theorem cycle_positive (c : CycleId σ) : 0 < cycleLength σ c := by
  apply IsPeriodicPt.minimalPeriod_pos (orderOf_pos σ)
  change σ^[orderOf σ] c.out = c.out
  rw [← Perm.coe_pow,pow_orderOf_eq_one]
  rfl

theorem cycle_reach (c : CycleId σ) (i : I) (hi : cycleId σ i = c) :
    ∃ n < cycleLength σ c, σ^[n] c.out = i := by
  have h : σ.SameCycle c.out i := Quotient.exact ((cycle_out σ c).trans hi.symm)
  obtain ⟨n,hn⟩ := h.exists_nat_pow_eq
  rw [Perm.coe_pow] at hn
  exact ⟨n % cycleLength σ c,Nat.mod_lt _ (cycle_positive σ c),
    iterate_mod_minimalPeriod_eq.trans hn⟩

def cycleIndex (i : I) := (cycle_reach σ (cycleId σ i) i rfl).choose

theorem cycle_index_spec (i : I) :
    cycleIndex σ i < cycleLength σ (cycleId σ i) ∧
    σ^[cycleIndex σ i] (cycleId σ i).out = i :=
  (cycle_reach σ (cycleId σ i) i rfl).choose_spec

theorem cycle_index_at (c : CycleId σ) (n : ℕ) (hn : n < cycleLength σ c) :
    cycleIndex σ (σ^[n] c.out) = n := by
  have h := cycle_index_spec σ (σ^[n] c.out)
  rw [cycle_iterate] at h
  exact cycle_unique σ c h.1 hn h.2

variable (w : I → Kˣ)

def segment (c : CycleId σ) (n : ℕ) := ∏ j ∈ range n, w (σ^[j] c.out)

def cycleWeight (c : CycleId σ) : Kˣ :=
  ∏ i ∈ univ.filter (fun i => cycleId σ i = c), w i

theorem segment_whole (c : CycleId σ) :
    segment σ w c (cycleLength σ c) = cycleWeight σ w c := by
  refine prod_bij (fun j _ => σ^[j] c.out) ?_ ?_ ?_ (fun _ _ => rfl)
  · intro j _
    exact mem_filter.mpr ⟨mem_univ _,cycle_iterate σ c j⟩
  · intro a ha b hb
    exact cycle_unique σ c (mem_range.mp ha) (mem_range.mp hb)
  · intro i hi
    obtain ⟨n,hn,he⟩ := cycle_reach σ c i (mem_filter.mp hi).2
    exact ⟨n,mem_range.mpr hn,he⟩

theorem singleton_weight (i : I) (hi : σ i = i) : cycleWeight σ w (cycleId σ i) = w i := by
  have hr : (cycleId σ i).out = i := by
    have hs : σ.SameCycle i (cycleId σ i).out :=
      Quotient.exact (cycle_out σ (cycleId σ i)).symm
    exact (hs.eq_of_left hi).symm
  have hl : cycleLength σ (cycleId σ i) = 1 := by
    rw [cycleLength,hr,minimalPeriod_eq_one_iff_isFixedPt]
    exact hi
  rw [← segment_whole,hl,segment,hr]
  simp

#print axioms cycle_step
#print axioms cycle_out
#print axioms cycle_iterate
#print axioms cycle_close
#print axioms cycle_unique
#print axioms cycle_positive
#print axioms cycle_reach
#print axioms cycle_index_spec
#print axioms cycle_index_at
#print axioms segment_whole
#print axioms singleton_weight

end ChebyshevLocal
