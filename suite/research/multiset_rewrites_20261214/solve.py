"""Compute two exact optima by increasing edge cost on affine coordinates."""
from collections import defaultdict, deque
import csv
import json
from pathlib import Path
import sys

parent = Path(__file__).resolve().parent.parent/'multiset_relations_20261214'
sys.path.insert(0,str(parent))
import basis

INV = [0]+[pow(a,-1,13) for a in range(1,13)]
SCALE = [bytes((i*a)%13 for i in range(256)) for a in range(13)]


class Links:
    """root i, scale x mean the unknown at the vertex equals x times root i."""
    def __init__(self):
        self.next = {}
        self.cycles = 0

    def find(self,i):
        u,a = i,1
        while u in self.next:
            u,b = self.next[u]
            a = a*b%13
        if i!=u:
            self.next[i] = u,a
        return u,a

    def add(self,i,j,c):
        u,a = self.find(i)
        v,b = self.find(j)
        if u==v:
            if u==-1 or a==c*b%13:
                return False
            self.next[u] = -1,0
            self.cycles += 1
        elif u==-1:
            self.next[v] = -1,0
        else:
            self.next[u] = v,INV[a]*c*b%13
        return True


def candidates(cols):
    n = len(cols[0])
    buckets = defaultdict(list)
    reps = {}
    # All columns here are nonzero. Contract cost-two proportional edges.
    for i,v in enumerate(cols):
        lead = next(x for x in v if x)
        key = v.translate(SCALE[INV[lead]])
        if key in reps:
            j,a = reps[key]
            buckets[2].append((i,j,lead*INV[a]%13))
        else:
            reps[key] = i,lead
    scaled = {}
    for i,_ in reps.values():
        v = cols[i]
        buckets[1+n-v.count(0)].append((i,-1,0))
        x = int.from_bytes(v,'little')
        for j,vals in scaled.items():
            # Only the two cheapest distinct gains are needed per pair.
            weights = [(2+n-(x^y).to_bytes(n,'little').count(0),a)
                       for a,y in enumerate(vals,1)]
            for w,a in sorted(weights)[:2]:
                buckets[w].append((i,j,a))
        scaled[i] = [int.from_bytes(v.translate(SCALE[a]),'little') for a in range(1,13)]
    return buckets,len(reps)


def orient(edges):
    adj = defaultdict(list)
    for i,j,c in edges:
        adj[j].append((i,c))
        if j!=-1:
            adj[i].append((j,INV[c]))
    queue = deque([-1])
    depth = {-1:0}
    out = []
    while queue:
        j = queue.popleft()
        for i,c in adj[j]:
            if i not in depth:
                queue.append(i)
                depth[i] = depth[j]+1
                out.append((i,j,c))
    assert len(out)==len(edges)
    return out,max(depth.values())


def expand(cols,edges):
    rules = []
    for i,j,c in edges:
        rhs = cols[i] if j==-1 else [(x-c*y)%13 for x,y in zip(cols[i],cols[j])]
        rules.append((i,j,c,[(k,a) for k,a in enumerate(rhs) if a]))
    return rules


def solve(cols):
    buckets,s = candidates(cols)
    tree,free = Links(),Links()
    top,linear = [],[]
    tc = lc = 0
    for w in sorted(buckets):
        for i,j,c in buckets[w]:
            if tree.add(i,j,int(j!=-1)):
                top.append((i,j,c))
                tc += w
            if free.add(i,j,c):
                linear.append((i,j,c))
                lc += w
        if len(top)==len(linear)==len(cols):
            break
    assert len(top)==len(linear)==len(cols) and tc>=lc
    direct,depth = orient(top)
    return dict(tree=expand(cols,direct),two=expand(cols,linear)),[s,depth,free.cycles,tc,lc,tc-lc]


def run(dest):
    with (parent/'costs.csv').open() as stream:
        controls = list(csv.DictReader(stream))
    systems = []
    with (dest/'costs.csv').open('w') as out:
        w = csv.writer(out,lineterminator='\n')
        w.writerow('plan t n m original sparse classes depth cycles tree two gap'.split())
        for table,r in zip(basis.inputs(dest),controls,strict=True):
            assert (r['plan'],int(r['t']))==(table['index'],table['t'])
            rules,stats = solve([bytes(v) for _,v in table['rows']])
            systems.append(dict(plan=r['plan'],t=table['t'],**rules))
            w.writerow([r[k] for k in ('plan','t','n','m','old','new')]+stats)
    (dest/'rules.json').write_text(json.dumps(systems,separators=(',',':'))+'\n')


if __name__=='__main__':
    run(Path(sys.argv[1]))
