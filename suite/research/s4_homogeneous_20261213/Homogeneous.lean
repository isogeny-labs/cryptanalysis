namespace Homogeneous

-- A section supported in matching degrees acts independently on each layer.
theorem layer {I V W : Type} (encode : V → W)
    (project : I → W → W) (part : I → V → V)
    (locality : ∀ i v, project i (encode v) = encode (part i v))
    (decode : W → V) (inverse : ∀ v, decode (encode v) = v)
    (i : I) (v : V) :
    decode (project i (encode v)) = part i v := by
  rw [locality, inverse]

-- Equivalent ordinary rows, together with the whole graph kernel, suffice.
theorem quotient {V P : Type} [Add V] [Sub V] (proj : V → P)
    (rows : V → Prop) (plain : P → Prop)
    (sound : ∀ x, rows x → plain (proj x))
    (cover : ∀ p, plain p → ∃ x, rows x ∧ proj x = p)
    (kernel : ∀ x y, proj x = proj y → rows (x-y))
    (closed : ∀ x y, rows x → rows y → rows (x+y))
    (cancel : ∀ x y : V, x-y+y=x)
    (v : V) : rows v ↔ plain (proj v) := by
  refine ⟨sound v, ?_⟩
  intro h
  obtain ⟨x,hx,e⟩ := cover _ h
  have r := closed _ _ (kernel v x e.symm) hx
  rw [cancel] at r
  exact r

-- a,b,c,d count slots of degrees 8,7,6,5.
def feasible (a b c d : Nat) : Bool :=
  decide (153 ≤ a*(a+1)/2 ∧ 136 ≤ a*b ∧
          120 ≤ a*c + b*(b+1)/2 ∧ 105 ≤ a*d + b*c)

def good (a b c : Nat) : Bool :=
  let d := 34-a-b-c
  !feasible a b c d || decide (a = 17 ∧ b = 8 ∧ c = 5 ∧ d = 4)

set_option maxRecDepth 8192 in
set_option maxHeartbeats 4000000 in
theorem enumeration :
    ((List.range 35).all fun a =>
      (List.range (35-a)).all fun b =>
        (List.range (35-a-b)).all fun c => good a b c) = true := by
  decide +kernel

theorem profile (a b c d : Nat) (total : a+b+c+d = 34)
    (layers : feasible a b c d = true) :
    a = 17 ∧ b = 8 ∧ c = 5 ∧ d = 4 := by
  have ha := List.all_eq_true.mp enumeration a (List.mem_range.mpr (by omega))
  have hb := List.all_eq_true.mp ha b (List.mem_range.mpr (by omega))
  have hc := List.all_eq_true.mp hb c (List.mem_range.mpr (by omega))
  have hd : 34-a-b-c = d := by omega
  simpa [good,hd,layers] using hc

end Homogeneous
#print axioms Homogeneous.layer
#print axioms Homogeneous.quotient
#print axioms Homogeneous.enumeration
#print axioms Homogeneous.profile
