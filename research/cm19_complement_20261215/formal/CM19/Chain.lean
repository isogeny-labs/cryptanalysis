import CM19.Mixed
open Lean.Grind
namespace CM19

def weight : Nat → Nat
  | 0 => 0
  | n+1 => weight n + 3^n

theorem twiceWeight (n : Nat) : 2*weight n + 1 = 3^n := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [weight, Nat.pow_succ]
    omega

variable {E : Type} [IntModule E]
def step (w : E → E) (v : E × E) := (v.1 - w v.2, triple v.2)
def chain (w : E → E) : Nat → E × E → E × E
  | 0, v => v
  | n+1, v => step w (chain w n v)

theorem chainFormula (w : E → E) (wa : ∀ x y, w (x+y) = w x + w y)
    (wz : w 0 = 0) (p q : E) (n : Nat) :
    chain w n (p,q) = (p - weight n • w q, (3^n : Nat) • q) := by
  have commute : ∀ m : Nat, w (m • q) = m • w q := by
    intro m
    induction m with
    | zero => rw [NatModule.zero_nsmul, NatModule.zero_nsmul, wz]
    | succ m ih =>
      rw [NatModule.add_one_nsmul, NatModule.add_one_nsmul, wa, ih]
  induction n with
  | zero =>
    rw [chain, weight, NatModule.zero_nsmul, Nat.pow_zero, NatModule.one_nsmul]
    simp only [Prod.mk.injEq]
    grind only
  | succ n ih =>
    rw [chain, ih, weight, NatModule.add_nsmul, Nat.pow_succ,
        Nat.mul_comm (3^n) 3, NatModule.mul_nsmul]
    unfold step triple
    simp only [commute]
    have tri (x : E) : (3:Nat) • x = x+x+x := by
      rw [show 3 = (1+1)+1 from rfl, NatModule.add_one_nsmul,
        NatModule.add_one_nsmul, NatModule.one_nsmul]
    rw [tri]
    simp only [Prod.mk.injEq]
    grind only

theorem chainKernel (w : E → E) (wa : ∀ x y, w (x+y) = w x + w y)
    (wz : w 0 = 0) (p q : E) (n : Nat) :
    chain w n (p,q) = (0,0) ↔ p = weight n • w q ∧ (3^n : Nat) • q = 0 := by
  rw [chainFormula w wa wz]
  simp only [Prod.mk.injEq]
  grind only

theorem chainInvariant (w : E → E) (wa : ∀ x y, w (x+y) = w x + w y)
    (v : E × E) (n : Nat) :
    (chain w n v).1 + (chain w n v).1 + w (chain w n v).2 = v.1 + v.1 + w v.2 := by
  induction n with
  | zero => rfl
  | succ n ih =>
    rw [chain]
    unfold step triple
    simp only [wa]
    grind only

#print axioms twiceWeight
#print axioms chainFormula
#print axioms chainKernel
#print axioms chainInvariant

theorem fifthReturn (w : E → E) (wa : ∀ x y, w (x+y) = w x + w y)
    (wz : w 0 = 0) (p q : E) (torsion : ∀ x : E, (11:Nat) • x = 0) :
    chain w 5 (p,q) = (p,q) := by
  rw [chainFormula w wa wz, show weight 5 = 11*11 from rfl,
    show (3:Nat)^5 = 22*11+1 from rfl, NatModule.add_one_nsmul (22*11) q,
    NatModule.mul_nsmul, NatModule.mul_nsmul, torsion, torsion,
    NatModule.nsmul_zero]
  simp only [Prod.mk.injEq]
  grind only

#print axioms fifthReturn
end CM19
