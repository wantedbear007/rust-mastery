# Beginner Exercises

**File: `src/main.rs`** | Run: `cargo run -p beginner-exercises`

## Overview

Eight exercises covering core Rust concepts. Each exercise includes:
1. A problem description
2. A function signature (the API you need to implement)
3. Tests that verify correctness
4. A complete solution

## Exercise List

### 1. Fibonacci Sequence
**Concepts:** Variables, loops, integer types
```
fib(0) = 0, fib(1) = 1, fib(n) = fib(n-1) + fib(n-2)
Implement an iterative solution.
```

### 2. String Reversal
**Concepts:** Ownership, strings, iterators
```
Reverse the characters in a string.
"hello" → "olleh"
```

### 3. Find Maximum
**Concepts:** Ownership, borrowing, slices, Option
```
Find the largest value in a slice of i32.
Return None for empty slices.
```

### 4. Rectangle Struct
**Concepts:** Structs, methods, associated functions, Display trait
```
Create a Rectangle with area(), perimeter(), is_square()
and an associated function square(size).
```

### 5. Safe Division
**Concepts:** Option, pattern matching
```
Return Some(a / b) or None when b is 0.
```

### 6. Parse and Double
**Concepts:** Result, error handling, parse
```
Parse a string as i32, double it, return Result<i32, String>.
```

### 7. Word Count
**Concepts:** HashMap, Entry API, iterators
```
Count word frequencies in a string.
Return HashMap<String, u32>.
```

### 8. Traffic Light
**Concepts:** Enums, pattern matching, Display trait, methods
```
Define TrafficLight with Red/Yellow/Green.
Each variant has an action() method.
```

## Running Tests

The exercises include inline tests that run when you execute `main()`:

```bash
cargo run -p beginner-exercises
```

Look for the "Running Tests" section at the end of the output.

## Tips

- Start with the function signature and make the tests pass
- Each exercise is independent—solve them in any order
- The solutions are already provided; study them and try rewriting from scratch
- For extra practice, try implementing alternative solutions (e.g., recursive fibonacci)
