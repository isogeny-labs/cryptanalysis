"""Render the budget counts directly from the certificate table."""
import csv
import lzma
from collections import Counter

with lzma.open('budgets.csv.xz','rt') as stream:
    counts=Counter((int(r['budget']),r['category']) for r in csv.DictReader(stream))
with open('report.svg','w') as out:
    def draw(s):
        print(s,file=out)
    def label(x,y,value,size=15,bold=400,anchor='start'):
        draw(f'<text x="{x}" y="{y}" font-size="{size}" font-weight="{bold}" text-anchor="{anchor}">{value}</text>')
    draw('<svg xmlns="http://www.w3.org/2000/svg" width="780" height="512" viewBox="0 0 780 512"><rect width="780" height="512" fill="#fbfaf5"/><g font-family="DejaVu Sans, sans-serif" fill="#152e41">')
    label(25,39,'Best attainable regularity by auxiliary budget',25,700)
    label(25,70,'891 finite S₄ algebras over F₁₃  ·  quadratic equations  ·  0 to 9 added coordinates')
    keys=['2','3','neither']
    colors=['#df8532','#266e71','#d6dfe2']
    label(25,110,'Budget',14,600)
    for i,name in enumerate(['Two','Three','Neither']):
        x=530+i*80
        draw(f'<rect x="{x-13}" y="99" width="10" height="10" fill="{colors[i]}"/>')
        label(x,110,name,14,600)
    for k in range(10):
        x=98
        y=125+32*k
        label(53,y+17,k,16,600,'middle')
        for i,key in enumerate(keys):
            v=counts[k,key]
            w=v*395/891
            draw(f'<rect x="{x}" y="{y}" width="{w}" height="22" fill="{colors[i]}"/>')
            label(550+i*80,y+17,v,16,500,'middle')
            x+=w
    label(25,469,'At nine, all inputs reach regularity at most three and 50 reach two.',17,600)
    label(25,496,'#2821  ·  Neither means both bounds are impossible within budget.  [pcc:unverified]',13)
    draw('</g></svg>')
