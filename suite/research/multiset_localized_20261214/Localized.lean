namespace Localized

-- Split output into omitted and retained coordinates.
variable {C F R : Type}
variable (pivot : C → F) (tail : C → R) (add sub : R → R → R)

def encode (x : C × R) : F × R :=
  (pivot x.1, add x.2 (tail x.1))

def decode (inv : F → C) (y : F × R) : C × R :=
  (inv y.1, sub y.2 (tail (inv y.1)))

theorem recover (inv : F → C) (left : ∀ c, inv (pivot c) = c)
    (cancel : ∀ r a, sub (add r a) a = r) (x : C × R) :
    decode tail sub inv (encode pivot tail add x) = x := by
  cases x
  simp [decode, encode, left, cancel]

theorem reconstruct (inv : F → C) (right : ∀ f, pivot (inv f) = f)
    (restore : ∀ r a, add (sub r a) a = r) (y : F × R) :
    encode pivot tail add (decode tail sub inv y) = y := by
  cases y
  simp [decode, encode, right, restore]

theorem necessary (zero : R) (restore : ∀ r a, add (sub r a) a = r)
    (inj : ∀ x y, encode pivot tail add x = encode pivot tail add y → x = y)
    (onto : ∀ y, ∃ x, encode pivot tail add x = y) :
    (∀ c d, pivot c = pivot d → c = d) ∧ (∀ f, ∃ c, pivot c = f) := by
  constructor
  · intro c d h
    have eq := inj (c, sub zero (tail c)) (d, sub zero (tail d)) (by
      simp [encode, restore, h])
    exact congrArg Prod.fst eq
  · intro f
    obtain ⟨x, hx⟩ := onto (f, zero)
    exact ⟨x.1, congrArg Prod.fst hx⟩

end Localized

#print axioms Localized.recover
#print axioms Localized.reconstruct
#print axioms Localized.necessary
