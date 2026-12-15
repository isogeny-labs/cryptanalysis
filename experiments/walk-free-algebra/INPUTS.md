# Frozen input manifest

- Study ID `walk-free-algebra-20261212`. Schema `walk-free-fixtures/v1`.
- Python reference distribution CPython 3.12.14, `random.Random` MT19937, initialized with the original integer seeds in each source file. Replicate master seeds are `0x000000000000608f` (24719) and `0x0000000000017323` (95011). Signed-shell stream seeds are the masters. Polynomial stream seeds are `0x0000000000006090` and `0x0000000000017324`. These offsets preserve the previous study. The native replay introduces no randomness.
- Exporter `python/export_fixtures.py`. The ordered ASCII TSV uses LF endings and contains 4,167 records. SHA-256 is `727e3f1be5cb363d4014fa1accefd332563ae0a256a3ea51531937adc8c435d6`.
- Native extensions use deterministic formulas from the protocol. Both evaluation arms consume the same ordered grid or stream. Six timing samples per arm are interleaved AB, BA, AB, BA, AB, BA. The rerun includes A/A controls for each timed case.
- The Taylor implementation shares powers of each modular increment across the retained derivative orders within a query. Model bytes refer to fixed-width persistent representation fields, with centers and these derived scratch lengths implicit. The batch memory metric is the capacity of the materialized output vector times the width of one value. Time measurements include evaluation and reduction.
