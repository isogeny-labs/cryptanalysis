"""Streaming, sharded generation: distributions on the fly, a bounded key sample, resumable shards.

At 10^5-10^6 keys per source the keys themselves are the problem (about 1.5 KB each with three
signatures), not the arithmetic. `run_source` splits the count into shards of `shard_size` keys,
runs them in `jobs` worker processes, and each worker tallies the feature vectors of every
transformation as it goes, keeps every `sample_every`-th key (up to `sample` of them), and verifies
every `verify_every`-th key against its public part. A finished shard is written atomically as
`shards/<index>.json`; a rerun skips finished shards, so an interrupted job resumes at shard
granularity and a preempted Spot worker loses at most one shard. Synthetic generators get a distinct
seed per shard (base seed, shard index), so the whole run is reproducible; library generators draw
fresh keys, and their provenance (version, host, time, shard counts) is recorded in `provenance.json`.

The merged output is a normal eccbias dataset directory: `meta.json` (records = all keys tallied,
files = the sample), `sample.jsonl.gz`, `dist.<transformation>.json` for each transformation, so
`eccbias group/compare/build/report` read it unchanged.
"""

import gzip
import hashlib
import json
import re
import os
import platform
import socket
import subprocess
import sys
import time
from concurrent.futures import ProcessPoolExecutor, as_completed

from eccbias import __version__
from eccbias.core import dataset, features
from eccbias.core.key import ECKey


def _model_trans(name):
    here = os.path.join(os.path.dirname(__file__), 'model', 'transformations', name + '.json')
    return features.Transformation.load(here if os.path.exists(here) else name)


def _git_commit():
    try:
        return subprocess.run(['git', '-C', os.path.dirname(__file__), 'rev-parse', 'HEAD'],
                              capture_output=True, text=True, check=True).stdout.strip()
    except Exception:
        return None


# generators that draw from a seeded PRNG and get a distinct seed per shard (recorded in provenance)
SEEDED_GENERATORS = ('synthetic', 'putty')


def tag_seed(tag):
    """Base seed for a seeded generator run under `tag` when no seed option is given: the tag's trailing
    digits ('run2' -> 2), else a stable hash of the tag. Without this, two replicate tags of a seeded
    generator would draw identical shards (seed 1 both), and the A/A pair would be a duplicate."""
    m = re.search(r'(\d+)$', tag)
    if m:
        return int(m.group(1))
    return int(hashlib.sha256(tag.encode()).hexdigest()[:8], 16) % 1000000 + 1

def run_shard(spec):
    """Worker: generate one shard and write shards/<index>.json. Returns the shard summary."""
    from eccbias import harness
    index = spec['index']
    out_path = os.path.join(spec['shard_dir'], '{:05d}.json'.format(index))
    if os.path.exists(out_path):
        with open(out_path) as f:
            return json.load(f)
    options = dict(spec['options'])
    if spec['generator'] in SEEDED_GENERATORS:
        base = int(options.get('seed', 1))
        options['seed'] = base * 100000 + index
    gen = harness.get_generator(spec['generator'], **options)
    trans = [_model_trans(t) for t in spec['trans']]
    counts = {t.name: {} for t in trans}
    sample = []
    verified = failed = 0
    n = 0
    t0 = time.time()
    for key in gen.generate(spec['curve'], spec['count'], sign=spec['sign']):
        n += 1
        if spec['verify_every'] and n % spec['verify_every'] == 1 % spec['verify_every']:
            ok = harness.verify_key(key)
            if ok is False:
                failed += 1
                raise RuntimeError('{} shard {}: key {} does not match its public part (d*G != Q)'.format(
                    spec['generator'], index, n))
            verified += 1 if ok else 0
        for t in trans:
            c = counts[t.name]
            for vec in t.vectors(key):
                k = features._key_to_str(vec)
                c[k] = c.get(k, 0) + 1
        if spec['sample_every'] and n % spec['sample_every'] == 0 and len(sample) < spec['sample_max']:
            key['id'] = index * spec['count'] + n - 1
            sample.append(key.export_dict())
    summary = {'index': index, 'records': n, 'verified': verified, 'failed': failed,
               'seconds': round(time.time() - t0, 3), 'seed': options.get('seed'),
               'counts': counts, 'sample': sample}
    tmp = out_path + '.tmp'
    with open(tmp, 'w') as f:
        json.dump(summary, f, separators=(',', ':'))
    os.replace(tmp, out_path)
    summary['sample'] = sample  # keep in memory for the merge
    return summary


def run_source(generator, curve, count, out_root, options=None, trans=('scalar_v1', 'nonce_v1', 'encoding_v1',
                                                                        'control_mod3', 'weight_v1'),
               sign=True, shard_size=5000, jobs=None, sample=5000, verify_every=20, tag=None, log=print):
    """Generate `count` keys of one source in shards and write the merged dataset directory."""
    from eccbias import harness
    options = dict(options or {})
    if generator in SEEDED_GENERATORS and tag and 'seed' not in options:
        options['seed'] = tag_seed(tag)
    gen = harness.get_generator(generator, **options)
    if not gen.available():
        raise SystemExit('Generator {} is not available here'.format(generator))
    if curve not in gen.curves() and not curve.startswith('toy'):
        raise SystemExit('{} does not generate {}'.format(generator, curve))
    src = gen.source(curve)
    if tag:
        src.version = '{} {}'.format(src.version, tag)
    out_dir = os.path.join(out_root, src.path())
    shard_dir = os.path.join(out_dir, 'shards')
    os.makedirs(shard_dir, exist_ok=True)
    jobs = jobs or max(1, (os.cpu_count() or 2) - 1)
    n_shards = (count + shard_size - 1) // shard_size
    sample_every = max(1, count // sample) if sample else 0
    sample_max_per_shard = max(1, (sample + n_shards - 1) // n_shards) if sample else 0
    specs = []
    for i in range(n_shards):
        n = min(shard_size, count - i * shard_size)
        specs.append({'index': i, 'count': n, 'generator': generator, 'options': options, 'curve': curve,
                      'sign': sign, 'trans': list(trans), 'shard_dir': shard_dir, 'verify_every': verify_every,
                      'sample_every': sample_every, 'sample_max': sample_max_per_shard})
    started = time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())
    t0 = time.time()
    results = []
    done = 0
    with ProcessPoolExecutor(max_workers=jobs) as pool:
        futures = [pool.submit(run_shard, s) for s in specs]
        for fut in as_completed(futures):
            r = fut.result()
            results.append(r)
            done += 1
            if done % max(1, n_shards // 10) == 0 or done == n_shards:
                log('{}: {}/{} shards, {} keys, {:.0f} s'.format(src.full_name(), done, n_shards,
                                                                 sum(x['records'] for x in results), time.time() - t0))
    results.sort(key=lambda r: r['index'])
    # merge
    trans_objs = [_model_trans(t) for t in trans]
    for t in trans_objs:
        total = {}
        for r in results:
            for k, v in r['counts'][t.name].items():
                total[k] = total.get(k, 0) + v
        d = features.Distribution(t.name, t.feature_names, {features._str_to_key(k): v for k, v in total.items()},
                                  t.level)
        with open(os.path.join(out_dir, 'dist.{}.json'.format(t.name)), 'w') as f:
            json.dump(d.to_dict(), f, separators=(',', ':'))
    records = sum(r['records'] for r in results)
    sample_path = os.path.join(out_dir, 'sample.jsonl.gz')
    h = hashlib.sha256()
    n_sample = 0
    with gzip.open(sample_path, 'wb') as f:
        for r in results:
            for k in r.get('sample', []):
                line = (json.dumps(k, sort_keys=True) + '\n').encode()
                h.update(line)
                f.write(line)
                n_sample += 1
    meta = {'source': src.to_dict(), 'format': 'jsonl', 'compressed': True,
            'files': [{'name': 'sample.jsonl.gz', 'records': n_sample, 'sha256': h.hexdigest()}],
            'records_total': records, 'sampled': True}
    with open(os.path.join(out_dir, 'meta.json'), 'w') as f:
        json.dump(meta, f, indent=2, sort_keys=True)
    prov = {'eccbias': __version__, 'eccbias_commit': _git_commit(), 'generator': generator, 'options': options,
            'library_version': str(gen.version()), 'curve': curve, 'count': records, 'shards': n_shards,
            'shard_size': shard_size, 'jobs': jobs, 'sign': sign, 'verify_every': verify_every,
            'verified': sum(r['verified'] for r in results), 'sample_every': sample_every, 'sample_records': n_sample,
            'transformations': list(trans), 'host': socket.gethostname(), 'platform': platform.platform(),
            'python': sys.version.split()[0], 'started': started,
            'finished': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime()), 'seconds': round(time.time() - t0, 1),
            'shard_seconds': [r['seconds'] for r in results], 'shard_seeds': [r.get('seed') for r in results]}
    with open(os.path.join(out_dir, 'provenance.json'), 'w') as f:
        json.dump(prov, f, indent=2, sort_keys=True)
    log('{}: {} keys in {} shards, {} verified, {} sampled, {:.0f} s -> {}'.format(
        src.full_name(), records, n_shards, prov['verified'], n_sample, prov['seconds'], out_dir))
    return out_dir, prov


def merge_sources(out_dir, source_dirs):
    """Sum the distributions of the same source measured in several places (hosts, runs) into out_dir."""
    metas = [dataset.DataSet.load(d) for d in source_dirs]
    names = {m.source.full_name() for m in metas}
    if len(names) != 1:
        raise SystemExit('Cannot merge different sources: {}'.format(sorted(names)))
    os.makedirs(out_dir, exist_ok=True)
    trans_names = set()
    for d in source_dirs:
        trans_names.update(f[5:-5] for f in os.listdir(d) if f.startswith('dist.') and f.endswith('.json'))
    records = 0
    for t in sorted(trans_names):
        total = None
        for d in source_dirs:
            p = os.path.join(d, 'dist.{}.json'.format(t))
            if os.path.exists(p):
                dist = features.Distribution.load(p)
                total = dist if total is None else total.add(dist)
        if total is not None:
            with open(os.path.join(out_dir, 'dist.{}.json'.format(t)), 'w') as f:
                json.dump(total.to_dict(), f, separators=(',', ':'))
            if t == 'scalar_v1':
                records = total.total
    meta = dict(metas[0].meta)
    meta['files'] = []
    meta['records_total'] = records
    meta['merged_from'] = [os.path.abspath(d) for d in source_dirs]
    with open(os.path.join(out_dir, 'meta.json'), 'w') as f:
        json.dump(meta, f, indent=2, sort_keys=True)
    return out_dir
