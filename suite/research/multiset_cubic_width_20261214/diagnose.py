from construct import *

dest = Path(sys.argv[1])
pool = dict(zip(upto(3,9),map(packed,chunks(dest/'pool.bin')),strict=True))
with (dest/'quotients.bin').open('rb') as f:
    maps = [(f.read(1)[0],[packed(f.read(N)) for _ in range(N)]) for t in range(13)]
original, = [x['forms'] for x in json.loads(
    Path('../multiset_grid_degree_20261214/witnesses.json').read_text()) if x['width']==7]
for seed in range(775,780):
    g = draw(seed-772)
    new = [[next(g) for _ in range(16)] for _ in range(7)]
    for w in (6,7,8,9,10):
        for forms in ((original+new)[:w-3],new[:w-3]):
            cols = list(columns(forms,pool,2))
            print(seed,w,forms[0]==original[0],len(cols)-len(list(relations(cols))), [len(cols)-len(list(relations([combine(v,p)[:n] for v in cols]))) for n,p in maps])
