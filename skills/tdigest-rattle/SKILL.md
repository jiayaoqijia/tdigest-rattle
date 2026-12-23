---
name: tdigest-rattle
description: "Use tdigest-rattle, the t-digest for Rattle. Use when Rattle code (.rt files) needs quantiles (p50, p99, p99.9), ranks or trimmed means of a stream of f64 in bounded memory, or a merge of such digests from several threads or machines; when porting Rust code that uses the `tdigest` crate; or when a proof has to say what a digest's count, sum, least and greatest value are, or when a query gives None. The accuracy of the estimates is not proved."
license: GPL-3.0-only
---

# tdigest-rattle

`TDigest` of the Rust crate `tdigest` 1.1.1: values are buffered, then compressed into at most about `max_size`
centroids, more of them at the tails, from which quantiles, ranks and trimmed means are interpolated. It is proved that
nothing panics, that the buffer stays bounded, what `push`, `extend_values`, `flush` and the merges do to the count, the
sum, the least and the greatest value, and exactly when each query gives `None`. The estimates are tested against the
crate bit for bit, not proved.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `tdigest-rattle`. If there is none, clone `https://github.com/jiayaoqijia/tdigest-rattle.git`
   beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "tdigest_rattle")
   local_path_override(module_name = "tdigest_rattle", path = "../tdigest-rattle")
   ```

3. Add `"@tdigest_rattle//tdigest"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use tdigest::TDigest;

let mut digest = TDigest::new_with_size(100);   // requires 0 < max_size, proved at each call
digest.push(latency);                           // or extend_values(&values), a slice
let p99 = digest.estimate_quantile(0.99);       // Option<f64>: None only when the digest is empty
let rank = digest.estimate_rank(250.0);         // Option<f64>, from 0 to 1
let mid = digest.trimmed_mean(0.1, 0.9);        // Option<f64>
let all = TDigest::merge_digests(vec_of_digests);
let more = digest.merge_unsorted(batch);        // a new digest; merge_sorted if the batch is sorted
```

- `max_size` must be proved positive at the call: the crate panics on 0, here it is a `requires`.
- `TDigest::new(centroids, sum, count, max, min, max_size)` requires that `min` and `max` are `None` exactly when there
  are no centroids, and that `count` is 0 for none and positive and finite otherwise.
- `centroids()` doesn't include the pending values. Call `flush` first.
- **Missing**: serde, `Default`, `Clone`, `Debug`, `PartialEq`, `Extend` and `FromIterator`. `extend_values` takes a
  slice. Don't write a stand-in that claims a proof.

## Prove with it

The definitions are in `Rattle.tdigest.specs`. "Empty" is `eqb (length d.centroids + length d.buffer) 0 ≡ true`.

| Function | Contract |
|:--|:--|
| every digest | `0 < max_size`; `length buffer < buffer_limit max_size` (5 · max_size, saturating, at least 1); `min` and `max` are `None` exactly when empty; `count` is ±0 when empty, else positive and finite |
| `new_with_size(m)` | No centroid or value, `max_size ≡ m`, count and sum +0, min and max `None` |
| `push(v)` | `canonicalize count ≡ sum count one`; if `count ≡ float n` and `n + 1 ≤ 2^53`, then `float (n + 1)`; `canonicalize sum ≡ sum sum v`; `min ≡ Some (least_with min v)`, `max` likewise; the buffer is `old ++ [v]` and the centroids unchanged unless it filled, and then the buffer is `[]` |
| `extend_values(xs)` | count, sum, min and max as `push` gives them, one value after the other (`counted`, `summed`, `least_of`, `greatest_of`) |
| `flush()` | Buffer `[]`; count, sum, min, max, max_size unchanged; nothing changes when the buffer was empty; no centroid exactly when it was empty |
| `merge_sorted(xs)`, `merge_unsorted(xs)` | Empty `xs`: count, min and max unchanged. Else `canonicalize count ≡ sum count (float (length xs))`; for `merge_sorted`, `min ≡ Some (least_with min xs[0])` and `max` with the last; for `merge_unsorted`, min and max are `Some`; `max_size` kept |
| `merge_digests(ds)` | `count ≡ merged_count positive_zero (map count ds)`, `min ≡ merged_least None (map min ds)`, `max ≡ merged_greatest None (map max ds)`; at most `max_size` centroids when `max_size < 2^53` |
| `estimate_quantile(q)` | `None` exactly when empty; `q ≤ 0` gives `min`; `q ≥ 1` gives `max`; `bounded`: with `buffer ≡ []`, `min ≡ Some lo`, `max ≡ Some hi` and `All centroids (λ c. Between lo hi c.mean)`, every answer is `Between lo hi` |
| `quantiles(qs)` | As many answers as `qs`; each is `None` exactly when empty; `bounded`: under the same hypotheses as `estimate_quantile`, `All result (Answered lo hi)` |
| `estimate_rank(v)` | `None` exactly when empty; an answer r has `IsRank r`: a NaN, or `Between +0 1 r` |
| `mean()` | `None` exactly when empty |
| `trimmed_mean(lo, hi)` | `None` when empty, `lo` or `hi` is a NaN, `hi ≤ lo`, or `clamp hi · count ≤ clamp lo · count` |
| readers | `sum`, `count`, `min`, `max`, `max_size`, `centroids` give the field; `is_empty` is `count == 0`, and true exactly when empty |

`sum` here is `add binary64`, rounded once, and `least`/`greatest` are `f64::min`/`f64::max`. Nothing says how close an
estimate is, that `flush` and the merges but `merge_digests` keep at most `max_size` centroids, or that the centroids
keep the weight and the mean: the tests check those. `TDigest::new` requires centroids that weigh more than +0.

The estimate's bound needs the means between the extrema: `new` proves that for at most `max_size` centroids that have
it (`ensures means`), but `push`, `flush` and the merges are not proved to keep it. Inside the library the proof reaches
the greedy step: `Centroid::merge` ensures `means` (a mean between the two merged, for finite means and a finite weight
merged in) and `Greedy::push` and `compress_centroids` ensure `means` for the centroids they make. To prove `All
centroids (λ c. Between lo hi c.mean)` and to use `Between`, cite `Rattle.tdigest.specs.Lemmas.Bounds`: `le-refl` (no
NaN is below itself), `le-trans`, `le-left`, `le-right`, `between-low`, `between-high` and `between-of-ends`.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Floats: the default tactic doesn't know them. `RattleIeee` and `RattleFloats` have the lemmas; this library's
  `Rattle.tdigest.specs.Lemmas.Bounds` has some on `<=`.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
