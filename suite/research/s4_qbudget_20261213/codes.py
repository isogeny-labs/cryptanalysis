import csv
choices = {}
for file, offset in [('screen',1),('mixed',40),('squares',80),('early',110)]:
    with open(file+'.csv') as f:
        for mask,t,code,a,b in list(csv.reader(f))[1:]:
            if a==b=='0':
                assert (mask,t) not in choices
                choices[mask,t]=offset+int(code)
assert len(choices)==62
for (mask,t),code in sorted(choices.items()):
    print(mask,t,code,sep=',')
