"""Render the paired finite counts from results.csv. Run from this folder."""
import csv
import html
from pathlib import Path

with open("results.csv", encoding="utf8") as f:
    data = [{k: int(v) for k, v in row.items()} for row in csv.DictReader(f)]
assert len(data) == 12
svg = ['<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="690" viewBox="0 0 1000 690">',
       '<rect width="100%" height="100%" fill="#f7f8f4"/>']
ink, green, red = "#142e3d", "#006965", "#ad411d"

def label(x, y, text, size=16, color=ink, weight=400, anchor="start"):
    svg.append(f'<text x="{x}" y="{y}" fill="{color}" font-family="DejaVu Sans" '
               f'font-size="{size}" font-weight="{weight}" text-anchor="{anchor}">'
               f'{html.escape(str(text))}</text>')

label(40, 42, "S₄  /  EXACT FINITE GRID CHECKS     •     FIELD OF 13 ELEMENTS", 14, green, 700)
label(40, 89, "Degree of regularity and input size", 33, ink, 700)
label(40, 124, "Three coefficients", 17, green, 700)
label(250, 124, "Four variables with bucket label", 17, red, 700)
label(40, 165, "Width", 14, ink, 700)
label(110, 165, "t", 14, ink, 700)
label(150, 165, "Dim.", 14, ink, 700)
label(240, 165, "Regularity", 14, ink, 700)
label(580, 165, "Rows", 14, ink, 700, "end")
label(742, 165, "Nonzero terms", 14, ink, 700, "end")
label(954, 165, "Dense slots", 14, ink, 700, "end")
for i in range(6):
    a,b = data[2*i:2*i+2]
    assert (a["variables"],b["variables"]) == (3,4)
    assert all(a[k]==b[k] for k in ["width","t","dimension"])
    y=177+62*i
    svg.append(f'<path d="M40 {y}H954" stroke="#ccd5d3"/>')
    for x,k in [(40,"width"),(110,"t"),(150,"dimension")]:
        label(x,y+36,a[k],17)
    for r,dy,color in [(a,23,green),(b,47,red)]:
        width=11*r["dreg"]
        svg.append(f'<rect x="240" y="{y+dy-12}" width="{width}" height="11" fill="{color}"/>')
        label(250+width,y+dy,r["dreg"],15,color,700)
        for x,k in [(580,"rows"),(742,"terms"),(954,"dense_slots")]:
            label(x,y+dy,format(r[k],","),16,color,400,"end")
label(40,585,"Dim. is the common quotient dimension. Each pair uses the same grid and fourth coordinate.",15)
label(40,612,"Dense slots count rows × all monomials through the maximum input degree. No runtime was measured.",15)
label(40,653,"Source   suite/research/s4_bucket_check_20261213/results.csv    •    PR #2772    •    [pcc:unverified]",14,green)
Path("report.svg").write_text("\n".join(svg+["</svg>"])+"\n",encoding="utf8")
