"""Plot the final two homogeneous pieces. No external Python dependencies."""
import csv
from pathlib import Path

with open("results.csv", encoding="utf8") as f:
    rows = list(csv.DictReader(f))
assert len(rows) == 12
ink, old, new = "#172d44", "#af4820", "#076859"
out = ['<svg xmlns="http://www.w3.org/2000/svg" width="1030" height="660">',
       '<rect width="100%" height="100%" fill="#f8f8f4"/>']

def label(x, y, s, size=15, color=ink, weight=400):
    out.append(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{weight}" '
               f'font-family="DejaVu Sans" fill="{color}">{s}</text>')

label(42,43,"S₄  /  COEFFICIENT ROWS     •     FIELD OF 13 ELEMENTS",15,new,700)
label(42,93,"Elimination narrows the gap but leaves the cutoff unchanged",27,ink,700)
label(42,132,"Dimensions still missing one degree below regularity, for the four-variable input",18)
label(42,171,"Original",16,old,700)
label(151,171,"Filtered basis",16,new,700)
label(42,212,"Width    t     Degree",15,ink,700)
label(765,212,"Rows",15,ink,700)
label(893,212,"Cutoff",15,ink,700)
for i, row in enumerate(rows[1::2]):
    y = 240+51*i
    assert row["original"] == row["optimal"]
    for key, x in [("width",42),("t",116),("original",162)]:
        label(x,y+7,int(row[key])-(key=="original"))
    for key, dy, color in [("original_deficits",0,old),("optimal_deficits",19,new)]:
        v = list(map(int,row[key].split(":")))
        assert v[-1]==0 and v[-2]>0
        length = v[-2]*1.9
        out.append(f'<rect x="235" y="{y+dy-11}" width="{length}" height="12" fill="{color}"/>')
        label(243+length,y+dy,v[-2],14,color,700)
    label(765,y+7,row["rows"]+" → "+row["basis"])
    label(893,y+7,row["original"]+" → "+row["optimal"])
label(42,561,"The three-variable inputs retain the same dimensions in every degree through the cutoff.",16)
label(42,593,"A strict control drops from degree 4 to 2. Input order reversal reproduces all twelve profiles.",16)
label(42,633,"Source   suite/research/s4_row_span_20261213/results.csv    •    PR #2775    •    [pcc:unverified]",14,new)
Path("report.svg").write_text("\n".join(out+["</svg>"])+"\n",encoding="utf8")
