// Copyright 2026 The tdigest-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The cases of the vector test, and what the digest gives for them, as text. This file compiles against this library
// and against the Rust crate, through `crate::Digest`, so what it writes says where they differ. Each float is written
// as the bits of its `f64`, and a NaN as `nan`.

use crate::Digest;

pub const GROUPS: usize = 8;

pub const NAMES: [&str; 8] = ["push", "extend", "sorted", "unsorted", "digests", "special", "queries", "centroid"];

const SIZES: [usize; 8] = [1, 2, 3, 5, 10, 25, 100, 1000];

const COUNTS: [usize; 8] = [0, 1, 2, 3, 7, 100, 1000, 6000];

// How many kinds of values `Stream::value` gives.
const KINDS: u64 = 9;

struct Stream {
    state: u64,
}

impl Stream {
    fn new(seed: u64) -> Stream {
        Stream { state: seed }
    }

    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        mix(self.state)
    }

    // A float in [0, 1).
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 * (1.0 / 9007199254740992.0)
    }

    // A value of one of nine kinds: uniform in [0, 1), uniform in [-1000, 1000), skewed, one of five values, negative,
    // of large magnitude, tiny, whole numbers, and a rising run.
    fn value(&mut self, kind: u64, i: usize) -> f64 {
        let u = self.unit();
        if kind == 0 {
            u
        } else if kind == 1 {
            u * 2000.0 - 1000.0
        } else if kind == 2 {
            u * u * u * u * 1.0e6
        } else if kind == 3 {
            (self.next() % 5) as f64
        } else if kind == 4 {
            -u * 50.0 - 1.0
        } else if kind == 5 {
            if self.next() % 2 == 0 { u * 1.0e300 } else { -u * 1.0e300 }
        } else if kind == 6 {
            u * 1.0e-300
        } else if kind == 7 {
            (self.next() % 1000000) as f64
        } else {
            i as f64 * 0.5
        }
    }
}

fn mix(x: u64) -> u64 {
    let mut z = x;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

fn show(x: f64) -> String {
    if x.is_nan() {
        String::from("nan")
    } else {
        format!("{}", x.to_bits())
    }
}

fn show_some(x: Option<f64>) -> String {
    match x {
        Some(v) => show(v),
        None => String::from("none"),
    }
}

fn values(kind: u64, seed: u64, n: usize) -> Vec<f64> {
    let mut stream = Stream::new(seed);
    let mut out = Vec::new();
    let mut i = 0;
    while i < n {
        out.push(stream.value(kind, i));
        i += 1;
    }
    out
}

fn pushed(max_size: usize, xs: &[f64]) -> Digest {
    let mut digest = Digest::new(max_size);
    let mut i = 0;
    while i < xs.len() {
        digest.push(xs[i]);
        i += 1;
    }
    digest
}

const QS: [f64; 14] = [-1.0, 0.0, 0.001, 0.01, 0.1, 0.25, 0.3333, 0.5, 0.75, 0.9, 0.99, 0.999, 1.0, 2.0];

// What a digest says, without changing it: its fields, its centroids, and its answers.
fn summary(digest: &Digest, probes: &[f64]) -> String {
    let mut line = format!(
        "{} {} {} {} {} {}",
        show(digest.count()),
        show(digest.sum()),
        show_some(digest.min()),
        show_some(digest.max()),
        digest.is_empty(),
        show_some(digest.mean())
    );
    let mut i = 0;
    while i < QS.len() {
        line.push(' ');
        line.push_str(&show_some(digest.quantile(QS[i])));
        i += 1;
    }
    let mut i = 0;
    while i < probes.len() {
        line.push(' ');
        line.push_str(&show_some(digest.rank(probes[i])));
        i += 1;
    }
    line.push_str(&format!(
        " t {} {} {} {}",
        show_some(digest.trimmed(0.0, 1.0)),
        show_some(digest.trimmed(0.1, 0.9)),
        show_some(digest.trimmed(0.25, 0.5)),
        show_some(digest.trimmed(0.5, 0.5))
    ));
    let centroids = digest.centroids();
    line.push_str(&format!(" c {}", centroids.len()));
    if centroids.len() > digest.max_size() {
        line.push_str(" OVER");
    }
    let mut i = 0;
    while i < centroids.len() {
        line.push_str(&format!(" {}:{}", show(centroids[i].0), show(centroids[i].1)));
        i += 1;
    }
    line
}

// The probes of `estimate_rank`: some values of the stream, and the ends.
fn probes(xs: &[f64]) -> Vec<f64> {
    let mut out = Vec::new();
    out.push(-1.0e308);
    out.push(0.0);
    out.push(1.0e308);
    let mut i = 0;
    while i < xs.len() && i < 5 {
        out.push(xs[i * 7 % xs.len()]);
        i += 1;
    }
    out
}

fn sorted(xs: &[f64]) -> Vec<f64> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < xs.len() {
        out.push(xs[i]);
        i += 1;
    }
    // Insertion sort with `total_cmp`, as the crate sorts.
    let mut i = 1;
    while i < out.len() {
        let mut j = i;
        while j > 0 && out[j - 1].total_cmp(&out[j]) == core::cmp::Ordering::Greater {
            out.swap(j - 1, j);
            j -= 1;
        }
        i += 1;
    }
    out
}

pub fn group(number: usize) -> Vec<String> {
    let mut lines = Vec::new();
    if number == 0 {
        // Values pushed one at a time, and the digest read as it stands, then after a flush.
        let mut s = 0;
        while s < SIZES.len() {
            let mut kind = 0;
            while kind < KINDS {
                let mut c = 0;
                while c < COUNTS.len() {
                    let xs = values(kind, 31 * s as u64 + 7 * kind + c as u64, COUNTS[c]);
                    let ps = probes(&xs);
                    let mut digest = pushed(SIZES[s], &xs);
                    let before = summary(&digest, &ps);
                    digest.flush();
                    lines.push(format!("push {} {} {} {} | {}", SIZES[s], kind, COUNTS[c], before, summary(&digest, &ps)));
                    c += 1;
                }
                kind += 1;
            }
            s += 1;
        }
    } else if number == 1 {
        // Values added in runs of several sizes.
        let runs: [usize; 4] = [1, 3, 50, 700];
        let mut s = 0;
        while s < SIZES.len() {
            let mut kind = 0;
            while kind < KINDS {
                let mut r = 0;
                while r < runs.len() {
                    let xs = values(kind, 1000 + 13 * s as u64 + kind + 100 * r as u64, 2100);
                    let mut digest = Digest::new(SIZES[s]);
                    let mut from = 0;
                    while from < xs.len() {
                        let mut to = from + runs[r];
                        if to > xs.len() {
                            to = xs.len();
                        }
                        digest.extend(&xs[from..to]);
                        from = to;
                    }
                    lines.push(format!("extend {} {} {} {}", SIZES[s], kind, runs[r], summary(&digest, &probes(&xs))));
                    r += 1;
                }
                kind += 1;
            }
            s += 1;
        }
    } else if number == 2 || number == 3 {
        // A batch of values merged into a digest, sorted first or not.
        let mut s = 0;
        while s < SIZES.len() {
            let mut kind = 0;
            while kind < KINDS {
                let mut a = 0;
                while a < 4 {
                    let mut b = 0;
                    while b < 5 {
                        let first = values(kind, 2000 + s as u64 + 10 * kind + a as u64, COUNTS[2 * a]);
                        let batch = values((kind + 1) % KINDS, 3000 + s as u64 + kind + 10 * b as u64, COUNTS[b + 2]);
                        let digest = pushed(SIZES[s], &first);
                        let merged = if number == 2 {
                            digest.merge_sorted(sorted(&batch))
                        } else {
                            digest.merge_unsorted(batch.clone())
                        };
                        lines.push(format!(
                            "{} {} {} {} {} {}",
                            NAMES[number],
                            SIZES[s],
                            kind,
                            COUNTS[2 * a],
                            COUNTS[b + 2],
                            summary(&merged, &probes(&batch))
                        ));
                        b += 1;
                    }
                    a += 1;
                }
                kind += 1;
            }
            s += 1;
        }
    } else if number == 4 {
        // Several digests merged, of sizes and counts that differ, some empty.
        let mut s = 0;
        while s < SIZES.len() {
            let mut many = 0;
            while many < 6 {
                let mut kind = 0;
                while kind < KINDS {
                    let mut digests = Vec::new();
                    let mut all = Vec::new();
                    let mut d = 0;
                    while d < many {
                        let n = COUNTS[(d + kind as usize) % COUNTS.len()];
                        let xs = values((kind + d as u64) % KINDS, 4000 + 3 * s as u64 + kind + 50 * d as u64, n);
                        let size = SIZES[(s + d) % SIZES.len()];
                        let mut digest = pushed(size, &xs);
                        if d % 2 == 1 {
                            digest.flush();
                        }
                        digests.push(digest);
                        let mut i = 0;
                        while i < xs.len() {
                            all.push(xs[i]);
                            i += 1;
                        }
                        d += 1;
                    }
                    let merged = Digest::merge_digests(digests);
                    lines.push(format!(
                        "digests {} {} {} {} {}",
                        SIZES[s],
                        many,
                        kind,
                        merged.max_size(),
                        summary(&merged, &probes(&all))
                    ));
                    kind += 1;
                }
                many += 1;
            }
            s += 1;
        }
    } else if number == 5 {
        // Signed zeros, infinities, NaN and the largest floats.
        let specials: [f64; 9] =
            [0.0, -0.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN, f64::MAX, -f64::MAX, f64::MIN_POSITIVE, 5e-324];
        let mut s = 0;
        while s < SIZES.len() {
            let mut a = 0;
            while a < specials.len() {
                let mut b = 0;
                while b < specials.len() {
                    let mut xs = values(0, 5000 + s as u64 + 10 * a as u64 + b as u64, 20);
                    xs.push(specials[a]);
                    xs.push(specials[b]);
                    xs.push(specials[a]);
                    let digest = pushed(SIZES[s], &xs);
                    let only = pushed(SIZES[s], &[specials[a], specials[b]]);
                    let merged = only.merge_unsorted(xs.clone());
                    lines.push(format!(
                        "special {} {} {} {} | {}",
                        SIZES[s],
                        a,
                        b,
                        summary(&digest, &specials),
                        summary(&merged, &specials)
                    ));
                    b += 1;
                }
                a += 1;
            }
            s += 1;
        }
    } else if number == 7 {
        // `Centroid::add` of a sum and a weight, ordinary and odd.
        let xs: [f64; 12] = [0.0, -0.0, 1.0, 2.5, -3.0, 1.0e300, -1.0e-300, 7.0, 0.1, f64::INFINITY, f64::NAN, 1.0e16];
        let mut a = 0;
        while a < xs.len() {
            let mut b = 0;
            while b < xs.len() {
                let mut c = 0;
                while c < xs.len() {
                    let mut d = 0;
                    while d < xs.len() {
                        let r = Digest::centroid_add(xs[a], xs[b], xs[c], xs[d]);
                        lines.push(format!("centroid {} {} {} {} {} {} {}", a, b, c, d, show(r.0), show(r.1), show(r.2)));
                        d += 1;
                    }
                    c += 1;
                }
                b += 1;
            }
            a += 1;
        }
    } else {
        // Many quantiles at once, which the crate answers another way from 16 on, and odd arguments.
        let odd: [f64; 6] = [f64::NAN, -0.0, f64::INFINITY, f64::NEG_INFINITY, 1e-300, 0.9999999999999999];
        let mut s = 0;
        while s < SIZES.len() {
            let mut kind = 0;
            while kind < KINDS {
                let mut c = 0;
                while c < COUNTS.len() {
                    let xs = values(kind, 6000 + s as u64 + 10 * kind + 100 * c as u64, COUNTS[c]);
                    let digest = pushed(SIZES[s], &xs);
                    let mut qs = Vec::new();
                    let mut k = 0;
                    while k < 40 {
                        qs.push(k as f64 / 37.0 - 0.02);
                        k += 1;
                    }
                    let mut k = 0;
                    while k < odd.len() {
                        qs.push(odd[k]);
                        k += 1;
                    }
                    let mut line = format!("queries {} {} {}", SIZES[s], kind, COUNTS[c]);
                    let few = digest.quantiles(&qs[0..10]);
                    let all = digest.quantiles(&qs);
                    let mut k = 0;
                    while k < few.len() {
                        line.push(' ');
                        line.push_str(&show_some(few[k]));
                        k += 1;
                    }
                    line.push_str(" |");
                    let mut k = 0;
                    while k < all.len() {
                        line.push(' ');
                        line.push_str(&show_some(all[k]));
                        k += 1;
                    }
                    line.push_str(" |");
                    let mut k = 0;
                    while k < odd.len() {
                        line.push(' ');
                        line.push_str(&show_some(digest.quantile(odd[k])));
                        line.push(' ');
                        line.push_str(&show_some(digest.rank(odd[k])));
                        line.push(' ');
                        line.push_str(&show_some(digest.trimmed(odd[k], 0.5)));
                        line.push(' ');
                        line.push_str(&show_some(digest.trimmed(0.5, odd[k])));
                        k += 1;
                    }
                    lines.push(line);
                    c += 1;
                }
                kind += 1;
            }
            s += 1;
        }
    }
    lines
}
