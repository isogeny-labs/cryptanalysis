import ProductSwap

namespace ChebyshevLocal
variable {K : Type*} [Field K] [DecidableEq K]

def pivotProd (q : Six K) := q 4*q 1
def sideProds (q : Six K) := (q 5*q 0,q 3*q 2)

-- Keep v fixed and change u only when the product is nonzero.
def changeFirst (u v a : K) := if v = 0 then u else a/v

def overwrite (q : Six K) (p : K × K) : Six K :=
  ![q 0,q 1,q 2,changeFirst (q 3) (q 2) p.2,q 4,changeFirst (q 5) (q 0) p.1]

def swapSix (q : Six K) := overwrite q (switchProducts (pivotProd q) (sideProds q))

theorem change_spec (u v a : K) (h : a = 0 ↔ u*v = 0) :
    changeFirst u v a * v = a ∧ (changeFirst u v a = 0 ↔ u = 0) := by
  by_cases hv : v = 0
  · have ha := h.mpr (by simp [hv])
    simp [changeFirst,hv,ha]
  · simp [changeFirst,hv,div_eq_zero_iff,h]

theorem change_reset (u v a : K) : changeFirst (changeFirst u v a) v (u*v) = u := by
  by_cases hv : v = 0 <;> simp [changeFirst,hv]

theorem overwrite_reset (q : Six K) (p : K × K) :
    overwrite (overwrite q p) (sideProds q) = q := by
  funext i
  fin_cases i <;> first | rfl | exact change_reset _ _ _

theorem overwrite_self (q : Six K) : overwrite q (sideProds q) = q := by
  have h (u v : K) : changeFirst u v (u*v) = u := by
    by_cases hv : v = 0 <;> simp [changeFirst,hv]
  funext i
  fin_cases i <;> first | rfl | exact h _ _

theorem pivot_fixed (q : Six K) : pivotProd (swapSix q) = pivotProd q := rfl

theorem side_swap (h₂ : (2 : K) ≠ 0) (q : Six K) :
    sideProds (swapSix q) = switchProducts (pivotProd q) (sideProds q) := by
  obtain ⟨_,_,_,ha,hc⟩ := switch_spec h₂ (pivotProd q) (sideProds q)
  exact Prod.ext (change_spec (q 5) (q 0) _ ha).1 (change_spec (q 3) (q 2) _ hc).1

theorem swap_involutive (h₂ : (2 : K) ≠ 0) : Function.Involutive (swapSix (K := K)) := by
  intro q
  change overwrite (swapSix q) (switchProducts (pivotProd (swapSix q)) (sideProds (swapSix q))) = q
  rw [pivot_fixed, side_swap h₂, (switch_spec h₂ _ _).1]
  exact overwrite_reset q _

theorem swap_support (h₂ : (2 : K) ≠ 0) (q : Six K) (i : Fin 6) :
    swapSix q i = 0 ↔ q i = 0 := by
  obtain ⟨_,_,_,ha,hc⟩ := switch_spec h₂ (pivotProd q) (sideProds q)
  fin_cases i
  · rfl
  · rfl
  · rfl
  · exact (change_spec (q 3) (q 2) _ hc).2
  · rfl
  · exact (change_spec (q 5) (q 0) _ ha).2

theorem change_scale (s : K) (hs : s ≠ 0) (u v a : K) :
    changeFirst (s*u) (s*v) (s^2*a) = s * changeFirst u v a := by
  by_cases hv : v = 0
  · simp [hv,changeFirst]
  · simp [hv,hs,changeFirst]
    field_simp

theorem swap_scale (s : K) (hs : s ≠ 0) (q : Six K) :
    swapSix (s • q) = s • swapSix q := by
  have hb : pivotProd (s • q) = s^2 * pivotProd q := by
    simp [pivotProd]; ring
  have hp : sideProds (s • q) = s^2 • sideProds q := by
    simp [sideProds,Prod.smul_mk]; constructor <;> ring
  have he (p : K × K) : overwrite (s • q) (s^2 • p) = s • overwrite q p := by
    funext i
    fin_cases i <;> first | rfl | exact change_scale s hs _ _ _
  rw [swapSix, hb, hp, switch_scale _ (pow_ne_zero _ hs), he]
  rfl


theorem swap_tests (h₂ : (2 : K) ≠ 0) (q : Six K) :
    (lineTest (pivotProd (swapSix q)) (sideProds (swapSix q)) ↔
      detTest (pivotProd q) (sideProds q)) ∧
    (detTest (pivotProd (swapSix q)) (sideProds (swapSix q)) ↔
      lineTest (pivotProd q) (sideProds q)) := by
  rw [pivot_fixed, side_swap h₂]
  exact ⟨(switch_spec h₂ _ _).2.1,(switch_spec h₂ _ _).2.2.1⟩

theorem swap_fixed (h₂ : (2 : K) ≠ 0) (q : Six K) :
    swapSix q = q ↔ (lineTest (pivotProd q) (sideProds q) ↔
      detTest (pivotProd q) (sideProds q)) := by
  constructor
  · intro h
    simpa only [h] using (swap_tests h₂ q).1
  · intro h
    rw [swapSix, (switch_fixed h₂ _ _).mpr h, overwrite_self]

local instance : Fact (Nat.Prime 7) := ⟨by decide⟩
local instance : Fact (Nat.Prime 3) := ⟨by decide⟩

-- (A,B,C) = (1,1,5) goes to (1,1,4) in F7.
theorem swap_seven :
    swapSix (![1,1,1,5,1,1] : Six (ZMod 7)) = ![1,1,1,4,1,1] := by
  funext i; fin_cases i <;> decide +kernel

-- B = 0, one member of its pair nonzero.
theorem swap_three :
    swapSix (![1,1,1,2,0,1] : Six (ZMod 3)) = ![1,1,1,2,0,2] := by
  funext i; fin_cases i <;> decide +kernel

#print axioms change_spec
#print axioms change_reset
#print axioms overwrite_reset
#print axioms overwrite_self
#print axioms pivot_fixed
#print axioms side_swap
#print axioms swap_involutive
#print axioms swap_support
#print axioms change_scale
#print axioms swap_scale
#print axioms swap_tests
#print axioms swap_fixed
#print axioms swap_seven
#print axioms swap_three

end ChebyshevLocal
