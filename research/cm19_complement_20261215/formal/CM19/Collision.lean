import Init
open Lean.Grind
namespace CM19
variable {R : Type} [CommRing R]

def firstStep (w:R) (p:R × R) := (p.1-w*p.2, 3*p.2)
def otherStep (b:R) (p:R × R) := (3*p.1, b*p.1+p.2)

theorem collisionDifference (w b p q:R) (norm : w*b=5) :
    let f := firstStep w
    let g := otherStep b
    let a := f (g (f (g (f (p,q)))))
    let c := g (f (g (f (g (p,q)))))
    (a.1-c.1,a.2-c.2) = (11*(2*p+w*q),11*(b*p-2*q)) := by
  simp only [firstStep,otherStep,Prod.mk.injEq]
  grind

theorem collisionSquare (w b p q:R) (norm : w*b=5) :
    2*(2*p+w*q)+w*(b*p-2*q) = 9*p ∧
    b*(2*p+w*q)-2*(b*p-2*q) = 9*q := by grind

theorem agreementGraph (w b p q:R) (norm : w*b=5) (hp : 9*p=0) (hq : 9*q=0) :
    (2*p+w*q=0 ∧ b*p-2*q=0) ↔ p = -5*w*q := by
  constructor
  · intro h
    have a := congrArg (fun y => 5*y) h.1
    grind
  · intro h
    rw [h]
    grind

theorem elevenFactors (x:R) : (x-1)*(x-7) = x^2+3*x+7-11*x := by grind

#print axioms collisionDifference
#print axioms collisionSquare
#print axioms agreementGraph
#print axioms elevenFactors
end CM19
