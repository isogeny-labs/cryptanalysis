import Init
open Lean.Grind
namespace CM19
variable {R : Type} [CommRing R]

-- Coefficients of u B + v I in the quadratic algebra B² = B - 9I.
def seqB (R : Type) [CommRing R] : Nat → R × R
  | 0 => (0,1)
  | n+1 => let (u,v) := seqB R n; (u+v,-9*u)

def alternate (w b : R) (p : R × R) :=
  (3*(p.1-w*p.2),b*(p.1-w*p.2)+3*p.2)

def iterB (w b : R) : Nat → R × R → R × R
  | 0, p => p
  | n+1, p => alternate w b (iterB w b n p)

theorem alternatingFormula (w b : R) (norm : w*b=5) (p q : R) (n:Nat) :
    let (u,v) := seqB R n
    iterB w b n (p,q) = ((3*u+v)*p-3*u*w*q, u*b*p+(v-2*u)*q) := by
  induction n with
  | zero =>
    simp only [seqB,iterB,Prod.mk.injEq]
    grind
  | succ n ih =>
    rw [seqB,iterB]
    cases hs : seqB R n with
    | mk u v =>
      rw [hs] at ih
      rw [ih]
      simp only [alternate, Prod.mk.injEq]
      grind

theorem alternatingDet (n : Nat) :
    let (u,v) := seqB R n
    9*u^2+u*v+v^2 = 9^n := by
  induction n with
  | zero =>
    rw [seqB]
    grind
  | succ n ih =>
    rw [seqB,Semiring.pow_succ]
    cases hs : seqB R n with
    | mk u v =>
      rw [hs] at ih
      dsimp at ih ⊢
      grind

theorem alternatingUnit {S : Type} [CommRing S] [IsCharP S 3] (n : Nat) :
    seqB S (n+1) = (1,0) := by
  induction n with
  | zero => simp only [seqB,Prod.mk.injEq]; grind
  | succ n ih =>
    rw [seqB,ih]
    simp only [Prod.mk.injEq]
    grind

theorem alternatingElimination (w b u v p q : R) (norm : w*b=5) :
    (v-2*u)*((3*u+v)*p-3*u*w*q)+3*u*w*(u*b*p+(v-2*u)*q) =
    (9*u^2+u*v+v^2)*p := by grind

#print axioms alternatingFormula
#print axioms alternatingDet
#print axioms alternatingUnit
#print axioms alternatingElimination
end CM19
