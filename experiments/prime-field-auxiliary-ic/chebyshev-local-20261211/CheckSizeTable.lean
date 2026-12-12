import SizeProjections

open ChebyshevLocal

-- Expand each grouped row back to its weights for the independent comparison.
def checkSizes (Q order : ℕ) (name : String) (rows : List OrbitTriple) (count : ℕ) :
    IO Unit := do
  let table := sizeTable rows
  if table.length != count then throw (IO.userError "wrong size count")
  let mut fixes := []
  for (s,ws) in table do
    if ws.isEmpty || ws.eraseDups != ws then throw (IO.userError "invalid weights")
    let f := order*(Q-1)^5/s
    if fixes.contains f then throw (IO.userError "repeated fixing count")
    fixes := f :: fixes
    for n in ws do
      IO.println s!"bin {Q} {name} {n} {s} {f}"
  IO.eprintln s!"{Q} {name} {table.length} {fixes.length}"

def main : IO Unit := do
  for Q in [2,3,4,5,7,9] do
    let t := Q-1
    checkSizes Q 4 "klein" (kleinSpectrum t) (kleinSizeCount t)
    checkSizes Q 8 "matching" (matchingSpectrum t) (matchingSizeCount t)
