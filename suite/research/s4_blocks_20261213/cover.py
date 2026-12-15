"""Exact minimum subset of B whose translates of B cover degree <=10."""
import itertools

def minimum(b):
    index={x:i for i,x in enumerate(b)}
    needs=set()
    for x in itertools.product(range(11),repeat=3):
        if sum(x)<=10:
            opts=frozenset(i for i,y in enumerate(b)
                           if tuple(a-c for a,c in zip(x,y)) in index)
            assert opts
            needs.add(opts)
    needs=sorted((s for s in needs if not any(t<s for t in needs)),
                 key=lambda s:(len(s),sorted(s)))
    best=list(range(len(b)))
    visits=0
    def search(todo,path):
        nonlocal best,visits
        visits+=1
        if not todo:
            if len(path)<len(best):
                best=sorted(path)
            return
        # A disjoint family of requirements needs distinct shifts.
        used=set()
        bound=len(path)
        for row in todo:
            if used.isdisjoint(row):
                bound+=1
                if bound>=len(best):
                    return
                used.update(row)
        for i in sorted(todo[0],key=lambda i:(-sum(i in r for r in todo),i)):
            search([r for r in todo if i not in r],path+[i])
    search(needs,[])
    return best,visits

if __name__=='__main__':
    with open('block.txt') as f:
        b=[tuple(map(int,line.strip())) for line in f]
    print(minimum(b))
