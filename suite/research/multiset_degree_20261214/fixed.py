"""Apply the four shared lists without a candidate search on the pinned panel."""
import json
from pathlib import Path
import sys

from search import Case, capacity


def apply(inputs, banks):
    tables, work = [], []
    for t, data in enumerate(inputs):
        c = Case(t, data)
        for D in range(2,8):
            a = c.alg.certificate(D, None)['lower']
            e = 0 if not a else next(i for i in range(1,len(c.h))
                                     if capacity(13,c.h,D-1,a,i)[0] >= c.n)
            name = 'empty' if not a else 'linear' if D == 2 else f'deg{e}'
            prefix = banks[name][:a]
            if len(prefix) != a:
                raise ValueError('published list too short')
            result = c.attempt(D, prefix)
            if result is None:
                raise ValueError('published list does not span')
            tables.append(dict(t=t,D=D,a=a,lower=e,bank=name,**result))
        work.append(dict(c.work))
    return tables,work


if __name__ == '__main__':
    source,dest = map(Path,sys.argv[1:])
    with source.open() as stream:
        inputs = [json.loads(next(stream)) for _ in range(13)]
    banks = json.loads(Path(__file__).with_name('formulas.json').read_text())
    tables, work = apply(inputs,banks)
    for key, data in [('fixed',tables),('fixed_work',work)]:
        (dest/(key+'.json')).write_text(json.dumps(data,separators=(',',':'))+'\n')
    print('fixed work', {k:sum(w[k] for w in work) for k in work[0]})
