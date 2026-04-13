# Fearless Concurrency in Rust

## From Book Basics to Production Mastery 🦀⚡

---

# PART 1: THE FUNDAMENTALS — WHY RUST CONCURRENCY HITS DIFFERENT

## The Problem with Concurrency (in other languages)

```rust
// In C/C++, this compiles and creates a data race:
// int counter = 0;
// // Thread 1:          // Thread 2:
// counter++;            counter++;
// // Result: undefined behavior, maybe 1, maybe 2, maybe 🔥

// In Rust, the compiler REFUSES to let you write data races.
// "Fearless" = if it compiles, it's free of data races.
```

## Rust's Concurrency Guarantees

```rust
// Two rules enforced at compile time:
// 1. Multiple readers OR one writer (never both)
// 2. References must always be valid

// These rules that prevent memory bugs ALSO prevent data races.
// Same ownership system, different problem, same solution.

// Data race requires ALL THREE:
// - Multiple threads accessing same data
// - At least one is writing  
// - No synchronization
// Rust makes #1 or #2 impossible without explicit sync primitives.
```

---

# PART 2: THREADS — THE BASICS

## Spawning Threads

```rust
use std::thread;
use std::time::Duration;

fn main() {
    // Spawn a new thread
    let handle = thread::spawn(|| {
        for i in 1..10 {
            println!("spawned thread: {}", i);
            thread::sleep(Duration::from_millis(1));
        }
    });

    // Main thread continues
    for i in 1..5 {
        println!("main thread: {}", i);
        thread::sleep(Duration::from_millis(1));
    }

    // Wait for spawned thread to finish
    handle.join().unwrap();
}
```

## The `move` Keyword — Ownership Across Threads

```rust
use std::thread;

fn main() {
    let data = vec![1, 2, 3];

    // ❌ This won't compile:
    // let handle = thread::spawn(|| {
    //     println!("{:?}", data);  // data borrowed, but might outlive main!
    // });

    // ✅ Move ownership into the thread:
    let handle = thread::spawn(move || {
        println!("{:?}", data);  // thread owns data now
    });

    // println!("{:?}", data);  // ❌ Can't use here, it moved

    handle.join().unwrap();
}
```

## Thread Builder — Pro Configuration

```rust
use std::thread;

let handle = thread::Builder::new()
    .name("worker-1".into())      // name for debugging
    .stack_size(4 * 1024 * 1024)  // 4MB stack
    .spawn(|| {
        println!("thread name: {:?}", thread::current().name());
    })
    .expect("failed to spawn thread");

handle.join().unwrap();
```

## Getting Results from Threads

```rust
use std::thread;

let handle = thread::spawn(|| {
    // do some work
    let result = expensive_computation();
    result  // return value
});

// join() returns Result<T, Box<dyn Any + Send>>
// T is the thread's return value
// Err means the thread panicked
let result = handle.join().unwrap();
println!("thread returned: {}", result);
```

## Handling Thread Panics

```rust
use std::thread;

let handle = thread::spawn(|| {
    panic!("oops!");
});

match handle.join() {
    Ok(value) => println!("thread returned: {:?}", value),
    Err(panic_info) => {
        // Thread panicked! Get the panic message if possible
        if let Some(s) = panic_info.downcast_ref::<&str>() {
            println!("thread panicked with: {}", s);
        } else if let Some(s) = panic_info.downcast_ref::<String>() {
            println!("thread panicked with: {}", s);
        } else {
            println!("thread panicked with unknown message");
        }
    }
}
```

---

# PART 3: MESSAGE PASSING — "DO NOT COMMUNICATE BY SHARING MEMORY"

## Channels: `mpsc` (Multiple Producer, Single Consumer)

```rust
use std::sync::mpsc;
use std::thread;

fn main() {
    // Create a channel
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let msg = String::from("hello from thread");
        tx.send(msg).unwrap();
        // println!("{}", msg);  // ❌ msg was moved into send()
    });

    // Blocks until message received
    let received = rx.recv().unwrap();
    println!("got: {}", received);
}
```

## Multiple Messages

```rust
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

let (tx, rx) = mpsc::channel();

thread::spawn(move || {
    let msgs = vec!["hi", "from", "the", "thread"];
    for msg in msgs {
        tx.send(msg).unwrap();
        thread::sleep(Duration::from_millis(100));
    }
    // tx dropped here, channel closes
});

// Iterate over received messages
for received in rx {  // blocks, ends when channel closes
    println!("got: {}", received);
}
```

## Multiple Producers

```rust
use std::sync::mpsc;
use std::thread;

let (tx, rx) = mpsc::channel();

// Clone the sender for each producer
for i in 0..3 {
    let tx_clone = tx.clone();
    thread::spawn(move || {
        tx_clone.send(format!("from thread {}", i)).unwrap();
    });
}

drop(tx);  // Drop original sender so channel can close

for msg in rx {
    println!("{}", msg);
}
```

## Non-Blocking Operations

```rust
use std::sync::mpsc::{self, TryRecvError, RecvTimeoutError};
use std::time::Duration;

let (tx, rx) = mpsc::channel::<i32>();

// Try to receive without blocking
match rx.try_recv() {
    Ok(msg) => println!("got: {}", msg),
    Err(TryRecvError::Empty) => println!("nothing yet"),
    Err(TryRecvError::Disconnected) => println!("channel closed"),
}

// Receive with timeout
match rx.recv_timeout(Duration::from_secs(1)) {
    Ok(msg) => println!("got: {}", msg),
    Err(RecvTimeoutError::Timeout) => println!("timed out"),
    Err(RecvTimeoutError::Disconnected) => println!("channel closed"),
}
```

## Synchronous Channels (Bounded)

```rust
use std::sync::mpsc;

// sync_channel with buffer size
// send() blocks when buffer is full
let (tx, rx) = mpsc::sync_channel::<i32>(3);  // buffer size 3

tx.send(1).unwrap();  // doesn't block
tx.send(2).unwrap();  // doesn't block
tx.send(3).unwrap();  // doesn't block
// tx.send(4).unwrap();  // BLOCKS until someone receives

// Zero-capacity = rendezvous channel (sender blocks until receiver takes it)
let (tx, rx) = mpsc::sync_channel::<i32>(0);
```

---

# PART 4: SHARED STATE — MUTEX AND ARC

## Mutex: Mutual Exclusion

```rust
use std::sync::Mutex;

fn main() {
    let m = Mutex::new(5);  // Mutex wraps the data

    {
        // lock() returns MutexGuard, blocks if locked
        let mut num = m.lock().unwrap();
        *num = 6;
        // MutexGuard dropped here, lock released
    }

    println!("m = {:?}", m);
}
```

## Why Mutex::lock Returns Result

```rust
use std::sync::Mutex;

let m = Mutex::new(5);

// If a thread panics while holding the lock, 
// the mutex becomes "poisoned"
// lock() returns Err to warn you the data might be inconsistent

match m.lock() {
    Ok(guard) => {
        // use the data
    }
    Err(poisoned) => {
        // Another thread panicked while holding this lock!
        // You can still access the data if you want:
        let guard = poisoned.into_inner();
        // But be careful, it might be in inconsistent state
    }
}

// Common pattern: just unwrap (crash if poisoned)
let guard = m.lock().unwrap();

// Or recover the guard
let guard = m.lock().unwrap_or_else(|e| e.into_inner());
```

## Arc: Atomic Reference Counting

```rust
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    // Arc = Atomic Rc, safe to share across threads
    // Rc is NOT thread-safe, won't compile with thread::spawn
    let counter = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);  // cheap clone (bumps ref count)
        let handle = thread::spawn(move || {
            let mut num = counter.lock().unwrap();
            *num += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", *counter.lock().unwrap());  // 10
}
```

## The Arc<Mutex<T>> Pattern (Very Common)

```rust
use std::sync::{Arc, Mutex};
use std::collections::HashMap;

// Shared mutable state pattern
type SharedState = Arc<Mutex<HashMap<String, i32>>>;

fn main() {
    let state: SharedState = Arc::new(Mutex::new(HashMap::new()));

    let state_clone = Arc::clone(&state);
    let writer = std::thread::spawn(move || {
        let mut map = state_clone.lock().unwrap();
        map.insert("key".into(), 42);
    });

    let state_clone = Arc::clone(&state);
    let reader = std::thread::spawn(move || {
        loop {
            let map = state_clone.lock().unwrap();
            if let Some(value) = map.get("key") {
                println!("found: {}", value);
                break;
            }
            drop(map);  // release lock before sleeping
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    });

    writer.join().unwrap();
    reader.join().unwrap();
}
```

---

# PART 5: RWLOCK — MULTIPLE READERS OR ONE WRITER

```rust
use std::sync::{Arc, RwLock};
use std::thread;

fn main() {
    let data = Arc::new(RwLock::new(vec![1, 2, 3]));
    let mut handles = vec![];

    // Multiple readers can access simultaneously
    for i in 0..3 {
        let data = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            let read_guard = data.read().unwrap();
            println!("reader {}: {:?}", i, *read_guard);
            // Multiple threads can be here at once
        }));
    }

    // Writer gets exclusive access
    {
        let data = Arc::clone(&data);
        handles.push(thread::spawn(move || {
            let mut write_guard = data.write().unwrap();
            write_guard.push(4);
            println!("writer: {:?}", *write_guard);
            // No other readers or writers while this is held
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }
}
```

## When to Use RwLock vs Mutex

```rust
// Use RwLock when:
// - Many more reads than writes
// - Read operations are slow (computation, I/O)
// - You can tolerate write starvation

// Use Mutex when:
// - Reads and writes are roughly equal
// - Operations are fast
// - Simpler is better (RwLock has more overhead)
// - Default choice if unsure

// Real example: config that's read constantly, rarely updated
let config = Arc::new(RwLock::new(Config::load()?));

// Many threads reading
let cfg = config.read().unwrap();
do_something(&cfg.api_key);

// Occasional update
let mut cfg = config.write().unwrap();
cfg.reload()?;
```

---

# PART 6: SEND AND SYNC TRAITS — THE MAGIC BEHIND IT ALL

## What Are They?

```rust
// Send: safe to TRANSFER ownership to another thread
// Sync: safe to SHARE references between threads

// T: Send means you can move T to another thread
// T: Sync means &T can be sent to another thread

// Most types are both Send and Sync automatically!
// The compiler derives them when all fields are Send/Sync
```

## Types That Are NOT Send or Sync

```rust
use std::rc::Rc;
use std::cell::RefCell;

// Rc is NOT Send or Sync (non-atomic reference counting)
let rc = Rc::new(5);
// thread::spawn(move || { rc; });  // ❌ Compile error!

// RefCell is NOT Sync (runtime borrow checking isn't thread-safe)  
let cell = RefCell::new(5);
// Can't share &RefCell across threads

// Raw pointers are NOT Send or Sync by default
let ptr = 5 as *const i32;
// Need unsafe impl to send across threads

// Use Arc instead of Rc for thread-safe reference counting
// Use Mutex/RwLock instead of RefCell for thread-safe interior mutability
```

## Implementing Send/Sync (Unsafe!)

```rust
// Only do this if you KNOW it's safe!

struct MyType {
    ptr: *mut i32,  // raw pointer, not Send/Sync by default
}

// "I promise this is safe to send between threads"
unsafe impl Send for MyType {}

// "I promise &MyType is safe to share between threads"
unsafe impl Sync for MyType {}

// Common pattern for FFI wrappers:
struct DatabaseConnection {
    handle: *mut ffi::DBHandle,  // C library handle
}

// If the C library is thread-safe:
unsafe impl Send for DatabaseConnection {}
// Note: usually NOT Sync because you can't call methods concurrently
```

## The Rules

```rust
// A type is Send if all its fields are Send
// A type is Sync if all its fields are Sync
// &T is Send if T is Sync
// &mut T is Send if T is Send
// Arc<T> is Send if T is Send + Sync
// Mutex<T> is Send + Sync if T is Send

// Examples:
// Vec<i32>: Send + Sync ✅
// Vec<Rc<i32>>: NOT Send (Rc is not Send)
// Arc<Mutex<Vec<i32>>>: Send + Sync ✅
// Rc<RefCell<i32>>: NOT Send, NOT Sync
```

---

# PART 7: ATOMICS — LOCK-FREE CONCURRENCY

## Basic Atomic Types

```rust
use std::sync::atomic::{AtomicUsize, AtomicBool, AtomicI64, Ordering};
use std::sync::Arc;
use std::thread;

fn main() {
    let counter = Arc::new(AtomicUsize::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                // Atomic increment, no lock needed!
                counter.fetch_add(1, Ordering::SeqCst);
            }
        }));
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("Result: {}", counter.load(Ordering::SeqCst));  // 10000
}
```

## Memory Ordering (The Scary Part)

```rust
use std::sync::atomic::Ordering;

// Ordering determines visibility guarantees:

// Ordering::Relaxed
// - Only guarantees atomicity
// - No synchronization with other threads
// - Fastest, but dangerous
counter.fetch_add(1, Ordering::Relaxed);

// Ordering::SeqCst (Sequentially Consistent)
// - Full synchronization
// - Everyone agrees on order of operations
// - Slowest, but safest — DEFAULT CHOICE
counter.fetch_add(1, Ordering::SeqCst);

// Ordering::Acquire / Release
// - For implementing locks and synchronization primitives
// - Acquire: reads "acquire" changes from Release stores
// - Release: makes prior writes visible to Acquire loads
flag.store(true, Ordering::Release);  // writer
if flag.load(Ordering::Acquire) { }   // reader sees writer's changes

// Ordering::AcqRel
// - Both Acquire and Release
// - For read-modify-write operations

// Rule: If unsure, use SeqCst. Perf difference is usually negligible.
```

## Atomic Patterns

```rust
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread;

// Pattern 1: Shutdown flag
let shutdown = Arc::new(AtomicBool::new(false));
let shutdown_clone = Arc::clone(&shutdown);

let worker = thread::spawn(move || {
    while !shutdown_clone.load(Ordering::SeqCst) {
        // do work
    }
    println!("worker shutting down");
});

// Later:
shutdown.store(true, Ordering::SeqCst);
worker.join().unwrap();

// Pattern 2: Statistics counter
let requests = Arc::new(AtomicUsize::new(0));
// In request handler:
requests.fetch_add(1, Ordering::Relaxed);  // Relaxed OK for stats

// Pattern 3: Compare and swap (CAS) - foundation of lock-free algorithms
let value = AtomicUsize::new(5);

// "If value is 5, change it to 10"
match value.compare_exchange(5, 10, Ordering::SeqCst, Ordering::SeqCst) {
    Ok(old) => println!("swapped {} for 10", old),
    Err(current) => println!("value was {}, not 5", current),
}

// compare_exchange_weak: may spuriously fail, use in loops
loop {
    let current = value.load(Ordering::SeqCst);
    let new = current + 1;
    match value.compare_exchange_weak(current, new, Ordering::SeqCst, Ordering::SeqCst) {
        Ok(_) => break,
        Err(_) => continue,  // retry
    }
}
```

## AtomicPtr — Atomic Pointer Swaps

```rust
use std::sync::atomic::{AtomicPtr, Ordering};
use std::ptr;

let data = Box::new(42);
let ptr = AtomicPtr::new(Box::into_raw(data));

// Atomically swap the pointer
let old_ptr = ptr.swap(Box::into_raw(Box::new(100)), Ordering::SeqCst);

// Don't forget to free the old data!
unsafe {
    drop(Box::from_raw(old_ptr));
}

// Read current value
let current = ptr.load(Ordering::SeqCst);
let value = unsafe { *current };
```

---

# PART 8: PARKING_LOT — THE BETTER MUTEX

```toml
# Cargo.toml
[dependencies]
parking_lot = "0.12"
```

```rust
use parking_lot::{Mutex, RwLock, Once, Condvar};
use std::sync::Arc;

// Same API, but:
// - Never poisoned (no .unwrap() needed)
// - Smaller (1 byte vs 40+ bytes for std)
// - Faster in most cases
// - Fair locking available
// - Timeout support built-in

fn main() {
    let m = Arc::new(Mutex::new(0));

    let mut guard = m.lock();  // No .unwrap()!
    *guard += 1;

    // Try lock with timeout
    if let Some(mut guard) = m.try_lock_for(std::time::Duration::from_secs(1)) {
        *guard += 1;
    }

    // RwLock with upgradable read lock
    let rw = RwLock::new(vec![1, 2, 3]);
    
    let read_guard = rw.upgradable_read();
    if read_guard.len() < 5 {
        let mut write_guard = parking_lot::RwLockUpgradableReadGuard::upgrade(read_guard);
        write_guard.push(4);
    }
}

// Pro tip: In production, almost always use parking_lot over std
```

---

# PART 9: CROSSBEAM — THE CONCURRENCY TOOLKIT

```toml
[dependencies]
crossbeam = "0.8"
# Or individual crates:
crossbeam-channel = "0.5"
crossbeam-utils = "0.8"
crossbeam-epoch = "0.9"
```

## Scoped Threads — Borrow Across Threads!

```rust
use crossbeam::thread;

fn main() {
    let data = vec![1, 2, 3, 4, 5];
    let sum = std::sync::atomic::AtomicI32::new(0);

    // Scoped threads can borrow local variables!
    thread::scope(|s| {
        // No need for Arc, no need for move!
        s.spawn(|_| {
            for n in &data {  // borrowing data
                sum.fetch_add(*n, std::sync::atomic::Ordering::SeqCst);
            }
        });

        s.spawn(|_| {
            println!("data: {:?}", data);  // can borrow in multiple threads!
        });

        // Threads are joined automatically when scope ends
    }).unwrap();

    println!("sum: {}", sum.load(std::sync::atomic::Ordering::SeqCst));
    println!("data still here: {:?}", data);  // data is still valid!
}
```

## Crossbeam Channels — Better Than std::mpsc

```rust
use crossbeam::channel::{bounded, unbounded, select, Receiver, Sender};
use std::thread;
use std::time::Duration;

// Unbounded channel (like std::mpsc::channel)
let (tx, rx) = unbounded::<i32>();

// Bounded channel (like std::mpsc::sync_channel)
let (tx, rx) = bounded::<i32>(10);

// MPMC: Multiple Producer, Multiple Consumer!
// std::mpsc can't do this
let (tx, rx) = bounded::<String>(100);

// Multiple consumers
for i in 0..3 {
    let rx = rx.clone();
    thread::spawn(move || {
        while let Ok(msg) = rx.recv() {
            println!("worker {}: {}", i, msg);
        }
    });
}

// Zero-capacity for rendezvous
let (tx, rx) = bounded::<i32>(0);
// tx.send() blocks until someone calls rx.recv()
```

## Select — Wait on Multiple Channels

```rust
use crossbeam::channel::{bounded, select, Receiver};
use std::time::Duration;

let (tx1, rx1) = bounded(1);
let (tx2, rx2) = bounded(1);

thread::spawn(move || {
    thread::sleep(Duration::from_millis(100));
    tx1.send("from channel 1").unwrap();
});

thread::spawn(move || {
    thread::sleep(Duration::from_millis(200));
    tx2.send("from channel 2").unwrap();
});

// Wait for first message from either channel
select! {
    recv(rx1) -> msg => println!("rx1: {:?}", msg),
    recv(rx2) -> msg => println!("rx2: {:?}", msg),
    default(Duration::from_secs(1)) => println!("timeout!"),
}

// Select in a loop
loop {
    select! {
        recv(rx1) -> msg => {
            match msg {
                Ok(m) => println!("rx1: {}", m),
                Err(_) => break,  // channel closed
            }
        },
        recv(rx2) -> msg => {
            match msg {
                Ok(m) => println!("rx2: {}", m),
                Err(_) => break,
            }
        },
    }
}
```

---

# PART 10: RAYON — PARALLEL ITERATORS (EASY MODE)

```toml
[dependencies]
rayon = "1.8"
```

## Basic Parallel Iteration

```rust
use rayon::prelude::*;

fn main() {
    let nums: Vec<i32> = (0..1_000_000).collect();

    // Sequential
    let sum: i32 = nums.iter().map(|n| n * 2).sum();

    // Parallel — just change iter() to par_iter()!
    let sum: i32 = nums.par_iter().map(|n| n * 2).sum();

    // That's it. Rayon handles thread pool, work stealing, everything.
}
```

## Parallel Iterator Methods

```rust
use rayon::prelude::*;

let data: Vec<i32> = (0..10000).collect();

// par_iter: parallel immutable iteration
let doubled: Vec<i32> = data.par_iter()
    .map(|n| n * 2)
    .collect();

// par_iter_mut: parallel mutable iteration
let mut data: Vec<i32> = (0..10000).collect();
data.par_iter_mut()
    .for_each(|n| *n *= 2);

// into_par_iter: parallel consuming iteration
let data: Vec<i32> = (0..10000).collect();
let strings: Vec<String> = data.into_par_iter()
    .map(|n| format!("num: {}", n))
    .collect();

// Parallel operations
let sum: i32 = data.par_iter().sum();
let product: i32 = data.par_iter().product();
let any_negative = data.par_iter().any(|&n| n < 0);
let all_positive = data.par_iter().all(|&n| n >= 0);
let min = data.par_iter().min();
let max = data.par_iter().max();

// Filter and map
let evens: Vec<i32> = data.par_iter()
    .filter(|n| *n % 2 == 0)
    .map(|n| n * 10)
    .collect();

// Reduce
let sum = data.par_iter()
    .reduce(|| 0, |a, b| a + b);

// Fold (more flexible, allows different accumulator type)
let sum: i64 = data.par_iter()
    .fold(|| 0i64, |acc, &n| acc + n as i64)
    .sum();
```

## Parallel Sorting

```rust
use rayon::prelude::*;

let mut data: Vec<i32> = (0..1_000_000).rev().collect();

// Parallel sort
data.par_sort();

// Parallel sort with comparator
data.par_sort_by(|a, b| b.cmp(a));  // descending

// Parallel sort by key
data.par_sort_by_key(|n| std::cmp::Reverse(*n));

// Unstable sort (faster, doesn't preserve order of equal elements)
data.par_sort_unstable();
```

## Custom Thread Pool

```rust
use rayon::ThreadPoolBuilder;

// Create custom thread pool
let pool = ThreadPoolBuilder::new()
    .num_threads(4)
    .thread_name(|i| format!("worker-{}", i))
    .build()
    .unwrap();

// Run code in the custom pool
pool.install(|| {
    let result: Vec<i32> = (0..1000)
        .into_par_iter()
        .map(|n| expensive_computation(n))
        .collect();
});

// Set global thread pool (do this at program start)
ThreadPoolBuilder::new()
    .num_threads(8)
    .build_global()
    .unwrap();
```

## When Rayon Shines

```rust
use rayon::prelude::*;

// ✅ Great for:
// - CPU-bound work
// - Large collections
// - Embarrassingly parallel problems

// Image processing
let pixels: Vec<Pixel> = image.par_chunks(4)
    .map(|chunk| process_pixel(chunk))
    .collect();

// Data transformation
let results: Vec<Output> = inputs.par_iter()
    .map(|input| expensive_transform(input))
    .collect();

// Searching
let found = huge_dataset.par_iter()
    .find_any(|item| matches_criteria(item));

// ❌ Not great for:
// - I/O-bound work (use async instead)
// - Small collections (overhead > benefit)
// - Fine-grained synchronization needed
```

---

# PART 11: ASYNC/AWAIT — THE MODERN WAY

```toml
[dependencies]
tokio = { version = "1", features = ["full"] }
```

## Async Basics

```rust
// async fn returns a Future, doesn't execute until awaited
async fn fetch_data(url: &str) -> Result<String, Error> {
    // .await pauses this function until the future completes
    // but doesn't block the thread!
    let response = reqwest::get(url).await?;
    let body = response.text().await?;
    Ok(body)
}

// Main must use a runtime
#[tokio::main]
async fn main() {
    let data = fetch_data("https://example.com").await.unwrap();
    println!("{}", data);
}

// Or manually run the runtime
fn main() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let data = fetch_data("https://example.com").await.unwrap();
        println!("{}", data);
    });
}
```

## Spawning Async Tasks

```rust
use tokio;

#[tokio::main]
async fn main() {
    // Spawn a task (like thread::spawn, but for async)
    let handle = tokio::spawn(async {
        // This runs concurrently
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
        42
    });

    // Do other stuff...
    println!("doing other stuff");

    // Wait for the task
    let result = handle.await.unwrap();
    println!("task returned: {}", result);
}
```

## Concurrent Execution

```rust
use tokio;
use futures::future::join_all;

#[tokio::main]
async fn main() {
    // Run futures concurrently with join!
    let (a, b, c) = tokio::join!(
        fetch_data("url1"),
        fetch_data("url2"),
        fetch_data("url3"),
    );

    // Or with a vector of futures
    let urls = vec!["url1", "url2", "url3"];
    let futures: Vec<_> = urls.iter().map(|url| fetch_data(url)).collect();
    let results: Vec<_> = join_all(futures).await;

    // Select first to complete
    tokio::select! {
        result = fetch_data("fast") => println!("fast: {:?}", result),
        result = fetch_data("slow") => println!("slow: {:?}", result),
    }
}
```

## Async Channels

```rust
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    // Tokio's async channel
    let (tx, mut rx) = mpsc::channel::<String>(100);

    tokio::spawn(async move {
        tx.send("hello".into()).await.unwrap();
        tx.send("world".into()).await.unwrap();
    });

    while let Some(msg) = rx.recv().await {
        println!("received: {}", msg);
    }
}
```

## Async Mutex

```rust
use tokio::sync::Mutex;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let data = Arc::new(Mutex::new(0));

    let mut handles = vec![];

    for _ in 0..10 {
        let data = Arc::clone(&data);
        handles.push(tokio::spawn(async move {
            let mut lock = data.lock().await;  // .await, not blocking!
            *lock += 1;
        }));
    }

    for handle in handles {
        handle.await.unwrap();
    }

    println!("result: {}", *data.lock().await);
}
```

## When to Use Async vs Threads

```rust
// Use THREADS when:
// - CPU-bound work (heavy computation)
// - Need true parallelism
// - Simple concurrent tasks
// - Blocking I/O you can't avoid

// Use ASYNC when:
// - I/O-bound work (network, files)
// - Many concurrent connections (thousands)
// - Building servers/clients
// - Need to scale with limited threads

// Can mix both!
#[tokio::main]
async fn main() {
    // Spawn blocking work on a thread pool
    let result = tokio::task::spawn_blocking(|| {
        cpu_heavy_computation()  // runs on separate thread
    }).await.unwrap();

    // Continue with async work
    send_result_to_server(result).await;
}
```

---

# PART 12: PRO PATTERNS AND BEST PRACTICES

## Actor Pattern

```rust
use tokio::sync::mpsc;

// Messages the actor can receive
enum CounterMsg {
    Increment,
    Decrement,
    Get(tokio::sync::oneshot::Sender<i32>),
}

// The actor
struct Counter {
    count: i32,
    receiver: mpsc::Receiver<CounterMsg>,
}

impl Counter {
    fn new(receiver: mpsc::Receiver<CounterMsg>) -> Self {
        Self { count: 0, receiver }
    }

    async fn run(&mut self) {
        while let Some(msg) = self.receiver.recv().await {
            match msg {
                CounterMsg::Increment => self.count += 1,
                CounterMsg::Decrement => self.count -= 1,
                CounterMsg::Get(reply) => {
                    let _ = reply.send(self.count);
                }
            }
        }
    }
}

// Handle to communicate with the actor
#[derive(Clone)]
struct CounterHandle {
    sender: mpsc::Sender<CounterMsg>,
}

impl CounterHandle {
    fn new() -> Self {
        let (sender, receiver) = mpsc::channel(32);
        let mut actor = Counter::new(receiver);
        tokio::spawn(async move { actor.run().await });
        Self { sender }
    }

    async fn increment(&self) {
        self.sender.send(CounterMsg::Increment).await.unwrap();
    }

    async fn get(&self) -> i32 {
        let (send, recv) = tokio::sync::oneshot::channel();
        self.sender.send(CounterMsg::Get(send)).await.unwrap();
        recv.await.unwrap()
    }
}

#[tokio::main]
async fn main() {
    let counter = CounterHandle::new();

    counter.increment().await;
    counter.increment().await;

    println!("count: {}", counter.get().await);  // 2
}
```

## Worker Pool Pattern

```rust
use std::sync::Arc;
use tokio::sync::{mpsc, Semaphore};

struct WorkerPool {
    sender: mpsc::Sender<Box<dyn FnOnce() + Send + 'static>>,
}

impl WorkerPool {
    fn new(num_workers: usize) -> Self {
        let (sender, receiver) = mpsc::channel::<Box<dyn FnOnce() + Send + 'static>>(100);
        let receiver = Arc::new(tokio::sync::Mutex::new(receiver));

        for _ in 0..num_workers {
            let receiver = Arc::clone(&receiver);
            tokio::spawn(async move {
                loop {
                    let job = {
                        let mut lock = receiver.lock().await;
                        lock.recv().await
                    };
                    
                    match job {
                        Some(f) => f(),
                        None => break,
                    }
                }
            });
        }

        Self { sender }
    }

    async fn execute<F>(&self, f: F)
    where
        F: FnOnce() + Send + 'static,
    {
        self.sender.send(Box::new(f)).await.unwrap();
    }
}
```

## Rate Limiter

```rust
use std::sync::Arc;
use tokio::sync::Semaphore;
use tokio::time::{interval, Duration};

struct RateLimiter {
    semaphore: Arc<Semaphore>,
}

impl RateLimiter {
    fn new(permits_per_second: usize) -> Self {
        let semaphore = Arc::new(Semaphore::new(permits_per_second));
        let sem_clone = Arc::clone(&semaphore);

        // Replenish permits every second
        tokio::spawn(async move {
            let mut ticker = interval(Duration::from_secs(1));
            loop {
                ticker.tick().await;
                // Add permits back up to the limit
                let available = sem_clone.available_permits();
                let to_add = permits_per_second.saturating_sub(available);
                sem_clone.add_permits(to_add);
            }
        });

        Self { semaphore }
    }

    async fn acquire(&self) {
        let permit = self.semaphore.acquire().await.unwrap();
        permit.forget();  // Don't return the permit, it's consumed
    }
}

#[tokio::main]
async fn main() {
    let limiter = RateLimiter::new(10);  // 10 requests per second

    for i in 0..20 {
        limiter.acquire().await;
        println!("request {}", i);
    }
}
```

## Graceful Shutdown

```rust
use tokio::sync::broadcast;
use tokio::signal;

#[tokio::main]
async fn main() {
    // Create a shutdown channel
    let (shutdown_tx, _) = broadcast::channel::<()>(1);

    // Spawn workers
    for i in 0..3 {
        let mut shutdown_rx = shutdown_tx.subscribe();
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = shutdown_rx.recv() => {
                        println!("worker {} shutting down", i);
                        break;
                    }
                    _ = do_work() => {
                        // work completed
                    }
                }
            }
        });
    }

    // Wait for Ctrl+C
    signal::ctrl_c().await.unwrap();
    println!("shutdown signal received");

    // Notify all workers
    drop(shutdown_tx);

    // Give workers time to finish
    tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    println!("shutdown complete");
}

async fn do_work() {
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
}
```

## Double-Checked Locking with OnceCell

```rust
use tokio::sync::OnceCell;

static CONFIG: OnceCell<Config> = OnceCell::const_new();

async fn get_config() -> &'static Config {
    CONFIG.get_or_init(|| async {
        // Expensive initialization, only runs once
        load_config_from_disk().await
    }).await
}

// For sync code, use std::sync::OnceLock (Rust 1.70+)
// or once_cell crate
use std::sync::OnceLock;

static SYNC_CONFIG: OnceLock<Config> = OnceLock::new();

fn get_sync_config() -> &'static Config {
    SYNC_CONFIG.get_or_init(|| {
        load_config_sync()
    })
}
```

---

# QUICK REFERENCE

```text
╔════════════════════════════════════════════════════════════════════════╗
║                    CONCURRENCY CHEAT SHEET                             ║
╠════════════════════════════════════════════════════════════════════════╣
║                                                                        ║
║  THREADS                                                               ║
║  ───────                                                               ║
║  thread::spawn(move || { })    spawn new thread                       ║
║  handle.join()                 wait for thread to finish              ║
║  thread::sleep(duration)       pause current thread                   ║
║                                                                        ║
║  CHANNELS (std::sync::mpsc)                                            ║
║  ──────────────────────────                                            ║
║  channel()                     unbounded, async send                   ║
║  sync_channel(n)               bounded, blocking send                  ║
║  tx.send(msg)                  send message                           ║
║  rx.recv()                     blocking receive                       ║
║  rx.try_recv()                 non-blocking receive                   ║
║                                                                        ║
║  SHARED STATE                                                          ║
║  ────────────                                                          ║
║  Arc<T>                        thread-safe Rc (atomic ref count)      ║
║  Mutex<T>                      mutual exclusion                       ║
║  RwLock<T>                     multiple readers OR one writer         ║
║  Atomic*                       lock-free primitives                   ║
║                                                                        ║
║  TRAITS                                                                ║
║  ──────                                                                ║
║  Send                          safe to transfer to another thread     ║
║  Sync                          safe to share references across threads║
║                                                                        ║
║  CRATES                                                                ║
║  ──────                                                                ║
║  parking_lot                   better Mutex/RwLock                    ║
║  crossbeam                     scoped threads, MPMC channels          ║
║  rayon                         parallel iterators                     ║
║  tokio                         async runtime                          ║
║                                                                        ║
╠════════════════════════════════════════════════════════════════════════╣
║                    DECISION TREE                                       ║
╠════════════════════════════════════════════════════════════════════════╣
║                                                                        ║
║  Need shared state?                                                    ║
║    ├─ Read-only: Arc<T>                                               ║
║    ├─ Simple counter: AtomicUsize                                     ║
║    ├─ Mostly reads: Arc<RwLock<T>>                                    ║
║    └─ Mixed reads/writes: Arc<Mutex<T>>                               ║
║                                                                        ║
║  Parallel computation?                                                 ║
║    └─ Use rayon: .par_iter()                                          ║
║                                                                        ║
║  Need to borrow data in threads?                                       ║
║    └─ Use crossbeam::scope                                            ║
║                                                                        ║
║  Many concurrent I/O operations?                                       ║
║    └─ Use async/await with tokio                                      ║
║                                                                        ║
║  Simple concurrent tasks?                                              ║
║    └─ std::thread + channels                                          ║
║                                                                        ║
╚════════════════════════════════════════════════════════════════════════╝
```

```text
╔════════════════════════════════════════════════════════════════════════╗
║                    COMMON MISTAKES TO AVOID                            ║
╠════════════════════════════════════════════════════════════════════════╣
║                                                                        ║
║  ❌ Holding locks while doing I/O                                      ║
║     → Release lock before blocking operations                          ║
║                                                                        ║
║  ❌ Using Rc/RefCell across threads                                    ║
║     → Use Arc/Mutex instead                                            ║
║                                                                        ║
║  ❌ Forgetting to clone Arc before moving into thread                  ║
║     → let clone = Arc::clone(&arc); thread::spawn(move || clone)       ║
║                                                                        ║
║  ❌ Blocking in async code                                             ║
║     → Use spawn_blocking for CPU work                                  ║
║                                                                        ║
║  ❌ Creating threads in a loop without limit                           ║
║     → Use thread pool or bounded concurrency                           ║
║                                                                        ║
║  ❌ Ignoring Mutex poison                                              ║
║     → Use parking_lot or handle PoisonError                            ║
║                                                                        ║
║  ❌ Using Relaxed ordering without understanding it                    ║
║     → Default to SeqCst, optimize later if needed                      ║
║                                                                        ║
╚════════════════════════════════════════════════════════════════════════╝
```

Now go write some fearless concurrent code bestie 🦀⚡
