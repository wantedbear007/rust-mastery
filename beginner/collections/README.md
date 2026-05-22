# Collections

**File: `src/main.rs`** | Run: `cargo run -p beginner-collections`

## Learning Objectives

- Use `HashMap` for key-value storage with Entry API
- Use `HashSet` for unique elements and set operations
- Use `BTreeMap`/`BTreeSet` for sorted data and range queries
- Use `VecDeque` for efficient double-ended queue operations
- Understand when `LinkedList` is (rarely) appropriate
- Use `BinaryHeap` as a max-heap / priority queue
- Implement custom hash keys with `Eq + Hash`

## Collection Quick Reference

| Collection    | Order      | Lookup   | Memory  | Use Case                  |
|---------------|------------|----------|---------|---------------------------|
| `HashMap`     | Unordered  | O(1) avg | Medium  | Key-value cache           |
| `HashSet`     | Unordered  | O(1) avg | Medium  | Dedup, set ops            |
| `BTreeMap`    | Sorted     | O(log n) | Low     | Sorted keys, range query  |
| `BTreeSet`    | Sorted     | O(log n) | Low     | Sorted unique items       |
| `VecDeque`    | Insertion  | O(1) ends| Medium  | Queue/deque               |
| `LinkedList`  | Insertion  | O(n)     | High    | Rarely needed             |
| `BinaryHeap`  | Priority   | O(1) max | Medium  | Priority queue            |

## Entry API (HashMap)

The idiomatic way to insert or update values:

```rust
let count = map.entry(key).or_insert(0);
*count += 1;

// Also:
map.entry(key).or_default().push(value);
map.entry(key).and_modify(|v| *v += 1).or_insert(1);
```

## Set Operations (HashSet)

```rust
a.union(&b)              // elements in a OR b
a.intersection(&b)       // elements in a AND b
a.difference(&b)         // elements in a but NOT b
a.symmetric_difference(&b) // elements in a or b but not both
```

## Custom Hash Keys

```rust
#[derive(Hash, Eq, PartialEq)]
struct Product { id: u32, name: String }

let mut map: HashMap<Product, u32> = HashMap::new();
```

## Common Pitfalls

- ❌ Using `LinkedList` when `VecDeque` would be faster
- ❌ Forgetting that HashMap iteration order is unpredictable
- ❌ Inserting without the Entry API (causes extra lookups)
- ❌ Not deriving both `Eq` and `Hash` for custom keys
- ✅ Use Entry API for insert-or-modify patterns
