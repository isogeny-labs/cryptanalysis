"""Search using only the coefficient quotient files of #2852."""
from collections import defaultdict, Counter
from copy import copy
import hashlib
from itertools import combinations_with_replacement as words
import json
from pathlib import Path
import sys

parent = Path(__file__).resolve().parent.parent/'multiset_actions_20261214'
sys.path.insert(0, str(parent))
from actions import Algebra, Span, unit


def capacity(q, h, L, a, e):
    """Capacity after projection past level s and one-factor substitutions."""
    def H(i):
        return 0 if i < 0 else h[min(i, len(h)-1)]
    c = [1]+[0]*L
    for _ in range(a):
        c = [sum(c[max(0, j-q+1):j+1]) for j in range(L+1)]
    bounds = []
    for s in range(L, max(L+1, len(h))):
        size = H(s)
        for j in range(1, L+1):
            cutoff = max(s-e*j, L-j+1-e)
            size += c[j]*max(0, H(L-j)-H(cutoff))
        bounds.append((size, s))
    return min(bounds)


def monomials(e):
    return [''.join(t) for j in range(2, e+1) for t in words('012', j)]


def proposals(e, a, tag):
    """Deterministic terms with nonzero coefficients. Normalize the first to 1."""
    pool = monomials(e)
    for size, count in [(1,8),(2,16),(3,16),(5,16),(9,16),(len(pool),24)]:
        if size > len(pool):
            continue
        for seed in range(count):
            formula = []
            for j in range(a):
                key = f'{tag}/{e}/{size}/{seed}/{j}'.encode()
                stream = hashlib.shake_256(key).digest(3*len(pool))
                order = sorted(range(len(pool)), key=lambda i: stream[3*i:3*i+2])
                # Include at least one term in the requested top layer.
                top = next(i for i in order if len(pool[i]) == e)
                order.remove(top)
                indices = [top]+order[:size-1]
                formula.append({pool[i]: (1 if u == 0 else 1+stream[3*i+2] % 12)
                                for u, i in enumerate(indices)})
            yield formula


class Case:
    def __init__(self, t, data):
        assert data['p'] == 13
        self.t = t
        self.alg = Algebra(data)
        self.n = n = self.alg.n
        self.h = [sum(len(w) <= j for w in self.alg.basis)
                  for j in range(1+len(self.alg.basis[-1]))]
        self.raw = copy(self.alg)
        # Pass complete polynomial vectors to attempt, including affine components.
        self.raw.k = 0
        self.cache = {'': unit(n, 0)}
        self.work = Counter()

    def vector(self, word):
        if word not in self.cache:
            v = [0]*self.n
            for c, row in zip(self.vector(word[:-1]), self.alg.actions[int(word[-1])]):
                self.alg.f.axpy(v, c, row)
            self.cache[word] = v
            self.work['raw_actions'] += 1
        return self.cache[word]

    def coeff(self, poly):
        out = [0]*self.n
        for term, c in poly.items():
            self.alg.f.axpy(out, c, self.vector(term))
            self.work['terms'] += 1
        return out

    def attempt(self, D, polynomials):
        stats = dict(build=0, products=0, probes=0)
        result = self.raw.attempt(D, [self.coeff(p) for p in polynomials], stats)
        self.work.update({k:stats[k] for k in ('build','products','probes')})
        self.work['attempts'] += 1
        return result


def common_linear(cases):
    # At D=2 the lifted columns themselves must span. Extend all active
    # quotient bases at once. Ignore a case once its required prefix ends.
    groups = []
    for case in cases:
        span = Span(case.alg.f, case.n)
        for i in range(case.alg.k):
            span.insert(i, unit(case.n, i))
        groups.append((case,span))
    out = []
    e = max(len(case.h)-1 for case in cases)
    pool = monomials(e)
    while groups:
        def candidates():
            yield from ({w:1} for w in pool)
            for p in proposals(e, 1, f'linear/{len(out)}'):
                yield p[0]
        for p in candidates():
            vals = []
            for case, span in groups:
                v = case.coeff(p)
                case.work['prefix_tests'] += 1
                if span.insert(None, v, probe=True) is not None:
                    break
                vals.append(v)
            else:
                for (case, span), v in zip(groups, vals):
                    if span.insert(len(span.keys), v) is not None:
                        raise ArithmeticError('prefix dependence')
                out.append(p)
                groups = [(c, s) for c, s in groups if len(s.keys) < c.n]
                break
        else:
            return None
    return out


def search(inputs):
    cases = [Case(i, data) for i, data in enumerate(inputs)]
    banks, results, trials = {}, {}, []
    def save(key, polys, jobs):
        banks[key] = polys
        for (case,D,a,lb), table in jobs:
            assert table is not None
            results[case.t,D] = dict(t=case.t,D=D,a=a,lower=lb,bank=key,**table)

    prefix = common_linear(cases)
    buckets = defaultdict(list)
    for c in cases:
        for D in range(2,8):
            a = c.alg.certificate(D, None)['lower']
            lb = 0 if not a else next(e for e in range(1,len(c.h))
                                      if capacity(13,c.h,D-1,a,e)[0] >= c.n)
            job = (c,D,a,lb)
            if not a:
                save('empty', [], [(job,c.attempt(D, []))])
            elif D == 2:
                if prefix:
                    save('linear', prefix, [(job,c.attempt(D,prefix[:a]))])
                else:
                    p = [{''.join(map(str,t)):1} for t in c.alg.basis[c.alg.k:]]
                    save(f'linear-{c.t}', p, [(job,c.attempt(D,p))])
            else:
                buckets[lb].append(job)

    def seek(key, e, jobs):
        order = list(jobs)
        for attempt, polys in enumerate(proposals(e,max(j[2] for j in jobs),key),1):
            success = []
            for i, job in enumerate(order):
                c,D,a,_ = job
                table = c.attempt(D,polys[:a])
                if table is None:
                    order.insert(0, order.pop(i))
                    break
                success.append((job,table))
            else:
                save(key, polys, success)
                trials.append([key,attempt,True])
                return True
        trials.append([key,attempt,False])
        return False

    for e, jobs in sorted(buckets.items()):
        if seek(f'deg{e}',e,jobs):
            continue
        # Retain every case that works individually at this degree and
        # retry sharing a common list for that subset.
        keep = []
        for job in jobs:
            c,D,a,lb = job
            for deg in range(e,len(c.h)):
                if seek(f't{c.t}D{D}e{deg}',deg,[job]):
                    if deg == e:
                        keep.append(job)
                    break
            else:
                r = c.alg.search(D)
                assert r['a'] == a
                polys = [{''.join(map(str,w)):x for w,x in zip(c.alg.basis[c.alg.k:], row)
                          if x} for row in r['definitions']]
                save(f'fallback{c.t}-{D}',polys,[(job,c.attempt(D,polys))])
        if keep and len(keep)<len(jobs):
            seek(f'partial{e}',e,keep)
    used = sorted({v['bank'] for v in results.values()})
    return ({k:banks[k] for k in used}, [results[k] for k in sorted(results)],
            dict(trials=trials,work=[dict(c.work) for c in cases]))


if __name__ == '__main__':
    source, dest = map(Path, sys.argv[1:])
    with source.open() as stream:
        inputs = [json.loads(next(stream)) for _ in range(13)]
    banks, results, work = search(inputs)
    for name, data in [('formulas',banks),('tables',results),('work',work)]:
        (dest/(name+'.json')).write_text(json.dumps(data,separators=(',',':'))+'\n')
    print('trials',work['trials'])
    for key, polys in banks.items():
        print('formula',key,len(polys),sum(map(len,polys)))
    for r in results:
        print('case',r['t'],r['D'],r['a'],r['lower'],r['bank'],r['regularity'])
