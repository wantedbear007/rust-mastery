//! # Vectors in Rust
//!
//! `Vec<T>` is a heap-allocated, growable array. It's the most commonly
//! used collection in Rust.
//!
//! ## Memory Layout:
//!
//! ```text
//! let mut v = Vec::with_capacity(4);
//! v.push(1);
//! v.push(2);
//!
//! Stack (24 bytes)              Heap
//! ┌────────────────┐           ┌──────────────────────┐
//! │ ptr: 0x...     │──────►   │ 1 | 2 | uninit | uninit│
//! │ len: 2         │           └──────────────────────┘
//! │ cap: 4         │
//! └────────────────┘
//!
//! When capacity is exceeded, a new buffer (usually 2x size) is allocated
//! and elements are moved:
//!
//! v.push(3); v.push(4); v.push(5);  // triggers reallocation
//!
//! Before reallocation:            After reallocation:
//! cap: 4                           cap: 8
//! [1, 2, 3, 4]                     [1, 2, 3, 4, 5, uninit, uninit, uninit]
//!        ↑                         ↑ new buffer (old one freed)
//!        old buffer freed
//! ```

fn main() {
    // ──────────────────────────────────────────────
    // 1. CREATING VECTORS
    // ──────────────────────────────────────────────
    println!("═══ Creating Vectors ═══");

    // Vec::new() - empty vector
    let v1: Vec<i32> = Vec::new();
    println!("Vec::new(): len={}, cap={}", v1.len(), v1.capacity());

    // vec![] macro - with initial elements
    let v2 = vec![1, 2, 3, 4, 5];
    println!("vec![]: {v2:?}");

    // vec! with repeat count
    let v3 = vec![0; 5];
    println!("vec![0; 5]: {v3:?}");

    // From iterator:
    let v4: Vec<i32> = (1..=5).collect();
    println!("From range (1..=5): {v4:?}");

    // With capacity:
    let v5: Vec<i32> = Vec::with_capacity(10);
    println!("with_capacity(10): len={}, cap={}", v5.len(), v5.capacity());

    // ──────────────────────────────────────────────
    // 2. ADDING / REMOVING ELEMENTS
    // ──────────────────────────────────────────────
    println!("\n═══ Adding & Removing ═══");

    let mut v = Vec::new();

    // push - add to end
    v.push(10);
    v.push(20);
    v.push(30);
    println!("After push: {v:?}");

    // pop - remove from end
    if let Some(last) = v.pop() {
        println!("Popped: {last}, remaining: {v:?}");
    }

    // insert - insert at index (shifts elements right)
    v.insert(0, 5);
    println!("After insert(0, 5): {v:?}");

    // remove - remove at index (shifts elements left)
    let removed = v.remove(1);
    println!("Removed index 1: {removed}, remaining: {v:?}");

    // Clear all:
    v.clear();
    println!("After clear: {v:?}");

    // ──────────────────────────────────────────────
    // 3. ACCESSING ELEMENTS
    // ──────────────────────────────────────────────
    println!("\n═══ Accessing Elements ═══");

    let v = vec![10, 20, 30, 40, 50];

    // Indexing (panics on out of bounds):
    println!("v[2]: {}", v[2]);

    // get() - safe access (returns Option):
    println!("v.get(2): {:?}", v.get(2));
    println!("v.get(10): {:?}", v.get(10));

    // first / last:
    println!("First: {:?}", v.first());
    println!("Last: {:?}", v.last());

    // ──────────────────────────────────────────────
    // 4. ITERATING
    // ──────────────────────────────────────────────
    println!("\n═══ Iterating ═══");

    let v = vec![1, 2, 3, 4, 5];

    // for loop (by reference):
    println!("for &v[i]:");
    for x in &v {
        print!("{x} ");
    }
    println!();

    // iter() - explicit iterator:
    println!("iter():");
    for x in v.iter() {
        print!("{x} ");
    }
    println!();

    // iter_mut() - mutable iteration:
    let mut nums = vec![1, 2, 3];
    for x in nums.iter_mut() {
        *x *= 10;
    }
    println!("After iter_mut: {nums:?}");

    // into_iter() - consumes the vector:
    let v = vec![10, 20, 30];
    for x in v {
        print!("{x} "); // v is consumed
    }
    println!();
    // println!("{v:?}"); // ERROR: v was moved

    // ──────────────────────────────────────────────
    // 5. CAPACITY AND REALLOCATION
    // ──────────────────────────────────────────────
    println!("\n═══ Capacity & Reallocation ═══");

    let mut v = Vec::with_capacity(4);
    println!("Initial: len={}, cap={}", v.len(), v.capacity());

    for i in 0..8 {
        v.push(i);
        println!("After push({i}): len={}, cap={}", v.len(), v.capacity());
        // When cap is exceeded, Rust typically doubles it
    }

    // Manual capacity management:
    v.shrink_to_fit();
    println!("After shrink_to_fit: len={}, cap={}", v.len(), v.capacity());

    v.reserve(100);
    println!("After reserve(100): len={}, cap={}", v.len(), v.capacity());

    // ──────────────────────────────────────────────
    // 6. COMMON PATTERNS
    // ──────────────────────────────────────────────
    println!("\n═══ Common Patterns ═══");

    // Drain: removes elements but keeps the vector
    let mut v = vec![1, 2, 3, 4, 5];
    let drained: Vec<i32> = v.drain(1..3).collect();
    println!("Drained: {drained:?}, remaining: {v:?}");

    // Retain: keep elements matching a predicate
    let mut v = vec![1, 2, 3, 4, 5, 6];
    v.retain(|&x| x % 2 == 0);
    println!("After retain (evens): {v:?}");

    // Dedup: remove consecutive duplicates
    let mut v = vec![1, 1, 2, 2, 2, 3, 1, 1];
    v.dedup();
    println!("After dedup: {v:?}"); // [1, 2, 3, 1] (only consecutive removed)

    // Sort:
    let mut v = vec![5, 3, 1, 4, 2];
    v.sort();
    println!("After sort: {v:?}");

    // Sort in reverse:
    v.reverse();
    println!("After reverse: {v:?}");

    // Map/filter with iterators:
    let v = vec![1, 2, 3, 4, 5];
    let doubled: Vec<i32> = v.iter().map(|x| x * 2).collect();
    println!("Map (x2): {doubled:?}");

    let evens: Vec<&i32> = v.iter().filter(|&&x| x % 2 == 0).collect();
    println!("Filter (evens): {evens:?}");

    // ──────────────────────────────────────────────
    // 7. VEC VS ARRAY
    // ──────────────────────────────────────────────
    println!("\n═══ Vec vs Array ═══");

    let array: [i32; 3] = [1, 2, 3];        // Fixed size, stack
    let vector: Vec<i32> = vec![1, 2, 3];   // Dynamic size, heap

    println!("Array (stack): {array:?}, size: {} bytes", std::mem::size_of_val(&array));
    println!("Vec (heap): {vector:?}, size: {} bytes", std::mem::size_of::<Vec<i32>>());

    // Vec can change size; array cannot:
    // array.push(4); // COMPILE ERROR: arrays don't have push

    // Array is Copy (if elements are Copy); Vec is not:
    let arr2 = array;  // Copy
    println!("Array copied: {arr2:?}");

    // ──────────────────────────────────────────────
    // 8. Vec<Vec<T>> (nested vectors)
    // ──────────────────────────────────────────────
    println!("\n═══ Nested Vectors ═══");

    let matrix: Vec<Vec<i32>> = vec![
        vec![1, 2, 3],
        vec![4, 5, 6],
        vec![7, 8, 9],
    ];
    println!("Matrix: {matrix:?}");
    println!("Element [1][1]: {}", matrix[1][1]);

    // ──────────────────────────────────────────────
    // 9. CONVERSIONS
    // ──────────────────────────────────────────────
    println!("\n═══ Conversions ═══");

    // Vec -> array (via try_into):
    let v: Vec<i32> = vec![1, 2, 3];
    let arr_result: Result<[i32; 3], _> = v.try_into();
    if let Ok(arr) = arr_result {
        println!("Vec converted to array: {arr:?}");
    }

    // &Vec -> &[i32] (auto-deref):
    let v = vec![1, 2, 3];
    let slice: &[i32] = &v;
    println!("As slice: {slice:?}");

    // ──────────────────────────────────────────────
    // 10. SUMMARY
    // ──────────────────────────────────────────────
    println!("\n═══ Summary ═══");
    println!("✓ Vec::new(), vec![], Vec::with_capacity(n)");
    println!("✓ push/pop (end), insert/remove (anywhere)");
    println!("✓ Access: [index] (panics), .get() (safe), .first(), .last()");
    println!("✓ Iterate: for x in &v, .iter(), .iter_mut(), .into_iter()");
    println!("✓ Capacity grows exponentially (usually 2x)");
    println!("✓ Common ops: sort, reverse, dedup, retain, drain");
    println!("✓ Vec vs Array: heap vs stack, dynamic vs fixed");
    println!("✓ Conversion: &Vec auto-derefs to &[T]");
}
