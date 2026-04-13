


# Rust Pointers: Pain Notes : 

## Table of Contents
1. [The Pointer Zoo](#1-the-pointer-zoo)
2. [Common Patterns](#2-common-patterns)
3. [Pro Patterns](#3-pro-patterns)

---

## 1. The Pointer Zoo

### 1.1 — References: `&T` and `&mut T`

These are your **everyday pointers**. Think of `&T` as `const T*` and `&mut T` as `T*`, except the compiler *actually enforces* the rules at compile time.

**The rule:** Many `&T` OR exactly one `&mut T`. Never both. Ever.

```rust
fn main() {
    let mut score = 100;

    // Like: const int* r1 = &score; const int* r2 = &score;
    let r1 = &score;
    let r2 = &score;
    println!("Both fine: {} {}", r1, r2);
    // r1 and r2 are no longer used after this point, so their borrows end.

    // Like: int* m = &score;
    let m = &mut score;
    *m += 50;
    println!("Mutated: {}", m); // 150

    // This is the big difference from C — this is a COMPILE ERROR:
    // let oops = &score;  // can't borrow immutably while `m` is alive
    // println!("{} {}", m, oops);
}
```

**Key difference from C:** References are *never* null. They *always* point to valid memory. The borrow checker statically proves this. No `NULL` checks needed.

```rust
// In C:   void process(const int* data) { if (!data) return; ... }
// In Rust: if it compiles, it's valid.
fn process(data: &i32) {
    println!("Always valid: {}", data);
}

// Want nullable? Be explicit:
fn maybe_process(data: Option<&i32>) {
    match data {
        Some(val) => println!("Got: {}", val),
        None => println!("Nothing!"),
    }
}
```

**Fat references (slices and trait objects):**

```rust
fn main() {
    let arr = [1, 2, 3, 4, 5];

    // &[i32] is a "fat pointer": (ptr, len) — 2 words wide
    // Like: struct slice { const int* ptr; size_t len; };
    let slice: &[i32] = &arr[1..4];
    println!("{:?}", slice); // [2, 3, 4]
    println!("size of &i32:   {}", std::mem::size_of::<&i32>());     // 8
    println!("size of &[i32]: {}", std::mem::size_of::<&[i32]>());   // 16 (ptr + len)
    println!("size of &dyn std::fmt::Debug: {}",
        std::mem::size_of::<&dyn std::fmt::Debug>());                // 16 (ptr + vtable)
}
```

---

### 1.2 — Raw Pointers: `*const T` and `*mut T`

Welcome home, C developer. These are your old friends. You can *create* them in safe code, but *dereferencing* them requires `unsafe`.

```rust
fn main() {
    let mut x = 42;

    // Creating raw pointers — totally safe, no unsafe needed
    let r: *const i32 = &x;          // like: const int* r = &x;
    let m: *mut i32 = &mut x;        // like: int* m = &x;

    // Can also create from addresses (the sketchy stuff)
    let dangling: *const i32 = 0xDEAD_BEEF as *const i32;

    // Dereferencing — HERE be dragons
    unsafe {
        println!("*r = {}", *r);     // 42
        *m = 99;
        println!("*m = {}", *m);     // 99

        // Don't do this (but nothing stops you):
        // println!("{}", *dangling); // 💥 segfault, just like C
    }

    // Useful: pointer arithmetic works
    let arr = [10i32, 20, 30, 40, 50];
    let base: *const i32 = arr.as_ptr();
    unsafe {
        for i in 0..5 {
            // base.add(i) is like (base + i) in C
            print!("{} ", *base.add(i));
        }
        println!();

        // Or use offset (can go negative)
        let mid = base.add(2);
        println!("mid[-1] = {}", *mid.offset(-1)); // 20
    }
}
```

**When to use raw pointers:**
- FFI with C libraries
- Building your own data structures (linked lists, trees)
- Performance-critical code where you've proven safety yourself
- Implementing `unsafe` abstractions that expose safe interfaces

```rust
// FFI example — calling libc
extern "C" {
    fn abs(input: i32) -> i32;
    fn strlen(s: *const std::ffi::c_char) -> usize;
}

fn main() {
    unsafe {
        println!("abs(-5) = {}", abs(-5));

        let c_string = b"Hello from C\0".as_ptr() as *const std::ffi::c_char;
        println!("strlen = {}", strlen(c_string));
    }
}
```

---

### 1.3 — `Box<T>`: The Owned Heap Pointer

`Box<T>` ≈ `malloc` + automatic `free`. It's a pointer that *owns* its heap data. When the `Box` goes out of scope, the memory is freed. No `free()` calls. No leaks. No double-frees.

```rust
fn main() {
    // C equivalent:
    // int* p = malloc(sizeof(int));
    // *p = 42;
    // ... use p ...
    // free(p);

    // Rust:
    let p = Box::new(42);
    println!("Heap value: {}", p);  // auto-derefs, no *p needed
    // `p` dropped here, memory freed. Done.

    // Recursive types REQUIRE Box (otherwise infinite size)
    #[derive(Debug)]
    enum List {
        Cons(i32, Box<List>),
        Nil,
    }

    let list = List::Cons(1,
        Box::new(List::Cons(2,
            Box::new(List::Cons(3,
                Box::new(List::Nil))))));
    println!("{:?}", list);

    // You can move ownership out of a Box
    let boxed = Box::new(String::from("hello"));
    let unboxed: String = *boxed;  // moves the String out, frees the box
    println!("{}", unboxed);
}
```

**Converting between Box and raw pointers (critical for FFI):**

```rust
fn main() {
    // Box → raw pointer (leak the box, you manage the memory now)
    let b = Box::new(vec![1, 2, 3]);
    let raw: *mut Vec<i32> = Box::into_raw(b);
    // `b` is consumed. No double-free. You now own `raw`.

    unsafe {
        // Use the raw pointer
        (*raw).push(4);
        println!("{:?}", *raw);

        // raw pointer → Box (reclaim ownership, will auto-free)
        let b = Box::from_raw(raw);
        println!("{:?}", b);
        // `b` dropped here, memory freed
    }
}
```

---

### 1.4 — `Rc<T>`: Reference-Counted Shared Ownership

Like `shared_ptr` in C++, or like adding `refcount` to your C structs manually — but automatic.

**Single-threaded only.** No atomic operations = faster.

```rust
use std::rc::Rc;

fn main() {
    //  ┌──────────────┐
    //  │ Rc { count: 3,│
    //  │    data: ...  }│
    //  └──────────────┘
    //    ↑     ↑     ↑
    //    a     b     c

    let a = Rc::new(vec![1, 2, 3]);
    println!("ref count: {}", Rc::strong_count(&a)); // 1

    let b = Rc::clone(&a);  // increment ref count, NOT deep clone
    println!("ref count: {}", Rc::strong_count(&a)); // 2

    let c = Rc::clone(&a);
    println!("ref count: {}", Rc::strong_count(&a)); // 3

    // All three see the same data
    println!("a: {:?}", a);
    println!("b: {:?}", b);
    println!("c: {:?}", c);

    drop(b);
    println!("after dropping b, ref count: {}", Rc::strong_count(&a)); // 2

    // The data is freed when the last Rc is dropped.

    // NOTE: Rc gives you IMMUTABLE access only.
    // a.push(4);  // ERROR: cannot borrow as mutable
    // For mutation, combine with interior mutability (see patterns below)
}
```

---

### 1.5 — `Arc<T>`: Atomic Reference Counting (Thread-Safe `Rc`)

Same as `Rc` but uses atomic operations for the refcount, so it's safe to share across threads.

```rust
use std::sync::Arc;
use std::thread;

fn main() {
    let data = Arc::new(vec![1, 2, 3, 4, 5]);
    let mut handles = vec![];

    for i in 0..3 {
        let data = Arc::clone(&data);   // cheap refcount bump
        handles.push(thread::spawn(move || {
            let sum: i32 = data.iter().sum();
            println!("Thread {i}: sum = {sum}");
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    println!("Final ref count: {}", Arc::strong_count(&data)); // 1
}
```

**`Arc` vs `Rc` — when to use which:**

| | `Rc<T>` | `Arc<T>` |
|---|---|---|
| Thread-safe? | ❌ No | ✅ Yes |
| Performance | Faster (no atomics) | Slight overhead |
| Use when | Single-threaded sharing | Cross-thread sharing |

---

### 1.6 — `Weak<T>`: Breaking Reference Cycles

Both `Rc` and `Arc` have a `Weak` variant. Like weak references — they don't keep the data alive.

```rust
use std::rc::{Rc, Weak};
use std::cell::RefCell;

// Classic example: a tree where children point back to parents
#[derive(Debug)]
struct Node {
    value: i32,
    parent: RefCell<Weak<Node>>,         // weak: doesn't own parent
    children: RefCell<Vec<Rc<Node>>>,    // strong: owns children
}

fn main() {
    let leaf = Rc::new(Node {
        value: 3,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![]),
    });

    let branch = Rc::new(Node {
        value: 5,
        parent: RefCell::new(Weak::new()),
        children: RefCell::new(vec![Rc::clone(&leaf)]),
    });

    // Set leaf's parent to branch (weak reference — no cycle!)
    *leaf.parent.borrow_mut() = Rc::downgrade(&branch);

    // Access parent through weak ref
    if let Some(parent) = leaf.parent.borrow().upgrade() {
        println!("Leaf's parent value: {}", parent.value);
    }

    println!("branch strong: {}, weak: {}",
        Rc::strong_count(&branch), Rc::weak_count(&branch));
}
```

---

### 1.7 — `NonNull<T>`: Non-Null Raw Pointer

This is for unsafe code authors. It's a raw pointer that is guaranteed non-null, enabling niche optimization (e.g., `Option<NonNull<T>>` is the same size as a raw pointer).

```rust
use std::ptr::NonNull;

fn main() {
    let mut x = 42;
    let ptr = NonNull::new(&mut x as *mut i32).expect("null pointer!");

    unsafe {
        println!("Value: {}", *ptr.as_ptr());   // 42
        *ptr.as_ptr() = 99;
        println!("Mutated: {}", *ptr.as_ptr());  // 99
    }

    // The killer feature: niche optimization
    println!("size of *mut i32:             {}", std::mem::size_of::<*mut i32>());             // 8
    println!("size of Option<*mut i32>:     {}", std::mem::size_of::<Option<*mut i32>>());     // 16 !!
    println!("size of NonNull<i32>:         {}", std::mem::size_of::<NonNull<i32>>());         // 8
    println!("size of Option<NonNull<i32>>: {}", std::mem::size_of::<Option<NonNull<i32>>>()); // 8 !!
    // ^ Option<NonNull<T>> uses null as the None variant. Zero overhead!
}
```

---

### 1.8 — `Cow<'a, T>`: Clone-On-Write

Not exactly a pointer, but acts like one. It holds either a reference (`&T`) or an owned value. It only clones when you need to mutate.

```rust
use std::borrow::Cow;

// Imagine a config parser: most values are used as-is, a few need modification
fn normalize_path(input: &str) -> Cow<'_, str> {
    if input.contains('\\') {
        // Allocation only when needed!
        Cow::Owned(input.replace('\\', "/"))
    } else {
        // Zero-cost: just borrows the input
        Cow::Borrowed(input)
    }
}

fn main() {
    let unix_path = "/usr/local/bin";
    let win_path = "C:\\Users\\dev";

    let n1 = normalize_path(unix_path);
    let n2 = normalize_path(win_path);

    println!("n1: {} (allocated: {})", n1, matches!(n1, Cow::Owned(_)));   // false
    println!("n2: {} (allocated: {})", n2, matches!(n2, Cow::Owned(_)));   // true

    // You can also force mutation — triggers clone if borrowed
    let mut lazy = Cow::Borrowed("hello");
    println!("Before: {}", lazy);
    lazy.to_mut().push_str(" world");  // clones "hello" into owned String, then appends
    println!("After:  {}", lazy);
}
```

---

### 1.9 — `Pin<P>`: Pinned Memory

This one's unique to Rust — it guarantees a value **will not move in memory**. Critical for self-referential structs and `async`/`await`.

```rust
use std::pin::Pin;
use std::marker::PhantomPinned;

// A self-referential struct: `ptr` points into `data`
struct SelfRef {
    data: String,
    ptr: *const String,   // points to `data` above
    _pin: PhantomPinned,  // opts out of Unpin — can't be moved
}

impl SelfRef {
    fn new(s: &str) -> Pin<Box<Self>> {
        let mut boxed = Box::new(SelfRef {
            data: String::from(s),
            ptr: std::ptr::null(),
            _pin: PhantomPinned,
        });

        // Set the internal pointer AFTER the data is at its final location
        let self_ptr: *const String = &boxed.data;
        unsafe {
            let mut_ref = Pin::as_mut(&mut Pin::new_unchecked(&mut *boxed));
            Pin::get_unchecked_mut(mut_ref).ptr = self_ptr;
        }

        // Once pinned, this Box can never be moved
        unsafe { Pin::new_unchecked(boxed) }
    }

    fn get_data(&self) -> &str {
        &self.data
    }

    fn get_ptr_data(&self) -> &str {
        unsafe { &*self.ptr }
    }
}

fn main() {
    let pinned = SelfRef::new("I won't move!");
    println!("data:     {}", pinned.get_data());
    println!("via ptr:  {}", pinned.get_ptr_data());
    // Both print the same thing. The internal pointer is valid because
    // Pin guarantees the data hasn't moved.

    // This would be a COMPILE ERROR:
    // let moved = *pinned;  // can't move out of Pin
}
```

---

### 1.10 — Function Pointers: `fn(T) -> U`

Just like C function pointers, but with nicer syntax.

```rust
// fn pointer type: fn(i32, i32) -> i32
// Like: typedef int (*binop)(int, int);

fn add(a: i32, b: i32) -> i32 { a + b }
fn mul(a: i32, b: i32) -> i32 { a * b }

fn apply(f: fn(i32, i32) -> i32, x: i32, y: i32) -> i32 {
    f(x, y)
}

fn main() {
    // Bare fn pointers — no captures, like C function pointers
    let ops: Vec<fn(i32, i32) -> i32> = vec![add, mul];
    for op in &ops {
        println!("{}", op(6, 7));
    }
    println!("apply add: {}", apply(add, 3, 4));

    // Closures are NOT fn pointers (they capture environment)
    let offset = 10;
    // This closure captures `offset`, so it's NOT a fn pointer
    let closure = |x: i32| x + offset;

    // For closures, use generics or trait objects:
    fn apply_closure(f: &dyn Fn(i32) -> i32, x: i32) -> i32 { f(x) }
    println!("closure: {}", apply_closure(&closure, 5));

    // But non-capturing closures CAN coerce to fn pointers:
    let no_capture = |x: i32, y: i32| x + y;
    let fp: fn(i32, i32) -> i32 = no_capture;  // works!
    println!("coerced: {}", fp(3, 4));
}
```

---

## 2. Common Patterns

### 2.1 — Interior Mutability: Mutating Behind Immutable References

In C, you'd use `mutable` fields or just cast away `const`. Rust has *safe* patterns for this:

```rust
use std::cell::{Cell, RefCell};
use std::sync::{Mutex, RwLock};

// ╔════════════════════════════════════════════════════════════╗
// ║  Type        │  Thread-safe?  │  Overhead     │  Panics?  ║
// ╠════════════════════════════════════════════════════════════╣
// ║  Cell<T>     │  ❌            │  Zero         │  ❌       ║
// ║  RefCell<T>  │  ❌            │  Runtime check│  ✅       ║
// ║  Mutex<T>    │  ✅            │  OS mutex     │  ❌*      ║
// ║  RwLock<T>   │  ✅            │  OS rwlock    │  ❌*      ║
// ╚════════════════════════════════════════════════════════════╝
// * poisoning on panic, but returns Result

fn main() {
    // ── Cell: Copy types, zero overhead ──
    struct HitCounter {
        count: Cell<u64>,  // can mutate even behind &self
    }

    impl HitCounter {
        fn hit(&self) {
            self.count.set(self.count.get() + 1);
        }
    }

    let counter = HitCounter { count: Cell::new(0) };
    counter.hit();
    counter.hit();
    counter.hit();
    println!("Hits: {}", counter.count.get()); // 3

    // ── RefCell: runtime borrow checking ──
    let data = RefCell::new(vec![1, 2, 3]);

    // Multiple immutable borrows: fine
    {
        let r1 = data.borrow();
        let r2 = data.borrow();
        println!("r1: {:?}, r2: {:?}", *r1, *r2);
    }

    // Mutable borrow
    data.borrow_mut().push(4);
    println!("After push: {:?}", data.borrow());

    // This would PANIC at runtime (not compile error!):
    // let r = data.borrow();
    // let m = data.borrow_mut();  // 💥 panic: already borrowed

    // ── Rc + RefCell = shared mutable state (single-threaded) ──
    use std::rc::Rc;
    let shared = Rc::new(RefCell::new(String::from("hello")));
    let clone1 = Rc::clone(&shared);
    let clone2 = Rc::clone(&shared);

    clone1.borrow_mut().push_str(" world");
    clone2.borrow_mut().push_str("!");
    println!("Shared: {}", shared.borrow()); // "hello world!"

    // ── Mutex: thread-safe interior mutability ──
    use std::sync::Arc;
    use std::thread;

    let shared_data = Arc::new(Mutex::new(0));
    let mut handles = vec![];

    for _ in 0..10 {
        let data = Arc::clone(&shared_data);
        handles.push(thread::spawn(move || {
            let mut lock = data.lock().unwrap();
            *lock += 1;
            // lock auto-released (RAII) when dropped
        }));
    }

    for h in handles { h.join().unwrap(); }
    println!("Mutex result: {}", *shared_data.lock().unwrap()); // 10
}
```

---

### 2.2 — Deref Coercion: Smart Pointers Acting Like References

Rust auto-derefs smart pointers. This is why `Box<String>` "just works" as a `&str`.

```rust
use std::ops::Deref;

// Build your own smart pointer!
struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> Self { MyBox(x) }
}

impl<T> Deref for MyBox<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}

fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn main() {
    let boxed = MyBox::new(String::from("Rustacean"));

    // This works because of the Deref chain:
    // &MyBox<String> → &String → &str
    greet(&boxed);

    // The compiler automatically inserts:
    // greet(&(*(&(*boxed))))
    // i.e., greet(boxed.deref().deref())

    // Standard library deref chains:
    let b: Box<String> = Box::new(String::from("hello"));
    let s: &str = &b;  // Box<String> → String → str
    println!("{}", s);

    let v: Box<Vec<i32>> = Box::new(vec![1, 2, 3]);
    let slice: &[i32] = &v;  // Box<Vec<i32>> → Vec<i32> → [i32]
    println!("{:?}", slice);
}
```

---

### 2.3 — Pointer Casting and Transmutation

For the C developer who misses `(void*)`:

```rust
fn main() {
    // ── Pointer casts with `as` ──
    let x: i32 = 42;
    let ptr: *const i32 = &x;

    // Pointer to integer (like (uintptr_t)ptr in C)
    let addr: usize = ptr as usize;
    println!("Address: {:#x}", addr);

    // Integer back to pointer
    let reconstructed: *const i32 = addr as *const i32;
    unsafe { println!("Value: {}", *reconstructed); }

    // ── Type punning (like union in C) ──
    let float: f32 = std::f32::consts::PI;
    let bits: u32 = float.to_bits();  // safe! preferred over transmute
    println!("π bits: {:#010x}", bits); // 0x40490fdb

    let back: f32 = f32::from_bits(bits);
    println!("Back to float: {}", back);

    // ── transmute: the nuclear option ──
    // Like memcpy + reinterpret_cast. Same rules as C type punning.
    unsafe {
        let raw_bytes: [u8; 4] = std::mem::transmute::<f32, [u8; 4]>(std::f32::consts::E);
        println!("e as bytes: {:?}", raw_bytes);

        // Fun: bool is guaranteed to be 0 or 1
        let truthy: bool = std::mem::transmute::<u8, bool>(1u8);
        println!("transmuted bool: {}", truthy);
        // transmute::<u8, bool>(2) is INSTANT UB. Don't.
    }

    // ── Safer alternative: pointer::cast ──
    let nums: [i32; 4] = [1, 2, 3, 4];
    let int_ptr: *const i32 = nums.as_ptr();
    let byte_ptr: *const u8 = int_ptr.cast::<u8>();  // cleaner than `as`
    unsafe {
        // Read first 4 bytes of the first integer
        for i in 0..4 {
            print!("{:02x} ", *byte_ptr.add(i));
        }
        println!();
    }
}
```

---

### 2.4 — The `Drop` Trait: Your `free()` on Steroids

```rust
struct DatabaseConnection {
    id: u32,
}

impl DatabaseConnection {
    fn new(id: u32) -> Self {
        println!("[{}] Connection opened", id);
        Self { id }
    }

    fn query(&self, sql: &str) {
        println!("[{}] Executing: {}", self.id, sql);
    }
}

impl Drop for DatabaseConnection {
    fn drop(&mut self) {
        println!("[{}] Connection closed (automatic!)", self.id);
        // In real code: close socket, release handle, etc.
    }
}

fn main() {
    let conn1 = DatabaseConnection::new(1);
    {
        let conn2 = DatabaseConnection::new(2);
        conn2.query("SELECT * FROM users");
        // conn2 dropped here — "Connection closed" printed
    }
    conn1.query("INSERT INTO logs VALUES(...)");
    // conn1 dropped here at end of main

    // You can also drop early:
    let conn3 = DatabaseConnection::new(3);
    conn3.query("BEGIN TRANSACTION");
    drop(conn3);  // explicit drop — like free() but type-safe
    println!("conn3 already cleaned up!");

    // Output order:
    // [1] Connection opened
    // [2] Connection opened
    // [2] Executing: SELECT * FROM users
    // [2] Connection closed (automatic!)
    // [1] Executing: INSERT INTO logs VALUES(...)
    // [3] Connection opened
    // [3] Executing: BEGIN TRANSACTION
    // [3] Connection closed (automatic!)
    // conn3 already cleaned up!
    // [1] Connection closed (automatic!)
}
```

---

## 3. Pro Patterns

### 3.1 — `PhantomData`: Ghost Pointers for Type Safety

Carry type information without actually storing data. Zero runtime cost.

```rust
use std::marker::PhantomData;

// Type-state pattern: compile-time state machine using zero-sized types
struct Locked;
struct Unlocked;

struct Safe<State> {
    content: String,
    _state: PhantomData<State>,  // zero-sized! no runtime cost
}

impl Safe<Locked> {
    fn new(content: &str) -> Self {
        Safe {
            content: content.to_string(),
            _state: PhantomData,
        }
    }

    fn unlock(self, password: &str) -> Result<Safe<Unlocked>, Safe<Locked>> {
        if password == "swordfish" {
            Ok(Safe {
                content: self.content,
                _state: PhantomData,
            })
        } else {
            Err(self)
        }
    }
}

impl Safe<Unlocked> {
    fn read(&self) -> &str {
        &self.content
    }

    fn lock(self) -> Safe<Locked> {
        Safe {
            content: self.content,
            _state: PhantomData,
        }
    }
}

fn main() {
    let safe = Safe::<Locked>::new("💎 The Crown Jewels 💎");

    // safe.read();  // COMPILE ERROR: no method `read` on Safe<Locked>

    match safe.unlock("swordfish") {
        Ok(opened) => {
            println!("Contents: {}", opened.read());  // works!
            let _relocked = opened.lock();
            // _relocked.read();  // COMPILE ERROR again!
        }
        Err(_) => println!("Wrong password!"),
    }
}
```

---

### 3.2 — Arena Allocation: Bump Allocators with Lifetimes

Allocate many objects, free them all at once. Like memory pools in C game engines.

```rust
// Simple typed arena using standard library concepts
struct Arena {
    chunks: RefCell<Vec<Vec<u8>>>,
}

use std::cell::RefCell;

impl Arena {
    fn new() -> Self {
        Arena {
            chunks: RefCell::new(Vec::new()),
        }
    }

    fn alloc<T>(&self, value: T) -> &T {
        let layout_size = std::mem::size_of::<T>();
        let align = std::mem::align_of::<T>();

        // Allocate aligned storage
        let mut storage = Vec::<u8>::with_capacity(layout_size + align);
        let ptr = storage.as_mut_ptr();

        // Align the pointer
        let aligned = ((ptr as usize + align - 1) / align * align) as *mut T;

        unsafe {
            std::ptr::write(aligned, value);
        }

        // Store the backing memory so it lives as long as the arena
        self.chunks.borrow_mut().push(storage);

        // Return a reference tied to the arena's lifetime
        unsafe { &*aligned }
    }
}

#[derive(Debug)]
struct Monster {
    name: &'static str,
    hp: i32,
}

fn main() {
    let arena = Arena::new();

    let m1 = arena.alloc(Monster { name: "Goblin", hp: 30 });
    let m2 = arena.alloc(Monster { name: "Dragon", hp: 500 });
    let m3 = arena.alloc(Monster { name: "Slime", hp: 10 });

    // All valid simultaneously — no individual frees needed
    println!("{:?}", m1);
    println!("{:?}", m2);
    println!("{:?}", m3);

    // When `arena` drops, ALL memory freed at once.
    // In real code, use the `bumpalo` or `typed-arena` crate.
}
```

For production code, use the `bumpalo` crate:
```rust
// With bumpalo (cargo add bumpalo --features collections):
// use bumpalo::Bump;
// let bump = Bump::new();
// let x = bump.alloc(42);
// let s = bump.alloc_str("arena-allocated string!");
// let v = bumpalo::vec![in &bump; 1, 2, 3];
```

---

### 3.3 — Custom Smart Pointers with `Deref` + `Drop`

Building a copy-on-write pointer from scratch:

```rust
use std::ops::Deref;

/// A smart pointer that counts how many times the inner value is accessed.
struct Spy<T> {
    inner: T,
    reads: std::cell::Cell<usize>,
}

impl<T> Spy<T> {
    fn new(value: T) -> Self {
        Spy {
            inner: value,
            reads: std::cell::Cell::new(0),
        }
    }

    fn read_count(&self) -> usize {
        self.reads.get()
    }
}

impl<T> Deref for Spy<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.reads.set(self.reads.get() + 1);
        &self.inner
    }
}

impl<T: std::fmt::Debug> Drop for Spy<T> {
    fn drop(&mut self) {
        println!(
            "🕵️ Spy dropped. {:?} was accessed {} times",
            self.inner,
            self.reads.get()
        );
    }
}

fn main() {
    let password = Spy::new(String::from("hunter2"));

    // Each deref is tracked
    println!("Length: {}", password.len());       // deref #1
    println!("Upper: {}", password.to_uppercase()); // deref #2
    println!("Contains 'hunt': {}", password.contains("hunt")); // deref #3

    println!("Total reads: {}", password.read_count()); // 3

    // Drop prints: 🕵️ Spy dropped. "hunter2" was accessed 3 times
}
```

---

### 3.4 — Pointer Provenance and `strict_provenance` (Bleeding Edge)

This is Rust's answer to the pointer provenance problems that also plague C (P2318R1 in C23!):

```rust
#![allow(unstable_features)]
// In nightly: #![feature(strict_provenance)]

fn main() {
    let arr = [10u32, 20, 30, 40, 50];

    let ptr = arr.as_ptr();

    // ── Instead of casting ptr → usize → ptr (loses provenance): ──
    // Bad (but works today):
    // let addr = ptr as usize;
    // let new_ptr = addr as *const u32;  // provenance lost!

    // ── Use these instead: ──
    let addr = ptr.addr();  // extract address WITHOUT destroying provenance
    println!("Address: {:#x}", addr);

    // Create a new pointer with provenance from `ptr` but a different address
    let ptr_to_third = ptr.wrapping_add(2);
    unsafe {
        println!("Third element: {}", *ptr_to_third); // 30
    }

    // map_addr: modify address while preserving provenance
    let aligned_ptr = ptr.map_addr(|a| (a + 15) & !15);
    println!("Aligned addr: {:#x}", aligned_ptr.addr());

    // Why this matters: Miri and future hardware (CHERI) track provenance.
    // Pointers aren't just integers. A ptr cast through usize loses its
    // "permission" to access memory in strict provenance models.
}
```

---

### 3.5 — `MaybeUninit<T>`: Uninitialized Memory (Like C, But Safe-ish)

Your C `malloc` returns uninitialized memory. Rust's equivalent:

```rust
use std::mem::MaybeUninit;

fn main() {
    // ── Initialize an array element-by-element ──
    // In C: int arr[1000]; for (int i = 0; i < 1000; i++) arr[i] = i*i;
    // In Rust, you can't have uninitialized [i32; 1000] safely. Use MaybeUninit:

    let mut arr: [MaybeUninit<i32>; 10] = unsafe {
        MaybeUninit::uninit().assume_init()
        // This is safe because MaybeUninit<i32> doesn't require initialization
    };

    for i in 0..10 {
        arr[i].write((i * i) as i32);
    }

    // Transmute to initialized type (all elements are now written)
    let arr: [i32; 10] = unsafe {
        // ptr::read is needed because we can't move out of arrays normally
        std::ptr::read(&arr as *const [MaybeUninit<i32>; 10] as *const [i32; 10])
    };

    println!("{:?}", arr); // [0, 1, 4, 9, 16, 25, 36, 49, 64, 81]

    // ── Partially initialize a struct ──
    #[derive(Debug)]
    struct BigStruct {
        id: u64,
        name: String,
        data: [u8; 1024],
    }

    let big = unsafe {
        let mut s = MaybeUninit::<BigStruct>::uninit();
        let ptr = s.as_mut_ptr();

        // Initialize field by field (like C designated initializers)
        std::ptr::addr_of_mut!((*ptr).id).write(42);
        std::ptr::addr_of_mut!((*ptr).name).write(String::from("chunky"));
        std::ptr::addr_of_mut!((*ptr).data).write([0xAB; 1024]);

        s.assume_init()
    };

    println!("id: {}, name: {}, data[0]: {:#x}", big.id, big.name, big.data[0]);
}
```

---

### 3.6 — Intrusive Linked List with Raw Pointers

The classic unsafe data structure. This is how you'd build it in C, but with Rust ownership layered on top:

```rust
use std::ptr;

struct Node<T> {
    data: T,
    next: *mut Node<T>,
    prev: *mut Node<T>,
}

struct LinkedList<T> {
    head: *mut Node<T>,
    tail: *mut Node<T>,
    len: usize,
}

impl<T: std::fmt::Debug> LinkedList<T> {
    fn new() -> Self {
        LinkedList {
            head: ptr::null_mut(),
            tail: ptr::null_mut(),
            len: 0,
        }
    }

    fn push_back(&mut self, data: T) {
        let node = Box::into_raw(Box::new(Node {
            data,
            next: ptr::null_mut(),
            prev: self.tail,
        }));

        if self.tail.is_null() {
            self.head = node;
        } else {
            unsafe { (*self.tail).next = node; }
        }
        self.tail = node;
        self.len += 1;
    }

    fn push_front(&mut self, data: T) {
        let node = Box::into_raw(Box::new(Node {
            data,
            next: self.head,
            prev: ptr::null_mut(),
        }));

        if self.head.is_null() {
            self.tail = node;
        } else {
            unsafe { (*self.head).prev = node; }
        }
        self.head = node;
        self.len += 1;
    }

    fn pop_front(&mut self) -> Option<T> {
        if self.head.is_null() {
            return None;
        }

        unsafe {
            let node = Box::from_raw(self.head);
            self.head = node.next;

            if self.head.is_null() {
                self.tail = ptr::null_mut();
            } else {
                (*self.head).prev = ptr::null_mut();
            }

            self.len -= 1;
            Some(node.data)
        }
    }

    fn iter(&self) -> impl Iterator<Item = &T> {
        struct Iter<'a, T> {
            current: *const Node<T>,
            _marker: std::marker::PhantomData<&'a T>,
        }

        impl<'a, T> Iterator for Iter<'a, T> {
            type Item = &'a T;
            fn next(&mut self) -> Option<Self::Item> {
                if self.current.is_null() {
                    None
                } else {
                    unsafe {
                        let data = &(*self.current).data;
                        self.current = (*self.current).next;
                        Some(data)
                    }
                }
            }
        }

        Iter {
            current: self.head,
            _marker: std::marker::PhantomData,
        }
    }
}

impl<T> Drop for LinkedList<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}

fn main() {
    let mut list = LinkedList::new();

    list.push_back("world");
    list.push_front("hello");
    list.push_back("!");

    print!("List: ");
    for item in list.iter() {
        print!("{} ", item);
    }
    println!("(len: {})", list.len);

    while let Some(val) = list.pop_front() {
        println!("Popped: {}", val);
    }
    // All nodes freed properly via Drop
}
```

---

### 3.7 — Variance and `PhantomData` in Unsafe Code

This is critical when building containers with raw pointers. Get it wrong and the borrow checker can't protect you:

```rust
use std::marker::PhantomData;
use std::ptr::NonNull;

// WRONG — covariant over T, but we OWN T (need invariance or drop check)
struct NaiveVec<T> {
    ptr: NonNull<T>,  // NonNull is covariant over T
    len: usize,
    cap: usize,
}

// RIGHT — PhantomData<T> signals "I own T values"
struct ProperVec<T> {
    ptr: NonNull<T>,
    len: usize,
    cap: usize,
    _owns_t: PhantomData<T>,  // tells dropck we drop T values
}

// Why this matters:
fn main() {
    // Without PhantomData, the compiler might allow dangling references
    // in certain edge cases involving lifetimes and drop order.
    // PhantomData<T> tells the compiler:
    //   "this type logically owns values of type T"
    //   "when I'm dropped, T's destructors need to run"

    // The three phantom flavors:
    // PhantomData<T>          — "I own T" (covariant, dropck)
    // PhantomData<*const T>   — "I reference T" (covariant, no dropck)
    // PhantomData<*mut T>     — "I mutably reference T" (invariant, no dropck)
    // PhantomData<fn(T)>      — "I consume T" (contravariant)
    // PhantomData<fn() -> T>  — "I produce T" (covariant)

    println!("size of PhantomData<String>: {}", std::mem::size_of::<PhantomData<String>>()); // 0
    println!("It's truly zero-sized!");
}
```

---

### 3.8 — Thin Wrappers over FFI Pointers (The Newtype Pattern)

The idiomatic way to wrap C library handles:

```rust
use std::ffi::CString;
use std::ptr;

// Imagine this is a C library
mod ffi {
    use std::ffi::c_char;

    // Opaque handle (like typedef struct Database* DatabaseHandle; in C)
    #[repr(C)]
    pub struct RawDatabase {
        _private: [u8; 0],  // opaque! can't construct in Rust
    }

    extern "C" {
        // Simulated — in real code these would be in a C library
        // pub fn db_open(path: *const c_char) -> *mut RawDatabase;
        // pub fn db_close(db: *mut RawDatabase);
        // pub fn db_execute(db: *mut RawDatabase, sql: *const c_char) -> i32;
    }
}

// Safe Rust wrapper
struct Database {
    handle: ptr::NonNull<ffi::RawDatabase>,
}

impl Database {
    fn open(path: &str) -> Result<Self, String> {
        let c_path = CString::new(path).map_err(|e| e.to_string())?;

        // In real code: let raw = unsafe { ffi::db_open(c_path.as_ptr()) };
        let raw: *mut ffi::RawDatabase = ptr::null_mut(); // placeholder

        ptr::NonNull::new(raw)
            .map(|handle| Database { handle })
            .ok_or_else(|| "Failed to open database".to_string())
    }

    fn execute(&self, sql: &str) -> Result<(), String> {
        let c_sql = CString::new(sql).map_err(|e| e.to_string())?;
        // In real code:
        // let result = unsafe { ffi::db_execute(self.handle.as_ptr(), c_sql.as_ptr()) };
        println!("Would execute: {}", sql);
        Ok(())
    }
}

impl Drop for Database {
    fn drop(&mut self) {
        // In real code:
        // unsafe { ffi::db_close(self.handle.as_ptr()); }
        println!("Database handle closed");
    }
}

// Mark it Send/Sync if the C library is thread-safe
// unsafe impl Send for Database {}
// unsafe impl Sync for Database {}

fn main() {
    println!("This is the pattern used by every Rust FFI wrapper crate:");
    println!("  • Raw C pointer inside");
    println!("  • Safe Rust API outside");
    println!("  • Drop handles cleanup");
    println!("  • NonNull for niche optimization");
}
```

---

### 3.9 — Stacked Borrows Mental Model (How Miri Thinks)

Understanding this prevents subtle UB in unsafe code:

```rust
fn main() {
    // The "stacked borrows" model: every memory location has a stack
    // of "permissions." Creating a reference pushes a permission;
    // using an older reference pops everything above it.

    let mut x = 42i32;

    // Permission stack for x: [x(Write)]

    let ptr1: *mut i32 = &mut x;
    // Stack: [x(Write), ptr1(Write)]

    let ptr2: *mut i32 = &mut x;
    // Stack: [x(Write), ptr2(Write)]
    // ptr1's permission was popped!

    unsafe {
        // Using ptr2 is fine — it's on top
        *ptr2 = 100;
        println!("ptr2 wrote: {}", x);

        // Using ptr1 would be UB! Its permission was invalidated.
        // *ptr1 = 200;  // 💥 Miri would catch this!
    }

    // ── How to correctly have multiple mutable raw pointers: ──
    let mut y = 42i32;
    let ptr = &mut y as *mut i32;

    unsafe {
        // Derive new pointers FROM the original, don't create new borrows
        let ptr_a = ptr;
        let ptr_b = ptr;

        // Both derived from `ptr`, both valid as long as we don't
        // interleave with safe references to `y`
        *ptr_a = 10;
        *ptr_b = 20;
        println!("y = {}", *ptr); // 20
    }
}
```

---

### 3.10 — The Grand Unified Example: A Lock-Free Stack

Putting it all together — raw pointers, atomics, `Box`, `unsafe`, provenance-aware code:

```rust
use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::fmt::Debug;

/// A lock-free stack using Treiber's algorithm.
/// Multiple threads can push/pop concurrently without locks.
struct LockFreeStack<T> {
    head: AtomicPtr<Node<T>>,
}

struct Node<T> {
    data: T,
    next: *mut Node<T>,
}

impl<T> LockFreeStack<T> {
    fn new() -> Self {
        LockFreeStack {
            head: AtomicPtr::new(ptr::null_mut()),
        }
    }

    fn push(&self, data: T) {
        let new_node = Box::into_raw(Box::new(Node {
            data,
            next: ptr::null_mut(),
        }));

        loop {
            let old_head = self.head.load(Ordering::Relaxed);
            unsafe { (*new_node).next = old_head; }

            // CAS: if head is still old_head, set it to new_node
            if self
                .head
                .compare_exchange_weak(
                    old_head,
                    new_node,
                    Ordering::Release,
                    Ordering::Relaxed,
                )
                .is_ok()
            {
                break;
            }
            // If CAS failed, another thread modified head. Retry.
        }
    }

    fn pop(&self) -> Option<T> {
        loop {
            let old_head = self.head.load(Ordering::Acquire);
            if old_head.is_null() {
                return None;
            }

            let next = unsafe { (*old_head).next };

            if self
                .head
                .compare_exchange_weak(
                    old_head,
                    next,
                    Ordering::Release,
                    Ordering::Relaxed,
                )
                .is_ok()
            {
                // We own old_head now. Reclaim it.
                let node = unsafe { Box::from_raw(old_head) };
                return Some(node.data);
            }
        }
    }
}

impl<T> Drop for LockFreeStack<T> {
    fn drop(&mut self) {
        while self.pop().is_some() {}
    }
}

// SAFETY: The atomic operations ensure thread safety
unsafe impl<T: Send> Send for LockFreeStack<T> {}
unsafe impl<T: Send> Sync for LockFreeStack<T> {}

fn main() {
    use std::sync::Arc;
    use std::thread;

    let stack = Arc::new(LockFreeStack::new());
    let mut handles = vec![];

    // 4 producer threads
    for t in 0..4 {
        let stack = Arc::clone(&stack);
        handles.push(thread::spawn(move || {
            for i in 0..100 {
                stack.push(t * 100 + i);
            }
        }));
    }

    for h in handles {
        h.join().unwrap();
    }

    // Drain the stack
    let mut count = 0;
    while let Some(_val) = stack.pop() {
        count += 1;
    }
    println!("Popped {} items from lock-free stack!", count); // 400
}
```

---

## Quick Reference Card

```text
╔═══════════════════╦══════════════════════════════════════════════════╗
║  Rust             ║  C Equivalent                                   ║
╠═══════════════════╬══════════════════════════════════════════════════╣
║  &T               ║  const T* (guaranteed non-null, valid)          ║
║  &mut T           ║  T* (exclusive, non-null, valid)                ║
║  *const T         ║  const T*                                       ║
║  *mut T           ║  T*                                             ║
║  Box<T>           ║  T* via malloc (auto-free, single owner)        ║
║  Rc<T>            ║  T* with refcount (shared, single-thread)       ║
║  Arc<T>           ║  T* with atomic refcount (shared, multi-thread) ║
║  Weak<T>          ║  T* with weak refcount (no prevent free)        ║
║  NonNull<T>       ║  T* __attribute__((nonnull))                    ║
║  Cow<'a, T>       ║  const T* that copies on write                  ║
║  Pin<Box<T>>      ║  T* const (address is frozen)                   ║
║  fn(A) -> B       ║  B (*)(A)                                       ║
║  &dyn Trait       ║  struct { void* data; vtable* vt; }             ║
║  &[T]             ║  struct { const T* ptr; size_t len; }           ║
║  Option<&T>       ║  const T* (NULL = None)                         ║
║  Cell<T>          ║  volatile T (sort of)                           ║
║  RefCell<T>       ║  T + runtime borrow flag                        ║
║  Mutex<T>         ║  pthread_mutex_t + T                            ║
║  MaybeUninit<T>   ║  T (uninitialized)                              ║
╚═══════════════════╩══════════════════════════════════════════════════╝
```

**The golden rules for a C dev coming to Rust:**

1. **Reach for `&T` / `&mut T` first.** 99% of the time, that's all you need.
2. **Use `Box<T>` when you need heap allocation** with clear single ownership.
3. **Use `Rc/Arc` when ownership is genuinely shared.** This is rare — question why you need it.
4. **Use raw pointers only at FFI boundaries or when building data structures** that genuinely can't express their invariants with safe Rust.
5. **Wrap every `unsafe` in a safe API.** The `unsafe` block is your promise: "I, the programmer, have verified the invariants the compiler can't check."
6. **Run `cargo miri test` regularly.** It catches UB that tests and sanitizers miss.
