// ============================================================================
// INTERMEDIATE: Iterators Deep Dive
// ============================================================================
//
// Iterators are Rust's zero-cost abstraction for sequence processing. They
// are lazy — no work is done until a consuming adapter is called.
//
// Key traits:
//   - Iterator: yields items via next() -> Option<Self::Item>
//   - IntoIterator: converts a type into an iterator
//
// Categories:
//   - Consuming adapters: collect, sum, count, fold, reduce, any, all
//   - Lazy adapters: map, filter, take, skip, zip, enumerate, chain,
//     flatten, flat_map, inspect
//   - itertools extensions: sorted, unique, join, group_by, interleave
// ============================================================================

use itertools::Itertools;
use std::collections::HashMap;

// ============================================================================
// 1. Iterator Trait and Manual next()
// ============================================================================

/// Demonstrates manual iteration using `next()`.
pub fn manual_next_demo() {
    println!("=== 1. Manual Iterator with next() ===");

    let numbers = vec![10, 20, 30, 40, 50];
    let mut iter = numbers.iter();

    // Manually calling next() — what `for` loops desugar to.
    println!("  Manual calls to next():");
    while let Some(val) = iter.next() {
        println!("    Got: {}", val);
    }

    // After exhaustion, next() returns None.
    assert_eq!(iter.next(), None);
    println!("  After exhaustion: next() = None");
}

// ============================================================================
// 2. Consuming Adapters
// ============================================================================

/// Consuming adapters call `next` repeatedly until `None`, consuming the
/// iterator in the process.
pub fn consuming_adapters_demo() {
    println!("\n=== 2. Consuming Adapters ===");

    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // collect — transforms an iterator into a collection.
    let doubled: Vec<i32> = numbers.iter().map(|x| x * 2).collect();
    println!("  collect: {:?}", doubled);

    // sum — sums all elements (requires Sum trait).
    let sum: i32 = numbers.iter().sum();
    println!("  sum: {}", sum);

    // count — counts the number of elements.
    let count = numbers.iter().count();
    println!("  count: {}", count);

    // fold — general-purpose reduction with initial value.
    let product = numbers.iter().fold(1, |acc, x| acc * x);
    println!("  fold (product): {}", product);

    // reduce — like fold but uses first element as initial value.
    let max = numbers.iter().copied().reduce(|a, b| a.max(b));
    println!("  reduce (max): {:?}", max);

    // any — returns true if any element satisfies the predicate.
    let has_even = numbers.iter().any(|&x| x % 2 == 0);
    println!("  any (even): {}", has_even);

    // all — returns true if ALL elements satisfy the predicate.
    let all_positive = numbers.iter().all(|&x| x > 0);
    println!("  all (positive): {}", all_positive);

    // for_each — applies a closure to each element (side effects only).
    print!("  for_each: ");
    numbers.iter().for_each(|x| print!("{} ", x));
    println!();

    // position — finds index of first matching element.
    let pos = numbers.iter().position(|&x| x == 7);
    println!("  position of 7: {:?}", pos);

    // nth — returns the nth element (zero-indexed).
    let third = numbers.iter().nth(2);
    println!("  nth(2): {:?}", third);
}

// ============================================================================
// 3. Lazy (Iterator) Adapters
// ============================================================================

/// Lazy adapters transform one iterator into another. They do nothing
/// until a consuming adapter is called.
pub fn lazy_adapters_demo() {
    println!("\n=== 3. Lazy Adapters ===");

    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    // map — transforms each element.
    let squares: Vec<i32> = numbers.iter().map(|x| x * x).collect();
    println!("  map (squares): {:?}", squares);

    // filter — keeps elements matching a predicate.
    let evens: Vec<&i32> = numbers.iter().filter(|&&x| x % 2 == 0).collect();
    println!("  filter (evens): {:?}", evens);

    // take — yields only the first N elements.
    let first_three: Vec<&i32> = numbers.iter().take(3).collect();
    println!("  take(3): {:?}", first_three);

    // skip — skips the first N elements.
    let after_five: Vec<&i32> = numbers.iter().skip(5).collect();
    println!("  skip(5): {:?}", after_five);

    // zip — pairs elements from two iterators.
    let letters = ['a', 'b', 'c', 'd', 'e'];
    let zipped: Vec<(&i32, &char)> = numbers.iter().take(5).zip(letters.iter()).collect();
    println!("  zip: {:?}", zipped);

    // enumerate — adds an index to each element.
    let enumerated: Vec<(usize, &i32)> = numbers.iter().take(5).enumerate().collect();
    println!("  enumerate: {:?}", enumerated);

    // chain — concatenates two iterators.
    let first = vec![1, 2, 3];
    let second = vec![4, 5, 6];
    let chained: Vec<i32> = first.iter().chain(second.iter()).copied().collect();
    println!("  chain: {:?}", chained);

    // flatten — flattens nested iterators (one level).
    let nested = vec![vec![1, 2], vec![3, 4, 5], vec![6]];
    let flat: Vec<i32> = nested.iter().flatten().copied().collect();
    println!("  flatten: {:?}", flat);

    // flat_map — map + flatten in one step.
    let words = vec!["hello", "world"];
    let chars: Vec<char> = words.iter().flat_map(|s| s.chars()).collect();
    println!("  flat_map: {:?}", chars);

    // inspect — for debugging: calls a closure with a reference to each
    // element as it passes through the pipeline.
    let inspected: Vec<i32> = numbers
        .iter()
        .inspect(|&x| println!("    inspect: about to process {}", x))
        .take(3)
        .map(|x| x * 10)
        .collect();
    println!("  inspect result: {:?}", inspected);

    // filter_map — filter + map in one step (returns Option).
    let texts = vec!["1", "two", "3", "four", "5"];
    let parsed: Vec<i32> = texts.iter().filter_map(|s| s.parse().ok()).collect();
    println!("  filter_map: {:?}", parsed);

    // cycle — endlessly repeats the iterator.
    let cycled: Vec<i32> = numbers.iter().take(5).copied().cycle().take(12).collect();
    println!("  cycle (12 elements): {:?}", cycled);
}

// ============================================================================
// 4. Custom Iterator
// ============================================================================

/// A custom iterator that yields powers of 2 up to a limit.
pub struct PowersOfTwo {
    current: u64,
    limit: u64,
}

impl PowersOfTwo {
    pub fn new(limit: u64) -> Self {
        PowersOfTwo { current: 1, limit }
    }
}

impl Iterator for PowersOfTwo {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current > self.limit {
            return None;
        }
        let result = self.current;
        // Compute the next power: multiply by 2, but guard against overflow.
        self.current = self.current.saturating_mul(2);
        Some(result)
    }
}

pub fn custom_iterator_demo() {
    println!("\n=== 4. Custom Iterator ===");

    let powers: Vec<u64> = PowersOfTwo::new(100).collect();
    println!("  PowersOfTwo up to 100: {:?}", powers);
}

// ============================================================================
// 5. IntoIterator Trait
// ============================================================================

/// `IntoIterator` defines how a type is converted into an iterator.
/// A `for` loop desugars to `IntoIterator::into_iter(...)`.
pub fn into_iterator_demo() {
    println!("\n=== 5. IntoIterator Trait ===");

    // Vec<T> implements IntoIterator (consumes the Vec).
    let v = vec![1, 2, 3];
    let mut iter = v.into_iter(); // consumes v
    assert_eq!(iter.next(), Some(1));
    assert_eq!(iter.next(), Some(2));
    assert_eq!(iter.next(), Some(3));
    assert_eq!(iter.next(), None);
    // println!("{:?}", v); // ERROR: v was moved

    // &Vec<T> implements IntoIterator (borrows).
    let v2 = vec![4, 5, 6];
    for x in &v2 {
        // x: &i32
        print!("{} ", x);
    }
    println!("  (v2 still usable: {:?})", v2);

    // Custom type implementing IntoIterator.
    struct Range {
        start: i32,
        end: i32,
    }

    impl IntoIterator for Range {
        type Item = i32;
        type IntoIter = RangeIter;

        fn into_iter(self) -> Self::IntoIter {
            RangeIter {
                current: self.start,
                end: self.end,
            }
        }
    }

    struct RangeIter {
        current: i32,
        end: i32,
    }

    impl Iterator for RangeIter {
        type Item = i32;
        fn next(&mut self) -> Option<i32> {
            if self.current >= self.end {
                return None;
            }
            let val = self.current;
            self.current += 1;
            Some(val)
        }
    }

    let range = Range { start: 0, end: 5 };
    let range_vec: Vec<i32> = range.into_iter().collect();
    println!("  Custom IntoIterator range: {:?}", range_vec);
}

// ============================================================================
// 6. itertools Examples
// ============================================================================

/// Using the `itertools` crate for additional iterator adapters.
pub fn itertools_demo() {
    println!("\n=== 6. itertools Crate ===");

    let data = vec![3, 1, 4, 1, 5, 9, 2, 6, 5, 3, 5];

    // sorted — returns a sorted Vec (consuming).
    let sorted = data.iter().sorted();
    println!("  sorted: {:?}", sorted);

    // unique — removes consecutive duplicates (more efficient than dedup).
    let unique: Vec<i32> = data.iter().unique().copied().collect();
    println!("  unique: {:?}", unique);

    // join — concatenates string representations with a separator.
    let joined = data.iter().join(", ");
    println!("  join: \"{}\"", joined);

    // group_by — groups consecutive equal elements.
    let groups = data.iter().sorted().chunk_by(|&&x| x % 2 == 0);
    println!("  chunk_by (even/odd):");
    for (is_even, group) in &groups {
        println!("    {}: {:?}", if is_even { "even" } else { "odd" }, group.collect::<Vec<_>>());
    }

    // interleave — alternates elements from two iterators.
    let a = vec![1, 2, 3];
    let b = vec![10, 20, 30, 40];
    let interleaved: Vec<i32> = a.iter().interleave(b.iter()).copied().collect();
    println!("  interleave: {:?}", interleaved);

    // zip_eq — like zip but panics if lengths differ (debug builds).
    let names = vec!["Alice", "Bob", "Carol"];
    let scores = vec![95, 82, 73];

    println!("  zip_eq: {:?}", names.iter().zip_eq(scores.iter()).collect::<Vec<_>>());

    // coalesce — merges adjacent elements with a custom function.
    let coalesced: Vec<i32> = data
        .iter()
        .copied()
        .sorted()
        .coalesce(|a, b| {
            if (a - b).abs() <= 1 {
                Ok(a + b)
            } else {
                Err((a, b))
            }
        })
        .collect();
    println!("  coalesce: {:?}", coalesced);

    // counts — returns a HashMap of element frequencies.
    let counts: HashMap<i32, usize> = data.iter().copied().counts();
    println!("  counts: {:?}", counts);

    // positions — find all positions matching a predicate.
    let positions: Vec<usize> = data.iter().positions(|x| *x == 5).collect();
    println!("  positions of 5: {:?}", positions);
}

// ============================================================================
// 7. Performance Notes
// ============================================================================

/// Iterators are zero-cost: they compile to roughly the same assembly as
/// hand-written loops. The compiler inlines and optimizes the pipeline.
pub fn performance_notes() {
    println!("\n=== 7. Performance: Zero-Cost Iterators ===");

    // This pipeline:
    let result: i32 = (0..1_000_000)
        .filter(|x| x % 2 == 0)
        .map(|x| x * x)
        .take(100)
        .sum();

    // Compiles to the same assembly as a hand-written loop:
    //   let mut sum = 0;
    //   let mut count = 0;
    //   for i in 0..1_000_000 {
    //       if count >= 100 { break; }
    //       if i % 2 == 0 {
    //           sum += i * i;
    //           count += 1;
    //       }
    //   }
    println!("  Result (zero-cost pipeline): {}", result);

    // Lazy evaluation: the pipeline is NOT evaluated until `sum()` is
    // called. Adapters like `filter` and `map` return new iterator types
    // that only store the closure.

    println!("  Iterator types are zero-sized when no captures needed:");
    let _empty_iter = 0..0;
    println!("    std::mem::size_of::<Range<i32>>() = {} bytes",
             std::mem::size_of::<std::ops::Range<i32>>());
}

// ============================================================================
// MAIN
// ============================================================================

fn main() {
    println!("============================================================");
    println!("  INTERMEDIATE: Iterators Deep Dive");
    println!("============================================================");

    manual_next_demo();
    consuming_adapters_demo();
    lazy_adapters_demo();
    custom_iterator_demo();
    into_iterator_demo();
    itertools_demo();
    performance_notes();

    println!("\n============================================================");
    println!("  All iterator demonstrations completed.");
    println!("============================================================");
}
