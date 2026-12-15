"""Check the positive-hint fragment of LRAT, retaining all derived clauses."""
import sys

def verify(source, proof):
    clauses = {}
    with open(source) as f:
        tag,kind,n,m=f.readline().split()
        assert (tag,kind)==('p','cnf')
        for i,line in enumerate(f,1):
            terms=list(map(int,line.split()))
            assert terms.pop()==0 and all(0<abs(x)<=int(n) for x in terms)
            clauses[i]=terms
        assert len(clauses)==int(m)
    steps=0
    with open(proof) as f:
        for line in f:
            words=line.split()
            if words[1]=='d':
                continue
            idx,*data=map(int,words)
            assert idx not in clauses and data.pop()==0
            end=data.index(0)
            clause=data[:end]
            false=set(clause)
            assert all(0<abs(v)<=int(n) and -v not in false for v in clause)
            for hint in data[end+1:]:
                assert hint>0
                free=[v for v in clauses[hint] if v not in false]
                steps+=1
                if not free:
                    break
                assert len(free)==1 and -free[0] not in false
                false.add(-free[0])
            else:
                raise ValueError('missing contradiction')
            clauses[idx]=clause
            if not clause:
                print('Checked empty clause',idx,'with',steps,'propagation steps')
                return
    raise ValueError('no empty clause')

if __name__=='__main__':
    verify(*sys.argv[1:])
