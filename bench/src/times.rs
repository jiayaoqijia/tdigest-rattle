// Copyright 2026 The tdigest-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times the digest. This file also compiles against the Rust crate `tdigest`, through `crate::Digest`, with which it
// compares: see README.md. Each time is the best of several runs.

use crate::Digest;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 9;

fn report(name: &str, best: u64, items: usize) {
    let hundredths = best * 100 / items as u64;
    println!("{:<44} {:>11}.{:02} ns", name, hundredths / 100, hundredths % 100);
}

fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn value(i: u64) -> f64 {
    (mix(i) >> 11) as f64 * (1.0 / 9007199254740992.0) * 1000.0
}

fn values(n: u64, seed: u64) -> Vec<f64> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        out.push(value(seed + i));
        i += 1;
    }
    out
}

fn filled(max_size: usize, n: u64, seed: u64) -> Digest {
    let mut digest = Digest::new(max_size);
    let mut i = 0;
    while i < n {
        digest.push(value(seed + i));
        i += 1;
    }
    digest.flush();
    digest
}

// Pushing `n` values into a new digest, a time for each value.
fn pushes(name: &str, max_size: usize, n: u64) {
    let mut best = u64::MAX;
    let mut run = 0;
    while run < RUNS {
        let mut digest = Digest::new(max_size);
        let start = Instant::now();
        let mut i = 0;
        while i < n {
            digest.push(black_box(value(i)));
            i += 1;
        }
        digest.flush();
        let took = start.elapsed().as_nanos() as u64;
        black_box(digest.count());
        if took < best {
            best = took;
        }
        run += 1;
    }
    report(name, best, n as usize);
}

// Merging `n` values, unsorted, into a digest of `n`, once.
fn merges_unsorted(name: &str, max_size: usize, n: u64) {
    let digest = filled(max_size, n, 1);
    let mut best = u64::MAX;
    let mut run = 0;
    while run < RUNS {
        let batch = values(n, 7 + run as u64);
        let start = Instant::now();
        let merged = digest.merge_unsorted(batch);
        let took = start.elapsed().as_nanos() as u64;
        black_box(merged.count());
        if took < best {
            best = took;
        }
        run += 1;
    }
    report(name, best, 1);
}

// Merging `many` digests of `n` values each, once.
fn merges_digests(name: &str, max_size: usize, many: u64, n: u64) {
    let mut best = u64::MAX;
    let mut run = 0;
    while run < RUNS {
        let mut digests = Vec::new();
        let mut d = 0;
        while d < many {
            digests.push(filled(max_size, n, 1000 * d));
            d += 1;
        }
        let start = Instant::now();
        let merged = Digest::merge_digests(digests);
        let took = start.elapsed().as_nanos() as u64;
        black_box(merged.count());
        if took < best {
            best = took;
        }
        run += 1;
    }
    report(name, best, 1);
}

// Queries of a flushed digest of `n` values, a time for each query.
fn queries(max_size: usize, n: u64) {
    let digest = filled(max_size, n, 3);
    let mut qs = Vec::new();
    let mut k = 0;
    while k < 1000 {
        qs.push(value(50 + k) / 1000.0);
        k += 1;
    }
    let mut times = [u64::MAX; 4];
    let mut run = 0;
    while run < RUNS {
        let start = Instant::now();
        let mut k = 0;
        while k < qs.len() {
            black_box(digest.quantile(black_box(qs[k])));
            k += 1;
        }
        let took = start.elapsed().as_nanos() as u64;
        if took < times[0] {
            times[0] = took;
        }
        let start = Instant::now();
        black_box(digest.quantiles(black_box(&qs)));
        let took = start.elapsed().as_nanos() as u64;
        if took < times[1] {
            times[1] = took;
        }
        let start = Instant::now();
        let mut k = 0;
        while k < qs.len() {
            black_box(digest.rank(black_box(qs[k] * 1000.0)));
            k += 1;
        }
        let took = start.elapsed().as_nanos() as u64;
        if took < times[2] {
            times[2] = took;
        }
        let start = Instant::now();
        let mut k = 0;
        while k < 100 {
            black_box(digest.trimmed(black_box(qs[k] * 0.5), black_box(0.5 + qs[k] * 0.5)));
            k += 1;
        }
        let took = start.elapsed().as_nanos() as u64;
        if took < times[3] {
            times[3] = took;
        }
        run += 1;
    }
    report("estimate_quantile, max size 100", times[0], 1000);
    report("quantiles, 1,000 at once, for each", times[1], 1000);
    report("estimate_rank, max size 100", times[2], 1000);
    report("trimmed_mean, max size 100", times[3], 100);
}

pub fn all() {
    pushes("push, max size 100, 10^6 values, for each", 100, 1000000);
    pushes("push, max size 1000, 10^6 values, for each", 1000, 1000000);
    merges_unsorted("merge_unsorted of 10^5 into 10^5", 100, 100000);
    merges_digests("merge_digests of 100 digests of 1,000", 100, 100, 1000);
    queries(100, 1000000);
}
