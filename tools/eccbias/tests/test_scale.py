import json
import os

from eccbias import scale
from eccbias.core import dataset, features


def _dist(path, t='scalar_v1'):
    return features.Distribution.load(os.path.join(path, 'dist.{}.json'.format(t)))


def test_dist_only_matches_stored_keys_path(tmp_path):
    """Shard i of base seed s uses seed s*100000+i, so one shard equals a plain run with that seed."""
    from eccbias import harness
    out, prov = scale.run_source('synthetic', 'P-256', 300, str(tmp_path / 'scale'),
                                 options={'variant': 'uniform+k_uniform', 'seed': '7'}, shard_size=300, jobs=1,
                                 sample=50, verify_every=10, sign=True)
    assert prov['count'] == 300 and prov['shards'] == 1 and prov['verified'] == 30 and prov['sample_records'] == 50
    gen = harness.get_generator('synthetic', variant='uniform+k_uniform', seed=700000)
    t = scale._model_trans('scalar_v1')
    plain = features.Distribution.tally(t, [t.apply(k) for k in gen.generate('P-256', 300, sign=True)])
    assert _dist(out).counts == plain.counts
    # the merged directory is a readable dataset whose keys are the sample
    ds = dataset.DataSet.find(str(tmp_path / 'scale'))[0]
    assert ds.meta['records_total'] == 300 and ds.records() == 50
    assert len(list(ds.iterator(verify=True))) == 50


def test_shards_sum_and_resume(tmp_path):
    root = str(tmp_path / 'r')
    out, prov = scale.run_source('synthetic', 'P-256', 1000, root, options={'variant': 'topbit', 'seed': '3'},
                                 shard_size=250, jobs=2, sample=100, verify_every=0, sign=False)
    assert prov['shards'] == 4 and prov['verified'] == 0
    d1 = _dist(out)
    assert d1.total == 1000
    shard_total = 0
    for f in sorted(os.listdir(os.path.join(out, 'shards'))):
        with open(os.path.join(out, 'shards', f)) as fh:
            shard_total += json.load(fh)['records']
    assert shard_total == 1000
    # remove one shard: rerun regenerates only that one and the totals are unchanged
    os.remove(os.path.join(out, 'shards', '00002.json'))
    out2, prov2 = scale.run_source('synthetic', 'P-256', 1000, root, options={'variant': 'topbit', 'seed': '3'},
                                   shard_size=250, jobs=2, sample=100, verify_every=0, sign=False)
    assert out2 == out and _dist(out2).counts == d1.counts
    # every topbit scalar has deficit 0
    assert {k[1] for k in d1.counts} == {0}


def test_merge_sources(tmp_path):
    a, _ = scale.run_source('synthetic', 'P-256', 200, str(tmp_path / 'a'), options={'variant': 'uniform', 'seed': '1'},
                            shard_size=200, jobs=1, sample=10, verify_every=0, sign=False)
    b, _ = scale.run_source('synthetic', 'P-256', 200, str(tmp_path / 'b'), options={'variant': 'uniform', 'seed': '2'},
                            shard_size=200, jobs=1, sample=10, verify_every=0, sign=False)
    # the same source name is required: both have version 'uniform+k_uniform' and the same generator
    m = scale.merge_sources(str(tmp_path / 'm'), [a, b])
    assert _dist(m).total == 400
    assert _dist(m).counts == _dist(a).add(_dist(b)).counts


def test_tag_seed_distinguishes_replicates():
    """Seeded generators run under replicate tags draw different shards (regression: run1 == run2)."""
    assert scale.tag_seed('run1') == 1 and scale.tag_seed('run2') == 2
    assert scale.tag_seed('alpha') != scale.tag_seed('beta')


def test_tagged_seeded_runs_differ(tmp_path):
    root = str(tmp_path)
    a, pa = scale.run_source('synthetic', 'P-256', 200, root, options={'variant': 'uniform'}, shard_size=100, jobs=1,
                             sample=0, sign=False, tag='run1', log=lambda *a: None)
    b, pb = scale.run_source('synthetic', 'P-256', 200, root, options={'variant': 'uniform'}, shard_size=100, jobs=1,
                             sample=0, sign=False, tag='run2', log=lambda *a: None)
    assert pa['shard_seeds'] == [100000, 100001] and pb['shard_seeds'] == [200000, 200001]
    import json, os
    da = json.load(open(os.path.join(a, 'dist.scalar_v1.json')))['counts']
    db = json.load(open(os.path.join(b, 'dist.scalar_v1.json')))['counts']
    assert da != db
