<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">tdigest-rattle</h1>

<p align="center">
  <strong>The t-digest, streaming quantiles in bounded memory, with what each call does to the count, the sum and the extrema proved in floats</strong>
  <br />
  The Rust crate <a href="https://github.com/MnO2/t-digest"><code>tdigest</code></a> 1.1.1 rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20tdigest%201.1.1-26%2C136%20cases-blue" alt="tested against tdigest 1.1.1: 26,136 cases" /></a>
  <img src="https://img.shields.io/badge/port-partial-orange" alt="port: partial" />
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/MnO2/t-digest"><img src="https://img.shields.io/badge/port%20of-tdigest-dea584?logo=rust&amp;logoColor=white" alt="port of: tdigest" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!IMPORTANT]
> **This is a research project, and it isn't ready for production. It is a partial port.** Rattle is itself a research
> preview, and nobody has audited this code for security.
>
> Proved, in IEEE floats: `push` adds 1 to the count and the value to the sum, each rounded once, takes the least and
> the greatest value with `f64::min` and `f64::max`, and appends the value to the pending ones unless the buffer fills,
> when it compresses them; the count stays the exact number of values up to 2^53. `extend_values`, `flush`,
> `merge_sorted` and `merge_digests` are proved to give the count, the least and the greatest value from those of their
> inputs, and `merge_unsorted` the count; `merge_digests` keeps at most `max_size` centroids. Proved of every digest:
> its buffer stays below 5 · `max_size`, every centroid weighs more than +0, and the least and greatest value are
> `None`, and the count 0, exactly when it holds no value. `estimate_quantile`, `quantiles`, `estimate_rank` and `mean`
> give `None` exactly when the digest is empty, `estimate_quantile` gives the least value for q ≤ 0 and the greatest for
> q ≥ 1, and, for a digest with no pending value whose centroids' means lie between its least and greatest value, a
> value between those two for every q, as does each answer of `quantiles`; `estimate_rank` gives a NaN or a rank from 0
> to 1; `trimmed_mean` gives `None` for an empty digest, a NaN bound or an empty interval, and nothing panics, overflows
> or runs for ever. Only `new` is proved to give centroids whose means lie between the extrema; a merge of two centroids
> is proved to give a mean between the two, but that `push`, `flush` and the merges keep the means between the extrema
> is only tested. Also only tested: that `push`, `flush` and the other merges keep at most `max_size` centroids, that
> the centroids keep the weight and the mean of the values, the accuracy and the monotonicity of the estimates, the
> least and greatest value after `merge_unsorted`, and `Centroid::add`; the results have the crate's bits in all 26,136
> cases of the tests. Missing: serde, `Default`, `Clone`, `Debug`, `PartialEq`, `Extend` and `FromIterator`. It runs on
> x86-64 Linux only. The rest is [missing](#what-is-missing).

What is the 99th percentile of a million latencies, or of a billion spread over many machines? An exact answer keeps
every value. A t-digest keeps a few hundred centroids, each a mean and a weight, small at the tails and large in the
middle, so that p99 and p99.9 come out close while p50 may be a little coarser. Values wait in a buffer, which is
sorted and merged into the centroids when it fills; digests of separate streams merge into one. This port is the
crate's code, statement by statement, with its fast paths, and gives the crate's bits.

```rust
let mut digest = TDigest::new_with_size(100);          // at most about 100 centroids
digest.push(latency);                                  // or extend_values(&values)
let p99 = digest.estimate_quantile(0.99);              // Option<f64>, None only when empty
let rank = digest.estimate_rank(250.0);                // the share of values below 250
let all = TDigest::merge_digests(digests);             // one digest of many
```

| Claim | Basis |
|:--|:--|
| `push` adds 1 to the count and the value to the sum, each rounded once as `f64` addition is; the least and greatest value are `f64::min` and `f64::max` of the old ones and the value | **Proved** |
| The count is the exact number of values, as long as it stays below 2^53 | **Proved**, from the above |
| `push` appends the value to the pending ones and leaves the centroids, or, when the buffer fills, empties it into the centroids; `flush` empties it and keeps the count, the sum and the extrema | **Proved** |
| `extend_values` is `push` of each value in turn, for the count, the sum and the extrema | **Proved** |
| The merges give the count, and, but for `merge_unsorted`, the least and greatest value, from those of their inputs | **Proved** |
| Every digest has `0 < max_size`, a buffer below 5 · `max_size`, centroids that each weigh more than +0, and the extrema `None` and the count 0 exactly when it holds no value | **Proved** |
| `merge_digests` keeps at most `max_size` centroids (for `max_size` below 2^53) | **Proved** |
| `estimate_quantile`, `quantiles`, `estimate_rank` and `mean` give `None` exactly when the digest is empty; `estimate_quantile(q)` is the least value for q ≤ 0 and the greatest for q ≥ 1; `trimmed_mean` gives `None` for an empty digest, a NaN bound or an empty interval | **Proved** |
| `estimate_quantile(q)`, for every q, a NaN too, and every answer of `quantiles`, lies between the least and greatest value, when no value is pending and the means of the centroids lie between them | **Proved** |
| `new` gives such a digest from such centroids, when there are at most `max_size` of them | **Proved** |
| Merging a centroid into another (the crate's `Centroid::merge`, its fallback `interpolate` included) gives a mean between the two means, for finite means and a finite weight merged in; the greedy pass over centroids (`compress_centroids`, the last step of `merge_digests`) keeps every mean it makes between finite bounds that hold its inputs | **Proved**, in IEEE floats |
| `push`, `flush` and the merges keep the means between the least and greatest value | **Tested**: not proved past the greedy pass over centroids, so the bound of the estimates is proved only for digests from `new`; a search of 6·10^8 merges and 3·10^5 digests found no mean outside |
| `estimate_rank` gives a NaN or a rank from +0 to 1 | **Proved** |
| Nothing panics or overflows, no index is out of bounds, and every call ends: the library is `#![total]`, with no `#[partial]` function | **Proved** |
| `push`, `flush`, `merge_sorted` and `merge_unsorted` keep at most `max_size` centroids | **Tested**, in every case |
| The centroids keep the weight and the mean of the values; the estimates are accurate and rise with q and with the value | **Tested**, as the bits of the crate's results |
| Counts, sums, extrema, centroids, quantiles, ranks and trimmed means have the bits of the crate's, in 26,136 cases of up to 6,000 values with max sizes from 1 to 1,000, merges, infinities and NaN | **Tested** |
| About as fast as the crate: `push` 12% slower, queries the same, `trimmed_mean` 23% faster | **Measured**, on one machine |
| serde, `Default`, `Clone`, `Debug`, `PartialEq`, `Extend`, `FromIterator` | **Missing** |

## Features

- **The count, the sum and the extrema, exactly in floats.** The contracts speak of IEEE binary64 addition and of
  `f64::min` and `f64::max`, as [`tdigest/specs/Lib.antt`](tdigest/specs/Lib.antt) defines them, not of real numbers.
- **The crate's own code**: the buffer of 5 · `max_size` values, the greedy compression by the scale function k₂,
  the two-lane fast path that compresses the two halves of a long run at once, the interpolation of quantiles between
  the boundaries of the centroids, and the bulk path of `quantiles` from 16 queries on.
- **Bounded memory**: the buffer is proved to stay below 5 · `max_size`, with the crate's saturating arithmetic, and
  `merge_digests` to keep at most `max_size` centroids: the bucket counter of the greedy pass stays exact, and the
  limit of the last bucket is infinite.
- **No `unsafe`**, and no panics: the crate's indexing, `unwrap`s and assertions are proved to be safe, or are
  contracts that each caller proves, such as `0 < max_size`.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Bazelisk](https://bazel.build/install/bazelisk) installed as `bazel`,
and [rustup](https://rustup.rs). Rattle has no package manager and no binary release, so its compiler is built from
source first. That takes four to six hours, needs 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more. Rust is needed again only for the crate that the tests compare with.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/tdigest-rattle.git
cd tdigest-rattle

# Check every proof, and run the example
bazel build //...
bazel run //example

# Write what the Rust crate gives for each test case, then compare the proved program with it
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/tdigest.txt
bazel run //tests/vector_test -- $PWD/tests/vectors/tdigest.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about fifteen minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "tdigest_rattle")
local_path_override(module_name = "tdigest_rattle", path = "../tdigest-rattle")
```

Then depend on the library in a `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@tdigest_rattle//tdigest",
    ],
)
```

Your proofs can cite the theorems in [`tdigest/lemmas`](tdigest/lemmas), such as
`from Rattle.tdigest.specs.Lemmas.Bounds use le-refl, le-trans`, as the example does.

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts are in
[`tdigest/src`](tdigest/src), and the definitions that they use in [`tdigest/specs/Lib.antt`](tdigest/specs/Lib.antt).
Every digest keeps these, between any two calls:

```rattle
pub struct TDigest {
    centroids: Vec<Centroid>,
    max_size: usize,
    sum: f64,
    count: f64,
    max: Option<f64>,
    min: Option<f64>,
    buffer: Vec<f64>,
    ghost sized: { 0 < max_size },
    ghost pending: { length buffer < specs.buffer_limit max_size },
    ghost extrema: {
        (specs.is_none min ≡ eqb (length centroids + length buffer) 0)
            × (specs.is_none max ≡ eqb (length centroids + length buffer) 0)
    },
    ghost counted: { specs.Counted (eqb (length centroids + length buffer) 0) count },
    ghost weighed: { specs.All centroids (λ c. specs.heavy c.weight) },
}
```

`buffer_limit m` is `max 1 (min (5 · m) (2^64 - 1))`, the crate's saturating `5 * max_size`, and `Counted` says that
the count is a zero when the digest holds no value, and positive and finite when it holds one; `heavy w` is w > +0.
`push` says what it does
to each field, in floats: `specs.sum` is `add binary64`, one rounded addition, and `canonicalize` sets aside the bits of
a NaN, which IEEE leaves open:

```rattle
pub fn push(&mut self, value: f64)
    ensures count { canonicalize self.new.count ≡ specs.sum self.old.count specs.one }
    ensures exact {
        (n : ℕ) → n + 1 ≤ 2 ^ 53 → self.old.count ≡ specs.float n → self.new.count ≡ specs.float (n + 1)
    }
    ensures sum { canonicalize self.new.sum ≡ specs.sum self.old.sum value }
    ensures min { self.new.min ≡ Some (specs.least_with self.old.min value) }
    ensures max { self.new.max ≡ Some (specs.greatest_with self.old.max value) }
    ensures size { self.new.max_size ≡ self.old.max_size }
    ensures kept {
        length self.old.buffer + 1 < specs.buffer_limit self.old.max_size
            → (self.new.buffer ≡ self.old.buffer ++ [ value ]) × (self.new.centroids ≡ self.old.centroids)
    }
    ensures flushed { specs.buffer_limit self.old.max_size ≤ length self.old.buffer + 1 → self.new.buffer ≡ [] }
```

The queries say when they give an answer:

```rattle
pub fn estimate_quantile(&self, q: f64) -> Option<f64>
    ensures none { specs.is_none result ≡ eqb (length self.now.centroids + length self.now.buffer) 0 }
    ensures low { le q specs.positive_zero ≡ true → result ≡ self.now.min }
    ensures high { (le q specs.positive_zero ≡ false) → le specs.one q ≡ true → result ≡ self.now.max }
    ensures bounded {
        (lo hi : Float) → self.now.buffer ≡ [] → self.now.min ≡ Some lo → self.now.max ≡ Some hi
            → specs.All self.now.centroids (λ c. specs.Between lo hi c.mean)
            → (v : Float) → result ≡ Some v → specs.Between lo hi v
    }

pub fn estimate_rank(&self, value: f64) -> Option<f64>
    ensures none { specs.is_none result ≡ eqb (length self.now.centroids + length self.now.buffer) 0 }
    ensures rank { (r : Float) → result ≡ Some r → specs.IsRank r }

pub fn merge_digests(mut digests: Vec<TDigest>) -> TDigest
    ensures count { result.count ≡ specs.merged_count specs.positive_zero (map (λ d. d.count) digests) }
    ensures min { result.min ≡ specs.merged_least None (map (λ d. d.min) digests) }
    ensures max { result.max ≡ specs.merged_greatest None (map (λ d. d.max) digests) }
    ensures size { result.max_size < 2 ^ 53 → length result.centroids ≤ result.max_size }
```

`merged_count` adds, in order, the counts that are above 0, as the crate's loop does, and `merged_least` takes
`f64::min` of the least values that are there.

```mermaid
flowchart LR
    src["<b>tdigest/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>tdigest/specs</b><br/>sums, extrema, counts in floats"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>tdigest/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Part | Promise |
|:--|:--|
| Every `TDigest` | `0 < max_size`; fewer than `buffer_limit max_size` pending values; every centroid's weight above +0; `min` and `max` are `None` exactly when there is no centroid and no pending value; the count is a zero then, and else positive and finite |
| `new_with_size(m)` | No centroid and no value, `max_size` m, count and sum +0, `min` and `max` `None` |
| `new(…)` | Requires `0 < max_size`, the extrema `None` exactly when there are no centroids, a count to match, and centroids that weigh more than +0; keeps `min` and `max`; with at most `max_size` centroids whose means lie between lo and hi, no pending value and centroids whose means still do |
| `push(v)` | Count + 1 and sum + v, each rounded once; `min` and `max` by `f64::min` and `f64::max`; the count exact below 2^53; the buffer `old ++ [v]` and the centroids unchanged, or the buffer empty when it filled; `max_size` kept |
| `extend_values(xs)` | Count, sum, `min` and `max` as `push` of each value in turn gives them; `max_size` kept |
| `flush()` | The buffer empty; count, sum, `min`, `max` and `max_size` kept; nothing changes if nothing was pending; no centroid exactly when the digest was empty |
| `merge_sorted(xs)` | With no values, the count and the extrema of `self`. Else the count + `len(xs)`, rounded once; `min` from the first value, `max` from the last; `max_size` kept |
| `merge_unsorted(xs)` | With no values, the count and the extrema of `self`. Else the count + `len(xs)`, rounded once, and some `min` and `max`; `max_size` kept |
| `merge_digests(ds)` | The count, the sum in order of those above 0; `min` and `max` the least and greatest of the inputs'; at most `max_size` centroids, for `max_size` below 2^53 |
| `estimate_quantile(q)` | `None` exactly when empty; for q ≤ 0 the least value, for q ≥ 1 the greatest; with no pending value, `min` `Some lo`, `max` `Some hi` and every mean between lo and hi, an answer between lo and hi for every q |
| `quantiles(qs)` | One answer for each q; each `None` exactly when empty; under the hypotheses of `estimate_quantile`, each answer between lo and hi, through both paths |
| `estimate_rank(v)` | `None` exactly when empty; else a NaN or a rank r with +0 ≤ r ≤ 1 |
| `mean()` | `None` exactly when empty |
| `trimmed_mean(lo, hi)` | `None` when empty, when `lo` or `hi` is a NaN, when `hi ≤ lo`, and when the clamped bounds times the count give an empty interval. Its last `None`, when no centroid overlaps the interval, is not stated |
| The readers | `sum`, `count`, `min`, `max`, `max_size`, `centroids`, `Centroid::new`, `mean` and `weight` give the fields; `is_empty` is `count == 0.0`, and true exactly when the digest holds no value |
| Everything | Nothing panics or overflows, no index is out of bounds, and every loop ends, the fast paths and the queries included |

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The contracts.** A proof shows that the code does what they say, not that they say what you want. They are the
  part to review: the ones in [`tdigest/src`](tdigest/src), and the definitions in
  [`tdigest/specs/Lib.antt`](tdigest/specs/Lib.antt).
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, its model of IEEE floats, and the model of the processor and of Linux. Rattle's
  [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

`Between lo hi x` is `lo <= x` and `x <= hi` as floats compare, so no NaN lies between two floats, and `IsRank r` is
that r is a NaN or between +0 and 1. `quantiles` says the same of each of its answers, `Answered lo hi o` being that `o`
is `None` or `Some v` with `Between lo hi v`. The bound of an estimate needs no rounding argument: each step of the
crate's interpolation either takes one of two values that lie between lo and hi, or clamps between them. What it needs
is the means of the centroids between the least and the greatest value. `new` keeps that. The compression takes weighted
means in floats, and the proof that it keeps them reaches as far as its greedy step: `Centroid::merge` gives a mean
between the two it merges, for finite means and a finite weight merged in, and `Greedy::push` and the greedy pass over
centroids, `compress_centroids`, keep every mean they make between any two finite bounds that hold their inputs. That
needed a rounding argument, for the fallback `a + (b - a) * f`: with f = 1 it can pass b by one unit (it gives
0.9999999999999982 for a = 0.2728339110729842, b = 0.9999999999999981), but the merge takes the fallback only with f
below 1, and then the result stays between a and b ([`proofs/Fallback.antt`](tdigest/proofs/Fallback.antt)). The lanes
of the fast path, the pass that merges values in (`compress_sorted`), and `push`, `flush` and the merges are not yet
proved to keep the means, so the theorem applies as it stands to digests from `new`, and with no pending value.

The accuracy of the estimates is not proved: nothing says how close a quantile comes to the true one, or that the
centroids keep the weight and the mean of the values. That a digest keeps at most `max_size` centroids is proved for
`merge_digests`, whose greedy pass is the plain one, as the crate's Lean model proves it. `flush`, which `push` and the
other merges call, may take the fast path, whose second lane takes its counter and limit from a search; that the two
lanes give the centroids of the plain pass was not proved, and so their bound is only tested.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Part | Code | Contracts and specification | Proofs |
|:--|--:|--:|--:|
| `tdigest` | 1,167 | 411 | 1,719 |

Most of the code is the crate's compression and its queries; the floats are carried in Rattle's `MaybeNan` where a NaN
can come out, as the crate computes freely. Most of the proofs are about floats. The count needed lemmas that adding a
positive finite float to a positive or zero one gives a positive one, that the float of a whole number n plus 1.0 is
that of n + 1 while n + 1 ≤ 2^53, and that the bits of a NaN don't change a sum. The merge of digests has a loop with
nine clauses: what was added so far, and what the rest of the digests will add, give what all of them give, for the
count, the least and the greatest value, with the emptiness of the digest taken along. The buffer's bound is one clause
of the digest's invariant, kept through each `push` by the test that flushes a full buffer. The bound on the centroids
of `merge_digests` needed every centroid's weight above +0, kept through both lanes of the fast path and the sort by
a lemma that a permutation keeps what holds of each item, so that a running weight is never a NaN and a bucket ends
only while its limit is finite; then the bucket counter, a float that the greedy pass adds 1.0 to, is the float of the
number of buckets so far plus 2, exactly, and the limit becomes +∞ once that reaches `max_size`.
The bound of the estimates needed that `<=` of floats chains, proved from Rattle's comparison of finite floats over a
common denominator, and that no NaN is below anything; each boundary of a centroid's interval is then one of two
means, the least or the greatest value, or clamped between two of them, and the estimate is clamped between the two
boundaries. Every rank is the crate's `clamp(0.0, 1.0)` of a quotient, or 0 or 1.
The merge of two centroids needed a rounding argument, in rationals with `fl` the rounding to nearest: with
0 ≤ f < 1 a float, `fl(fl(b - a) * f)` is at most b - a, because rounding `d * f` back up to `d = fl(b - a)` would
need f closer to 1 than the float below 1 is, so the fallback `a + (b - a) * f` stays between a and b. Floats near a
power of two, the subnormals and the opposite order b < a each take their own case. The merge's fraction is below 1
whenever it takes the fallback, since a fraction of 1 gives a combined mean equal to the mean, which the test accepts.

## Design

**The code is the crate's.** A value goes this way:

```mermaid
flowchart LR
    v["value"] --> push["push: count + 1,<br/>sum + v, min, max"]
    push --> buf["buffer"]
    buf -- "5 · max_size values" --> sort["sort by total_cmp"]
    sort --> greedy["greedy compression:<br/>k₂ limits"]
    greedy -- "a long run" --> lanes["two lanes, split<br/>at the middle"]
    greedy --> cents["centroids"]
    lanes --> cents
    cents --> q["quantile, rank,<br/>trimmed mean"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    class push,sort,greedy,lanes step
    class cents done
```

The compression walks the sorted values and centroids together and adds each to the current centroid while the
weight stays below the limit that the scale function gives for its place, `k_to_q`. When a run of values is long and
every running weight is a whole number below 2^53, the crate splits it: `split_point` searches where the second half's
centroids start, and two `Lane`s fold the two halves, which the crate does for speed; `fold_values` sums a run that a
centroid absorbs whole. The port follows each of these, so the centroids have the crate's bits.

Queries and merges that see pending values work on a flushed copy, as the crate does. `estimate_quantile` finds the
centroid whose interval of ranks holds `q · count`, and interpolates between the boundaries of that centroid, which
come from the slopes of the secants between neighbouring centres. `quantiles` with 16 or more queries computes the
boundaries once and finds each centroid with the probes of `partition_point` of Rust's standard library.

Sorting is by `f64::total_cmp`, of the values and of the centroids by mean and then weight. Two items that this order
calls equal have the same bits, so any sort gives the same list, and Rattle's `sort_unstable_by_key` gives the
crate's. The floats are carried in `MaybeNan`, since the plain float operators of Rattle require that no NaN comes
out.

## API

| Part | Available |
|:--|:--|
| `TDigest` | `new_with_size`, `new`, `push`, `extend_values`, `flush`, `merge_sorted`, `merge_unsorted`, `merge_digests`, `estimate_quantile`, `quantiles`, `estimate_rank`, `trimmed_mean`, `mean`, `sum`, `count`, `min`, `max`, `is_empty`, `max_size`, `centroids` |
| `Centroid` | `new`, `mean`, `weight`, `add` |

### What is missing

- Serialization with serde, and the validation of a digest that it reads.
- `Default` (`new_with_size(100)`), `Clone`, `Debug` and `PartialEq` of `TDigest`, and `Default`, `Debug`, `PartialEq`
  and `Ord` of `Centroid`.
- `Extend<f64>` and `FromIterator<f64>`. Use `extend_values`.
- The switch between `std` and `no_std`: Rattle has its own standard library.

### What is different

- `new_with_size` and `new` require `0 < max_size` of their caller, where the crate panics. `new` also requires
  that the extrema and the count match the centroids, and that every centroid weighs more than +0.
- `extend_values` takes a slice, not any `IntoIterator<Item = f64>`.
- `merge_sorted` and `merge_unsorted` take any values, infinities and NaN too, but the estimates mean something only
  for finite ones, and `merge_sorted` needs them in order. The tests pass infinities and NaN to `merge_unsorted`.
- `merge_digests` gives a digest of `max_size` 100 when it gets none, as the crate's `unwrap_or(100)` does, by a test
  instead of an `Option`.
- `split_point` tests again, in whole numbers, that the running weights stay below 2^53, which the crate's float test
  has already made sure of. The test is never true after it, and is there for the proof.
- The bits of a NaN that a sum or a mean gives may differ from the crate's, as IEEE allows. No contract and no test
  looks at them.

## Use it with an AI model

[`skills/tdigest-rattle`](skills/tdigest-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each part
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/tdigest-rattle
/plugin install tdigest-rattle@tdigest-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
mkdir -p ~/.claude/skills
cp -r skills/tdigest-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Keep the p50, p99 and p99.9 of request latencies for each worker, and merge the workers' digests every minute.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`tdigest/src`](tdigest/src) | The code, with its contracts |
| [`tdigest/specs`](tdigest/specs) | The definitions of sums, extrema and counts in floats |
| [`tdigest/proofs`](tdigest/proofs) | The proofs |
| [`tdigest/lemmas`](tdigest/lemmas) | Theorems for your own proofs, as `Rattle.tdigest.specs.Lemmas.Bounds`: the order of floats as `<=` gives it |
| [`example`](example) | Percentiles of a stream of latencies, and proofs that a digest with a value has a median and that a digest of one centroid answers with its value, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes what the Rust crate gives |
| [`tests/vector_test`](tests/vector_test) | The test cases, and the proved program that compares |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The same [source](tests/vector_test/src/cases.rs) is compiled with the Rust crate and with this library. Each case
writes a line: the count, the sum, the least and greatest value, `is_empty`, the mean, 14 quantiles from -1 to 2, ranks
of 3 to 8 values, 4 trimmed means and every centroid's mean and weight, each float as its bits. The cases, at max sizes
1, 2, 3, 5, 10, 25, 100 and 1,000, and with nine kinds of values: uniform in [0, 1) and in [-1000, 1000), skewed
toward 0, five values that repeat, negative, of magnitude up to 10^300, below 10^-300, whole numbers below a million,
and a rising run:

- `push` of 0, 1, 2, 3, 7, 100, 1,000 and 6,000 values, read before and after `flush`;
- `extend_values` of 2,100 values in runs of 1, 3, 50 and 700;
- `merge_sorted` and `merge_unsorted` of batches of 2 to 1,000 values into digests of 0 to 1,000;
- `merge_digests` of 0 to 5 digests of different max sizes and counts, some flushed and some with pending values;
- digests with ±0, ±∞, NaN, the largest float, the least normal and the least subnormal among their values;
- `quantiles` of 10 and of 46 values of q, through both of the crate's paths, and each query at a NaN, ±0, ±∞ and q
  just below 1;
- `Centroid::add` of every four of twelve numbers as the mean, the weight, the sum and the weight added, among them
  ±0, 10^300, ∞ and NaN.

The proved program compares its lines with those of the crate 1.1.1: all 26,136 are the same. It also checks that no
digest holds more than `max_size` centroids, and none does.

The [quickstart](#quickstart) has the commands.

<details>
<summary><b>65 planted bugs: the build refused 64</b></summary>

Each bug below was planted in a clean copy of the repository, one at a time, and `bazel build //tdigest:tdigest`
refused all but one. The goal named is the one left open; where a hand-written answer cited the step that the bug
changes, that answer was taken out, so that the goal shows instead of a missing name.

| Function | Bug | Refused by |
|:--|:--|:--|
| `push` | does nothing | open `count`, `exact`, `kept`, `flushed` |
| `push` | adds 2 to the count | open `count`, `exact` and the invariant |
| `push` | adds 0.0 to the sum | open `sum` |
| `push` | takes the greater as `min` | open `min` |
| `push` | keeps the old `max` | open `max` |
| `push` | forgets the value | open `kept`, `flushed` |
| `push` | flushes one value late | open `flushed` |
| `buffer_limit` | one more | open `returns` |
| `extend_values` | pushes each value twice | open loop invariant |
| `flush` | does nothing | open `empties`, `empty` |
| `flush_into` | forgets the centroids | open `returns` |
| `new_with_size` | count 1.0 | open `returns` and the invariant |
| `new` | swaps `min` and `max` | open `min`, `max` |
| `Centroid::new`, `Centroid::mean` | swaps the fields; gives the weight | open `returns` |
| `mean` | always `None` | open `returns` |
| `sum`, `count`, `min`, `max` | give one another's field | open `returns` |
| `is_empty`, `max_size`, `centroids` | at 1.0; halved; no centroids | open `returns` |
| `merge_sorted` | count one less; `min` from the last value; pending values lost | open `count`; `min`; `requires` |
| `merge_unsorted` | drops the sort's values | open `count` |
| `merge_digests` | counts twice; `min` 0; takes digests of count 0 | open loop invariant |
| `estimate_quantile` | always `None` | open `none`, `low`, `high` |
| `quantile_flushed` | `max` for q ≤ 0 | open `low` |
| `quantiles` | `None` for q ≥ 1; skips a query | open loop invariants |
| `estimate_rank` | always `None` | open `none` |
| `estimate_rank` | `panic!()` when there are 7 centroids | open `panic!abort-allowed` |
| `rank_flushed` | `None` when `min == max` | open `none` |
| `trimmed_mean` | lets a NaN `hi` through; `Some` for an empty interval | open `refuses`; `narrow` |
| `split_point` | searches past the middle | open loop invariant |
| `Lane::next_bucket` | a bucket of weight 0 | open invariant |
| `Greedy::push` | writes a bucket of weight -1 | the proof of the weights, which finds the planted centroid |
| `weight_limit` | infinite one bucket late | open `returns` |
| `Greedy::new` | counter starts at 1 | open `returns` |
| `compress_centroids` | the last bucket twice | open `size` |
| `compress_centroids` | never moves on to the next centroid | open `loop-i-smaller`, the measure |
| `clamp_to` | lets a value above the upper end through | open `returns` |
| `floats::interpolate_quantile` | doesn't clamp the estimate | open `returns` |
| `inner_boundary` | doesn't clamp the boundary between two means | open `returns` |
| `least` | gives the greatest value | open `returns` |
| `boundaries_of` | the lower end of the first centroid 0.0 | open `returns` |
| `quantile_flushed` | `max` + 1.0 for q ≥ 1 | open `high`, `bounded` |
| `rank_below_first` | doesn't clamp the rank | open `returns` |
| `rank_flushed` | 2.0 when `min == max` | open `rank` |
| `sort_centroids` | sets the first mean to 0.0 | open `means` |
| `quantiles`, bulk path | the first boundary 0.0; `max` + 1.0 for q ≥ 1 | open loop invariants |
| `merged_mean` | its fallback with a fraction of 1.0 | open `between` |
| `interpolate` | `left + (right - left)`, without the fraction | open `between` |
| `floats::merge` | doubles the mean when the means are equal | open `means` |
| `Centroid::merge` | doubles the merged mean | open `means` |
| `Greedy::push` | merges `next.mean + 1.0` | open `means` |
| `compress_centroids` | pushes each centroid with its mean + 1.0 | open loop invariant |
| `Lane::next_bucket` | starts the bucket at the value + 1.0 | open `means` |

Not refused: `quantile_flushed` giving `max` from q ≥ 0.5 on. It was run again against the bound of the estimates,
and that doesn't catch it either: the greatest value lies between the least and the greatest. No contract says which
value between them a quantile strictly between 0 and 1 is, so only the tests catch it.

</details>

## Benchmarks

The lower the better. `Rust` is `tdigest` 1.1.1, compiled by rustc 1.97 with LTO. Rattle always assumes a processor
with AVX2 and FMA, and the last column lets rustc assume them too.

| Operation | This port | Rust | Rust with AVX2 |
|:--|--:|--:|--:|
| `push`, max size 100, 10^6 values, for each | 55.7 ns | 49.7 ns | 46.3 ns |
| `push`, max size 1,000, 10^6 values, for each | 60.5 ns | 53.5 ns | 49.7 ns |
| `merge_unsorted` of 10^5 values into a digest of 10^5 | 5.38 ms | 4.58 ms | 4.22 ms |
| `merge_digests` of 100 digests of 1,000 values | 661 µs | 627 µs | 649 µs |
| `estimate_quantile`, max size 100, for each | 155 ns | 148 ns | 150 ns |
| `quantiles` of 1,000 at once, for each | 54.1 ns | 51.5 ns | 49.6 ns |
| `estimate_rank`, max size 100, for each | 74.6 ns | 75.3 ns | 74.5 ns |
| `trimmed_mean`, max size 100 | 299 ns | 388 ns | 322 ns |

The queries take as long as the crate's. `push` takes about 12% longer, and `merge_unsorted` 17%: most of both is the
sort of the buffer, which here is Rattle's `sort_unstable_by_key` on the bits of `total_cmp`, and in the crate Rust's
`sort_unstable_by`; that this is the reason is likely, but it wasn't measured apart. `push` includes the flushes, a
sort and a compression every 500 or 5,000 values.

Measured on an Intel Xeon at 2.2 GHz that other programs used too. Each number is the least of 45 measurements, 9 in
each of 5 runs, with the three programs in turn.

`cargo run --release --manifest-path bench/rust/Cargo.toml` and `bazel run //bench` time the same source.

## FAQ

### Is it ready for production?

No. Rattle is a research preview, this code has had no security audit and has no users yet, and part of the crate is
missing.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `tdigest` there.

### Is the estimate proved to be accurate?

No. What is proved is what each call does to the count, the sum and the extrema, in floats, that the buffer stays
bounded, and when a query has an answer. The tests show that the estimates have the crate's bits. The crate's own Lean
model proves more of the algorithm over rational numbers, such as the monotonicity of the quantiles; that is a proof
about the model, not about this code.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //tdigest:tdigest.dev` is faster than a build and lists the
goals that are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine
before it is pushed.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/tdigest-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one. A contract that is proved but says the wrong thing does.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

tdigest-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change
and share it. If you distribute a program that contains it, that program has to be under a compatible license, with
its source.

The code follows the Rust crate [`tdigest`](https://github.com/MnO2/t-digest) by Paul Meng, which is under the Apache
License 2.0 and follows Facebook's folly `TDigest`. The t-digest is by Ted Dunning and Otmar Ertl. The crate's author
has no part in this port. [THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
