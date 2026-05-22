//! # Collections in Rust
//!
//! Rust's standard library provides several collection types:
//!
//! - **HashMap<K, V>**: hash table (O(1) average lookup)
//! - **HashSet<T>**: hash set (unique elements)
//! - **BTreeMap<K, V>**: sorted map (O(log n) lookup)
//! - **BTreeSet<T>**: sorted set
//! - **VecDeque<T>**: double-ended queue
//! - **LinkedList<T>**: doubly-linked list
//! - **BinaryHeap<T>**: max-heap / priority queue
//!
//! ## When to use each:
//!
//! | Collection   | Order       | Duplicates | Lookup | Use case                |
//! |-------------|-------------|------------|--------|-------------------------|
//! | HashMap     | Unordered   | Unique keys| O(1)   | Key-value cache, lookup |
//! | HashSet     | Unordered   | Unique     | O(1)   | Duplicate removal       |
//! | BTreeMap    | Sorted      | Unique keys| O(log n)| Sorted key iteration    |
//! | BTreeSet    | Sorted      | Unique     | O(log n)| Sorted unique items     |
//! | VecDeque    | Insertion   | Duplicates | O(1) ends| Queue/deque            |
//! | LinkedList  | Insertion   | Duplicates | O(n)   | Rarely needed           |
//! | BinaryHeap  | Priority    | Duplicates | O(1) max| Priority queue          |

use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};

fn main() {
    // ──────────────────────────────────────────────
    // 1. HashMap<K, V>
    // ──────────────────────────────────────────────
    println!("═══ HashMap ═══");

    let mut scores: HashMap<String, u32> = HashMap::new();

    // Insert
    scores.insert(String::from("Alice"), 95);
    scores.insert(String::from("Bob"), 82);
    scores.insert(String::from("Charlie"), 91);
    println!("Initial map: {scores:?}");

    // Get (returns Option<&V>)
    for name in &["Alice", "Dave"] {
        match scores.get(*name) {
            Some(score) => println!("{name}: {score}"),
            None => println!("{name}: not found"),
        }
    }

    // Entry API (idiomatic way to insert or update)
    scores.entry(String::from("Dave")).or_insert(78);
    let bob_score = scores.entry(String::from("Bob")).or_insert(0);
    *bob_score += 5; // Bob gets a bonus
    println!("After entry API: {scores:?}");

    // Remove
    scores.remove("Dave");
    println!("After remove: {scores:?}");

    // Iterate
    for (name, score) in &scores {
        println!("  {name}: {score}");
    }

    // ──────────────────────────────────────────────
    // 2. HashSet<T>
    // ──────────────────────────────────────────────
    println!("\n═══ HashSet ═══");

    let mut set = HashSet::new();

    set.insert("apple");
    set.insert("banana");
    set.insert("orange");
    set.insert("apple"); // Duplicate—no effect
    println!("Set: {set:?}");

    println!("contains 'apple': {}", set.contains("apple"));
    println!("contains 'grape': {}", set.contains("grape"));

    // Set operations
    let set_a: HashSet<_> = [1, 2, 3, 4].iter().copied().collect();
    let set_b: HashSet<_> = [3, 4, 5, 6].iter().copied().collect();

    println!("A: {set_a:?}");
    println!("B: {set_b:?}");
    println!("Union:       {:?}", set_a.union(&set_b).collect::<Vec<_>>());
    println!("Intersection:{:?}", set_a.intersection(&set_b).collect::<Vec<_>>());
    println!("Difference A-B: {:?}", set_a.difference(&set_b).collect::<Vec<_>>());
    println!("Difference B-A: {:?}", set_b.difference(&set_a).collect::<Vec<_>>());
    println!("Symmetric Diff: {:?}", set_a.symmetric_difference(&set_b).collect::<Vec<_>>());

    // ──────────────────────────────────────────────
    // 3. BTreeMap<K, V> (Sorted Map)
    // ──────────────────────────────────────────────
    println!("\n═══ BTreeMap ═══");

    let mut btree = BTreeMap::new();
    btree.insert("c", 3);
    btree.insert("a", 1);
    btree.insert("b", 2);
    println!("BTreeMap (sorted): {btree:?}");

    // Range queries
    for (key, val) in btree.range("a"..="b") {
        println!("  Range a..=b: {key}: {val}");
    }

    // ──────────────────────────────────────────────
    // 4. BTreeSet<T>
    // ──────────────────────────────────────────────
    println!("\n═══ BTreeSet ═══");

    let mut bset = BTreeSet::new();
    bset.insert(5);
    bset.insert(1);
    bset.insert(3);
    bset.insert(4);
    bset.insert(2);
    println!("BTreeSet (sorted): {bset:?}");

    for val in bset.range(2..=4) {
        println!("  Range 2..=4: {val}");
    }

    // ──────────────────────────────────────────────
    // 5. VecDeque<T> (Double-Ended Queue)
    // ──────────────────────────────────────────────
    println!("\n═══ VecDeque ═══");

    let mut deque: VecDeque<i32> = VecDeque::new();

    // Efficient front/back operations (O(1))
    deque.push_back(3);
    deque.push_back(4);
    deque.push_front(2);
    deque.push_front(1);
    println!("VecDeque: {deque:?}");

    if let Some(front) = deque.pop_front() {
        println!("Popped front: {front}");
    }
    if let Some(back) = deque.pop_back() {
        println!("Popped back: {back}");
    }
    println!("Remaining: {deque:?}");

    // Rotate
    let mut d = VecDeque::from([1, 2, 3, 4, 5]);
    d.rotate_left(2);
    println!("Rotate left 2: {d:?}");
    d.rotate_right(1);
    println!("Rotate right 1: {d:?}");

    // Truncate from front
    let mut q = VecDeque::from([10, 20, 30, 40, 50]);
    q.truncate(3);
    println!("Truncate to 3: {q:?}");

    // ──────────────────────────────────────────────
    // 6. LinkedList<T>
    // ──────────────────────────────────────────────
    println!("\n═══ LinkedList (Rarely Used) ═══");

    let mut list = LinkedList::new();
    list.push_back(1);
    list.push_back(2);
    list.push_front(0);
    println!("LinkedList: {list:?}");

    // In Rust, LinkedList is rarely the right choice:
    // - VecDeque is faster for most queue/deque patterns
    // - Vec is faster for almost everything else
    // - Caching and memory locality matter on modern CPUs
    // Use LinkedList only when you need O(1) split/merge
    // or are doing a LOT of insertions in the middle.

    // ──────────────────────────────────────────────
    // 7. BinaryHeap<T> (Max-Heap / Priority Queue)
    // ──────────────────────────────────────────────
    println!("\n═══ BinaryHeap ═══");

    let mut heap = BinaryHeap::new();
    heap.push(5);
    heap.push(1);
    heap.push(10);
    heap.push(3);
    heap.push(8);
    println!("BinaryHeap: {heap:?}");

    // Pop in priority order (largest first)
    println!("Popping in order:");
    while let Some(max) = heap.pop() {
        print!("{max} ");
    }
    println!();

    // For min-heap, use std::cmp::Reverse:
    let mut min_heap = BinaryHeap::new();
    min_heap.push(std::cmp::Reverse(5));
    min_heap.push(std::cmp::Reverse(1));
    min_heap.push(std::cmp::Reverse(10));
    println!("Min-heap (via Reverse) peek: {:?}", min_heap.peek()); // Reverse(1) = smallest

    // Peek (borrows the max)
    if let Some(max) = min_heap.peek() {
        println!("Min-heap peek: {:?}", max.0);
    }

    // ──────────────────────────────────────────────
    // 8. ENTRY API (DETAILED)
    // ──────────────────────────────────────────────
    println!("\n═══ Entry API Details ═══");

    let mut word_counts: HashMap<String, u32> = HashMap::new();
    let text = "the cat in the hat";

    for word in text.split_whitespace() {
        let count = word_counts.entry(word.to_string()).or_insert(0);
        *count += 1;
    }
    println!("Word counts: {word_counts:?}");

    // Entry API provides:
    // - or_insert(value) - insert if absent, return &mut V
    // - or_default()     - insert Default::default()
    // - and_modify(f)    - modify if present

    let mut data: HashMap<&str, Vec<i32>> = HashMap::new();
    data.entry("numbers").or_default().push(1);
    data.entry("numbers").or_default().push(2);
    data.entry("numbers").or_default().push(3);
    println!("Entry or_default: {data:?}");

    // ──────────────────────────────────────────────
    // 9. HASHING AND CUSTOM KEYS
    // ──────────────────────────────────────────────
    println!("\n═══ Custom Hash Keys ═══");

    // To use a custom type as HashMap key, it needs:
    // - Eq + Hash traits

    #[derive(Hash, Eq, PartialEq, Debug)]
    struct Product {
        id: u32,
        name: String,
    }

    let mut inventory: HashMap<Product, u32> = HashMap::new();
    inventory.insert(
        Product { id: 1, name: String::from("Laptop") },
        10,
    );
    inventory.insert(
        Product { id: 2, name: String::from("Phone") },
        25,
    );
    println!("Inventory: {inventory:?}");

    // ──────────────────────────────────────────────
    // 10. SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ HashMap: key-value with O(1) lookup");
    println!("✓ HashSet: unique elements");
    println!("✓ BTreeMap/BTreeSet: sorted order, range queries");
    println!("✓ VecDeque: efficient front/back operations");
    println!("✓ LinkedList: rarely optimal in Rust (use VecDeque instead)");
    println!("✓ BinaryHeap: max-heap / priority queue");
    println!("✓ Entry API: idiomatic insert-or-modify pattern");
    println!("✓ Custom keys need Eq + Hash traits");
}
