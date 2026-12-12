import WordClassSizes

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
variable {K : Type*} [Field K]

namespace Effective

variable {H : Subgroup FourPerm}

-- The two entries are class size and centralizer order, in that order.
def liftOrders (t : ℕ) (j : Fin 5) (v : ℕ × ℕ) :=
  let g := Nat.gcd 2 t
  if j = 1 then (v.1*t,v.2*t^3) else (v.1*(t^2/g),v.2*(t^2*g))

variable [Fintype K]

theorem lift_orders {h : H} (hn : h ≠ 1) (x : SquareFiber K h) :
    (conjSize x.val,centralOrder x.val) =
      liftOrders (Fintype.card K-1) (vertexRow h.val) (conjSize h,centralOrder h) := by
  have hs := ((square_iff x.val).mp x.property.2).1
  rw [x.property.1] at hs
  rcases projected_rows h.val hs (fun he => hn (Subtype.ext he)) with hr|hr
  · rw [liftOrders,ite_eq_left hr]
    exact Prod.ext (single_class_orders hn x hr).1 (single_class_orders hn x hr).2
  · have he : vertexRow h.val ≠ 1 := by rw [hr]; decide
    rw [liftOrders,ite_eq_right he]
    exact Prod.ext (double_class_orders hn x hr).1 (double_class_orders hn x hr).2

theorem klein_lift_orders {h : KleinPerm} (hn : h ≠ 1) (x : SquareFiber K h) :
    (conjSize x.val,centralOrder x.val) =
      ((Fintype.card K-1)^2 / Nat.gcd 2 (Fintype.card K-1),
        4*((Fintype.card K-1)^2 * Nat.gcd 2 (Fintype.card K-1))) := by
  have hr := (keeps_rows h.val).mp ((klein_mem _).mp h.property)
  have hs := ((square_iff x.val).mp x.property.2).1
  rw [x.property.1] at hs
  have hd : vertexRow h.val = 2 := by
    have ht := projected_rows h.val hs (fun he => hn (Subtype.ext he))
    omega
  obtain ⟨a,b⟩ := double_class_orders hn x hd
  rw [a,b,(klein_vertex_orders h).1,(klein_vertex_orders h).2,one_mul]

theorem matching_lift_orders {h : MatchingPerm} (hn : h ≠ 1) (x : SquareFiber K h) :
    (conjSize x.val,centralOrder x.val) =
      liftOrders (Fintype.card K-1) (vertexRow h.val)
        (if h.val = doubleSwap then (1,8) else (2,4)) := by
  rw [lift_orders hn x,matching_vertex_orders h hn]

theorem full_lift_orders {h : ↥(⊤ : Subgroup FourPerm)} (hn : h ≠ 1) (x : SquareFiber K h) :
    (conjSize x.val,centralOrder x.val) =
      liftOrders (Fintype.card K-1) (vertexRow h.val)
        (if vertexRow h.val = 1 then (6,4) else (3,8)) := by
  have hs := ((square_iff x.val).mp x.property.2).1
  rw [x.property.1] at hs
  rw [lift_orders hn x,full_vertex_orders h
    (projected_rows h.val hs (fun he => hn (Subtype.ext he)))]

theorem char_two_lift_orders (hc : ringChar K = 2) {h : H} (hn : h ≠ 1)
    (x : SquareFiber K h) :
    (conjSize x.val,centralOrder x.val) =
      if vertexRow h.val = 1 then
        (conjSize h*(Fintype.card K-1),centralOrder h*(Fintype.card K-1)^3)
      else (conjSize h*(Fintype.card K-1)^2,centralOrder h*(Fintype.card K-1)^2) := by
  have hg : Nat.card (UnitClass K) = 1 := Nat.card_eq_one_iff_unique.mpr
    ⟨unitClass_even (FiniteField.even_card_of_char_two hc),inferInstance⟩
  rw [unitClass_card] at hg
  simp only [lift_orders hn x,liftOrders,hg,Nat.div_one,mul_one]

theorem binary_lift_orders (hq : Fintype.card K = 2) {h : H} (hn : h ≠ 1)
    (x : SquareFiber K h) :
    (conjSize x.val,centralOrder x.val) = (conjSize h,centralOrder h) := by
  rw [lift_orders hn x,hq]
  simp [liftOrders]

theorem klein_word_orders (hc : ringChar K ≠ 2) (b : Bool) (p : Fin 8) :
    let n : ℕ := ![1,4,4,4,4,1,1,1] p
    let x := wordMap kleinSubgroup K b p
    (conjSize x,centralOrder x) = (n,4*(Fintype.card K-1)^4/n) := by
  dsimp only
  rw [word_class_size hc,word_central_order hc,klein_pattern_size,klein_order]

theorem matching_word_orders (hc : ringChar K ≠ 2) (b : Bool) (p : Fin 8) :
    let n : ℕ := ![1,4,4,4,4,1,2,2] p
    let x := wordMap matchingSubgroup K b p
    (conjSize x,centralOrder x) = (n,8*(Fintype.card K-1)^4/n) := by
  dsimp only
  rw [word_class_size hc,word_central_order hc,matching_pattern_size,matching_order]

theorem full_word_orders (hc : ringChar K ≠ 2) (b : Bool) (p : Fin 8) :
    let n : ℕ := ![1,4,4,4,4,3,3,3] p
    let x := wordMap ⊤ K b p
    (conjSize x,centralOrder x) = (n,24*(Fintype.card K-1)^4/n) := by
  dsimp only
  rw [word_class_size hc,word_central_order hc,full_pattern_size,all_vertex_order]

#print axioms lift_orders
#print axioms klein_lift_orders
#print axioms matching_lift_orders
#print axioms full_lift_orders
#print axioms char_two_lift_orders
#print axioms binary_lift_orders
#print axioms klein_word_orders
#print axioms matching_word_orders
#print axioms full_word_orders

end Effective
end ChebyshevLocal
