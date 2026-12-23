// Copyright 2026 The tdigest-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

use tdigest::TDigest;

// A digest, as the benchmarks use it.
pub struct Digest {
    inner: TDigest,
}

impl Digest {
    pub fn new(max_size: usize) -> Digest {
        let size = if max_size == 0 { 1 } else { max_size };
        Digest { inner: TDigest::new_with_size(size) }
    }

    pub fn push(&mut self, value: f64) {
        self.inner.push(value);
    }

    pub fn flush(&mut self) {
        self.inner.flush();
    }

    pub fn count(&self) -> f64 {
        self.inner.count()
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
}

fn main() {
    times::all();
}
