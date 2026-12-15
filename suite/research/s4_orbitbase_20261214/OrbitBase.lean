namespace OrbitBase

-- An invariant vector has one coefficient per orbit. No additive or
-- multiplicative structure, hence no invertibility assumption, is needed.
variable {I J A : Type}

def invariant (label : I → J) (c : I → A) : Prop :=
  ∀ i j, label i = label j → c i = c j

theorem orbitCoordinates (label : I → J) (pick : J → I)
    (sectionLaw : ∀ j, label (pick j) = j) (c : I → A) :
    invariant label c ↔ ∃ v : J → A, (∀ i, c i = v (label i)) ∧
        (∀ w : J → A, (∀ i, c i = w (label i)) → w = v) := by
  constructor
  · intro hc
    refine ⟨fun j => c (pick j), fun i => hc i _ (sectionLaw _).symm, ?_⟩
    intro w hw
    funext j
    have h := hw (pick j)
    rw [sectionLaw] at h
    exact h.symm
  · rintro ⟨v,hv,_⟩ i j h
    rw [hv, hv j, h]

theorem operator (label : I → J) (pick : J → I)
    (sectionLaw : ∀ j, label (pick j) = j)
    (op : (I → A) → (I → A)) (stable : ∀ c, invariant label c → invariant label (op c))
    (v : J → A) (i : I) : op (v ∘ label) (pick (label i)) = op (v ∘ label) i :=
  stable _ (fun _ _ h => congrArg v h) _ _ (sectionLaw _)

-- A span containing one and closed under the three actions contains every word.
theorem saturated {X : Type} (W : X → Prop) (one : X) (step : Fin 3 → X → X)
    (base : W one) (closed : ∀ j x, W x → W (step j x)) (word : List (Fin 3)) :
    W (word.foldr step one) := by
  induction word with
  | nil => exact base
  | cons j js ih => exact closed j _ ih

theorem sharp (n k aux : Nat) (h : n ≤ k + aux) (hk : k ≤ n) (cap : k ≤ 4) :
    4 + n - k ≤ 4 + aux ∧
    (4 + n - k) * (4 + n - k - 1) / 2 ≤ (4 + aux) * (4 + aux - 1) / 2 ∧
    (4 + n - k = n ↔ k = 4) := by
  have b : 4 + n - k ≤ 4 + aux := by omega
  exact ⟨b, Nat.div_le_div_right (Nat.mul_le_mul b (Nat.sub_le_sub_right b 1)), by omega⟩

end OrbitBase
#print axioms OrbitBase.orbitCoordinates
#print axioms OrbitBase.operator
#print axioms OrbitBase.saturated
#print axioms OrbitBase.sharp
