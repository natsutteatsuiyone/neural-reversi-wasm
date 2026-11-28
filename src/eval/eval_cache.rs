//! Hash table for caching neural network evaluation results.

mod policy;

use std::cell::Cell;

use crate::score::Score;

use self::policy::{EMPTY_ENTRY, WAYS, bucket_count, location, pack, select_way};

/// One cache set. `align(32)` keeps every bucket inside a single 64-byte line.
#[repr(C, align(32))]
struct Bucket {
    entries: [Cell<u64>; WAYS],
}

/// A four-way set-associative cache for neural network evaluation results.
pub struct EvalCache {
    table: Box<[Bucket]>,
    mask: u64,
}

impl EvalCache {
    /// Creates a new cache with `2^size_log2` entries, rounded up to one bucket
    /// when `size_log2` is smaller than a bucket.
    pub fn new(size_log2: u32) -> Self {
        let bucket_count = bucket_count(size_log2);
        let mask = bucket_count as u64 - 1;

        EvalCache {
            table: (0..bucket_count)
                .map(|_| Bucket {
                    entries: [const { Cell::new(EMPTY_ENTRY) }; WAYS],
                })
                .collect(),
            mask,
        }
    }

    /// Returns a cached score or evaluates and stores it on a miss.
    ///
    /// # Panics
    ///
    /// On a miss, panics if the evaluator returns a score outside the inclusive
    /// range between the score sentinels.
    #[inline(always)]
    pub fn get_or_insert_with(&self, key: u64, evaluate: impl FnOnce() -> Score) -> Score {
        let (index, victim_way) = location(key, self.mask);
        // SAFETY: `location()` masks `index` to `0..self.table.len()`.
        let bucket = unsafe { self.table.get_unchecked(index) };

        let entries: [u64; WAYS] = std::array::from_fn(|way| {
            // SAFETY: `way` is bounded by the array length.
            unsafe { bucket.entries.get_unchecked(way) }.get()
        });

        let (cached, way) = select_way(key, &entries, victim_way);
        if let Some(score) = cached {
            return score;
        }

        let score = evaluate();
        // SAFETY: `select_way` returns a way below `WAYS`.
        unsafe { bucket.entries.get_unchecked(way) }.set(pack(key, score));
        score
    }
}
