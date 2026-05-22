// ============================================================================
// Advanced Exercises: Problems with Solutions and Tests
// ============================================================================
//
// Each exercise follows the pattern:
//   1. Problem description (what to implement)
//   2. Implementation (solution)
//   3. Test (verification)
//
// Run with: cargo test -p advanced-exercises

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

// ═══════════════════════════════════════════════════════════════════════════
// Exercise 1: Async Timeout Wrapper
// ═══════════════════════════════════════════════════════════════════════════
//
// Problem: Create a function that wraps an async operation with a timeout.
// If the operation completes in time, return its result.
// If it times out, return a default value.
//
// This is useful for operations that might hang (e.g., network requests
// to an unresponsive server).

/// Wraps an async operation with a timeout, returning a default on timeout.
async fn with_timeout<T: Send + 'static>(
    future: impl std::future::Future<Output = T> + Send + 'static,
    timeout_duration: Duration,
    default: T,
) -> T {
    // tokio::time::timeout races the future against a timer.
    // If the timer completes first, we get Err(Elapsed).
    match tokio::time::timeout(timeout_duration, future).await {
        Ok(result) => result,
        Err(_elapsed) => {
            // The future was cancelled when the timeout fired.
            default
        }
    }
}

#[cfg(test)]
mod test_exercise1 {
    use super::*;

    #[tokio::test]
    async fn test_with_timeout_completes() {
        let result = with_timeout(
            async { 42 },
            Duration::from_secs(1),
            0,
        ).await;
        assert_eq!(result, 42, "Should complete within time");
    }

    #[tokio::test]
    async fn test_with_timeout_expires() {
        let result = with_timeout(
            async {
                tokio::time::sleep(Duration::from_secs(10)).await;
                42
            },
            Duration::from_millis(10),
            0,
        ).await;
        assert_eq!(result, 0, "Should return default on timeout");
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Exercise 2: Thread-Safe Counter
// ═══════════════════════════════════════════════════════════════════════════
//
// Problem: Create a thread-safe counter using Arc<AtomicUsize>.
// Multiple threads should be able to increment it concurrently.
// Provide a get() method for reading the current value.
//
// Hint: Use Ordering::Relaxed for the counter since we only need atomicity,
// not ordering guarantees.

/// A lock-free, thread-safe counter using atomics.
#[derive(Clone)]
struct ThreadSafeCounter {
    value: Arc<AtomicUsize>,
}

impl ThreadSafeCounter {
    fn new() -> Self {
        Self {
            value: Arc::new(AtomicUsize::new(0)),
        }
    }

    /// Atomically increments the counter by 1.
    /// Returns the new value.
    fn increment(&self) -> usize {
        // fetch_add returns the OLD value, so we add 1 for the new value.
        self.value.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Returns the current value (atomically).
    fn get(&self) -> usize {
        self.value.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod test_exercise2 {
    use super::*;
    use std::thread;

    #[test]
    fn test_thread_safe_counter() {
        let counter = ThreadSafeCounter::new();
        let mut handles = Vec::new();

        // Spawn 10 threads, each incrementing 1000 times.
        for _ in 0..10 {
            let c = counter.clone();
            handles.push(thread::spawn(move || {
                for _ in 0..1000 {
                    c.increment();
                }
            }));
        }

        for h in handles {
            h.join().unwrap();
        }

        assert_eq!(counter.get(), 10_000, "All increments should be counted");
        println!("  Counter final value: {} (expected 10000)", counter.get());
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Exercise 3: Channel-Based Pipeline
// ═══════════════════════════════════════════════════════════════════════════
//
// Problem: Create a 3-stage pipeline using channels:
//   Stage 1: Generates numbers 1..=N
//   Stage 2: Doubles each number
//   Stage 3: Prints the result
//
// Each stage runs in its own thread/ task.
// Use std::sync::mpsc or crossbeam channels.

/// Runs a 3-stage pipeline: generate → double → print.
/// Returns the number of items processed.
fn run_pipeline(n: u32) -> u32 {
    // Stage 1 → Stage 2 channel
    let (tx1, rx1) = std::sync::mpsc::channel::<u32>();
    // Stage 2 → Stage 3 channel
    let (tx2, rx2) = std::sync::mpsc::channel::<u32>();

    // Stage 1: Generator
    let stage1 = std::thread::spawn(move || {
        for i in 1..=n {
            tx1.send(i).unwrap();
        }
        // Drop sender to signal end of data.
    });

    // Stage 2: Doubler
    let doubler = std::thread::spawn(move || {
        for val in rx1 {
            tx2.send(val * 2).unwrap();
        }
    });

    // Stage 3: Consumer (this thread)
    let mut count = 0;
    for doubled in rx2 {
        println!("    Pipeline output: {doubled}");
        count += 1;
    }

    stage1.join().unwrap();
    doubler.join().unwrap();
    count
}

#[cfg(test)]
mod test_exercise3 {
    use super::*;

    #[test]
    fn test_pipeline() {
        let count = run_pipeline(5);
        assert_eq!(count, 5, "Should process all 5 items");
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Exercise 4: Simple TCP Echo Client
// ═══════════════════════════════════════════════════════════════════════════
//
// Problem: Create a simple TCP echo client that connects to a server,
// sends a message, and receives the echoed response.
//
// Note: This connects to an existing echo server. Use with tcp_server
// module as the server.

use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;

/// Connects to an echo server, sends a message, and returns the echo.
async fn echo_client(addr: &str, message: &str) -> Result<String, Box<dyn std::error::Error>> {
    // Connect to the server
    let mut stream = TcpStream::connect(addr).await?;

    // Send the message (with newline for line-based protocol)
    stream.write_all(message.as_bytes()).await?;
    stream.write_all(b"\n").await?;
    stream.shutdown().await?; // Signal we're done writing

    // Read the echoed response
    let reader = BufReader::new(&mut stream);
    let mut lines = reader.lines();
    let response = lines
        .next_line()
        .await?
        .unwrap_or_default();

    Ok(response)
}

#[cfg(test)]
mod test_exercise4 {
    use super::*;

    // Note: This test requires an echo server running on localhost:12345.
    // It's marked as ignored by default - run with `cargo test -- --ignored`
    // after starting the tcp_server example.
    #[tokio::test]
    #[ignore]
    async fn test_echo_client() {
        let response = echo_client("127.0.0.1:12345", "Hello, server!")
            .await
            .unwrap();
        assert_eq!(response, "Hello, server!");
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Exercise 5: Custom Serializer for a Custom Type
// ═══════════════════════════════════════════════════════════════════════════
//
// Problem: Implement a custom serialization format for a struct.
// Instead of using serde, implement a simple custom format that
// serializes to a string in the format: "field1:value1,field2:value2"

#[derive(Debug, PartialEq)]
struct Person {
    name: String,
    age: u8,
    email: String,
}

/// Custom serialization: "name:Alice,age:30,email:alice@example.com"
fn serialize_person(person: &Person) -> String {
    format!(
        "name:{},age:{},email:{}",
        person.name, person.age, person.email
    )
}

/// Custom deserialization: parse the serialized format back.
fn deserialize_person(s: &str) -> Option<Person> {
    let mut name = None;
    let mut age = None;
    let mut email = None;

    for part in s.split(',') {
        let mut kv = part.splitn(2, ':');
        let key = kv.next()?;
        let value = kv.next()?;

        match key {
            "name" => name = Some(value.to_string()),
            "age" => age = Some(value.parse::<u8>().ok()?),
            "email" => email = Some(value.to_string()),
            _ => {} // Unknown field, skip
        }
    }

    Some(Person {
        name: name?,
        age: age?,
        email: email?,
    })
}

#[cfg(test)]
mod test_exercise5 {
    use super::*;

    #[test]
    fn test_custom_serializer() {
        let person = Person {
            name: "Alice".into(),
            age: 30,
            email: "alice@example.com".into(),
        };

        let serialized = serialize_person(&person);
        assert_eq!(serialized, "name:Alice,age:30,email:alice@example.com");

        let deserialized = deserialize_person(&serialized).unwrap();
        assert_eq!(person, deserialized);

        println!("  Serialized: {serialized}");
        println!("  Deserialized: {deserialized:?}");
    }

    #[test]
    fn test_custom_serializer_roundtrip() {
        let person = Person {
            name: "Bob".into(),
            age: 25,
            email: "bob@test.com".into(),
        };

        let s = serialize_person(&person);
        let d = deserialize_person(&s).unwrap();
        assert_eq!(person, d);
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Exercise 6: Pin-Based Self-Referential Struct
// ═══════════════════════════════════════════════════════════════════════════
//
// Problem: Create a self-referential struct using Pin.
// The struct owns a String and has a pointer to its bytes.
// This is safe ONLY with Pin (because moving the struct would
// invalidate the internal pointer).
//
// NOTE: This uses unsafe for the initial construction. The Pin
// guarantee ensures no moves after construction.

use std::marker::PhantomPinned;
use std::pin::Pin;

/// A self-referential struct: holds a String and a pointer into it.
/// !Unpin because of PhantomPinned.
struct SelfReferential {
    data: String,
    /// Pointer to `data`'s internal buffer.
    /// This is only valid if the struct is pinned.
    ptr: *const u8,
    /// Prevents Unpin, ensuring Pin guarantees apply.
    _pin: PhantomPinned,
}

impl SelfReferential {
    /// Creates a new SelfReferential.
    /// Returns a Pin<Box<Self>> because the struct must never move.
    fn new(data: String) -> Pin<Box<Self>> {
        let mut sr = Box::pin(SelfReferential {
            ptr: std::ptr::null(),
            data,
            _pin: PhantomPinned,
        });

        // SAFETY: We are initializing the pointer. The struct is pinned
        // (Box::pin), so it will not move. The pointer points into `data`
        // which is owned by the struct.
        let ptr: *const u8 = sr.data.as_ptr();
        unsafe {
            // We use get_unchecked_mut because Self is !Unpin.
            let mut_ref = Pin::as_mut(&mut sr);
            Pin::get_unchecked_mut(mut_ref).ptr = ptr;
        }

        sr
    }

    /// Reads the byte at the given index via the internal pointer.
    fn get_byte(self: Pin<&Self>, index: usize) -> Option<u8> {
        if index < self.data.len() {
            // SAFETY: The struct is pinned, so the pointer is still valid.
            unsafe { Some(*self.ptr.add(index)) }
        } else {
            None
        }
    }

    /// Returns the string representation.
    fn as_str(self: Pin<&Self>) -> &str {
        // SAFETY: We're referencing self.data directly, not via the internal ptr.
        // Since self is pinned, the reference to self.data has the same lifetime
        // as the Pin's inner reference.
        self.get_ref().data.as_str()
    }
}

#[cfg(test)]
mod test_exercise6 {
    use super::*;

    #[test]
    fn test_self_referential() {
        let sr = SelfReferential::new("Hello, world!".into());
        let pinned = sr.as_ref();

        // Verify internal pointer is valid.
        assert_eq!(pinned.get_byte(0), Some(b'H'));
        assert_eq!(pinned.get_byte(7), Some(b'w'));
        assert_eq!(pinned.get_byte(100), None);

        // Verify as_str works.
        assert_eq!(pinned.as_str(), "Hello, world!");

        println!("  SelfReferential data: {}", pinned.as_str());
        println!("  First byte: {:?}", pinned.get_byte(0));
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// Main: Just runs the exercises as standalone (not tests)
// ═══════════════════════════════════════════════════════════════════════════

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    println!("═══ Advanced Exercises ═══");
    println!("Each exercise demonstrates a key Rust concept.");
    println!("Run `cargo test -p advanced-exercises` for full verification.");
    println!();

    // Exercise 1: Timeout
    println!("═══ Exercise 1: Async Timeout Wrapper ═══");
    let result = with_timeout(async { 99 }, Duration::from_secs(1), 0).await;
    println!("  with_timeout completed: {result}");
    let result = with_timeout(
        async {
            tokio::time::sleep(Duration::from_secs(10)).await;
            42
        },
        Duration::from_millis(10),
        -1,
    )
    .await;
    println!("  with_timeout expired: {result} (expected -1)");

    // Exercise 2: Thread-safe counter
    println!();
    println!("═══ Exercise 2: Thread-Safe Counter ═══");
    let counter = ThreadSafeCounter::new();
    let mut handles = Vec::new();
    for _ in 0..10 {
        let c = counter.clone();
        handles.push(std::thread::spawn(move || {
            for _ in 0..1000 {
                c.increment();
            }
        }));
    }
    for h in handles {
        h.join().unwrap();
    }
    println!("  Counter: {} (expected 10000)", counter.get());

    // Exercise 3: Pipeline
    println!();
    println!("═══ Exercise 3: Channel Pipeline ═══");
    let count = run_pipeline(5);
    println!("  Pipeline processed {count} items");

    // Exercise 4: TCP echo client (needs running server)
    println!();
    println!("═══ Exercise 4: TCP Echo Client ═══");
    println!("  To test: start 'cargo run -p advanced-tcp-server' in another terminal,");
    println!("  then run: cargo test -p advanced-exercises -- --ignored");
    println!("  Or connect manually with: nc localhost 12345");

    // Exercise 5: Custom serializer
    println!();
    println!("═══ Exercise 5: Custom Serializer ═══");
    let person = Person {
        name: "Charlie".into(),
        age: 35,
        email: "charlie@example.com".into(),
    };
    let ser = serialize_person(&person);
    let deser = deserialize_person(&ser).unwrap();
    println!("  Original: {person:?}");
    println!("  Serialized: {ser}");
    println!("  Roundtrip: {deser:?}");
    assert_eq!(person, deser);

    // Exercise 6: Pin self-referential
    println!();
    println!("═══ Exercise 6: Pin Self-Referential ═══");
    let sr = SelfReferential::new("Rust Pin!".into());
    println!("  String: {}", Pin::as_ref(&sr).as_str());
    println!("  Byte 5: {:?}", Pin::as_ref(&sr).get_byte(5));

    println!();
    println!("═══ All exercises demonstrated. Run tests for full verification. ═══");
    Ok(())
}
