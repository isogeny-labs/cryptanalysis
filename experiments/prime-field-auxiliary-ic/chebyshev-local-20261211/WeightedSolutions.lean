import CyclePositions

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

open Function Equiv
variable {I : Type*} (σ : Perm I)
variable [Fintype I] (w : I → Kˣ)

def weightedFixed (v : I → K) : Prop := ∀ i, v i = ↑(w i) * v (σ i)

abbrev GoodCycle := {c : CycleId σ // cycleWeight σ w c = 1}
abbrev FixedVectors := {v : I → K // weightedFixed σ w v}

omit [Fintype I] in
theorem segment_step (c : CycleId σ) (n : ℕ) :
    segment σ w c (n+1) = segment σ w c n * w (σ^[n] c.out) := prod_range_succ _ _

omit [Fintype I] in
theorem fixed_walk {v : I → K} (hv : weightedFixed σ w v) (c : CycleId σ) (n : ℕ) :
    v c.out = ↑(segment σ w c n) * v (σ^[n] c.out) := by
  induction n with
  | zero => simp [segment]
  | succ n ih =>
    rw [segment_step,Units.val_mul,iterate_succ_apply',mul_assoc,← hv]
    exact ih

theorem bad_seed {v : I → K} (hv : weightedFixed σ w v) (c : CycleId σ)
    (hc : cycleWeight σ w c ≠ 1) : v c.out = 0 := by
  have h := fixed_walk σ w hv c (cycleLength σ c)
  rw [cycle_close,segment_whole] at h
  by_contra hn
  apply hc
  exact Units.ext (mul_right_cancel₀ hn (h.symm.trans (one_mul _).symm))

theorem bad_cycle_zero {v : I → K} (hv : weightedFixed σ w v) (i : I)
    (hi : cycleWeight σ w (cycleId σ i) ≠ 1) : v i = 0 := by
  have h := fixed_walk σ w hv (cycleId σ i) (cycleIndex σ i)
  rw [(cycle_index_spec σ i).2,bad_seed σ w hv _ hi] at h
  exact (mul_eq_zero.mp h.symm).resolve_left (Units.ne_zero _)

def seed (a : GoodCycle σ w → K) (c : CycleId σ) :=
  if h : cycleWeight σ w c = 1 then a ⟨c,h⟩ else 0

def spread (a : GoodCycle σ w → K) (i : I) :=
  seed σ w a (cycleId σ i) / ↑(segment σ w (cycleId σ i) (cycleIndex σ i))

theorem spread_before (a : GoodCycle σ w → K) (c : CycleId σ) (n : ℕ)
    (hn : n < cycleLength σ c) :
    spread σ w a (σ^[n] c.out) = seed σ w a c / ↑(segment σ w c n) := by
  rw [spread,cycle_iterate,cycle_index_at σ c n hn]

theorem spread_out (a : GoodCycle σ w → K) (c : CycleId σ) :
    spread σ w a c.out = seed σ w a c := by
  simpa [segment] using spread_before σ w a c 0 (cycle_positive σ c)

-- At the last step the cycle product is one or the assigned seed is zero.
theorem spread_through (a : GoodCycle σ w → K) (c : CycleId σ) (n : ℕ)
    (hn : n ≤ cycleLength σ c) :
    spread σ w a (σ^[n] c.out) = seed σ w a c / ↑(segment σ w c n) := by
  rcases hn.eq_or_lt with rfl|h
  · rw [cycle_close,spread_out,segment_whole]
    by_cases h : cycleWeight σ w c = 1 <;> simp [seed,h]
  · exact spread_before σ w a c n h

theorem spread_fixed (a : GoodCycle σ w → K) : weightedFixed σ w (spread σ w a) := by
  intro i
  obtain ⟨n,hn,he⟩ := cycle_reach σ (cycleId σ i) i rfl
  let c := cycleId σ i
  have h : spread σ w a (σ^[n] c.out) = ↑(w (σ^[n] c.out)) *
      spread σ w a (σ (σ^[n] c.out)) := by
    rw [← iterate_succ_apply' σ n c.out,spread_through σ w a c _ hn,
      spread_before σ w a c n hn,segment_step,Units.val_mul]
    field_simp
  rw [← he]
  exact h

def fixedParameters : FixedVectors σ w ≃ (GoodCycle σ w → K) where
  toFun v c := v.val c.val.out
  invFun a := ⟨spread σ w a,spread_fixed σ w a⟩
  left_inv v := by
    apply Subtype.ext
    funext i
    change spread σ w (fun c => v.val c.val.out) i = v.val i
    rw [spread,div_eq_iff (Units.ne_zero _),mul_comm]
    have h := fixed_walk σ w v.property (cycleId σ i) (cycleIndex σ i)
    rw [(cycle_index_spec σ i).2] at h
    rw [← h,seed]
    split
    · rfl
    · exact (bad_seed σ w v.property _ (by assumption)).symm
  right_inv a := by
    funext c
    change spread σ w a c.val.out = a c
    rw [spread_out,seed,dite_eq_left c.property]

#print axioms fixedParameters
#print axioms segment_step
#print axioms fixed_walk
#print axioms bad_seed
#print axioms bad_cycle_zero
#print axioms spread_before
#print axioms spread_out
#print axioms spread_through
#print axioms spread_fixed

end ChebyshevLocal
