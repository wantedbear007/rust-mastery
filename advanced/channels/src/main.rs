// ============================================================================
// Rust Channels: Message Passing Between Threads/Tasks
// ============================================================================
//
// Channels are Rust's answer to communicating between threads without shared
// state. The mantra: "Do not communicate by sharing memory; instead, share
// memory by communicating."
//
// ┌─────────────────────────────────────────────────────────────────────┐
// │                      Channel Types                                 │
// ├──────────────┬────────┬────────┬──────────┬────────────────────────┤
// │   Channel    │ #Senders│#Recv  │ Bounded? │        Use Case        │
// ├──────────────┼────────┼────────┼──────────┼────────────────────────┤
// │ std::mpsc    │   N    │   1    │   No     │ Simple sync threads    │
// │ crossbeam    │   N    │   N    │ Both     │ Select, work stealing  │
// │ tokio::mpsc  │   N    │   1    │   Yes    │ Async multi-producer   │
// │ tokio::onesht│   1    │   1    │   No     │ One-shot response      │
// │ tokio::bcst  │   N    │   N    │   Yes    │ Fan-out (pub/sub)      │
// │ tokio::watch │   N    │   N    │   No     │ State observation      │
// └──────────────┴────────┴────────┴──────────┴────────────────────────┘

use std::thread;
use std::time::Duration;

// ═══════════════════════════════════════════════════════════════════════════
// 1. std::sync::mpsc (Multi-Producer, Single-Consumer)
// ═══════════════════════════════════════════════════════════════════════════
// The simplest channel: any number of senders, one receiver, unbounded.

fn demo_std_mpsc() {
    println!();
    println!("═══ std::sync::mpsc ═══");

    let (tx, rx) = std::sync::mpsc::channel::<String>();

    // Spawn 3 sender threads
    let mut senders = Vec::new();
    for id in 0..3 {
        let tx_clone = tx.clone();
        senders.push(thread::spawn(move || {
            for i in 0..3 {
                let msg = format!("Sender {id}: message {i}");
                // send() blocks if the channel is full (unbounded → never blocks).
                // send() returns Err if the receiver has been dropped.
                tx_clone.send(msg).unwrap();
                thread::sleep(Duration::from_millis(10));
            }
        }));
    }

    // Drop the original sender so the channel closes when senders are done.
    drop(tx);

    // Receiver: blocks on recv(), or use try_recv() for non-blocking.
    println!("Receiving messages (std::mpsc):");
    for msg in rx {
        println!("  Got: {msg}");
    }
    println!("  Channel closed (all senders dropped)");

    // try_recv: non-blocking receive.
    let (tx, rx) = std::sync::mpsc::channel();
    tx.send("quick").unwrap();
    // Immediately available.
    match rx.try_recv() {
        Ok(val) => println!("  try_recv: {val} (immediately available)"),
        Err(e) => println!("  try_recv: {e:?}"),
    }
    // Nothing available.
    match rx.try_recv() {
        Ok(_) => unreachable!(),
        Err(std::sync::mpsc::TryRecvError::Empty) => println!("  try_recv: Empty (no message)"),
        Err(std::sync::mpsc::TryRecvError::Disconnected) => println!("  try_recv: Disconnected"),
    }

    for h in senders {
        h.join().unwrap();
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 2. crossbeam Channel (Unbounded, Bounded, Select!)
// ═══════════════════════════════════════════════════════════════════════════
// crossbeam channels are more flexible than std::sync::mpsc:
// - Multiple receivers (broadcast via clone)
// - Bounded and unbounded modes
// - select! macro for waiting on multiple channels
// - No poisoning (like parking_lot)
// - Faster in many cases

fn demo_crossbeam() {
    println!();
    println!("═══ crossbeam Channel ═══");

    // Unbounded channel
    let (unbounded_tx, unbounded_rx) = crossbeam::channel::unbounded::<u32>();

    // Spawn sender
    let sender = thread::spawn(move || {
        for i in 1..=5 {
            unbounded_tx.send(i).unwrap();
            thread::sleep(Duration::from_millis(20));
        }
    });

    // Receive with timeout
    println!("Receiving from unbounded crossbeam channel:");
    loop {
        // recv() blocks, or use recv_timeout() for non-blocking with timeout.
        match unbounded_rx.recv_timeout(Duration::from_millis(50)) {
            Ok(val) => println!("  Got: {val}"),
            Err(crossbeam::channel::RecvTimeoutError::Timeout) => {
                println!("  Timeout waiting - no more messages in time");
                break;
            }
            Err(crossbeam::channel::RecvTimeoutError::Disconnected) => {
                println!("  Channel disconnected");
                break;
            }
        }
    }

    sender.join().unwrap();

    // Bounded channel (capacity 2)
    println!();
    println!("  Bounded channel (capacity 2):");
    let (bounded_tx, bounded_rx) = crossbeam::channel::bounded::<u32>(2);

    // When bounded channel is full, send() BLOCKS until space is available.
    let producer = thread::spawn(move || {
        for i in 1..=6 {
            // send() will block on i=3 and i=5 because the channel is full.
            bounded_tx.send(i).unwrap();
            println!("    Produced: {i}");
        }
    });

    // Slow consumer (demonstrates backpressure)
    thread::sleep(Duration::from_millis(50));
    while let Ok(val) = bounded_rx.try_recv() {
        println!("    Consumed: {val} (slowly...)");
        thread::sleep(Duration::from_millis(30));
    }

    producer.join().unwrap();
    // Drain remaining
    while let Ok(val) = bounded_rx.try_recv() {
        println!("    Consumed (drain): {val}");
    }

    // select! - wait on multiple channels.
    println!();
    println!("  crossbeam::select!:");
    let (tx_a, rx_a) = crossbeam::channel::unbounded::<&str>();
    let (tx_b, rx_b) = crossbeam::channel::unbounded::<&str>();

    thread::spawn(move || {
        thread::sleep(Duration::from_millis(30));
        tx_a.send("from channel A").unwrap();
    });
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        tx_b.send("from channel B").unwrap();
    });

    // Wait for whichever arrives first.
    crossbeam::select! {
        recv(rx_a) -> msg => println!("    Select won: A = {:?}", msg),
        recv(rx_b) -> msg => println!("    Select won: B = {:?}", msg),
        default(Duration::from_millis(100)) => println!("    Select timeout"),
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 3. tokio::sync::mpsc (Async Multi-Producer, Single-Consumer)
// ═══════════════════════════════════════════════════════════════════════════

async fn demo_tokio_mpsc() {
    println!();
    println!("═══ tokio::sync::mpsc (Async) ═══");
    println!("tokio::mpsc is BOUNDED (must specify capacity).");
    println!("This provides BACKPRESSURE - if the consumer is slow,");
    println!("the sender .await will pause until space is available.");

    let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(4);

    // Spawn 3 async producers
    let mut producers = Vec::new();
    for id in 0..3 {
        let tx_clone = tx.clone();
        producers.push(tokio::spawn(async move {
            for i in 0..3 {
                // If channel is full, .await waits (backpressure).
                if tx_clone.send(format!("Producer {id}: msg {i}")).await.is_err() {
                    println!("  Producer {id}: receiver dropped");
                    return;
                }
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        }));
    }

    // Drop original sender
    drop(tx);

    // Consumer
    let mut count = 0;
    while let Some(msg) = rx.recv().await {
        println!("  Consumer got: {msg}");
        count += 1;
    }
    println!("  Total async mpsc messages: {count}");

    for h in producers {
        h.await.unwrap();
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 4. tokio::sync::oneshot (One-Shot Channel)
// ═══════════════════════════════════════════════════════════════════════════
// Exactly ONE message from sender to receiver. Used for request/response
// patterns where you need a single result from a task.

async fn demo_oneshot() {
    println!();
    println!("═══ tokio::sync::oneshot ═══");
    println!("One-shot: exactly ONE value, exactly ONE sender, one receiver.");
    println!("Perfect for request-response patterns.");

    let (tx, rx) = tokio::sync::oneshot::channel::<u32>();

    tokio::spawn(async move {
        // Simulate compute
        tokio::time::sleep(Duration::from_millis(50)).await;
        // Send result. Returns Err if receiver was dropped.
        let _ = tx.send(42);
    });

    // Await the result with a timeout.
    match tokio::time::timeout(Duration::from_millis(200), rx).await {
        Ok(Ok(val)) => println!("  Oneshot received: {val}"),
        Ok(Err(_)) => println!("  Oneshot: sender dropped without sending"),
        Err(_) => println!("  Oneshot: timed out"),
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// 5. tokio::sync::broadcast (Fan-Out / Pub-Sub)
// ═══════════════════════════════════════════════════════════════════════════
// Every message is sent to ALL receivers. Receivers can be added dynamically.
// If a receiver falls behind, it starts losing messages (lagged).

async fn demo_broadcast() {
    println!();
    println!("═══ tokio::sync::broadcast ═══");
    println!("Broadcast: each message goes to ALL receivers.");
    println!("If a receiver is slow, it LAGS and may miss messages.");

    let (tx, mut rx1) = tokio::sync::broadcast::channel::<String>(16);
    let mut rx2 = tx.subscribe(); // Another receiver

    // Spawn two consumers
    let consumer1 = tokio::spawn(async move {
        let mut count = 0;
        loop {
            match rx1.recv().await {
                Ok(msg) => {
                    println!("  Consumer 1 got: {msg}");
                    count += 1;
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    println!("  Consumer 1 lagged by {n} messages!");
                }
            }
        }
        count
    });

    let consumer2 = tokio::spawn(async move {
        let mut count = 0;
        loop {
            match rx2.recv().await {
                Ok(msg) => {
                    println!("  Consumer 2 got: {msg}");
                    count += 1;
                }
                Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                    println!("  Consumer 2 lagged by {n} messages!");
                }
            }
        }
        count
    });

    // Send 5 messages
    for i in 0..5 {
        // send() broadcasts to ALL receivers.
        // If all receivers have dropped, send() returns error.
        tx.send(format!("Broadcast #{i}")).unwrap();
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    // Drop the sender to close the channel.
    drop(tx);

    let count1 = consumer1.await.unwrap();
    let count2 = consumer2.await.unwrap();
    println!("  Consumer 1 received {count1} messages");
    println!("  Consumer 2 received {count2} messages");
}

// ═══════════════════════════════════════════════════════════════════════════
// 6. tokio::sync::watch (State Observation)
// ═══════════════════════════════════════════════════════════════════════════
// Watch channel: one producer broadcasts the LATEST value to many consumers.
// Consumers only see the most recent value (no buffering).

async fn demo_watch() {
    println!();
    println!("═══ tokio::sync::watch ═══");
    println!("Watch: one sender, many receivers, only LATEST value matters.");
    println!("Consumers see the most recent value, not every intermediate.");

    let (tx, mut rx) = tokio::sync::watch::channel("initial");

    let consumer = tokio::spawn(async move {
        // The receiver starts by seeing the current value.
        println!("  Consumer initial: {}", *rx.borrow());

        // Loop: wait for changes.
        while rx.changed().await.is_ok() {
            println!("  Consumer sees change: {}", *rx.borrow());
        }
        println!("  Consumer: sender dropped");
    });

    // Send updates
    tokio::time::sleep(Duration::from_millis(10)).await;
    tx.send("update 1").unwrap();

    tokio::time::sleep(Duration::from_millis(10)).await;
    tx.send("update 2").unwrap();

    // Only the LATEST value matters. If we send many values quickly,
    // the consumer may skip some.
    tx.send("update 3").unwrap();
    tx.send("update 4").unwrap(); // Consumer might see 4 without seeing 3.

    // Drop sender to close
    drop(tx);

    consumer.await.unwrap();
}

// ═══════════════════════════════════════════════════════════════════════════
// 7. Backpressure with Bounded Channels
// ═══════════════════════════════════════════════════════════════════════════
// Backpressure is a mechanism where a slow consumer causes the producer
// to slow down. This prevents unbounded memory growth.

async fn demo_backpressure() {
    println!();
    println!("═══ Backpressure with Bounded Channels ═══");
    println!("Backpressure: a slow consumer forces the producer to wait.");
    println!("This prevents the system from running out of memory.");

    // Small buffer = strong backpressure.
    let (tx, mut rx) = tokio::sync::mpsc::channel::<u32>(2);

    let producer = tokio::spawn(async move {
        let start = std::time::Instant::now();
        for i in 1..=10 {
            // send() .awaits when the channel is full.
            // The producer is PAUSED until the consumer catches up.
            tx.send(i).await.unwrap();
            println!("  Produced {i} (elapsed: {:?})", start.elapsed());
        }
    });

    // Slow consumer: takes 100ms per item.
    let consumer = tokio::spawn(async move {
        while let Some(val) = rx.recv().await {
            tokio::time::sleep(Duration::from_millis(50)).await;
            println!("  Consumed {val} (slowly...)");
        }
    });

    let _ = tokio::join!(producer, consumer);

    println!("  Without backpressure (unbounded), producer would finish fast.");
    println!("  With backpressure, producer is throttled by the consumer.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 8. Closing Channels with `drop`
// ═══════════════════════════════════════════════════════════════════════════
// Dropping the sender(s) closes the channel.
// Dropping the receiver causes sends to return errors.

fn demo_channel_close() {
    println!();
    println!("═══ Closing Channels with drop ═══");

    let (tx, rx) = std::sync::mpsc::channel::<&str>();
    drop(rx); // Drop receiver first.

    // Sender will fail.
    match tx.send("hello") {
        Ok(()) => println!("  Send succeeded (unexpected)"),
        Err(e) => println!("  Send failed (receiver dropped): {e}"),
    }

    // Channel closed by dropping all senders.
    let (tx, rx) = std::sync::mpsc::channel::<u32>();
    drop(tx); // Drop all senders.

    // Receiver sees None (channel closed).
    match rx.recv() {
        Ok(val) => println!("  Received: {val} (unexpected)"),
        Err(e) => println!("  Receiver: channel closed: {e}"),
    }

    println!("  Key: drop(sender) = close; drop(receiver) = send fails.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 9. Patterns: Worker Pool, Pipeline, Fan-Out/Fan-In
// ═══════════════════════════════════════════════════════════════════════════

/// Worker Pool: distribute work across multiple worker threads.
async fn demo_worker_pool() {
    println!();
    println!("═══ Pattern: Worker Pool ═══");
    println!("Distribute work items across a fixed pool of workers.");

    let (tx, rx) = std::sync::mpsc::channel::<u32>();
    let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));

    let num_workers = 4;
    let mut workers = Vec::new();

    for id in 0..num_workers {
        let rx = std::sync::Arc::clone(&rx);
        workers.push(thread::spawn(move || {
            loop {
                let job = {
                    let rx = rx.lock().unwrap();
                    rx.recv()
                };
                match job {
                    Ok(job_id) => {
                        println!("    Worker {id} processing job {job_id}");
                        thread::sleep(Duration::from_millis(20));
                    }
                    Err(_) => {
                        println!("    Worker {id}: channel closed, exiting");
                        break;
                    }
                }
            }
        }));
    }

    // Send 10 jobs
    for job_id in 0..10 {
        tx.send(job_id).unwrap();
    }
    drop(tx); // Close channel, workers will exit.

    for w in workers {
        w.join().unwrap();
    }
}

/// Pipeline: Chain of stages, each connected by a channel.
async fn demo_pipeline() {
    println!();
    println!("═══ Pattern: Pipeline ═══");
    println!("Data flows through stages: Generator → Processor → Output");

    let (tx_stage1, rx_stage1) = std::sync::mpsc::channel::<u32>();
    let (tx_stage2, rx_stage2) = std::sync::mpsc::channel::<String>();

    // Stage 1: Generator (produces numbers)
    let stage1 = thread::spawn(move || {
        for i in 1..=5 {
            tx_stage1.send(i).unwrap();
            thread::sleep(Duration::from_millis(10));
        }
        drop(tx_stage1);
    });

    // Stage 2: Processor (converts numbers to strings)
    let processor = thread::spawn(move || {
        for num in rx_stage1 {
            let result = format!("Number {num} squared is {}", num * num);
            tx_stage2.send(result).unwrap();
        }
        drop(tx_stage2);
    });

    // Stage 3: Consumer (outputs results)
    for result in rx_stage2 {
        println!("    Pipeline output: {result}");
    }

    stage1.join().unwrap();
    processor.join().unwrap();
}

/// Fan-Out / Fan-In: Broadcast work to many workers, then collect results.
async fn demo_fan_out_in() {
    println!();
    println!("═══ Pattern: Fan-Out / Fan-In ═══");

    // Fan-Out: one source → many workers.
    let (work_tx, work_rx) = crossbeam::channel::unbounded::<u32>();
    let (result_tx, result_rx) = crossbeam::channel::unbounded::<String>();

    let num_workers = 3;
    let mut workers = Vec::new();

    for id in 0..num_workers {
        let rx = work_rx.clone();
        let tx = result_tx.clone();
        workers.push(thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                let result = format!("Worker-{id} processed {job}");
                tx.send(result).unwrap();
            }
        }));
    }

    // Drop the extra receiver clones so only workers have them.
    drop(work_rx);
    drop(result_tx); // Drop so the collector below sees EOF.

    // Send work items (Fan-Out)
    for i in 1..=10 {
        work_tx.send(i).unwrap();
    }
    drop(work_tx); // Close work channel → workers exit.

    // Collect results (Fan-In)
    let mut results = Vec::new();
    for result in result_rx {
        results.push(result);
    }

    println!("    Fan-in collected {} results:", results.len());
    for r in &results {
        println!("      {r}");
    }

    for w in workers {
        w.join().unwrap();
    }
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN
// ═══════════════════════════════════════════════════════════════════════════

#[tokio::main]
async fn main() {
    println!("═══ Rust Channels: Message Passing ═══");
    println!("All major channel types and patterns demonstrated.");

    // Synchronous channels
    demo_std_mpsc();
    demo_crossbeam();

    // Async channels (need tokio runtime)
    demo_tokio_mpsc().await;
    demo_oneshot().await;
    demo_broadcast().await;
    demo_watch().await;
    demo_backpressure().await;

    // Channel lifecycle
    demo_channel_close();

    // Patterns
    demo_worker_pool().await;
    demo_pipeline().await;
    demo_fan_out_in().await;

    println!();
    println!("═══ Summary ═══");
    println!("✓ std::sync::mpsc: simple sync, unbounded, one receiver");
    println!("✓ crossbeam: unbounded/bounded, select!, multiple receivers");
    println!("✓ tokio::mpsc: async, bounded (backpressure), multi-producer");
    println!("✓ tokio::oneshot: one value, one-shot request/response");
    println!("✓ tokio::broadcast: fan-out, every message to all receivers");
    println!("✓ tokio::watch: latest value, state observation");
    println!("✓ Backpressure: bounded channels prevent memory growth");
    println!("✓ Patterns: worker pool, pipeline, fan-out/fan-in");
}
