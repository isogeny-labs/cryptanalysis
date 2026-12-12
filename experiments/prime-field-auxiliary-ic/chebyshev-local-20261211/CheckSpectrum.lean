import SpectrumCounts

open ChebyshevLocal

-- Evaluate the short table before looking up multiplicities in the support sums.
def printSpectrum (Q : ℕ) (name : String) (rows : List (ℕ × ℕ × ℕ))
    (vectors classes : ℕ → ℕ → ℕ → ℕ → ℕ) : IO Unit := do
  if rows.eraseDups.length != rows.length then throw (IO.userError "duplicate triple")
  let mut total := 0
  let mut orbits := 0
  for (n,s,f) in rows do
    let v := vectors Q n s f
    let c := classes Q n s f
    if c == 0 || v == 0 || v != c*s then throw (IO.userError "invalid row")
    IO.println s!"bin {Q} {name} {n} {s} {f} {v} {c}"
    total := total + v
    orbits := orbits + c
  if total != Q^6 then throw (IO.userError "missing mass")
  IO.println s!"total {Q} {name} {rows.length} {total} {orbits}"

def main : IO Unit := do
  for Q in [2,3,4,5,7,9] do
    printSpectrum Q "klein" (kleinSpectrum (Q-1)) kleinVectorBin kleinClassBin
    printSpectrum Q "matching" (matchingSpectrum (Q-1)) matchingVectorBin matchingClassBin
