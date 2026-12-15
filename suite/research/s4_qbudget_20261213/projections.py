import sys,csv
with open(sys.argv[1]) as stream:
    for r in csv.DictReader(stream):
        if r['missing']==r['excess']=='0':
            print(r['mask'],r['t'],r['code'],sep=',')
