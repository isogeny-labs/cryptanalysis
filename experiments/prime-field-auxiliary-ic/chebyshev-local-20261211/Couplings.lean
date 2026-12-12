import RankCounts
import Spectrum

noncomputable section
namespace ChebyshevLocal
open scoped Classical
open Finset
universe u
variable {K : Type u} [Field K]

open MvPolynomial
abbrev CoeffData (K : Type*) := Four K × Six K × Four K × K
abbrev Mask := Bool × Bool × Bool × Bool

def slot (v : CoeffData K) : Mask → K
  | (false,false,false,false) => 0
  | (true,false,false,false) => v.1 0
  | (false,true,false,false) => v.1 1
  | (false,false,true,false) => v.1 2
  | (false,false,false,true) => v.1 3
  | (true,true,false,false) => v.2.1 0
  | (true,false,true,false) => v.2.1 1
  | (true,false,false,true) => v.2.1 2
  | (false,true,true,false) => v.2.1 3
  | (false,true,false,true) => v.2.1 4
  | (false,false,true,true) => v.2.1 5
  | (false,true,true,true) => v.2.2.1 0
  | (true,false,true,true) => v.2.2.1 1
  | (true,true,false,true) => v.2.2.1 2
  | (true,true,true,false) => v.2.2.1 3
  | (true,true,true,true) => v.2.2.2

def exponentOf (b : Mask) := bits b.1 b.2.1 b.2.2.1 b.2.2.2

def coupling (v : CoeffData K) : Pol K :=
  ∑ b : Mask, monomial (exponentOf b) (slot v b)

theorem exponent_inj : Function.Injective exponentOf := by
  rintro ⟨a,b,c,d⟩ ⟨e,f,g,h⟩ he
  have hb (i j : Bool) : i.toNat = j.toNat ↔ i = j := by cases i <;> cases j <;> decide
  simpa [exponentOf, bits, hb] using he

theorem read_slot (v : CoeffData K) (a b c d : Bool) :
    (coupling v).coeff (bits a b c d) = slot v (a,b,c,d) := by
  unfold coupling
  rw [coeff_sum, sum_eq_single (a,b,c,d)]
  · simp [coeff_monomial,exponentOf]
  · intro m _ hm
    have hn : exponentOf m ≠ bits a b c d := exponent_inj.ne hm
    simp [coeff_monomial, hn]
  · simp

theorem coupling_zero (v : CoeffData K) : constantCoeff (coupling v) = 0 := by
  rw [constantCoeff_eq, ← (bits_zero false false false false).mpr (by simp), read_slot]
  rfl

theorem coupling_layers (v : CoeffData K) :
    (quadPart (coupling v), cubicPart (coupling v), quarticPart (coupling v)) = v.2 := by
  simp only [quadPart, cubicPart, quarticPart, read_slot]
  refine Prod.ext ?_ (Prod.ext ?_ rfl) <;> funext i <;> fin_cases i <;> rfl

theorem coupling_lin (v : CoeffData K) (i : Idx) : lin (coupling v) i = v.1 i := by
  simp [lin, constantCoeff_eq, coeff_pderiv]
  fin_cases i
  · erw [show Finsupp.single (0 : Idx) 1 = bits true false false false by
      simp [bits_ext], read_slot]
    rfl
  · erw [show Finsupp.single (1 : Idx) 1 = bits false true false false by
      simp [bits_ext], read_slot]
    rfl
  · erw [show Finsupp.single (2 : Idx) 1 = bits false false true false by
      simp [bits_ext], read_slot]
    rfl
  · erw [show Finsupp.single (3 : Idx) 1 = bits false false false true by
      simp [bits_ext], read_slot]
    rfl

theorem coupling_inj : Function.Injective (coupling (K := K)) := by
  intro v w h
  apply Prod.ext
  · funext i
    rw [← coupling_lin, h, coupling_lin]
  · rw [← coupling_layers, h, coupling_layers]

theorem mix_index (i j : Idx) (h : i ≠ j) :
    ∃ r : Fin 6, ∀ v : CoeffData K, mix (coupling v) i j = v.2.1 r := by
  have step (a b c d : Bool) (r : Fin 6)
      (he : Finsupp.single i 1 + Finsupp.single j 1 = bits a b c d)
      (hr : ∀ v : CoeffData K, slot v (a,b,c,d) = v.2.1 r) :
      ∀ v : CoeffData K, mix (coupling v) i j = v.2.1 r := by
    intro v
    simp [mix, constantCoeff_eq, coeff_pderiv, h, he, read_slot, hr]
  fin_cases i <;> fin_cases j <;> try exact (h rfl).elim
  · exact ⟨0, step true true false false 0 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨1, step true false true false 1 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨2, step true false false true 2 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨0, step true true false false 0 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨3, step false true true false 3 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨4, step false true false true 4 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨1, step true false true false 1 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨3, step false true true false 3 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨5, step false false true true 5 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨2, step true false false true 2 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨4, step false true false true 4 (by simp [bits_ext]) (fun _ => rfl)⟩
  · exact ⟨5, step false false true true 5 (by simp [bits_ext]) (fun _ => rfl)⟩

theorem square_free_iff (p : Pol K) :
    (∃ v, coupling v = p) ↔ constantCoeff p = 0 ∧
      ∀ m, (∀ b : Mask, exponentOf b ≠ m) → p.coeff m = 0 := by
  constructor
  · rintro ⟨v,rfl⟩
    refine ⟨coupling_zero v, fun m hm => ?_⟩
    rw [coupling, coeff_sum]
    exact sum_eq_zero fun b _ => by simp [coeff_monomial, hm b]
  · rintro ⟨h0,hp⟩
    let a : Four K := ![p.coeff (bits true false false false),p.coeff (bits false true false false),
      p.coeff (bits false false true false),p.coeff (bits false false false true)]
    let v : CoeffData K := (a,quadPart p,cubicPart p,quarticPart p)
    refine ⟨v,?_⟩
    ext m
    by_cases h : ∃ b, exponentOf b = m
    · obtain ⟨⟨i,j,k,l⟩,rfl⟩ := h
      change (coupling v).coeff (bits i j k l) = _
      rw [read_slot]
      cases i <;> cases j <;> cases k <;> cases l <;> try rfl
      change 0 = p.coeff (bits false false false false)
      rw [(bits_zero _ _ _ _).mpr (by simp)]
      exact h0.symm
    · push Not at h
      rw [hp _ h, coupling, coeff_sum]
      exact sum_eq_zero fun b _ => by simp [coeff_monomial, h b]

#print axioms exponent_inj
#print axioms read_slot
#print axioms coupling_zero
#print axioms coupling_layers
#print axioms coupling_lin
#print axioms coupling_inj
#print axioms mix_index
#print axioms square_free_iff

end ChebyshevLocal
