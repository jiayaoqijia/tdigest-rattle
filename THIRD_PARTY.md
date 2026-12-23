# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `tdigest`

The Rust crate `tdigest` 1.1.1 is by Paul Meng, under the [Apache License 2.0](licenses/tdigest/LICENSE). Its source
is in [MnO2/t-digest](https://github.com/MnO2/t-digest), and it follows Facebook's
[folly `TDigest`](https://github.com/facebook/folly/blob/main/folly/stats/TDigest.cpp). The files below are derived
from its `src/lib.rs`, and say so in their heading.

| Files | Follow |
|:--|:--|
| `tdigest/src/digest.rt` | The crate's `Centroid` and `TDigest`: `new_with_size`, `new`, the readers, `push`, `extend_values`, `flush`, `merge_sorted`, `merge_unsorted` and `merge_digests` |
| `tdigest/src/compress.rt` | The crate's compression: `Greedy`, `compress_sorted`, `compress_centroids`, `Lane`, `fold_values` and `split_point` |
| `tdigest/src/query.rt` | The crate's queries: `estimate_quantile`, `quantiles`, `estimate_rank` and `trimmed_mean`, with their knots, secants and boundaries |
| `tdigest/src/floats.rt` | The crate's float formulas: `interpolate`, `k_to_q`, the weight limits, the merge of two centroids and the steps of the queries |

The t-digest is by Ted Dunning and Otmar Ertl, "Computing Extremely Accurate Quantiles Using t-Digests" (2019).

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it.

## Rattle's standard library

The proofs cite lemmas of Rattle's standard library, of its logic of IEEE floats and of AnTT's library on numbers and
lists, under the Apache License 2.0. They copy no text from them.

## The random numbers of the tests and benchmarks

`tests/vector_test/src/cases.rs` and `bench/src/times.rs` have SplitMix64 by Guy Steele, Doug Lea and Christine Flood,
which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
