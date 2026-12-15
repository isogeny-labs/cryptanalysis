"""Apply the chosen projections to a symbolic stream. Never reads points."""
import csv
import sys

def parse(row):
    tag,*terms=row.split()
    assert tag=='R'
    return {key:int(x) for x,key in (t.split(',',1) for t in terms)}

def emit(row):
    print('R',*(f'{x},{key}' for key,x in sorted(row.items()) if x))

def compact(rows,m,z):
    ops=0
    for i,row in enumerate(rows[:m]):
        for j,extra in enumerate(rows[m:]):
            c=pow(1+512*z+16*i+j,-1,65537)%13
            if c:
                for key,x in extra.items():
                    row[key]=(row.get(key,0)+c*x)%13
                    ops+=1
    return rows[:m],ops

def main():
    with open('projection.csv') as f:
        selected={(a,b):int(z) for a,b,z in csv.reader(f)}
    with open(sys.argv[1]) as stream:
        print(next(stream).strip()+',projection,mix')
        for _ in range(891):
            f=next(stream).strip().split(',')
            rows=[parse(next(stream)) for _ in range(int(f[10]))]
            z=selected.pop(tuple(f[:2]),None)
            if z is not None:
                r=3+int(f[8])
                rows,ops=compact(rows,((r+1)*(r+2)+5)//6,z)
                f[10]=str(len(rows))
                for idx in (13,14):
                    f[idx]=str(int(f[idx])+ops)
            else:
                z,ops='-',0
            print(*f,z,ops,sep=',')
            for row in rows:
                emit(row)
        assert not selected and not stream.read()

if __name__=='__main__':
    main()
