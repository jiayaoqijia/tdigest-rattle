// Copyright 2026 The tdigest-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Goes over the cases and compares each line with that of the file named on the command line, which tests/oracle
// wrote.

mod cases;

use tdigest::{Centroid, TDigest};

// A digest, as the cases use it.
pub struct Digest {
    inner: TDigest,
}

impl Digest {
    // The cases never ask for 0, which this library refuses at compile time and the crate at run time.
    pub fn new(max_size: usize) -> Digest {
        let size = if max_size == 0 { 1 } else { max_size };
        Digest { inner: TDigest::new_with_size(size) }
    }

    pub fn push(&mut self, value: f64) {
        self.inner.push(value);
    }

    pub fn extend(&mut self, values: &[f64]) {
        self.inner.extend_values(values);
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

// The end of the line that starts at `from`.
fn line_end(data: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < data.len() && data[i] != b'\n' {
        i += 1;
    }
    i
}

fn has_over(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i + 5 <= bytes.len() {
        if &bytes[i..i + 5] == b" OVER" {
            return true;
        }
        i += 1;
    }
    false
}

fn main() {
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut passed = 0;
    let mut failed = 0;
    let mut over = 0;
    let mut from = 0;
    for number in 0..cases::GROUPS {
        let lines = cases::group(number);
        let mut wrong = 0;
        for line in &lines {
            let end = line_end(&data, from);
            if has_over(line) {
                over += 1;
            }
            if from < data.len() && line.as_bytes() == &data[from..end] {
                passed += 1;
            } else {
                failed += 1;
                wrong += 1;
                if wrong <= 3 {
                    println!("wrong: {}", line);
                    if from < data.len() {
                        println!("   not: {}", String::from_utf8_lossy(&data[from..end]));
                    }
                }
            }
            from = end + 1;
        }
        println!("{:<10} {:>8} cases, {} wrong", cases::NAMES[number], lines.len(), wrong);
    }
    if from < data.len() {
        println!("the file has more lines than there are cases");
        failed += 1;
    }
    println!("vector_test: {} passed, {} failed, {} with more centroids than max_size", passed, failed, over);
    if failed != 0 || over != 0 || passed < 2 {
        std::process::exit(1);
    }
}
