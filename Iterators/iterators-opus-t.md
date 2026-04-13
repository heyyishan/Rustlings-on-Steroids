# Rust Functional Features: Functions, Iterators & Closures

## The Absolute Banger Guide 🔥

---

# PART 1: FUNCTIONS — HOW PROS ACTUALLY WRITE THEM

## Basic Syntax (the warm-up)

```rust
// C:  int add(int a, int b) { return a + b; }
// Rust:
fn add(a: i32, b: i32) -> i32 {
    a + b  // no semicolon = implicit return (last expression)
}

// explicit return (use sparingly, only for early returns)
fn divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        return None;  // early return
    }
    Some(a / b)  // implicit return
}
```

## Unit Type `()` — The "I return nothing" type

```rust
// No return type = returns ()
fn greet(name: &str) {
    println!("yo {}", name);
}

// Same as:
fn greet_explicit(name: &str) -> () {
    println!("yo {}", name);
}

// () is a real value, you can use it
let nothing: () = greet("bestie");
```

## Never Type `!` — Function that never returns

```rust
// For functions that panic, loop forever, or exit
fn crash() -> ! {
    panic!("skill issue");
}

fn infinite() -> ! {
    loop {
        // grinding forever
    }
}

// Useful in match arms
let value: i32 = match some_option {
    Some(n) => n,
    None => panic!("gg"),  // ! coerces to any type
};
```

---

## Pro Function Signatures

### Taking References (the default move)

```rust
// ❌ noob: takes ownership for no reason
fn len_bad(s: String) -> usize {
    s.len()
}

// ✅ pro: borrows, caller keeps ownership
fn len_good(s: &str) -> usize {
    s.len()
}

// ✅ pro: takes &str not &String (more flexible)
let s = String::from("hello");
let lit = "world";
len_good(&s);   // works
len_good(lit);  // also works
```

### Slice Parameters > Specific Collection Types

```rust
// ❌ meh: only works with Vec
fn sum_vec(nums: &Vec<i32>) -> i32 {
    nums.iter().sum()
}

// ✅ based: works with Vec, array, slice, anything
fn sum_slice(nums: &[i32]) -> i32 {
    nums.iter().sum()
}

sum_slice(&vec![1, 2, 3]);      // Vec
sum_slice(&[1, 2, 3]);          // array
sum_slice(&[1, 2, 3, 4][1..3]); // slice of array
```

### Generic Functions

```rust
// Basic generic
fn first<T>(items: &[T]) -> Option<&T> {
    items.first()
}

// Multiple type params
fn zip_em<A, B>(a: A, b: B) -> (A, B) {
    (a, b)
}

// With trait bounds (T must implement Display)
fn print_it<T: std::fmt::Display>(thing: T) {
    println!("{}", thing);
}

// Multiple bounds
fn clone_and_print<T: Clone + std::fmt::Debug>(thing: &T) {
    let cloned = thing.clone();
    println!("{:?}", cloned);
}
```

### `where` Clauses — When Bounds Get Messy

```rust
// ❌ unreadable
fn process<T: Clone + Default + std::fmt::Debug, U: AsRef<str> + Clone>(t: T, u: U) { }

// ✅ clean af with where
fn process<T, U>(t: T, u: U)
where
    T: Clone + Default + std::fmt::Debug,
    U: AsRef<str> + Clone,
{
    // ...
}

// where can express things bounds can't
fn ensure_same<T, U>(t: T, u: U)
where
    T: Iterator,
    U: Iterator<Item = T::Item>,  // U yields same type as T
{
    // ...
}
```

### `impl Trait` — The Sigma Syntax

```rust
// In argument position: "accepts anything implementing this trait"
fn print_all(iter: impl Iterator<Item = i32>) {
    for x in iter {
        print!("{} ", x);
    }
}

// Same as:
fn print_all_verbose<T: Iterator<Item = i32>>(iter: T) { ... }

// In return position: "returns SOME type implementing this trait"
fn make_iter() -> impl Iterator<Item = i32> {
    vec![1, 2, 3].into_iter()  // caller doesn't know it's a vec::IntoIter
}

// Why is this fire? Lets you return closures and complex iterator chains
fn evens_doubled() -> impl Iterator<Item = i32> {
    (0..100)
        .filter(|n| n % 2 == 0)
        .map(|n| n * 2)
    // actual type is Filter<Map<Range<i32>, ...>> — nobody wants to write that
}
```

### Turbofish `::<>` — Explicit Type Params

```rust
// When Rust can't infer the type
let nums: Vec<i32> = vec![1, 2, 3];
let parsed = "42".parse::<i32>().unwrap();  // turbofish
let collected = (0..5).collect::<Vec<_>>();  // turbofish with inference

// Without turbofish, you'd annotate the variable:
let collected: Vec<i32> = (0..5).collect();
```

---

## Pro Patterns for Functions

### Builder-Style Method Chaining

```rust
struct Query {
    table: String,
    limit: Option<usize>,
    offset: Option<usize>,
}

impl Query {
    fn new(table: impl Into<String>) -> Self {
        Self { table: table.into(), limit: None, offset: None }
    }

    // take self, return Self — enables chaining
    fn limit(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self
    }

    fn offset(mut self, n: usize) -> Self {
        self.offset = Some(n);
        self
    }
}

// usage: reads like english
let q = Query::new("users").limit(10).offset(20);
```

### Accepting Multiple Types with `Into`

```rust
// ❌ inflexible
fn greet(name: String) { ... }

// ✅ accepts String, &str, Cow<str>, etc.
fn greet(name: impl Into<String>) {
    let name = name.into();
    println!("hello {}", name);
}

greet("literal");           // &str
greet(String::from("owned")); // String
greet(some_cow_string);      // Cow<str>
```

### Accepting Multiple Reference Types with `AsRef`

```rust
// Works with String, &str, OsString, PathBuf, etc.
fn read_file(path: impl AsRef<std::path::Path>) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

read_file("file.txt");              // &str
read_file(String::from("file.txt")); // String
read_file(std::path::Path::new("file.txt")); // &Path
```

### Option/Result Return Types

```rust
// Return Option when absence is normal
fn find_user(id: u64) -> Option<User> { ... }

// Return Result when failure needs info
fn parse_config(path: &str) -> Result<Config, ConfigError> { ... }

// Use anyhow/thiserror for real apps
fn do_stuff() -> anyhow::Result<()> {
    let config = parse_config("app.toml")?;
    let user = find_user(config.user_id).ok_or(anyhow::anyhow!("no user"))?;
    Ok(())
}
```

### Multiple Return Values with Tuples

```rust
fn min_max(nums: &[i32]) -> Option<(i32, i32)> {
    let min = *nums.iter().min()?;
    let max = *nums.iter().max()?;
    Some((min, max))
}

let (min, max) = min_max(&[3, 1, 4, 1, 5]).unwrap();
```

---

# PART 2: ITERATORS — THE CORE OF IDIOMATIC RUST

## What's an Iterator?

```rust
// Iterator is just a trait:
trait Iterator {
    type Item;  // what it yields
    fn next(&mut self) -> Option<Self::Item>;  // give me the next one
}

// That's it. Everything else is built on this.
```

## The Three Iterator Methods (memorize these fr)

```rust
let vec = vec![1, 2, 3];

// .iter() — borrows, yields &T
for x in vec.iter() {
    // x is &i32
}
// vec still usable

// .iter_mut() — mutably borrows, yields &mut T
let mut vec = vec![1, 2, 3];
for x in vec.iter_mut() {
    *x *= 2;  // x is &mut i32
}

// .into_iter() — takes ownership, yields T
for x in vec.into_iter() {
    // x is i32 (owned)
}
// vec is gone, consumed
```

### The `for` Loop Secret

```rust
// These are the same:
for x in &vec { }      // calls vec.iter()
for x in &mut vec { }  // calls vec.iter_mut()
for x in vec { }       // calls vec.into_iter()
```

---

## Iterator Adapters (lazy transforms)

### `map` — Transform Each Element

```rust
let nums = vec![1, 2, 3];
let doubled: Vec<i32> = nums.iter()
    .map(|x| x * 2)
    .collect();
// [2, 4, 6]

// map with method reference
let strings: Vec<String> = ["a", "b", "c"].iter()
    .map(|s| s.to_uppercase())  // or: .map(str::to_uppercase)
    .collect();
```

### `filter` — Keep Only Matching

```rust
let nums: Vec<i32> = (0..10)
    .filter(|n| n % 2 == 0)  // keep evens
    .collect();
// [0, 2, 4, 6, 8]

// filter with boolean field
let active: Vec<_> = users.iter()
    .filter(|u| u.is_active)
    .collect();
```

### `filter_map` — Filter + Map in One (based)

```rust
// Instead of .filter().map() or .map().filter()
let nums: Vec<i32> = strings.iter()
    .filter_map(|s| s.parse::<i32>().ok())  // parse, keep successes
    .collect();

// Returns Some(x) to keep, None to skip
let evens: Vec<_> = (0..10)
    .filter_map(|n| if n % 2 == 0 { Some(n * 10) } else { None })
    .collect();
```

### `flat_map` — Map Then Flatten

```rust
let words = vec!["hello world", "foo bar"];
let chars: Vec<char> = words.iter()
    .flat_map(|s| s.chars())
    .collect();
// ['h', 'e', 'l', 'l', 'o', ' ', 'w', ...]

// Useful for nested stuff
let nested = vec![vec![1, 2], vec![3, 4]];
let flat: Vec<i32> = nested.into_iter()
    .flat_map(|v| v)
    .collect();
// [1, 2, 3, 4]
```

### `flatten` — Flatten One Level

```rust
let nested = vec![vec![1, 2], vec![3, 4]];
let flat: Vec<i32> = nested.into_iter()
    .flatten()
    .collect();

// Also flattens Option/Result!
let opts = vec![Some(1), None, Some(3)];
let values: Vec<i32> = opts.into_iter()
    .flatten()  // Some becomes value, None disappears
    .collect();
// [1, 3]
```

### `take` and `skip`

```rust
// take: only first N
let first_5: Vec<_> = (0..100).take(5).collect();
// [0, 1, 2, 3, 4]

// skip: skip first N
let after_5: Vec<_> = (0..10).skip(5).collect();
// [5, 6, 7, 8, 9]

// combo
let middle: Vec<_> = (0..20).skip(5).take(10).collect();
// [5, 6, 7, 8, 9, 10, 11, 12, 13, 14]
```

### `take_while` and `skip_while`

```rust
// take_while: take until predicate fails
let nums: Vec<_> = [1, 2, 3, 10, 4, 5].iter()
    .take_while(|&&n| n < 10)
    .collect();
// [1, 2, 3]  — stops at 10, doesn't see 4, 5

// skip_while: skip until predicate fails
let nums: Vec<_> = [1, 2, 3, 10, 4, 5].iter()
    .skip_while(|&&n| n < 10)
    .collect();
// [10, 4, 5]
```

### `enumerate` — Get Index Too

```rust
for (idx, val) in ["a", "b", "c"].iter().enumerate() {
    println!("{}: {}", idx, val);
}
// 0: a
// 1: b
// 2: c

// In a chain
let indexed: Vec<_> = (10..15)
    .enumerate()
    .map(|(i, n)| format!("[{}] = {}", i, n))
    .collect();
```

### `zip` — Pair Two Iterators

```rust
let names = vec!["Alice", "Bob"];
let ages = vec![30, 25];

let people: Vec<_> = names.iter()
    .zip(ages.iter())
    .collect();
// [("Alice", 30), ("Bob", 25)]

// Unzip does the opposite
let pairs = vec![("a", 1), ("b", 2)];
let (letters, nums): (Vec<_>, Vec<_>) = pairs.into_iter().unzip();
```

### `chain` — Concatenate Iterators

```rust
let first = [1, 2, 3];
let second = [4, 5, 6];

let all: Vec<_> = first.iter()
    .chain(second.iter())
    .collect();
// [1, 2, 3, 4, 5, 6]
```

### `cycle` — Repeat Forever

```rust
let pattern = [1, 2, 3];
let repeated: Vec<_> = pattern.iter()
    .cycle()
    .take(10)
    .collect();
// [1, 2, 3, 1, 2, 3, 1, 2, 3, 1]
```

### `rev` — Reverse

```rust
let backwards: Vec<_> = (0..5).rev().collect();
// [4, 3, 2, 1, 0]

// Requires DoubleEndedIterator
```

### `peekable` — Look Ahead Without Consuming

```rust
let mut iter = [1, 2, 3].iter().peekable();

assert_eq!(iter.peek(), Some(&&1));  // look
assert_eq!(iter.next(), Some(&1));   // consume
assert_eq!(iter.peek(), Some(&&2));  // look at next
```

### `step_by` — Skip Every N

```rust
let evens: Vec<_> = (0..10).step_by(2).collect();
// [0, 2, 4, 6, 8]
```

### `inspect` — Debug Mid-Chain

```rust
let result: Vec<_> = (0..5)
    .inspect(|x| println!("before: {}", x))
    .map(|x| x * 2)
    .inspect(|x| println!("after: {}", x))
    .collect();
// Prints the values at each stage — great for debugging
```

### `cloned` and `copied`

```rust
let v = vec![1, 2, 3];

// .iter() gives &i32, we want i32
let owned: Vec<i32> = v.iter().copied().collect();  // for Copy types
let owned: Vec<i32> = v.iter().cloned().collect();  // for Clone types

// .copied() is preferred when type is Copy (more explicit)
```

---

## Consuming Adapters (they eat the iterator)

### `collect` — The GOAT

```rust
// Into Vec
let v: Vec<i32> = (0..5).collect();

// Into HashMap
let map: HashMap<&str, i32> = [("a", 1), ("b", 2)].into_iter().collect();

// Into String
let s: String = ['h', 'e', 'l', 'l', 'o'].iter().collect();

// Into Result<Vec, E> — fails fast!
let results: Result<Vec<i32>, _> = ["1", "2", "x"]
    .iter()
    .map(|s| s.parse::<i32>())
    .collect();
// Err(...) because "x" failed
```

### `sum` and `product`

```rust
let total: i32 = (1..=10).sum();       // 55
let factorial: i32 = (1..=5).product(); // 120

// Works with custom types that impl Sum/Product
```

### `count`

```rust
let num_evens = (0..100).filter(|n| n % 2 == 0).count();  // 50
```

### `fold` — Accumulate Into Anything

```rust
// fold(initial_value, |accumulator, element| -> new_acc)
let sum = (1..=5).fold(0, |acc, n| acc + n);  // 15

// Building a string
let sentence = ["hello", "world"].iter()
    .fold(String::new(), |mut acc, word| {
        if !acc.is_empty() { acc.push(' '); }
        acc.push_str(word);
        acc
    });
// "hello world"

// Fold is the ULTIMATE adapter — everything else is fold in disguise
// sum() = fold(0, |a, b| a + b)
// product() = fold(1, |a, b| a * b)
// count() = fold(0, |a, _| a + 1)
```

### `reduce` — Fold Without Initial Value

```rust
// Uses first element as initial
let max = [3, 1, 4, 1, 5].iter().copied().reduce(|a, b| a.max(b));
// Some(5)

// Returns None on empty iterator
let empty: Option<i32> = [].iter().copied().reduce(|a, b| a + b);
// None
```

### `min`, `max`, `min_by`, `max_by`

```rust
let min = [3, 1, 4].iter().min();  // Some(&1)
let max = [3, 1, 4].iter().max();  // Some(&4)

// With custom comparison
let longest = ["hi", "hello", "hey"].iter()
    .max_by_key(|s| s.len());
// Some(&"hello")

let cheapest = products.iter()
    .min_by(|a, b| a.price.partial_cmp(&b.price).unwrap());
```

### `find` and `position`

```rust
// find: first matching element
let first_even = (0..10).find(|n| n % 2 == 0);  // Some(0)

// position: index of first match
let idx = [10, 20, 30].iter().position(|&n| n == 20);  // Some(1)

// rposition: from the end
let last_idx = [1, 2, 2, 3].iter().rposition(|&n| n == 2);  // Some(2)
```

### `any` and `all`

```rust
let has_negative = [-1, 2, 3].iter().any(|&n| n < 0);  // true
let all_positive = [1, 2, 3].iter().all(|&n| n > 0);   // true

// Short-circuits! Stops as soon as answer is known
```

### `nth`

```rust
let third = (10..20).nth(2);  // Some(12) — 0-indexed
let missing = (0..5).nth(100); // None
```

### `last`

```rust
let last = (0..10).last();  // Some(9)
// Must consume entire iterator!
```

### `partition`

```rust
let (evens, odds): (Vec<_>, Vec<_>) = (0..10)
    .partition(|n| n % 2 == 0);
// evens: [0, 2, 4, 6, 8]
// odds: [1, 3, 5, 7, 9]
```

---

## Creating Your Own Iterators

### The Manual Way

```rust
struct Counter {
    count: u32,
    max: u32,
}

impl Counter {
    fn new(max: u32) -> Self {
        Self { count: 0, max }
    }
}

impl Iterator for Counter {
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < self.max {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}

// Now it works with everything!
let v: Vec<_> = Counter::new(5).collect();  // [1, 2, 3, 4, 5]
let sum: u32 = Counter::new(10).sum();      // 55
```

### The Easy Way with `std::iter::from_fn`

```rust
let mut count = 0;
let counter = std::iter::from_fn(move || {
    count += 1;
    if count <= 5 { Some(count) } else { None }
});

let v: Vec<_> = counter.collect();  // [1, 2, 3, 4, 5]
```

### Using `std::iter::successors`

```rust
// Each element is derived from the previous
let powers_of_2: Vec<_> = std::iter::successors(Some(1), |&n| {
    let next = n * 2;
    if next <= 256 { Some(next) } else { None }
}).collect();
// [1, 2, 4, 8, 16, 32, 64, 128, 256]

// Fibonacci
let fib: Vec<_> = std::iter::successors(Some((0, 1)), |&(a, b)| Some((b, a + b)))
    .map(|(a, _)| a)
    .take(10)
    .collect();
// [0, 1, 1, 2, 3, 5, 8, 13, 21, 34]
```

### `std::iter::repeat` and `repeat_with`

```rust
// Infinite iterator of same value
let zeros: Vec<i32> = std::iter::repeat(0).take(5).collect();

// Infinite iterator calling a function
let mut n = 0;
let incrementing: Vec<i32> = std::iter::repeat_with(|| {
    n += 1;
    n
}).take(5).collect();
// [1, 2, 3, 4, 5]
```

### `std::iter::once` and `empty`

```rust
// Single element iterator
let one = std::iter::once(42);

// Empty iterator
let none: std::iter::Empty<i32> = std::iter::empty();

// Useful for chaining
let with_prefix: Vec<_> = std::iter::once(0)
    .chain(1..5)
    .collect();
// [0, 1, 2, 3, 4]
```

---

## Iterator Performance (Zero-Cost Abstractions)

```rust
// These compile to THE SAME machine code:

// Iterator style
let sum: i32 = (0..1000)
    .filter(|n| n % 2 == 0)
    .map(|n| n * n)
    .sum();

// C-style loop
let mut sum = 0;
for n in 0..1000 {
    if n % 2 == 0 {
        sum += n * n;
    }
}

// The iterator version is often FASTER because:
// 1. No bounds checking (the iterator knows its length)
// 2. Better vectorization hints for the compiler
// 3. Fusion — intermediate collections are never created
```

### Lazy Evaluation Proof

```rust
// This does NOTHING until consumed
let lazy = (0..1_000_000)
    .filter(|_| {
        println!("filtering!");  // never prints
        true
    })
    .map(|n| {
        println!("mapping!");    // never prints
        n * 2
    });

// Only now does it run
let first = lazy.take(3).collect::<Vec<_>>();
// prints: filtering! mapping! filtering! mapping! filtering! mapping!
```

---

## Pro Iterator Patterns

### Early Exit with `try_fold`

```rust
// Like fold, but can short-circuit
let result = (1..=5).try_fold(0, |acc, n| {
    if n == 3 {
        None  // early exit
    } else {
        Some(acc + n)
    }
});
// None (stopped at 3)
```

### Fallible Iteration with `?`

```rust
fn parse_all(strings: &[&str]) -> Result<Vec<i32>, std::num::ParseIntError> {
    strings.iter()
        .map(|s| s.parse::<i32>())
        .collect()  // collects into Result<Vec<_>, E>
}

// First error fails the whole thing
assert!(parse_all(&["1", "2", "3"]).is_ok());
assert!(parse_all(&["1", "nope", "3"]).is_err());
```

### Window Functions

```rust
// Sliding window
let data = [1, 2, 3, 4, 5];
let moving_avg: Vec<f64> = data.windows(3)
    .map(|w| w.iter().sum::<i32>() as f64 / 3.0)
    .collect();
// [2.0, 3.0, 4.0]

// Pairwise comparison
let increasing = data.windows(2).all(|w| w[0] < w[1]);
```

### Interleaving

```rust
let a = [1, 3, 5];
let b = [2, 4, 6];

// Using flat_map + zip
let interleaved: Vec<_> = a.iter()
    .zip(&b)
    .flat_map(|(&a, &b)| [a, b])
    .collect();
// [1, 2, 3, 4, 5, 6]
```

### Batching/Chunking from Iterator

```rust
// chunks() is on slices, but what about iterators?
// Use the itertools crate, or:
fn chunks<I: Iterator>(iter: I, size: usize) -> impl Iterator<Item = Vec<I::Item>> {
    struct Chunks<I: Iterator> {
        iter: std::iter::Peekable<I>,
        size: usize,
    }

    impl<I: Iterator> Iterator for Chunks<I> {
        type Item = Vec<I::Item>;
        fn next(&mut self) -> Option<Self::Item> {
            if self.iter.peek().is_some() {
                Some(self.iter.by_ref().take(self.size).collect())
            } else {
                None
            }
        }
    }

    Chunks { iter: iter.peekable(), size }
}

let batches: Vec<_> = chunks(0..10, 3).collect();
// [[0, 1, 2], [3, 4, 5], [6, 7, 8], [9]]
```

---

# PART 3: CLOSURES — FUNCTIONS THAT CAPTURE THEIR ENVIRONMENT

## Basic Syntax

```rust
// Full syntax
let add = |a: i32, b: i32| -> i32 { a + b };

// Type inference (usually sufficient)
let add = |a, b| a + b;

// No args
let greet = || println!("hello");

// Multi-line body
let complex = |n| {
    let doubled = n * 2;
    let squared = doubled * doubled;
    squared
};
```

## Closures vs Functions

```rust
fn func(x: i32) -> i32 { x + 1 }
let closure = |x| x + 1;

// Same behavior, but closures can CAPTURE:
let multiplier = 10;
let closure = |x| x * multiplier;  // captures `multiplier`
// fn can't do this without explicit params
```

---

## Capturing Environment (The Big Brain Stuff)

### Borrowing (Default)

```rust
let name = String::from("Ferris");

let greet = || {
    println!("Hello, {}", name);  // borrows `name`
};

greet();
greet();
println!("name is still here: {}", name);  // still valid
```

### Mutable Borrowing

```rust
let mut count = 0;

let mut increment = || {
    count += 1;  // mutably borrows `count`
};

increment();
increment();
// Can't use `count` here — it's mutably borrowed
drop(increment);  // closure dropped, borrow ends
println!("count: {}", count);  // now we can use it
```

### Taking Ownership with `move`

```rust
let name = String::from("Ferris");

let greet = move || {
    println!("Hello, {}", name);  // owns `name` now
};

// println!("{}", name);  // ❌ ERROR: name was moved

greet();  // Still works, closure owns the data
```

### Why Use `move`?

```rust
// 1. Threading — data must outlive the thread
use std::thread;

let name = String::from("Ferris");
let handle = thread::spawn(move || {
    println!("Hello from thread, {}", name);
});
handle.join().unwrap();

// 2. Returning closures
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n  // must move, n goes out of scope otherwise
}

// 3. Async blocks (same reason as threads)
```

---

## The Three Closure Traits

```rust
// FnOnce — can be called at least once (might consume captured vars)
// FnMut  — can be called multiple times (might mutate captured vars)
// Fn     — can be called multiple times (only reads captured vars)

// Hierarchy: Fn: FnMut: FnOnce
// If you impl Fn, you automatically impl FnMut and FnOnce
```

### `FnOnce` — Consumes Captured Values

```rust
let name = String::from("Ferris");

let consume = move || {
    drop(name);  // consumes name
};

consume();
// consume();  // ❌ ERROR: can't call FnOnce twice
```

### `FnMut` — Mutates Captured Values

```rust
let mut total = 0;

let mut add_to_total = |n| {
    total += n;  // mutates total
};

add_to_total(5);
add_to_total(10);
// total is now 15
```

### `Fn` — Only Reads Captured Values

```rust
let name = "Ferris";

let greet = || {
    println!("Hello, {}", name);  // only reads
};

// Can be called from multiple places simultaneously (if refs allow)
greet();
greet();
```

---

## Closures as Arguments

### Using Trait Bounds

```rust
// Accept any closure that matches
fn apply<F>(f: F) where F: FnOnce() {
    f();
}

fn apply_mut<F>(mut f: F) where F: FnMut() {
    f();
    f();
}

fn apply_many<F>(f: F, times: usize) where F: Fn() {
    for _ in 0..times {
        f();
    }
}
```

### Using `impl Trait` (simpler)

```rust
fn apply(f: impl FnOnce()) {
    f();
}

fn map_vec(v: Vec<i32>, f: impl Fn(i32) -> i32) -> Vec<i32> {
    v.into_iter().map(f).collect()
}
```

### When to Use Which Trait

```rust
// FnOnce: you'll call it at most once
fn setup(init: impl FnOnce()) {
    init();
}

// FnMut: you might call it multiple times, it might mutate state
fn for_each(items: Vec<i32>, mut f: impl FnMut(i32)) {
    for item in items {
        f(item);
    }
}

// Fn: you might call it multiple times, from multiple threads maybe
fn filter_all(items: &[i32], predicate: impl Fn(&i32) -> bool) -> Vec<i32> {
    items.iter().filter(|&x| predicate(x)).copied().collect()
}
```

---

## Returning Closures

```rust
// Can't return closures directly (size unknown)
// fn make_closure() -> |i32| -> i32 { ... }  // ❌

// Use impl Trait
fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
    move |x| x + n
}

// Or Box for dynamic dispatch
fn make_adder_boxed(n: i32) -> Box<dyn Fn(i32) -> i32> {
    Box::new(move |x| x + n)
}

let add_5 = make_adder(5);
println!("{}", add_5(10));  // 15
```

### Returning Different Closures Conditionally

```rust
// Must use Box<dyn> for runtime polymorphism
fn make_operation(double: bool) -> Box<dyn Fn(i32) -> i32> {
    if double {
        Box::new(|x| x * 2)
    } else {
        Box::new(|x| x + 1)
    }
}
```

---

## Function Pointers vs Closures

```rust
// Function pointer: fn(Args) -> Return
fn add_one(x: i32) -> i32 { x + 1 }

let ptr: fn(i32) -> i32 = add_one;
println!("{}", ptr(5));  // 6

// Function pointers implement all closure traits
fn apply(f: impl Fn(i32) -> i32, x: i32) -> i32 {
    f(x)
}

apply(add_one, 5);      // function
apply(|x| x + 1, 5);    // closure

// But closures that capture CAN'T become function pointers
let n = 10;
let closure = |x| x + n;  // captures n
// let ptr: fn(i32) -> i32 = closure;  // ❌ ERROR
```

### When to Use Function Pointers

```rust
// For C FFI
extern "C" {
    fn set_callback(cb: fn(i32));
}

// When you need a concrete type in a collection
let ops: Vec<fn(i32) -> i32> = vec![
    |x| x + 1,  // ✅ works because no captures
    |x| x * 2,
    |x| x - 1,
];
```

---

## Pro Closure Patterns

### Closure as Configuration

```rust
struct Server {
    port: u16,
    on_request: Box<dyn Fn(&str) -> String>,
}

impl Server {
    fn new(port: u16) -> Self {
        Self {
            port,
            on_request: Box::new(|_| "default response".into()),
        }
    }

    fn on_request(mut self, handler: impl Fn(&str) -> String + 'static) -> Self {
        self.on_request = Box::new(handler);
        self
    }
}

let server = Server::new(8080)
    .on_request(|path| format!("You requested: {}", path));
```

### Memoization with Closures

```rust
fn memoize<A, R, F>(f: F) -> impl FnMut(A) -> R
where
    A: Eq + std::hash::Hash + Clone,
    R: Clone,
    F: Fn(A) -> R,
{
    let mut cache = std::collections::HashMap::new();
    move |arg: A| {
        cache.entry(arg.clone())
            .or_insert_with(|| f(arg))
            .clone()
    }
}

let mut fib = memoize(|n: u32| {
    if n <= 1 { n } else { /* recursive call would need more setup */ n }
});
```

### Callbacks with State

```rust
struct EventEmitter {
    listeners: Vec<Box<dyn FnMut(&str)>>,
}

impl EventEmitter {
    fn new() -> Self {
        Self { listeners: Vec::new() }
    }

    fn on(&mut self, callback: impl FnMut(&str) + 'static) {
        self.listeners.push(Box::new(callback));
    }

    fn emit(&mut self, event: &str) {
        for listener in &mut self.listeners {
            listener(event);
        }
    }
}

let mut emitter = EventEmitter::new();
let mut count = 0;
emitter.on(move |event| {
    count += 1;
    println!("Event #{}: {}", count, event);
});
```

---

## Quick Reference

```
╔════════════════════════════════════════════════════════════════════╗
║                    CLOSURES CHEAT SHEET                            ║
╠════════════════════════════════════════════════════════════════════╣
║                                                                    ║
║  SYNTAX                                                            ║
║  ──────                                                            ║
║  |args| expr                    single expression                  ║
║  |args| { statements }          multiple statements                ║
║  move |args| expr               take ownership of captures         ║
║                                                                    ║
║  TRAITS                                                            ║
║  ──────                                                            ║
║  FnOnce  — consumes self, call once                               ║
║  FnMut   — &mut self, can mutate captures                         ║
║  Fn      — &self, read-only access to captures                    ║
║                                                                    ║
║  Fn: FnMut: FnOnce  (inheritance hierarchy)                       ║
║                                                                    ║
║  CAPTURE MODES                                                     ║
║  ─────────────                                                     ║
║  Default: smallest possible (& → &mut → move)                     ║
║  move: forces ownership of all captures                           ║
║                                                                    ║
║  RETURNING CLOSURES                                                ║
║  ──────────────────                                                ║
║  impl Fn(A) -> B           — static dispatch, same closure type   ║
║  Box<dyn Fn(A) -> B>       — dynamic dispatch, different closures ║
║                                                                    ║
║  FUNCTION POINTERS                                                 ║
║  ─────────────────                                                 ║
║  fn(A) -> B                — only for non-capturing closures      ║
║                                                                    ║
╚════════════════════════════════════════════════════════════════════╝

╔════════════════════════════════════════════════════════════════════╗
║                    ITERATOR CHEAT SHEET                            ║
╠════════════════════════════════════════════════════════════════════╣
║                                                                    ║
║  CREATION                                                          ║
║  .iter()       → &T        borrow elements                        ║
║  .iter_mut()   → &mut T    mutably borrow elements                ║
║  .into_iter()  → T         take ownership of elements             ║
║                                                                    ║
║  ADAPTERS (lazy, return iterators)                                 ║
║  .map(|x| ...)             transform each element                 ║
║  .filter(|x| ...)          keep matching elements                 ║
║  .filter_map(|x| ...)      filter + map in one                    ║
║  .flat_map(|x| ...)        map then flatten                       ║
║  .flatten()                remove one level of nesting            ║
║  .take(n)                  first n elements                       ║
║  .skip(n)                  skip first n elements                  ║
║  .enumerate()              add index: (idx, elem)                 ║
║  .zip(other)               pair with another iterator             ║
║  .chain(other)             concatenate iterators                  ║
║  .cycle()                  repeat forever                         ║
║  .rev()                    reverse order                          ║
║  .peekable()               allow lookahead                        ║
║  .cloned() / .copied()     clone/copy elements                    ║
║                                                                    ║
║  CONSUMERS (eager, produce final value)                            ║
║  .collect()                gather into collection                 ║
║  .sum() / .product()       arithmetic reduction                   ║
║  .fold(init, |acc, x|)     custom accumulation                    ║
║  .reduce(|a, b|)           fold without initial value             ║
║  .count()                  number of elements                     ║
║  .any(|x|) / .all(|x|)     boolean checks                         ║
║  .find(|x|)                first matching element                 ║
║  .position(|x|)            index of first match                   ║
║  .min() / .max()           extremes                               ║
║  .last()                   final element                          ║
║  .nth(n)                   element at index n                     ║
║  .partition(|x|)           split into two collections             ║
║                                                                    ║
╚════════════════════════════════════════════════════════════════════╝
```

Now go write some bussin functional Rust fr fr 🦀🔥
