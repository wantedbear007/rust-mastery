// ============================================================================
// Async Traits in Rust: RPITIT, Trait Objects, and Practical Patterns
// ============================================================================
//
// Rust's async trait support has evolved significantly. Before Rust 1.75,
// you couldn't write `async fn` directly in traits. You needed helper crates
// like `async-trait`. Now, with RPITIT (Return Position Impl Trait In Traits),
// it's natively supported.
//
// Timeline:
//   Before 1.75: #[async_trait] macro → Box<dyn Future + Send> (heap allocation)
//   1.75+:      async fn in traits → impl Future (no boxing by default)
//   Future:     Async closures, async drop
//
// ┌─────────────────────────────────────────────────────────────────────┐
// │                       Async Trait Approaches                        │
// ├──────────────┬──────────────┬──────────────┬───────────────────────┤
// │  Approach    │   Allocation │   Dyn Compat │       Use Case        │
// ├──────────────┼──────────────┼──────────────┼───────────────────────┤
// │ RPITIT       │   Static     │   No         │ Monomorphized usage   │
// │ Box<dyn Fut> │   Heap       │   Yes        │ Dynamic dispatch      │
// │ #[async]     │   Heap       │   Yes        │ Legacy/ergonomic      │
// └──────────────┴──────────────┴──────────────┴───────────────────────┘

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use anyhow::Result;

// ---------------------------------------------------------------------------
// 1. Basic async fn in a trait using RPITIT (Rust 1.75+)
// ---------------------------------------------------------------------------
// The `async fn` syntax in a trait desugars to:
//   fn method(&self) -> impl Future<Output = ReturnType> + Send + '_;
//
// This means each impl generates its own concrete future type (monomorphization).
// No trait object (virtual table) dispatch unless you explicitly box.

#[derive(Debug, Clone)]
struct User {
    id: u64,
    name: String,
    email: String,
}

/// An async repository trait using RPITIT.
///
/// RPITIT allows each method to return `impl Future<...>`, meaning:
/// - No heap allocation for the future (it's a concrete, known-size type)
/// - Static dispatch (monomorphization) at the call site
/// - The concrete future type differs per implementation
trait AsyncRepository: Send + Sync {
    /// RPITIT desugars to:
    /// `fn get_user(&self, id: u64) -> impl Future<Output = Result<Option<User>>> + Send + '_`
    async fn get_user(&self, id: u64) -> Result<Option<User>>;

    /// The `'_` lifetime is the borrow of `self`.
    async fn list_users(&self) -> Result<Vec<User>>;

    /// This method consumes self (moves semantics).
    async fn create_user(&self, name: &str, email: &str) -> Result<User>;
}

// ---------------------------------------------------------------------------
// 2. In-Memory Implementation
// ---------------------------------------------------------------------------
// This implementation uses an in-memory HashMap. It's simple and fast,
// demonstrating the trait with no external dependencies.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

struct InMemoryRepo {
    users: Arc<Mutex<HashMap<u64, User>>>,
    next_id: Arc<std::sync::atomic::AtomicU64>,
}

impl InMemoryRepo {
    fn new() -> Self {
        Self {
            users: Arc::new(Mutex::new(HashMap::new())),
            next_id: Arc::new(std::sync::atomic::AtomicU64::new(1)),
        }
    }
}

impl AsyncRepository for InMemoryRepo {
    async fn get_user(&self, id: u64) -> Result<Option<User>> {
        // Simulate a tiny async operation (e.g., a cache lookup).
        tokio::time::sleep(Duration::from_millis(10)).await;

        let users = self.users.lock().await;
        Ok(users.get(&id).cloned())
    }

    async fn list_users(&self) -> Result<Vec<User>> {
        tokio::time::sleep(Duration::from_millis(20)).await;

        let users = self.users.lock().await;
        let mut result: Vec<User> = users.values().cloned().collect();
        result.sort_by_key(|u| u.id);
        Ok(result)
    }

    async fn create_user(&self, name: &str, email: &str) -> Result<User> {
        tokio::time::sleep(Duration::from_millis(15)).await;

        let id = self
            .next_id
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let user = User {
            id,
            name: name.to_string(),
            email: email.to_string(),
        };

        let mut users = self.users.lock().await;
        users.insert(id, user.clone());
        Ok(user)
    }
}

// ---------------------------------------------------------------------------
// 3. Mock Implementation (for testing)
// ---------------------------------------------------------------------------
// A mock that returns predefined data. No actual I/O, perfect for unit tests.

struct MockRepo {
    users: Vec<User>,
}

impl MockRepo {
    fn new() -> Self {
        Self {
            users: vec![
                User {
                    id: 1,
                    name: "Mock Alice".into(),
                    email: "alice@mock.com".into(),
                },
                User {
                    id: 2,
                    name: "Mock Bob".into(),
                    email: "bob@mock.com".into(),
                },
            ],
        }
    }
}

impl AsyncRepository for MockRepo {
    async fn get_user(&self, id: u64) -> Result<Option<User>> {
        // Mock: no sleep needed, but still async (for interface compatibility).
        Ok(self.users.iter().find(|u| u.id == id).cloned())
    }

    async fn list_users(&self) -> Result<Vec<User>> {
        Ok(self.users.clone())
    }

    async fn create_user(&self, _name: &str, _email: &str) -> Result<User> {
        let user = User {
            id: 999,
            name: _name.into(),
            email: _email.into(),
        };
        Ok(user)
    }
}

// ---------------------------------------------------------------------------
// 4. Generic Usage of the Async Trait
// ---------------------------------------------------------------------------
// Because `AsyncRepository` uses RPITIT, we can write generic functions
// that accept any implementation. The returned future type is concrete
// (known at compile time).

async fn print_user_count<R: AsyncRepository>(repo: &R) -> Result<()> {
    let users = repo.list_users().await?;
    println!("User count: {}", users.len());
    Ok(())
}

// ---------------------------------------------------------------------------
// 5. Trait Objects with Async (Box<dyn Future>)
// ---------------------------------------------------------------------------
// Sometimes you need dynamic dispatch (e.g., a collection of different repos).
// RPITIT methods CAN be made into trait objects by boxing the future.
//
// There are two approaches:
//   A) Use `Box<dyn Future>` explicitly in the trait definition
//   B) Cast a concrete impl to `&dyn AsyncRepository` at use site
//
// RPITIT methods are NOT object-safe by default because `impl Future` is
// a concrete type per impl. To make them object-safe, we need to box.

/// Object-safe version: returns `Pin<Box<dyn Future>>`.
/// This is what #[async_trait] did under the hood.
/// Note: we omit `Send` here because RPITIT futures may not be Send
/// (see explanation below).
trait DynAsyncRepository: Send + Sync {
    fn get_user_dyn(
        &self,
        id: u64,
    ) -> Pin<Box<dyn Future<Output = Result<Option<User>>> + '_>>;

    fn list_users_dyn(&self) -> Pin<Box<dyn Future<Output = Result<Vec<User>>> + '_>>;
}

// Implement DynAsyncRepository for any AsyncRepository.
// This bridges the static-dispatch world to the dynamic-dispatch world.
impl<T: AsyncRepository + Send + Sync> DynAsyncRepository for T {
    fn get_user_dyn(
        &self,
        id: u64,
    ) -> Pin<Box<dyn Future<Output = Result<Option<User>>> + '_>> {
        // RPITIT method called normally, then the resulting future is boxed.
        Box::pin(self.get_user(id))
    }

    fn list_users_dyn(&self) -> Pin<Box<dyn Future<Output = Result<Vec<User>>> + '_>> {
        Box::pin(self.list_users())
    }
}

/// Uses the trait object version (dynamic dispatch).
async fn use_dyn_repo(repo: &dyn DynAsyncRepository) -> Result<()> {
    let users = repo.list_users_dyn().await?;
    println!("Dyn repo returned {} users", users.len());
    Ok(())
}

// ---------------------------------------------------------------------------
// 6. When to use Async Traits vs Sync + spawn_blocking
// ---------------------------------------------------------------------------
//
// Async trait method          sync method + spawn_blocking
// ───────────────────────     ───────────────────────────────
// Non-blocking I/O            Blocking I/O (std::fs, reqwest blocking)
// Database drivers (sqlx)     Database drivers (rusqlite)
// Network services            CPU-heavy computation
// High-concurrency servers    Few concurrent operations
// Each call is cheap          Each call is expensive
//
// Rule of thumb:
//   - If the operation is I/O-bound and non-blocking → async trait
//   - If the operation is CPU-bound or blocking → sync trait + spawn_blocking
//   - If you need a trait that works in BOTH contexts → offer both methods

/// A sync version of the repository for CPU-bound or blocking work.
trait SyncRepository {
    fn get_user_sync(&self, id: u64) -> Result<Option<User>>;
    fn list_users_sync(&self) -> Result<Vec<User>>;
}

struct SyncInMemoryRepo {
    users: std::sync::Mutex<HashMap<u64, User>>,
    next_id: std::sync::atomic::AtomicU64,
}

impl SyncInMemoryRepo {
    fn new() -> Self {
        Self {
            users: std::sync::Mutex::new(HashMap::new()),
            next_id: std::sync::atomic::AtomicU64::new(1),
        }
    }
}

impl SyncRepository for SyncInMemoryRepo {
    fn get_user_sync(&self, id: u64) -> Result<Option<User>> {
        let users = self.users.lock().unwrap();
        Ok(users.get(&id).cloned())
    }

    fn list_users_sync(&self) -> Result<Vec<User>> {
        let users = self.users.lock().unwrap();
        let mut result: Vec<User> = users.values().cloned().collect();
        result.sort_by_key(|u| u.id);
        Ok(result)
    }
}

/// Bridges the sync → async gap using spawn_blocking.
async fn use_sync_repo_in_async(repo: Arc<SyncInMemoryRepo>) -> Result<Vec<User>> {
    // spawn_blocking moves the sync call to a dedicated thread pool.
    // This prevents blocking the async runtime.
    let result = tokio::task::spawn_blocking(move || repo.list_users_sync()).await??;
    Ok(result)
}

// ---------------------------------------------------------------------------
// 7. Main: Put it all together
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() -> Result<()> {
    println!("═══ Async Traits in Rust ═══");
    println!("This demonstrates async fn in traits using RPITIT.");

    // --- InMemoryRepo (async, with simulated I/O) ---
    println!();
    println!("─── InMemoryRepo (async) ───");
    let repo = InMemoryRepo::new();

    // Create some users
    let alice = repo.create_user("Alice", "alice@example.com").await?;
    println!("Created: {alice:?}");
    let bob = repo.create_user("Bob", "bob@example.com").await?;
    println!("Created: {bob:?}");

    // Get user by ID
    let user = repo.get_user(alice.id).await?;
    println!("Fetched {id}: {user:?}", id = alice.id);

    // List all users
    let users = repo.list_users().await?;
    println!("All users: {users:#?}");

    // Generic function call
    print_user_count(&repo).await?;

    // --- MockRepo (for testing) ---
    println!();
    println!("─── MockRepo (for tests) ───");
    let mock = MockRepo::new();
    let users = mock.list_users().await?;
    println!("Mock users: {users:#?}");

    // --- Dynamic dispatch ---
    println!();
    println!("─── Dynamic Dispatch (trait objects) ───");
    // Create a concrete repo, then coerce to &dyn DynAsyncRepository
    let dyn_repo: &dyn DynAsyncRepository = &InMemoryRepo::new();
    use_dyn_repo(dyn_repo).await?;

    // --- Sync repo in async context ---
    println!();
    println!("─── Sync Repo used via spawn_blocking ───");
    let sync_repo = Arc::new(SyncInMemoryRepo::new());
    let sync_users = use_sync_repo_in_async(sync_repo).await?;
    println!("Sync repo (via spawn_blocking): {sync_users:#?}");

    // --- Summary ---
    println!();
    println!("═══ Key Takeaways ═══");
    println!("1. RPITIT (Rust 1.75+): write `async fn` directly in traits");
    println!("2. Static dispatch: no boxing, concrete Future type per impl");
    println!("3. Dynamic dispatch: need Box<dyn Future> for trait objects");
    println!("4. Mock implementations: all async, but no real I/O");
    println!("5. Sync vs Async: use spawn_blocking for blocking operations");
    println!("6. async trait is for NON-BLOCKING I/O; sync + pool for CPU work");

    Ok(())
}
