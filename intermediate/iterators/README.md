# Rust Iterators

**File:** `src/main.rs`

## What Are Iterators?

Iterators are Rust's **lazy, zero-cost** abstraction for processing sequences of values. An iterator is any type that implements the `Iterator` trait, which requires only one method: `next()`.

```rust
let v = vec![1, 2, 3];
let mut iter = v.iter();
assert_eq!(iter.next(), Some(&1));
assert_eq!(iter.next(), Some(&2));
assert_eq!(iter.next(), Some(&3));
assert_eq!(iter.next(), None);
```

---

## The `Iterator` Trait

```rust
pub trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;

    // Many provided methods (adapters) with default implementations
    fn map<B, F>(self, f: F) -> Map<Self, F> { ... }
    fn filter<P>(self, predicate: P) -> Filter<Self, P> { ... }
    fn collect<B>(self) -> B where B: FromIterator<Self::Item> { ... }
    // ... ~70+ provided methods
}
```

The **associated type** `Item` is the type of element the iterator yields. This design avoids generic parameter noise while retaining full type safety.

---

## Consuming vs Adapting

Iterator methods fall into two categories:

### Consuming Adapters

These **drive the iterator** until it is exhausted, consuming it in the process:

```rust
let nums = vec![1, 2, 3, 4, 5];

let sum: i32 = nums.iter().sum();
let count = nums.iter().count();
let max = nums.iter().max();
let last = nums.iter().last();
let collected: Vec<&i32> = nums.iter().collect();
let any_greater = nums.iter().any(|&x| x > 3);
let all_positive = nums.iter().all(|&x| x > 0);
let found = nums.iter().find(|&&x| x == 3);
```

### Lazy (Iterator) Adapters

These return a **new iterator** and do nothing until consumed:

```rust
let nums = vec![1, 2, 3, 4, 5];
let doubled = nums.iter().map(|x| x * 2);      // nothing computed yet
let evens = nums.iter().filter(|x| *x % 2 == 0); // nothing computed yet

// Computation happens only when we consume:
let result: Vec<i32> = doubled.collect();
```

---

## Lazy Evaluation

Iterators are **lazy** — no work is done until a consuming adapter is called:

```rust
let v = vec![1, 2, 3, 4, 5];

v.iter()
    .map(|x| {
        println!("mapping {}", x);
        x * 2
    })
    .filter(|x| {
        println!("filtering {}", x);
        *x > 5
    });
// Nothing printed! No work done.

// Now the work happens:
let result: Vec<i32> = v.iter()
    .map(|x| x * 2)
    .filter(|x| *x > 5)
    .collect();
```

---

## Performance Characteristics

Iterator chains compile down to **hand-rolled loop equivalent** machine code. The abstractions are **zero-cost** — you pay only for what you use.

```rust
// This iterator chain:
let sum: i32 = (0..1000).filter(|x| x % 2 == 0).map(|x| x * x).sum();

// Compiles to the same as:
let mut sum = 0;
for i in 0..1000 {
    if i % 2 == 0 {
        sum += i * i;
    }
}
```

**Key optimization principles:**
- Each adapter is a struct wrapping the previous iterator.
- The compiler inlines and optimizes across adapter boundaries.
- No heap allocation (unless `collect` into `Vec`).
- No vtable dispatch — monomorphized at compile time.

---

## Common Iterator Adapters

| Adapter | Description | Lazy? |
|---|---|---|
| `map` | Transform each element | Yes |
| `filter` | Keep elements matching a predicate | Yes |
| `filter_map` | Filter and map in one pass | Yes |
| `flat_map` | Map to iterator, then flatten | Yes |
| `take(n)` | Take first n elements | Yes |
| `skip(n)` | Skip first n elements | Yes |
| `chain` | Concatenate two iterators | Yes |
| `zip` | Pair elements from two iterators | Yes |
| `enumerate` | Attach index to each element | Yes |
| `fold` | Accumulate left-to-right | No (consuming) |
| `reduce` | Like fold with first element as initial | No (consuming) |

---

## Custom Iterators

Implement `Iterator` for your own types:

```rust
struct Fibonacci {
    a: u64,
    b: u64,
    max: Option<u64>,
}

impl Fibonacci {
    fn new(max: Option<u64>) -> Self {
        Fibonacci { a: 0, b: 1, max }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let current = self.a;
        self.a = self.b;
        self.b = current + self.b;

        if let Some(max) = self.max {
            if current > max {
                return None;
            }
        }

        Some(current)
    }
}

let fib: Vec<u64> = Fibonacci::new(Some(100)).collect();
assert_eq!(fib, vec![0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89]);
```

### Iterators over Borrowed Data

For collections, implement iteration over `&T`, `&mut T`, and `T` separately:

```rust
struct MyCollection<T>(Vec<T>);

impl<T> IntoIterator for MyCollection<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter { self.0.into_iter() }
}

impl<'a, T> IntoIterator for &'a MyCollection<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter { self.0.iter() }
}
```

---

## Common Patterns

### Chaining for Readability

```rust
let result: Vec<_> = (0..100)
    .filter(|x| x % 2 == 0)
    .map(|x| x * 3)
    .take(10)
    .collect();
```

### Early Returns with `find` / `any` / `all`

```rust
let numbers = vec![1, 3, 5, 7, 9];
let has_even = numbers.iter().any(|x| x % 2 == 0);
assert!(!has_even);
```

### Grouping with `fold`

```rust
let groups = vec!["a", "b", "a", "c", "b", "a"];
let counts = groups.iter().fold(
    std::collections::HashMap::new(),
    |mut acc, s| {
        *acc.entry(s).or_insert(0) += 1;
        acc
    },
);
```

---

## The `itertools` Crate

The [`itertools`](https://docs.rs/itertools) crate provides additional iterator adapters not in std:

```rust
use itertools::Itertools;

let chars = "hello".chars();
let permutations = chars.permutations(2).collect::<Vec<_>>();
// [['h','e'], ['h','l'], ['h','l'], ['e','h'], ...]

let data = vec![1, 1, 2, 2, 2, 3];
let unique = data.into_iter().dedup().collect::<Vec<_>>();
// [1, 2, 3]

let results: Vec<_> = (1..=6).chunks(3).into_iter().collect();
// [[1,2,3], [4,5,6]]
```

Useful itertools adapters: `interleave`, `unique`, `sorted`, `group_by`, `merge`, `pad_using`, `cartesian_product`.

---

## Running

```bash
cargo run -p intermediate-iterators
```
