import Init
open Lean.Grind
namespace CM19
variable {R : Type} [CommRing R]

def letter (e:Bool) (p:R × R) : R × R :=
  if e then (3*p.1,5*p.1+p.2) else (p.1-p.2,3*p.2)

def adjLetter (e:Bool) (p:R × R) : R × R :=
  if e then (p.1,-5*p.1+3*p.2) else (3*p.1+p.2,p.2)

def diffStep (p:R × R) := (-2*p.1-p.2,-5*p.1+2*p.2)
def pairScale (a:R) (p:R × R) := (a*p.1,a*p.2)

theorem cancellation (e:Bool) (p:R × R) :
    adjLetter e (letter e p) = pairScale 3 p := by
  cases e <;> simp [letter,adjLetter,pairScale] <;> grind

theorem complementary (e:Bool) (p:R × R) :
    letter (!e) (diffStep (letter e p)) = pairScale 3 (diffStep p) := by
  cases e <;> simp [letter,diffStep,pairScale] <;> grind

theorem letterScale (e:Bool) (a:R) (p:R × R) :
    letter e (pairScale a p) = pairScale a (letter e p) := by
  cases e <;> simp [letter,pairScale] <;> grind

def forward : List Bool → R × R → R × R
  | [], p => p
  | e::es, p => forward es (letter e p)

-- The complemented first bit acts last.
def mirror : List Bool → R × R → R × R
  | [], p => p
  | e::es, p => letter (!e) (mirror es p)

theorem sandwich (es : List Bool) (p:R × R) :
    mirror es (diffStep (forward es p)) = pairScale ((3:R)^es.length) (diffStep p) := by
  induction es generalizing p with
  | nil =>
    simp only [forward, mirror, List.length_nil, pairScale]
    grind
  | cons e es ih =>
    rw [forward,mirror,ih,letterScale,complementary,List.length_cons,Semiring.pow_succ]
    simp only [pairScale,Prod.mk.injEq]
    grind

theorem twoFinal (a b : Bool) (p:R × R) :
    ∃ v:R × R, letter b (letter a (diffStep p)) = pairScale 9 v := by
  cases a <;> cases b
  · refine ⟨(2*p.1-p.2,-5*p.1+2*p.2),?_⟩
    simp [letter,diffStep,pairScale]; grind
  · refine ⟨(p.1-p.2,-p.2),?_⟩
    simp [letter,diffStep,pairScale]; grind
  · refine ⟨(p.1,-5*p.1-p.2),?_⟩
    simp [letter,diffStep,pairScale]; grind
  · refine ⟨(-2*p.1-p.2,-5*p.1-2*p.2),?_⟩
    simp [letter,diffStep,pairScale]; grind

#print axioms cancellation
#print axioms complementary
#print axioms letterScale
#print axioms sandwich
#print axioms twoFinal

def pairDiff (p q:R × R) := (p.1-q.1,p.2-q.2)

theorem stepDiff (e:Bool) (p q:R × R) :
    pairDiff (letter e p) (letter e q) = letter e (pairDiff p q) := by
  cases e <;> simp [pairDiff,letter] <;> grind

theorem mirrorDiff (es:List Bool) (p q:R × R) :
    pairDiff (mirror es p) (mirror es q) = mirror es (pairDiff p q) := by
  induction es with
  | nil => rfl
  | cons e es ih => rw [mirror,mirror,stepDiff,ih,mirror]

theorem boundaryEquality (es:List Bool) (a b:Bool) (p:R × R)
    (modulus : (3:R)^(es.length+2) = 0) :
    let run := fun e => letter b (letter a (mirror es (letter e (forward es p))))
    run false = run true := by
  have base (v:R × R) : pairDiff (letter false v) (letter true v) = diffStep v := by
    simp [pairDiff,letter,diffStep]
    grind
  have eq (v w:R × R) (h : pairDiff v w = pairScale 0 v) : v=w := by
    cases v; cases w
    simp only [pairDiff,pairScale,Prod.mk.injEq] at h ⊢
    grind
  dsimp
  apply eq
  rw [stepDiff,stepDiff,mirrorDiff,base,sandwich,letterScale,letterScale]
  obtain ⟨v,hv⟩ := twoFinal a b p
  rw [hv]
  rw [Semiring.pow_add] at modulus
  simp only [pairScale,Prod.mk.injEq]
  grind

#print axioms stepDiff
#print axioms mirrorDiff
#print axioms boundaryEquality

def five (alt e : Bool) (p:R × R) :=
  let f := if alt then !e else e
  forward [e,f,e,f,e] p

theorem fiveDiff (alt : Bool) (p:R × R) :
    pairDiff (five alt false p) (five alt true p) =
      pairScale (if alt then -11 else 121) (pairDiff (letter false p) (letter true p)) := by
  cases alt <;> simp [five,forward,letter,pairDiff,pairScale] <;> grind

theorem mirrorScale (es : List Bool) (x:R) (p:R × R) :
    mirror es (pairScale x p) = pairScale x (mirror es p) := by
  induction es generalizing p with
  | nil => rfl
  | cons e es ih => rw [mirror,ih,letterScale,mirror]

theorem jointDifference (es : List Bool) (a b alt : Bool) (p:R × R) :
    let wrap := fun v => letter b (letter a (mirror es v))
    let v := forward es p
    pairDiff (wrap (five alt false v)) (wrap (five alt true v)) =
      pairScale (if alt then -11 else 121)
        (pairDiff (wrap (letter false v)) (wrap (letter true v))) := by
  dsimp
  simp only [stepDiff,mirrorDiff,fiveDiff,mirrorScale,letterScale]

#print axioms fiveDiff
#print axioms mirrorScale
#print axioms jointDifference

-- Original coordinates. Neither w nor b needs to be a unit.
def project (w b:R) (e:Bool) (p:R × R) :=
  if e then (3*p.1,b*p.1+p.2) else (p.1-w*p.2,3*p.2)

def projectionDiff (w b:R) (p:R × R) :=
  pairDiff (project w b false p) (project w b true p)

def residual (w b:R) (x y:Bool) (p:R × R) : R × R :=
  match x,y with
  | false,false => (2*p.1-w*p.2,-b*p.1+2*p.2)
  | false,true => (p.1-w*p.2,-p.2)
  | true,false => (p.1,-b*p.1-p.2)
  | true,true => (-2*p.1-w*p.2,-b*p.1-2*p.2)

theorem originalPair (w b:R) (norm:w*b=5) (e:Bool) (p:R × R) :
    project w b (!e) (projectionDiff w b (project w b e p)) =
      pairScale 3 (projectionDiff w b p) := by
  cases e <;> simp [project,projectionDiff,pairDiff,pairScale] <;> grind

theorem originalTail (w b:R) (norm:w*b=5) (x y:Bool) (p:R × R) :
    project w b y (project w b x (projectionDiff w b p)) =
      pairScale 9 (residual w b x y p) := by
  cases x <;> cases y <;> simp [project,projectionDiff,pairDiff,pairScale,residual] <;> grind

theorem residualInverse (w b:R) (norm:w*b=5) (x y:Bool) (p:R × R) :
    residual w b (!y) (!x) (residual w b x y p) = p := by
  cases x <;> cases y <;> simp [residual,Prod.mk.injEq] <;> grind

#print axioms originalPair
#print axioms originalTail
#print axioms residualInverse
end CM19
