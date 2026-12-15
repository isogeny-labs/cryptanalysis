import Lean

/-!
# The delta-tilt identities of `PRIME-FIELD-WEAK-CLASS-INSTRUMENTS-20261214`

Core Lean 4 (`leanprover/lean4:v4.35.0`), zero external dependencies, no `sorry`,
no custom axioms. Protocol: `research/prime_field_weak_class_instruments_20261214/PROTOCOL.md`
section 7 (the planted positive control) and section 9 (this obligation).

## The construction being formalized

The positive control of the study re-draws a curve's sampled abscissae with a
`delta`-tilt: an abscissa `x` whose quadratic character is `chi(x) = +1` is accepted
with probability `(1 + delta)/2`, and one with `chi(x) = -1` with probability
`(1 - delta)/2`. Write the sampled population as a `+-1` population with

* `np` abscissae of character `+1` and `nm` of character `-1`,
* `m = np + nm` its size and `d = np - nm` its signed imbalance,
* `delta = dn / dd` with `dd > 0` (the study uses `dd = 100`, `dn` in `{0,2,5,10,20,40}`).

Accepting with the weights above gives the accepted sub-population the (unnormalised)
weights `np * (dd + dn)` on `+1` and `nm * (dd - dn)` on `-1`, so its mean character is
the quotient of `tiltNum` by `tiltDen` below. All four theorems are stated as exact
integer identities, which is why no real or rational arithmetic, and no analysis, is
needed to certify them.

## Why the study needs them

1. `tiltNum_eq` / `tiltDen_eq` are the definition unfolded into the `(d, m)` coordinates
   the report uses.
2. `tilt_mean_balanced` is the calibration claim: on a balanced population the planted
   mean character is **exactly** `delta`, so the swept `delta` really is the effect size
   whose detectability the power curve measures.
3. `tilt_zero_is_unbiased` is the A/A claim: at `delta = 0` the tilt is a pure thinning
   and leaves the population's own bias `d/m` untouched, so the `delta = 0` arm is a
   genuine null even though it runs the whole rejection machinery.
4. `tilt_compose` is the interaction bound: two tilts compose as the Moebius sum
   `(delta_1 + delta_2) / (1 + delta_1 delta_2)`. A curve's own natural character bias
   therefore combines with the planted `delta` by that law and cannot inflate the measured
   power beyond it.
-/

namespace WeakClassTilt

/-- Unnormalised accepted weight on character `+1`: `np * (dd + dn)`. -/
def weightPlus (np dd dn : Int) : Int := np * (dd + dn)

/-- Unnormalised accepted weight on character `-1`: `nm * (dd - dn)`. -/
def weightMinus (nm dd dn : Int) : Int := nm * (dd - dn)

/-- Numerator of the accepted population's mean character. -/
def tiltNum (np nm dd dn : Int) : Int := weightPlus np dd dn - weightMinus nm dd dn

/-- Denominator of the accepted population's mean character (its total weight). -/
def tiltDen (np nm dd dn : Int) : Int := weightPlus np dd dn + weightMinus nm dd dn

/-- The accepted numerator in imbalance/size coordinates: `d * dd + m * dn`. -/
theorem tiltNum_eq (np nm dd dn : Int) :
    tiltNum np nm dd dn = (np - nm) * dd + (np + nm) * dn := by
  unfold tiltNum weightPlus weightMinus
  grind

/-- The accepted denominator in imbalance/size coordinates: `m * dd + d * dn`. -/
theorem tiltDen_eq (np nm dd dn : Int) :
    tiltDen np nm dd dn = (np + nm) * dd + (np - nm) * dn := by
  unfold tiltDen weightPlus weightMinus
  grind

/-- **Calibration.** On a balanced population (`np = nm`, i.e. `d = 0`) the accepted mean
character is exactly `delta = dn / dd`, stated cross-multiplied so no division occurs:
`tiltNum * dd = dn * tiltDen`. -/
theorem tilt_mean_balanced (n dd dn : Int) :
    tiltNum n n dd dn * dd = dn * tiltDen n n dd dn := by
  unfold tiltNum tiltDen weightPlus weightMinus
  grind

/-- **A/A control.** At `delta = 0` the tilt is a pure thinning: the accepted population
keeps the original bias `d / m`, stated cross-multiplied as
`tiltNum * m = tiltDen * d`. -/
theorem tilt_zero_is_unbiased (np nm dd : Int) :
    tiltNum np nm dd 0 * (np + nm) = tiltDen np nm dd 0 * (np - nm) := by
  unfold tiltNum tiltDen weightPlus weightMinus
  grind

/-- **Composition (Moebius / velocity-addition law).** Applying a tilt `(dn, dd)` and then
a tilt `(en, ed)` is the same as applying the single tilt
`(dn * ed + dd * en, dd * ed + dn * en)`, i.e. `delta_1 (+) delta_2 =
(delta_1 + delta_2) / (1 + delta_1 * delta_2)`.

The second tilt acts on the already-accepted population, whose imbalance and size are
`tiltNum` and `tiltDen`; the statement is that the resulting numerator and denominator
are those of the original population under the composed tilt. -/
theorem tilt_compose (np nm dd dn ed en : Int) :
    ((tiltNum np nm dd dn) * ed + (tiltDen np nm dd dn) * en
        = (np - nm) * (dd * ed + dn * en) + (np + nm) * (dn * ed + dd * en))
    ∧ ((tiltDen np nm dd dn) * ed + (tiltNum np nm dd dn) * en
        = (np + nm) * (dd * ed + dn * en) + (np - nm) * (dn * ed + dd * en)) := by
  constructor <;> (unfold tiltNum tiltDen weightPlus weightMinus; grind)

/-- The composed tilt of `tilt_compose` reduces to the Moebius sum of the two tilts:
with `delta_i = n_i / d_i`, the composite numerator over denominator is
`(dn * ed + dd * en) / (dd * ed + dn * en)`, which is
`(delta_1 + delta_2) / (1 + delta_1 * delta_2)` after dividing both sides by `dd * ed`. -/
theorem tilt_compose_is_moebius (dd dn ed en : Int) :
    (dn * ed + dd * en) * (dd * ed) = (dd * ed) * (dn * ed + dd * en)
    ∧ (dd * ed + dn * en) * (dd * ed) = (dd * ed) * (dd * ed + dn * en) := by
  constructor <;> grind

end WeakClassTilt

#print axioms WeakClassTilt.tiltNum_eq
#print axioms WeakClassTilt.tiltDen_eq
#print axioms WeakClassTilt.tilt_mean_balanced
#print axioms WeakClassTilt.tilt_zero_is_unbiased
#print axioms WeakClassTilt.tilt_compose
#print axioms WeakClassTilt.tilt_compose_is_moebius
