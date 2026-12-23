# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

The contracts are in [`tdigest/src`](tdigest/src), and the definitions that they use in
[`tdigest/specs/Lib.antt`](tdigest/specs/Lib.antt). Floats are IEEE binary64, as Rattle's `RattleIeee` defines them:
`sum x y` is `add binary64 x y`, one rounded addition, and `least` and `greatest` are `f64::min` and `f64::max`. Where a
contract says `canonicalize`, it sets aside the bits of a NaN, which IEEE leaves open.

**Every digest keeps its shape.** Between any two calls, a `TDigest` has `0 < max_size`; fewer pending values than
`buffer_limit max_size`, which is `5 · max_size` with the crate's saturating arithmetic, and at least 1; `min` and
`max` that are `None` exactly when it has no centroid and no pending value; a count that is a zero then, and else
positive and finite; and centroids that each weigh more than +0. `new_with_size` and `new` require `0 < max_size` of
their caller, and `new` also requires the extrema and the count to match its centroids, and centroids that weigh
more than +0.

**What each call does to the count, the sum and the extrema.**

- `new_with_size(m)` gives no centroid and no pending value, `max_size` m, a count and a sum of +0, and `min` and `max`
  `None`. `new` keeps the `min` and `max` that it is given.
- `push(v)` makes the count `sum count 1.0` and the sum `sum sum v`, `min` `Some (f64::min old v)`, or `Some v` if
  there was none, and `max` likewise. It appends `v` to the pending values and leaves the centroids, unless the buffer
  reaches its limit, and then it leaves no pending value. It keeps `max_size`.
- The count is exact: if it is the float of a whole number n with n + 1 ≤ 2^53, `push` makes it the float of n + 1.
  So after `new_with_size` and n pushes it is n, for n up to 2^53.
- `extend_values(xs)` gives the count, the sum and the extrema that `push` of each value of `xs` in turn gives.
- `flush` leaves no pending value, keeps the count, the sum, the extrema and `max_size`, changes nothing if there was
  no pending value, and leaves no centroid exactly when the digest held no value.
- `merge_sorted(xs)` and `merge_unsorted(xs)` give, for no values, the count and the extrema of `self`, and else the
  count `sum count (float (length xs))`. `merge_sorted` gives `min` from `xs[0]` and `max` from the last value, as
  `push` would; `merge_unsorted` gives some `min` and `max`. Both keep `max_size`.
- `merge_digests(ds)` gives the count `merged_count`, the sum from +0, in order, of the counts that are above 0, and
  `min` and `max` the least and greatest of the inputs' that are not `None`. If its `max_size` is below 2^53, it keeps
  at most `max_size` centroids.

**When a query has an answer.**

- `estimate_quantile(q)`, `estimate_rank(v)` and `mean()` give `None` exactly when the digest holds no value.
  `quantiles(qs)` gives one answer for each q, and each is `None` exactly then.
- `estimate_quantile(q)` gives `min` when q ≤ 0, and `max` when q ≥ 1.
- `estimate_quantile(q)` gives a value v with `lo <= v` and `v <= hi`, for every q, a NaN too, when the digest has no
  pending value, `min` is `Some lo`, `max` is `Some hi`, and every centroid's mean m has `lo <= m <= hi`. `new` gives
  such a digest from such centroids when there are at most `max_size` of them. Each answer of `quantiles(qs)` lies
  there too, on both of its paths. `push`, `flush` and the merges are not proved to keep the means between the
  extrema; the proof reaches the greedy step of their compression and stops there.
- `Centroid::merge` (in `floats::merge` and `floats::merged_mean`) gives a mean between the two it merges, when both
  means and the weight merged in are finite and both weights are above +0 (`+∞` allowed for the centroid's own). This
  covers the fallback `interpolate`: with a fraction below 1, `a + (b - a) * f`, rounded at each step, stays
  between a and b (`tdigest/proofs/Fallback.antt`, from the nearest-rounding of `fl` and the grid of floats); with a
  fraction of 1 it can pass b by one unit, and the merge never calls it so. `Greedy::push`, and `compress_centroids`
  (the greedy pass of `merge_digests`), keep every mean they make between two finite bounds that hold the means they are
  given, when the weights given are finite, and a lane of the fast path starts each bucket at a value between the bounds
  that hold its values (`Lane::next_bucket`). Not proved: the two lanes of the fast path, `compress_sorted`, and the
  digest operations above them; and the means stay finite only while the weights merged in are finite, which a sum of
  weights past `f64::MAX` would break.
- `estimate_rank(v)` gives a NaN or a rank r with `+0 <= r <= 1`. It is a NaN only where a NaN comes into the
  computation, as for a NaN v; that is not stated.
- `trimmed_mean(lo, hi)` gives `None` when the digest holds no value, when `lo` or `hi` is a NaN, when `hi ≤ lo`, and
  when `clamp hi · count ≤ clamp lo · count`.
- `sum`, `count`, `min`, `max`, `max_size` and `centroids` give the fields; `is_empty` is `count == 0.0`, and is true
  exactly when the digest holds no value. `Centroid::new`, `mean` and `weight` give their fields.

**Nothing panics, and every call ends.** The library is `#![total]`, and no function in it is `#[partial]`, so every
`ensures` holds of every call, which returns. No index is out of bounds, no arithmetic on integers overflows, and every
loop has a measure that goes down: in the compression and its fast path of two lanes, in `split_point`'s search, and
in each query.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- No crate here has an `unsafe` block, calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an
  axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Does a digest keep at most `max_size` centroids? | Proved for `merge_digests`, whose greedy pass is the plain one. For `flush`, and so `push`, `extend_values`, `merge_sorted` and `merge_unsorted`, tested: the vector test checks it in every case, and none has more. The fast path's second lane takes its counter and limit from `split_point`'s search, and that the two lanes give what the plain path gives was not proved |
| Do the centroids keep the weight and the mean of the values? | Tested, as the bits of every centroid of the crate's |
| How close are the quantiles, ranks and means to the true ones? | Nothing here. The tests show that they have the crate's bits |
| Do the quantiles rise with q, and the ranks with the value? | Tested, as above. The crate's Lean model proves it over the rationals |
| Do the quantiles lie between `min` and `max`? | Proved for a digest with no pending value whose means lie between them, as from `new`. A merge of two centroids is proved to keep a mean between the two, and the greedy pass over centroids to keep the means between finite bounds; that `push`, `flush` and the merges keep the means between `min` and `max` is tested only |
| The extrema after `merge_unsorted` | Proved to be there; their values are tested |
| `trimmed_mean`'s last `None`, when no centroid overlaps the interval | Tested |
| `Centroid::add` | Tested, in 20,736 cases of means, weights and sums, ordinary and odd. The digest itself doesn't call it |
| serde, `Default`, `Clone`, `Debug`, `PartialEq`, `Extend`, `FromIterator` | Nothing: they are not in this port |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. `Counted`,
  `merged_count`, `merged_least` and `buffer_limit` in the specification are the part to read first.
- **Rattle's standard library**, whose contracts for `Vec`, slices, `sort_unstable_by_key`, `MaybeNan`, `f64::min`
  and `f64::max` say what they do, and its model of IEEE floats.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
