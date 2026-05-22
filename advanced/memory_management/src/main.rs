// ============================================================================
// Memory Management in Rust: Layout, Allocation, Arenas, and More
// ============================================================================
//
// Rust gives you fine-grained control over memory without a garbage collector.
// Understanding memory layout, alignment, allocation strategies, and when to
// use stack vs heap is crucial for writing performant Rust.
//
// Memory Layout:
//
//   ┌──────────────────────────────┐  ← Stack grows downward
//   │      Stack (per-thread)       │
//   │  ┌─────────────────────────┐  │
//   │  │ frames: local vars,     │  │
//   │  │ return addresses        │  │
//   │  │ LIFO, fast (~1 cycle)   │  │
//   │  └─────────────────────────┘  │
//   ├──────────────────────────────┤
//   │      Heap (global)            │
//   │  ┌─────────────────────────┐  │
//   │  │ Box, Vec, String, etc.  │  │
//   │  │ Alloc: malloc/new       │  │
//   │  │ Slower (allocator lock) │  │
//   │  └─────────────────────────┘  │
//   ├──────────────────────────────┤
//   │     Static/Constant           │
//   │  ┌─────────────────────────┐  │
//   │  │ Compiled into binary    │  │
//   │  │ Read-only or mutable    │  │
//   │  └─────────────────────────┘  │
//   └──────────────────────────────┘

use std::alloc::{self, Layout};
use std::mem::{align_of, size_of};

// ═══════════════════════════════════════════════════════════════════════════
// 1. Memory Layout: size_of and align_of
// ═══════════════════════════════════════════════════════════════════════════
// Every Rust type has:
//   - size_of::<T>(): total bytes occupied (includes padding)
//   - align_of::<T>(): alignment requirement (address must be multiple of this)

// A packed struct without alignment padding.
#[repr(C)] // C layout: fields in declaration order
struct PointC {
    x: u8,    // 1 byte
              // 3 bytes padding (to align y to 4)
    y: u32,   // 4 bytes
              // Total: 8 bytes
}

#[repr(C)]
struct Mixed {
    a: u8,    // 1 byte
              // 7 bytes padding (to align b to 8)
    b: u64,   // 8 bytes
    c: u8,    // 1 byte
              // 7 bytes padding (to align total to 8)
              // Total: 24 bytes!
}

// Optimized: reorder fields to minimize padding.
#[repr(C)]
struct MixedOptimized {
    b: u64,   // 8 bytes
    a: u8,    // 1 byte
    c: u8,    // 1 byte
              // 6 bytes padding (to align total to 8)
              // Total: 16 bytes!
}

fn demo_memory_layout() {
    println!();
    println!("═══ Memory Layout: size_of and align_of ═══");
    println!();

    // Primitive sizes
    println!("Primitive sizes:");
    println!("  u8:   {} bytes, align {}", size_of::<u8>(), align_of::<u8>());
    println!("  u16:  {} bytes, align {}", size_of::<u16>(), align_of::<u16>());
    println!("  u32:  {} bytes, align {}", size_of::<u32>(), align_of::<u32>());
    println!("  u64:  {} bytes, align {}", size_of::<u64>(), align_of::<u64>());
    println!("  f64:  {} bytes, align {}", size_of::<f64>(), align_of::<f64>());
    println!("  bool: {} bytes, align {}", size_of::<bool>(), align_of::<bool>());
    println!("  &T:   {} bytes, align {}", size_of::<&u8>(), align_of::<&u8>());
    println!("  () : {} bytes, align {}", size_of::<()>(), align_of::<()>());

    // Struct sizes (demonstrating padding)
    println!();
    println!("Struct sizes (repr(C)):");
    println!("  PointC (u8, u32):            {} bytes (y must align to 4)", size_of::<PointC>());
    println!("  Mixed (u8, u64, u8):         {} bytes (lots of padding!)", size_of::<Mixed>());
    println!("  MixedOptimized (u64, u8, u8): {} bytes (reordered!)", size_of::<MixedOptimized>());

    // The Rust default (repr(Rust)) may reorder fields to minimize padding.
    println!();
    println!("Rust default layout (may reorder):");
    #[allow(dead_code)]
    struct RustPoint {
        x: u8,
        y: u32,
    }
    println!("  RustPoint (u8, u32): {} bytes (Rust may reorder)", size_of::<RustPoint>());
}

// ═══════════════════════════════════════════════════════════════════════════
// 2. Vec Capacity Management
// ═══════════════════════════════════════════════════════════════════════════
// Vec's capacity management follows a specific growth strategy to amortize
// the cost of reallocation. Understanding this is key to writing efficient code.

fn demo_vec_capacity() {
    println!();
    println!("═══ Vec Capacity Management ═══");
    println!("Vec doubles capacity by default to amortize reallocation costs.");
    println!("You can pre-allocate with Vec::with_capacity() to avoid reallocs.");
    println!();

    // Default growth
    let mut v = Vec::new();
    println!("  Growth pattern (no pre-allocation):");
    for i in 0..16 {
        v.push(i);
        let cap = v.capacity();
        if cap.is_power_of_two() || cap == 1 {
            println!("    After push {i:2}: len={}, cap={}", v.len(), cap);
        }
    }

    // Pre-allocated
    let mut v = Vec::with_capacity(16);
    println!("  With pre-allocation (cap=16):");
    for i in 0..16 {
        v.push(i);
        if v.capacity() == v.len() {
            println!("    After push {i:2}: len={}, cap={} (FULL)", v.len(), v.capacity());
        }
    }
    println!("    No reallocations during the 16 pushes!");

    // Shrink to fit
    let mut v: Vec<u32> = (0..100).collect();
    v.clear();
    println!("  After clear: len={}, cap={}", v.len(), v.capacity());
    v.shrink_to_fit();
    println!("  After shrink_to_fit: len={}, cap={}", v.len(), v.capacity());

    println!();
    println!("  Best practices:");
    println!("    ✓ Use Vec::with_capacity(n) when you know the size");
    println!("    ✓ Use Vec::reserve(n) to grow incrementally");
    println!("    ✓ Use shrink_to_fit() when done adding and memory matters");
    println!("    ✓ Vec's growth is exponential (1, 2, 4, 8, 16,...)");
}

// ═══════════════════════════════════════════════════════════════════════════
// 3. Custom Allocator Concept (using std::alloc)
// ═══════════════════════════════════════════════════════════════════════════
// Rust exposes the global allocator via std::alloc. You can plug in
// custom allocators (jemalloc, mimalloc) or build your own.
//
// Here we demonstrate the raw allocation API for understanding.

fn demo_custom_allocator_concept() {
    println!();
    println!("═══ Custom Allocator Concept ═══");
    println!("std::alloc provides raw memory allocation (like malloc/free).");
    println!("Normally you use Box, Vec, etc. which call this internally.");
    println!();

    // Allocate memory for 4 u32 values.
    let layout = Layout::array::<u32>(4).unwrap();
    println!("  Layout: size={}, align={}", layout.size(), layout.align());

    // SAFETY: We must ensure proper deallocation.
    unsafe {
        // Allocate raw memory (like malloc).
        let ptr = alloc::alloc(layout);
        if ptr.is_null() {
            println!("  Allocation failed!");
            return;
        }
        println!("  Allocated memory at: {ptr:?}");

        // Write values to the allocated memory.
        let slice = std::slice::from_raw_parts_mut(ptr as *mut u32, 4);
        slice[0] = 10;
        slice[1] = 20;
        slice[2] = 30;
        slice[3] = 40;
        println!("  Values: {slice:?}");

        // Deallocate (like free).
        alloc::dealloc(ptr, layout);
        println!("  Memory deallocated");
    }

    println!();
    println!("  In practice, you use Box::new(), Vec::push(), etc.");
    println!("  Custom allocators (e.g., jemalloc) can be set via:");
    println!("    #[global_allocator]");
    println!("  They replace std::alloc::Global with your own.");
}

// ═══════════════════════════════════════════════════════════════════════════
// 4. Arena (Bump Allocator) Concept
// ═══════════════════════════════════════════════════════════════════════════
// An arena allocator pre-allocates a large block of memory and hands out
// small pieces sequentially. Deallocation happens all at once (reset).
//
//   ┌─────────────────────────────────────────┐
//   │              Arena                       │
//   │  ┌───┬───┬───┬───┬───┬───┬───────────┐ │
//   │  │ A │ B │ C │ D │ E │   │   free     │ │
//   │  └───┴───┴───┴───┴───┴───┴───────────┘ │
//   │         ▲ next alloc                    │
//   │         │ (bump pointer)                │
//   └─────────────────────────────────────────┘

/// A simple bump allocator (arena).
/// Pre-allocates memory and hands out slices by bumping a pointer.
struct BumpArena {
    memory: Vec<u8>,
    offset: usize,
}

impl BumpArena {
    fn with_capacity(capacity: usize) -> Self {
        Self {
            memory: vec![0u8; capacity],
            offset: 0,
        }
    }

    /// Allocates a slice of the given size.
    /// Returns None if there's not enough space.
    fn alloc(&mut self, size: usize) -> Option<&mut [u8]> {
        let start = self.offset;
        let end = start + size;
        if end > self.memory.len() {
            return None; // Out of memory
        }
        self.offset = end;
        Some(&mut self.memory[start..end])
    }

    /// Resets the arena - all allocations are freed at once.
    fn reset(&mut self) {
        self.offset = 0;
    }

    fn used(&self) -> usize {
        self.offset
    }

    fn remaining(&self) -> usize {
        self.memory.len() - self.offset
    }
}

fn demo_arena() {
    println!();
    println!("═══ Arena (Bump Allocator) Concept ═══");
    println!("Arena allocates once, then hands out slices by bumping a pointer.");
    println!("All deallocation happens at once (arena.reset()).");
    println!();

    let mut arena = BumpArena::with_capacity(1024);
    println!("  Arena: 1024 bytes total");

    // Allocate a few values.
    let a = arena.alloc(64).unwrap();
    a.fill(0x41); // Fill with 'A'
    println!("  Allocated 64 bytes. Used: {} Remaining: {}", arena.used(), arena.remaining());

    let b = arena.alloc(128).unwrap();
    b.fill(0x42); // Fill with 'B'
    println!("  Allocated 128 bytes. Used: {} Remaining: {}", arena.used(), arena.remaining());

    // Reset: all allocations invalidated at once.
    arena.reset();
    println!("  Reset arena. Used: {} Remaining: {}", arena.used(), arena.remaining());

    // After reset, old pointers are invalid. We can reuse the memory.
    let c = arena.alloc(32).unwrap();
    c.fill(0x43);
    println!("  Re-allocated 32 bytes after reset.");

    println!();
    println!("  Arena benefits:");
    println!("    ✓ Very fast allocation (just pointer bump)");
    println!("    ✓ No per-allocation tracking overhead");
    println!("    ✓ Bulk deallocation (reset) is instant");
    println!("  Arena drawbacks:");
    println!("    ✗ Can't free individual allocations");
    println!("    ✗ Memory can't be reused until reset");
}

// ═══════════════════════════════════════════════════════════════════════════
// 5. Memory Pooling Concept
// ═══════════════════════════════════════════════════════════════════════════
// A memory pool pre-allocates fixed-size blocks and hands them out.
// Freed blocks are returned to the pool for reuse. This avoids
// fragmentation and system calls.

/// A simple fixed-size block pool.
struct MemoryPool {
    blocks: Vec<Vec<u8>>,
    free_list: Vec<usize>,
    block_size: usize,
}

impl MemoryPool {
    fn new(block_size: usize, initial_blocks: usize) -> Self {
        let mut blocks = Vec::with_capacity(initial_blocks);
        let mut free_list = Vec::with_capacity(initial_blocks);
        for i in 0..initial_blocks {
            blocks.push(vec![0u8; block_size]);
            free_list.push(i);
        }
        Self {
            blocks,
            free_list,
            block_size,
        }
    }

    /// Acquires a block from the pool.
    fn acquire(&mut self) -> Option<&mut [u8]> {
        let index = self.free_list.pop()?;
        Some(&mut self.blocks[index])
    }

    /// Returns a block to the pool for reuse.
    fn release(&mut self, index: usize) {
        // In a real pool, you'd track which block is which.
        // Here we just push back to the free list.
        if index < self.blocks.len() {
            self.free_list.push(index);
        }
    }

    fn available(&self) -> usize {
        self.free_list.len()
    }
}

fn demo_memory_pool() {
    println!();
    println!("═══ Memory Pooling Concept ═══");
    println!("Pools avoid repeated system calls by reusing allocations.");
    println!();

    let mut pool = MemoryPool::new(256, 4);
    println!("  Pool: 4 blocks of 256 bytes each. Available: {}", pool.available());

    let block = pool.acquire().unwrap();
    block[0..5].copy_from_slice(b"hello");
    println!("  Acquired block, wrote 'hello'. Available: {}", pool.available());

    let block2 = pool.acquire().unwrap();
    println!("  Acquired another block. Available: {}", pool.available());

    // Release blocks back
    pool.release(0);
    pool.release(1);
    println!("  Released two blocks. Available: {}", pool.available());

    println!();
    println!("  Pool advantages:");
    println!("    ✓ No malloc/free per operation (fast)");
    println!("    ✓ No memory fragmentation");
    println!("    ✓ Bounded memory usage");
    println!("  Used in: jemalloc, tcmalloc, game engines");
}

// ═══════════════════════════════════════════════════════════════════════════
// 6. Memory-Mapped Files Concept
// ═══════════════════════════════════════════════════════════════════════════
// Memory-mapped files map a file's contents directly into virtual memory.
// Reading/writing the memory is equivalent to reading/writing the file.

// Memory-mapped files are available via the `memmap2` crate.
// Add `memmap2 = "0.9"` to workspace dependencies to enable this demo.
// fn demo_memory_mapped_files() {
//     println!();
//     println!("═══ Memory-Mapped Files ═══");
//     let temp_dir = std::env::temp_dir();
//     let file_path = temp_dir.join("rust_mmap_demo.txt");
//     let content = b"Hello, memory-mapped world!\nThis is line 2.";
//     std::fs::write(&file_path, content).unwrap();
//     let file = std::fs::File::open(&file_path).unwrap();
//     let mapped = unsafe { memmap2::Mmap::map(&file).unwrap() };
//     println!("  File content from memory-mapped region:");
//     let text = std::str::from_utf8(&mapped).unwrap();
//     println!("  {text}");
//     let file = std::fs::File::options()
//         .read(true).write(true).create(true)
//         .open(&temp_dir.join("rust_mmap_write_demo.txt")).unwrap();
//     file.set_len(26).unwrap();
//     let mut mapped = unsafe { memmap2::MmapMut::map_mut(&file).unwrap() };
//     mapped[0..13].copy_from_slice(b"Written via mmap!");
//     println!("  Memory-mapped I/O benefits: ...");
//     let _ = std::fs::remove_file(&file_path);
//     let _ = std::fs::remove_file(&temp_dir.join("rust_mmap_write_demo.txt"));
// }

// ═══════════════════════════════════════════════════════════════════════════
// 7. Stack vs Heap
// ═══════════════════════════════════════════════════════════════════════════

fn demo_stack_vs_heap() {
    println!();
    println!("═══ Stack vs Heap ═══");

    // Stack allocation: fixed size, compile-time known, fast.
    let stack_val: [u8; 1024] = [0; 1024]; // 1KB on stack
    println!("  Stack: [u8; 1024] at {:p}, size {}", &stack_val, size_of_val(&stack_val));

    // Heap allocation: dynamic size, runtime determined.
    let heap_val: Box<[u8]> = vec![0u8; 1024 * 1024].into_boxed_slice(); // 1MB on heap
    println!("  Heap: Box<[u8]> of 1MB at {:p}", &heap_val);

    println!();
    println!("  Stack characteristics:");
    println!("    ✓ Very fast allocation (just bump stack pointer)");
    println!("    ✓ Fixed size, known at compile time");
    println!("    ✓ Thread-local (per-thread stack)");
    println!("    ✓ Limited size (typically 1-8 MiB per thread)");
    println!("    ✓ Automatic cleanup (pop stack frame)");
    println!();
    println!("  Heap characteristics:");
    println!("    ✓ Dynamic size, runtime-determined");
    println!("    ✓ Global (shared across threads)");
    println!("    ✓ Larger capacity (limited by RAM)");
    println!("    ✓ Slower allocation (lock, find free block)");
    println!("    ✓ Manual or RAII cleanup");
    println!();
    println!("  When to use each:");
    println!("    Stack: small, fixed-size data; local variables");
    println!("    Heap: large data; dynamically-sized data; shared ownership");
    println!("    Both: Vec uses heap, reference (slice) can be on stack");
}

// ═══════════════════════════════════════════════════════════════════════════
// MAIN
// ═══════════════════════════════════════════════════════════════════════════

fn main() {
    println!("═══ Memory Management in Rust ═══");
    println!("This module demonstrates memory layout, allocation strategies,");
    println!("arenas, pools, memory-mapped files, and stack vs heap.");

    demo_memory_layout();
    demo_vec_capacity();
    demo_custom_allocator_concept();
    demo_arena();
    demo_memory_pool();
    demo_stack_vs_heap();

    println!();
    println!("═══ Summary ═══");
    println!("✓ size_of / align_of: understanding type layout and padding");
    println!("✓ Vec capacity management: pre-allocate, shrink_to_fit");
    println!("✓ std::alloc: raw memory allocation (malloc/free equivalent)");
    println!("✓ Arena allocator: bump pointer, bulk deallocation");
    println!("✓ Memory pool: fixed-size blocks, reuse, no fragmentation");
    println!("✓ Stack vs Heap: speed, size, lifetime characteristics");

    // Note: mmap requires the memmap2 crate, which is not in workspace deps.
}
