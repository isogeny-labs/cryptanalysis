"""Build the three selected sequences from multiplication actions alone."""
import json
from pathlib import Path
import sys

import build
import nested


def apply(source,dest):
    with source.open() as stream:
        cases = [nested.scan.search.Case(t,json.loads(next(stream))) for t in range(13)]
    plans = {
        'mono': [{'0001':1}, {'1111':1}, {'00':1}],
        'strict': [{'0000':1,'0001':2}, {'0002':1,'0111':1}, {'00':1,'01':1}],
        'compact': [{'0011':1}, {'0222':1}, {'11':1}],
    }
    nested.save(dest,'fixed.json',build.construct(cases,plans))


if __name__=='__main__':
    apply(*map(Path,sys.argv[1:]))
