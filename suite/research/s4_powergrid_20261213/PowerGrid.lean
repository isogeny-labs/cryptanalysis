namespace PowerGrid

variable {A : Type}

def orbit (add : A → A → A) (z x : A) : List (A → A) → A
  | [] => z
  | g :: gs => add (g x) (orbit add z x gs)

theorem invariantProduct (add mul : A → A → A) (z q x : A) (scale : A → A)
    (distrib : ∀ a b, mul q (add a b) = add (mul q a) (mul q b))
    (zero : mul q z = z)
    (linear : ∀ a, scale (mul q a) = mul q (scale a))
    (gs : List (A → A)) (hom : ∀ g ∈ gs, ∀ a b, g (mul a b) = mul (g a) (g b))
    (fixed : ∀ g ∈ gs, g q = q) :
    scale (orbit add z (mul q x) gs) = mul q (scale (orbit add z x gs)) := by
  have h : orbit add z (mul q x) gs = mul q (orbit add z x gs) := by
    induction gs with
    | nil => exact zero.symm
    | cons g gs ih =>
      have hh := ih (fun f hf => hom f (List.mem_cons_of_mem g hf))
                    (fun f hf => fixed f (List.mem_cons_of_mem g hf))
      rw [orbit, orbit, hh, distrib, hom g (by simp), fixed g (by simp)]
  rw [h, linear]

theorem normalStep {B : Type} (project : A → B) (mul : A → A → A)
    (act : B → B) (x : A) (step : ∀ v, project (mul x v) = act (project v))
    (v : A) (b : B) (previous : project v = b) : project (mul x v) = act b := by
  rw [step, previous]

theorem sameNormal {B C : Type} (project : A → B) (repr : B → C)
    (decode : C → B) (injective : ∀ u v, decode u = decode v → u = v)
    (right : ∀ b, decode (repr b) = b)
    (x : A) (old : C) (correct : decode old = project x) : repr (project x) = old :=
  injective _ _ ((right _).trans correct.symm)

end PowerGrid
#print axioms PowerGrid.invariantProduct
#print axioms PowerGrid.normalStep
#print axioms PowerGrid.sameNormal
