// Copyright 2026 The tdigest-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes what the Rust crate `tdigest` 1.1.1 gives for each case of `tests/vector_test/src/cases.rs`, one line for
//! each case.

use std::io::Write;

use tdigest::{Centroid, TDigest};

#[path = "../../vector_test/src/cases.rs"]
mod cases;

// A digest, as the cases use it.
pub struct Digest {
    inner: TDigest,
}

impl Digest {
    pub fn new(max_size: usize) -> Digest {
        Digest { inner: TDigest::new_with_size(max_size) }
    }

    pub fn push(&mut self, value: f64) {
        self.inner.push(value);
    }

    pub fn extend(&mut self, values: &[f64]) {
        self.inner.extend_values(values.iter().copied());
    }

    pub fn flush(&mut self) {
        self.inner.flush();
    }

    pub fn merge_sorted(&self, values: Vec<f64>) -> Digest {
        Digest { inner: self.inner.merge_sorted(values) }
    }

    pub fn merge_unsorted(&self, values: Vec<f64>) -> Digest {
        Digest { inner: self.inner.merge_unsorted(values) }
    }

    pub fn merge_digests(digests: Vec<Digest>) -> Digest {
        let mut inner = Vec::new();
        for digest in digests {
            inner.push(digest.inner);
        }
        Digest { inner: TDigest::merge_digests(inner) }
    }

    pub fn quantile(&self, q: f64) -> Option<f64> {
        self.inner.estimate_quantile(q)
    }

    pub fn quantiles(&self, qs: &[f64]) -> Vec<Option<f64>> {
        self.inner.quantiles(qs)
    }

    pub fn rank(&self, value: f64) -> Option<f64> {
        self.inner.estimate_rank(value)
    }

    pub fn trimmed(&self, lo: f64, hi: f64) -> Option<f64> {
        self.inner.trimmed_mean(lo, hi)
    }

    pub fn mean(&self) -> Option<f64> {
        self.inner.mean()
    }

    pub fn sum(&self) -> f64 {
        self.inner.sum()
    }

    pub fn count(&self) -> f64 {
        self.inner.count()
    }

    pub fn min(&self) -> Option<f64> {
        self.inner.min()
    }

    pub fn max(&self) -> Option<f64> {
        self.inner.max()
    }

    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub fn max_size(&self) -> usize {
        self.inner.max_size()
    }

    // `Centroid::new(mean, weight).add(sum, w)`: the new mean, the new weight and what `add` gives.
    pub fn centroid_add(mean: f64, weight: f64, sum: f64, w: f64) -> (f64, f64, f64) {
        let mut c = Centroid::new(mean, weight);
        let r = c.add(sum, w);
        (c.mean(), c.weight(), r)
    }

    pub fn centroids(&self) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for c in self.inner.centroids() {
            out.push((c.mean(), c.weight()));
        }
        out
    }
}

fn main() {
    let stdout = std::io::stdout();
    let mut out = std::io::BufWriter::new(stdout.lock());
    for number in 0..cases::GROUPS {
        for line in cases::group(number) {
            writeln!(out, "{}", line).unwrap();
        }
    }
}
