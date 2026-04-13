# Rust Collections: The No-Cap Comprehensive Guide 🔥

```rust
// ============================================================================
//  RUST COLLECTIONS MASTERCLASS — FOR C DEVS WHO ARE ABOUT TO GO SICKO MODE
//  
//  fr fr this is the only collections tutorial you'll ever need no cap
//  Save as main.rs → `cargo run` and watch the magic unfold bestie
// ============================================================================

#![allow(dead_code)]
#![allow(unused_variables)]
#![allow(clippy::needless_range_loop)]

use std::collections::{HashMap, HashSet, BTreeMap, BTreeSet, VecDeque, BinaryHeap, LinkedList};
use std::hash::{Hash, Hasher, BuildHasherDefault};
use std::collections::hash_map::Entry;
use std::fmt;

// ============================================================================
//  TABLE OF CONTENTS (because we're organized like that)
// ============================================================================
//
//  PART 1:  Vec<T>        — The GOAT, your daily driver, C's realloc on steroids
//  PART 2:  String        — UTF-8 strings that don't segfault (revolutionary)
//  PART 3:  HashMap<K,V>  — O(1) lookup, the hashmap that hits different
//  PART 4:  HashSet<T>    — When you need uniqueness (like your personality)
//  PART 5:  BTreeMap<K,V> — Sorted map, for when order matters bestie
//  PART 6:  BTreeSet<T>   — Sorted set, mathematically bussin
//  PART 7:  VecDeque<T>   — Double-ended queue, goes both ways 😏
//  PART 8:  BinaryHeap<T> — Priority queue, always picks the biggest/smallest
//  PART 9:  LinkedList<T> — The forbidden collection (explained why)
//  PART 10: Pro Patterns  — Galaxy brain moves that'll make senior devs cry
//
// ============================================================================

// ============================================================================
//  PART 1: Vec<T> — THE MAIN CHARACTER OF RUST COLLECTIONS
// ============================================================================
//
//  C equivalent: A malloc'd array that you realloc when it grows
//  
//  struct vec {
//      T* data;
//      size_t len;      // how many elements you have
//      size_t capacity; // how many you CAN have before realloc
//  };
//
//  But Vec handles all the memory management. No use-after-free. No double-free.
//  It's literally just better in every way, skill issue if you disagree.
// ============================================================================

fn part1_vec() {
    println!("═══ PART 1: Vec<T> — THE GOAT ═══\n");

    // ── Creating Vecs ──────────────────────────────────────────────────────
    
    // Empty vec (no allocation yet — zero cost until you add stuff)
    let mut v1: Vec<i32> = Vec::new();
    
    // vec! macro — the shorthand that slaps
    let v2 = vec![1, 2, 3, 4, 5];
    
    // Pre-allocate capacity (GIGACHAD move for performance)
    // Like: T* data = malloc(1000 * sizeof(T)); but you don't have to manage it
    let mut v3: Vec<String> = Vec::with_capacity(1000);
    println!("v3 len: {}, capacity: {}", v3.len(), v3.capacity());
    // len = 0 (nothing stored), capacity = 1000 (room for 1000 strings)
    
    // Create from iterator (more on this later, it's bussin)
    let v4: Vec<i32> = (0..10).collect();
    println!("v4: {:?}", v4);
    
    // Initialize with same value (like memset but type-safe)
    let v5 = vec![0u8; 100];  // 100 zeros
    let v6 = vec!["yeet"; 5]; // 5 "yeet"s
    println!("v6: {:?}", v6);

    // ── Basic Operations ───────────────────────────────────────────────────
    
    let mut scores: Vec<i32> = Vec::new();
    
    // Push (amortized O(1) — like C's dynamic array append)
    scores.push(100);
    scores.push(200);
    scores.push(300);
    println!("After push: {:?}", scores);
    
    // Pop (O(1) — returns Option<T> because it might be empty)
    let last = scores.pop();  // Some(300)
    println!("Popped: {:?}, remaining: {:?}", last, scores);
    
    // Access by index (bounds checked — no buffer overflow, just panic or None)
    let first = scores[0];       // Panics if out of bounds
    let maybe = scores.get(0);   // Returns Option<&T> — safe access
    let nope = scores.get(999);  // Returns None, no panic
    println!("first: {}, maybe: {:?}, nope: {:?}", first, maybe, nope);
    
    // Mutable access
    scores[0] = 999;
    if let Some(val) = scores.get_mut(1) {
        *val += 50;
    }
    println!("Modified: {:?}", scores);
    
    // Length and capacity
    println!("len: {}, capacity: {}", scores.len(), scores.capacity());
    println!("is_empty: {}", scores.is_empty());

    // ── Iteration (this is where Rust goes crazy) ──────────────────────────
    
    let nums = vec![10, 20, 30, 40, 50];
    
    // Immutable iteration (borrows the vec)
    print!("Immutable iter: ");
    for n in &nums {
        print!("{} ", n);
    }
    println!();
    
    // Mutable iteration (mutably borrows)
    let mut nums = nums;  // shadow to make mutable
    for n in &mut nums {
        *n *= 2;
    }
    println!("After doubling: {:?}", nums);
    
    // Consuming iteration (takes ownership — vec is gone after)
    let sum: i32 = nums.into_iter().sum();
    println!("Sum (vec consumed): {}", sum);
    // println!("{:?}", nums);  // ❌ COMPILE ERROR: nums moved
    
    // Index iteration (when you need the index too)
    let data = vec!["a", "b", "c"];
    for (idx, val) in data.iter().enumerate() {
        println!("  [{}] = {}", idx, val);
    }

    // ── Slices — The C Programmer's Best Friend ────────────────────────────
    // Slices are like: struct { T* ptr; size_t len; } — a view into contiguous memory
    
    let v = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    
    let slice: &[i32] = &v[..];      // entire vec as slice
    let first_3: &[i32] = &v[..3];   // [0, 1, 2]
    let last_3: &[i32] = &v[7..];    // [7, 8, 9]
    let middle: &[i32] = &v[3..7];   // [3, 4, 5, 6]
    
    println!("full slice: {:?}", slice);
    println!("first 3: {:?}", first_3);
    println!("last 3: {:?}", last_3);
    println!("middle: {:?}", middle);
    
    // Functions should usually take &[T] instead of &Vec<T>
    // Because &[T] accepts BOTH Vec and array references
    fn sum_slice(data: &[i32]) -> i32 {
        data.iter().sum()
    }
    
    let arr = [1, 2, 3];
    let vec = vec![4, 5, 6];
    println!("sum of array: {}", sum_slice(&arr));
    println!("sum of vec: {}", sum_slice(&vec));

    // ── Pro Methods That Go Hard ───────────────────────────────────────────
    
    let mut v = vec![3, 1, 4, 1, 5, 9, 2, 6, 5, 3];
    
    // Sorting (in-place, O(n log n), stable by default)
    v.sort();
    println!("Sorted: {:?}", v);
    
    // Sort with custom comparator
    v.sort_by(|a, b| b.cmp(a));  // Descending
    println!("Descending: {:?}", v);
    
    // Sort by key (extract a key to sort by)
    let mut words = vec!["banana", "apple", "cherry", "date"];
    words.sort_by_key(|s| s.len());
    println!("By length: {:?}", words);
    
    // Binary search (O(log n) — vec must be sorted!)
    let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9];
    match v.binary_search(&5) {
        Ok(idx) => println!("Found 5 at index {}", idx),
        Err(idx) => println!("5 not found, would insert at {}", idx),
    }
    
    // Dedup (remove consecutive duplicates — sort first for all dupes)
    let mut v = vec![1, 1, 2, 2, 2, 3, 1, 1];
    v.dedup();
    println!("After dedup (consecutive): {:?}", v);
    
    let mut v = vec![1, 1, 2, 2, 2, 3, 1, 1];
    v.sort();
    v.dedup();
    println!("Sorted then dedup (all): {:?}", v);
    
    // Retain — keep only elements matching predicate (in-place filter)
    let mut v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    v.retain(|&x| x % 2 == 0);  // Keep evens
    println!("Evens only: {:?}", v);
    
    // Retain with mutable access (modify while filtering)
    let mut v = vec![1, 2, 3, 4, 5];
    v.retain_mut(|x| {
        if *x % 2 == 1 {
            *x *= 10;  // Multiply odd numbers by 10
            true       // Keep them
        } else {
            false      // Remove evens
        }
    });
    println!("Odds * 10: {:?}", v);
    
    // Extend — append another iterator
    let mut v = vec![1, 2, 3];
    v.extend([4, 5, 6]);
    v.extend(vec![7, 8, 9]);
    println!("Extended: {:?}", v);
    
    // Drain — remove a range and iterate over removed elements
    let mut v = vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    let drained: Vec<i32> = v.drain(3..7).collect();
    println!("Drained: {:?}, remaining: {:?}", drained, v);
    
    // Split off — split vec at index
    let mut v = vec![1, 2, 3, 4, 5];
    let tail = v.split_off(3);
    println!("head: {:?}, tail: {:?}", v, tail);
    
    // Chunks — iterate in fixed-size chunks
    let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    println!("Chunks of 3:");
    for chunk in v.chunks(3) {
        println!("  {:?}", chunk);
    }
    
    // Windows — sliding window iteration (SUPER useful for algorithms)
    println!("Sliding windows of 3:");
    for window in v.windows(3) {
        println!("  {:?}", window);
    }
    
    // Reverse (in-place)
    let mut v = vec![1, 2, 3, 4, 5];
    v.reverse();
    println!("Reversed: {:?}", v);
    
    // Swap (O(1) element swap)
    v.swap(0, 4);
    println!("After swap(0, 4): {:?}", v);
    
    // Resize — grow or shrink to exact size
    let mut v = vec![1, 2, 3];
    v.resize(5, 0);  // Grow, fill with 0
    println!("Resized to 5: {:?}", v);
    v.resize(2, 0);  // Shrink
    println!("Resized to 2: {:?}", v);
    
    // Truncate — remove everything after index (like resize but only shrinks)
    let mut v = vec![1, 2, 3, 4, 5];
    v.truncate(2);
    println!("Truncated to 2: {:?}", v);
    
    // Clear — empty the vec but keep capacity
    let mut v = vec![1, 2, 3, 4, 5];
    let cap_before = v.capacity();
    v.clear();
    println!("After clear: len={}, cap={} (unchanged)", v.len(), v.capacity());
    
    // Shrink to fit — release excess capacity
    let mut v = Vec::with_capacity(100);
    v.extend([1, 2, 3]);
    println!("Before shrink: len={}, cap={}", v.len(), v.capacity());
    v.shrink_to_fit();
    println!("After shrink: len={}, cap={}", v.len(), v.capacity());

    // ── Memory Layout (for the C devs who need to KNOW) ────────────────────
    
    println!("\n── Memory Layout ──");
    println!("  size_of::<Vec<i32>>() = {} bytes", std::mem::size_of::<Vec<i32>>());
    println!("  (3 usizes: ptr, len, cap = 24 bytes on 64-bit)");
    
    let v = vec![1, 2, 3, 4, 5];
    println!("  v.as_ptr() = {:p}", v.as_ptr());  // Pointer to heap data
    println!("  v.len() = {}", v.len());
    println!("  v.capacity() = {}", v.capacity());
    
    // Converting to/from raw parts (advanced FFI stuff)
    let v = vec![1i32, 2, 3, 4, 5];
    let (ptr, len, cap) = {
        let mut v = std::mem::ManuallyDrop::new(v);
        (v.as_mut_ptr(), v.len(), v.capacity())
    };
    println!("  Raw parts: ptr={:p}, len={}, cap={}", ptr, len, cap);
    // Reconstruct (unsafe but sometimes necessary for FFI)
    let v = unsafe { Vec::from_raw_parts(ptr, len, cap) };
    println!("  Reconstructed: {:?}", v);

    println!();
}

// ============================================================================
//  PART 2: String — UTF-8 STRINGS THAT DON'T MAKE YOU CRY
// ============================================================================
//
//  C equivalent: char* that's heap-allocated, growable, and always valid UTF-8
//  
//  String is literally just Vec<u8> under the hood, but with UTF-8 guarantees.
//  &str is a string slice — like &[u8] but guaranteed valid UTF-8.
//
//  The relationship:
//    String : &str  ≈  Vec<T> : &[T]
//    (owned)   (borrowed)
// ============================================================================

fn part2_string() {
    println!("═══ PART 2: String — STRINGS THAT DON'T SEGFAULT ═══\n");

    // ── Creating Strings ───────────────────────────────────────────────────
    
    // Empty string (like Vec::new())
    let mut s = String::new();
    
    // From string literal (&str → String)
    let s1 = String::from("no cap this string bussin");
    let s2 = "same energy".to_string();
    let s3: String = "third option".into();
    
    // With capacity (for performance when you know the size)
    let mut s = String::with_capacity(100);
    
    // From bytes (must be valid UTF-8!)
    let bytes = vec![240, 159, 166, 128];  // 🦀 in UTF-8
    let s = String::from_utf8(bytes).expect("valid UTF-8");
    println!("From bytes: {}", s);
    
    // Lossy conversion (replaces invalid UTF-8 with �)
    let bad_bytes = vec![0xFF, 0xFE, b'h', b'i'];
    let s = String::from_utf8_lossy(&bad_bytes);
    println!("Lossy: {}", s);

    // ── Basic Operations ───────────────────────────────────────────────────
    
    let mut s = String::from("Hello");
    
    // Append a char
    s.push(' ');
    s.push('🦀');
    
    // Append a string slice
    s.push_str(" says hi");
    println!("After appending: {}", s);
    
    // Concatenation (+ operator consumes the left side)
    let s1 = String::from("Hello, ");
    let s2 = String::from("World!");
    let s3 = s1 + &s2;  // s1 is moved, s2 is borrowed
    // println!("{}", s1);  // ❌ COMPILE ERROR: s1 was moved
    println!("Concatenated: {}", s3);
    
    // format! macro (like sprintf but returns String)
    let name = "Ferris";
    let age = 7;
    let bio = format!("{} is {} years old and is lowkey goated", name, age);
    println!("Formatted: {}", bio);
    
    // Length (in BYTES, not characters — UTF-8 is variable width)
    let s = "Hello🦀";
    println!("'{}' is {} bytes", s, s.len());
    println!("'{}' is {} characters", s, s.chars().count());
    
    // ── Slicing (careful with UTF-8!) ──────────────────────────────────────
    
    let s = "Hello, World!";
    let hello = &s[0..5];     // "Hello" — OK because these are ASCII
    let world = &s[7..12];    // "World"
    println!("Slices: '{}' '{}'", hello, world);
    
    // ⚠️ WARNING: Slicing at non-char boundary PANICS
    let s = "🦀🦀🦀";
    // let bad = &s[0..2];  // ❌ PANIC: 🦀 is 4 bytes, slicing at 2 is invalid
    let good = &s[0..4];     // ✅ One crab
    println!("First crab: {}", good);
    
    // Safe character iteration
    for (i, c) in "🦀💻🔥".chars().enumerate() {
        println!("  char {}: {} ({} bytes)", i, c, c.len_utf8());
    }

    // ── Searching and Matching ─────────────────────────────────────────────
    
    let s = "Hello, World! Hello, Rust!";
    
    println!("contains 'Rust': {}", s.contains("Rust"));
    println!("starts_with 'Hello': {}", s.starts_with("Hello"));
    println!("ends_with '!': {}", s.ends_with("!"));
    println!("find 'World': {:?}", s.find("World"));  // Some(7)
    println!("rfind 'Hello': {:?}", s.rfind("Hello")); // Some(14)
    
    // Count occurrences
    let count = s.matches("Hello").count();
    println!("'Hello' appears {} times", count);
    
    // Split
    println!("Split on ', ':");
    for part in s.split(", ") {
        println!("  '{}'", part);
    }
    
    // Lines
    let multiline = "line 1\nline 2\r\nline 3";
    println!("Lines:");
    for line in multiline.lines() {
        println!("  '{}'", line);
    }

    // ── Modification ───────────────────────────────────────────────────────
    
    let mut s = String::from("  hello world  ");
    
    // Trimming (returns &str, doesn't modify original)
    println!("trimmed: '{}'", s.trim());
    println!("trim_start: '{}'", s.trim_start());
    println!("trim_end: '{}'", s.trim_end());
    
    // To uppercase/lowercase (returns new String)
    let s = "Hello World";
    println!("upper: {}", s.to_uppercase());
    println!("lower: {}", s.to_lowercase());
    
    // Replace (returns new String)
    let s = "I hate Rust";
    let fixed = s.replace("hate", "love");
    println!("Fixed: {}", fixed);
    
    // Replace with limit
    let s = "na na na na na na na na Batman!";
    let limited = s.replacen("na", "NA", 3);
    println!("Limited replace: {}", limited);
    
    // Make modifications directly (mut String)
    let mut s = String::from("hello");
    s.make_ascii_uppercase();  // In-place, ASCII only
    println!("In-place upper: {}", s);
    
    // Clear and truncate
    let mut s = String::from("hello world");
    s.truncate(5);  // Keep first 5 bytes
    println!("Truncated: '{}'", s);
    s.clear();
    println!("Cleared: '{}' (len={})", s, s.len());
    
    // Insert and remove (O(n) — shifts everything)
    let mut s = String::from("Hello!");
    s.insert(5, ',');
    s.insert_str(6, " World");
    println!("After inserts: {}", s);
    
    // Pop (removes last char)
    let mut s = String::from("Hello!");
    let c = s.pop();  // Some('!')
    println!("Popped {:?}, remaining: '{}'", c, s);
    
    // Drain (like Vec::drain)
    let mut s = String::from("Hello, World!");
    let drained: String = s.drain(5..12).collect();
    println!("Drained: '{}', remaining: '{}'", drained, s);
    
    // Retain (filter characters in-place)
    let mut s = String::from("h3ll0 w0rld");
    s.retain(|c| c.is_alphabetic());
    println!("Letters only: {}", s);

    // ── Parsing and Converting ─────────────────────────────────────────────
    
    // Parse string to number
    let num: i32 = "42".parse().expect("valid number");
    let num: f64 = "3.14159".parse().unwrap();
    
    // Or with turbofish
    let num = "255".parse::<u8>().unwrap();
    
    // Handle parse errors
    match "not_a_number".parse::<i32>() {
        Ok(n) => println!("Parsed: {}", n),
        Err(e) => println!("Parse error: {}", e),
    }
    
    // Number to string
    let s = 42.to_string();
    let s = format!("{}", 3.14159);
    let s = format!("{:08b}", 255);  // "11111111" (binary, padded)
    println!("Formatted binary: {}", s);

    // ── Pro String Patterns ────────────────────────────────────────────────
    
    // Build string efficiently with known size
    fn build_csv_row(values: &[&str]) -> String {
        // Calculate exact capacity needed
        let total_len: usize = values.iter().map(|s| s.len()).sum();
        let commas = if values.is_empty() { 0 } else { values.len() - 1 };
        
        let mut result = String::with_capacity(total_len + commas);
        for (i, val) in values.iter().enumerate() {
            if i > 0 {
                result.push(',');
            }
            result.push_str(val);
        }
        result
    }
    
    let row = build_csv_row(&["name", "age", "city"]);
    println!("CSV row: {}", row);
    
    // Join (the idiomatic way)
    let parts = vec!["one", "two", "three"];
    let joined = parts.join(", ");
    println!("Joined: {}", joined);
    
    // Collect chars into String
    let s: String = "hello".chars().map(|c| c.to_ascii_uppercase()).collect();
    println!("Uppercase: {}", s);
    
    // Repeat
    let s = "na ".repeat(8) + "Batman!";
    println!("{}", s);

    println!();
}

// ============================================================================
//  PART 3: HashMap<K, V> — O(1) LOOKUP THAT HITS DIFFERENT
// ============================================================================
//
//  C equivalent: Your hand-rolled hash table, but it actually works correctly
//  and you don't have to think about resize, collision handling, or tombstones.
//
//  Uses SipHash by default (cryptographically secure, prevents HashDoS).
//  For perf-critical code, you can use a faster hasher (covered in pro patterns).
// ============================================================================

fn part3_hashmap() {
    println!("═══ PART 3: HashMap<K, V> — O(1) VIBES ═══\n");

    // ── Creating HashMaps ──────────────────────────────────────────────────
    
    // Empty
    let mut scores: HashMap<String, i32> = HashMap::new();
    
    // With capacity (like Vec, prevents reallocations)
    let mut big_map: HashMap<i32, i32> = HashMap::with_capacity(10000);
    
    // From arrays/tuples
    let scores: HashMap<&str, i32> = HashMap::from([
        ("Ferris", 100),
        ("Crab", 95),
        ("Rustacean", 88),
    ]);
    println!("Initial: {:?}", scores);
    
    // From iterator of tuples
    let names = vec!["Alice", "Bob", "Charlie"];
    let ages = vec![30, 25, 35];
    let people: HashMap<&str, i32> = names.into_iter().zip(ages).collect();
    println!("People: {:?}", people);

    // ── Basic Operations ───────────────────────────────────────────────────
    
    let mut map: HashMap<String, i32> = HashMap::new();
    
    // Insert
    map.insert("health".to_string(), 100);
    map.insert("mana".to_string(), 50);
    map.insert("stamina".to_string(), 75);
    
    // Insert returns old value if key existed
    let old = map.insert("health".to_string(), 150);
    println!("Old health value: {:?}", old);  // Some(100)
    
    // Get (returns Option<&V>)
    let health = map.get("health");
    println!("Health: {:?}", health);  // Some(&150)
    
    let missing = map.get("luck");
    println!("Luck: {:?}", missing);  // None
    
    // Get with default
    let luck = map.get("luck").copied().unwrap_or(0);
    println!("Luck (with default): {}", luck);
    
    // Mutable get
    if let Some(mana) = map.get_mut("mana") {
        *mana += 25;
    }
    println!("After mana boost: {:?}", map.get("mana"));
    
    // Contains key
    println!("Has 'health': {}", map.contains_key("health"));
    
    // Remove (returns Option<V>)
    let removed = map.remove("stamina");
    println!("Removed stamina: {:?}", removed);
    
    // Length
    println!("Map size: {}", map.len());
    println!("Is empty: {}", map.is_empty());

    // ── The Entry API (THIS IS THE PRO MOVE) ───────────────────────────────
    //
    // Entry API lets you do get-or-insert atomically. No double lookup.
    // This is how you should handle "update or create" patterns.
    
    let mut word_counts: HashMap<String, u32> = HashMap::new();
    let text = "the quick brown fox jumps over the lazy dog the fox";
    
    for word in text.split_whitespace() {
        // OLD WAY (two lookups — cringe):
        // if map.contains_key(word) {
        //     *map.get_mut(word).unwrap() += 1;
        // } else {
        //     map.insert(word.to_string(), 1);
        // }
        
        // PRO WAY (one lookup — based):
        *word_counts.entry(word.to_string()).or_insert(0) += 1;
    }
    println!("Word counts: {:?}", word_counts);
    
    // Entry variations
    let mut map: HashMap<&str, Vec<i32>> = HashMap::new();
    
    // or_insert: insert this value if missing
    map.entry("a").or_insert(vec![]).push(1);
    map.entry("a").or_insert(vec![]).push(2);
    
    // or_insert_with: lazy initialization (closure only runs if needed)
    map.entry("b").or_insert_with(Vec::new).push(100);
    
    // or_default: use Default::default() if missing
    map.entry("c").or_default().push(999);
    
    println!("Entry API results: {:?}", map);
    
    // Modifying existing entries
    let mut scores: HashMap<&str, i32> = HashMap::from([
        ("player1", 100),
        ("player2", 200),
    ]);
    
    // and_modify: modify if exists
    scores.entry("player1").and_modify(|s| *s += 50);
    scores.entry("player3").and_modify(|s| *s += 50);  // Does nothing
    
    // Chained: modify if exists, or insert default
    scores.entry("player3").and_modify(|s| *s += 50).or_insert(0);
    
    println!("After and_modify: {:?}", scores);

    // ── Iteration ──────────────────────────────────────────────────────────
    
    let map = HashMap::from([
        ("apple", 3),
        ("banana", 5),
        ("cherry", 2),
    ]);
    
    // Iterate over key-value pairs
    println!("Iterating:");
    for (key, value) in &map {
        println!("  {}: {}", key, value);
    }
    
    // Just keys
    let keys: Vec<&&str> = map.keys().collect();
    println!("Keys: {:?}", keys);
    
    // Just values
    let values: Vec<&i32> = map.values().collect();
    println!("Values: {:?}", values);
    
    // Mutable iteration over values
    let mut map = map;
    for value in map.values_mut() {
        *value *= 2;
    }
    println!("Doubled values: {:?}", map);
    
    // Drain (removes all entries, yields them)
    for (k, v) in map.drain() {
        println!("  Drained: {} -> {}", k, v);
    }
    println!("After drain: len={}", map.len());
    
    // Retain (filter in place)
    let mut map = HashMap::from([
        ("a", 1), ("b", 2), ("c", 3), ("d", 4),
    ]);
    map.retain(|_k, v| *v % 2 == 0);  // Keep even values
    println!("After retain (evens): {:?}", map);

    // ── Key Requirements ───────────────────────────────────────────────────
    // Keys must implement: Eq + Hash
    // That's why you can't use f64 as a key (NaN != NaN, breaks Eq)
    
    // Custom key type
    #[derive(Debug, Clone, PartialEq, Eq, Hash)]
    struct Point {
        x: i32,
        y: i32,
    }
    
    let mut grid: HashMap<Point, char> = HashMap::new();
    grid.insert(Point { x: 0, y: 0 }, 'X');
    grid.insert(Point { x: 1, y: 0 }, 'O');
    grid.insert(Point { x: 0, y: 1 }, 'O');
    
    println!("Grid lookup at (0,0): {:?}", grid.get(&Point { x: 0, y: 0 }));

    println!();
}

// ============================================================================
//  PART 4: HashSet<T> — UNIQUE VALUES ONLY, NO DUPLICATES ALLOWED
// ============================================================================
//
//  C equivalent: HashMap where you only care about keys (value is void/unit)
//  It's literally implemented as HashMap<T, ()> under the hood.
//
//  Use for: membership testing, deduplication, set operations (union, intersect)
// ============================================================================

fn part4_hashset() {
    println!("═══ PART 4: HashSet<T> — NO DUPLICATES ZONE ═══\n");

    // ── Creating HashSets ──────────────────────────────────────────────────
    
    let mut set: HashSet<i32> = HashSet::new();
    
    // From array
    let set = HashSet::from([1, 2, 3, 4, 5]);
    
    // From iterator (automatically deduplicates!)
    let data = vec![1, 2, 2, 3, 3, 3, 4, 4, 4, 4];
    let unique: HashSet<i32> = data.into_iter().collect();
    println!("Deduplicated: {:?}", unique);

    // ── Basic Operations ───────────────────────────────────────────────────
    
    let mut skills: HashSet<&str> = HashSet::new();
    
    // Insert (returns bool: true if new, false if existed)
    let is_new = skills.insert("Rust");
    println!("Inserted 'Rust' (was new: {})", is_new);
    
    let is_new = skills.insert("Rust");  // Already exists
    println!("Inserted 'Rust' again (was new: {})", is_new);
    
    skills.insert("C");
    skills.insert("Python");
    
    // Contains (O(1) lookup)
    println!("Knows Rust: {}", skills.contains("Rust"));
    println!("Knows COBOL: {}", skills.contains("COBOL"));
    
    // Remove
    let removed = skills.remove("Python");
    println!("Removed Python: {}", removed);
    
    // Length
    println!("Skill count: {}", skills.len());

    // ── Set Operations (this is where HashSet shines) ──────────────────────
    
    let backend: HashSet<&str> = HashSet::from(["Rust", "Go", "Python", "Java"]);
    let frontend: HashSet<&str> = HashSet::from(["JavaScript", "TypeScript", "Rust", "Python"]);
    
    // Union: all unique elements from both
    let all: HashSet<_> = backend.union(&frontend).cloned().collect();
    println!("Union (all languages): {:?}", all);
    
    // Intersection: elements in BOTH
    let fullstack: HashSet<_> = backend.intersection(&frontend).cloned().collect();
    println!("Intersection (fullstack): {:?}", fullstack);
    
    // Difference: in first but not second
    let backend_only: HashSet<_> = backend.difference(&frontend).cloned().collect();
    println!("Backend only: {:?}", backend_only);
    
    // Symmetric difference: in one but not both
    let specialized: HashSet<_> = backend.symmetric_difference(&frontend).cloned().collect();
    println!("One but not both: {:?}", specialized);
    
    // Subset/superset checks
    let rust_only: HashSet<&str> = HashSet::from(["Rust"]);
    println!("rust_only is subset of backend: {}", rust_only.is_subset(&backend));
    println!("backend is superset of rust_only: {}", backend.is_superset(&rust_only));
    
    // Disjoint: no common elements
    let completely_different: HashSet<&str> = HashSet::from(["COBOL", "Fortran"]);
    println!("Disjoint: {}", backend.is_disjoint(&completely_different));

    // ── Efficient Deduplication Pattern ────────────────────────────────────
    
    // If you need ordered unique elements, use a Vec + HashSet combo
    fn unique_ordered<T: Clone + Eq + Hash>(items: Vec<T>) -> Vec<T> {
        let mut seen = HashSet::new();
        items.into_iter()
            .filter(|item| seen.insert(item.clone()))
            .collect()
    }
    
    let data = vec!["a", "b", "a", "c", "b", "d", "a"];
    let unique = unique_ordered(data);
    println!("Unique (order preserved): {:?}", unique);

    // ── Get or Take ────────────────────────────────────────────────────────
    
    // .get() returns a reference to the matching element
    // Useful when you store complex types and want the actual stored value
    #[derive(Debug, Hash, PartialEq, Eq)]
    struct Item {
        id: u32,
        name: String,
    }
    
    let mut items: HashSet<Item> = HashSet::new();
    items.insert(Item { id: 1, name: "Sword".into() });
    items.insert(Item { id: 2, name: "Shield".into() });
    
    // Create a lookup key (only id matters for Hash+Eq)
    // This pattern requires custom Hash/Eq that only uses id
    // For demo, let's use a simpler approach:
    let found = items.iter().find(|i| i.id == 1);
    println!("Found item: {:?}", found);

    println!();
}

// ============================================================================
//  PART 5: BTreeMap<K, V> — SORTED MAP, FOR WHEN ORDER MATTERS
// ============================================================================
//
//  C equivalent: Red-black tree / balanced BST implementation
//  
//  Keys are always sorted! Iteration is in order.
//  O(log n) operations instead of O(1), but you get ordering.
//
//  Use when:
//  - You need sorted iteration
//  - You need range queries
//  - Your key type doesn't implement Hash (but does implement Ord)
// ============================================================================

fn part5_btreemap() {
    println!("═══ PART 5: BTreeMap<K, V> — SORTED GANG ═══\n");

    // ── Basic Usage ────────────────────────────────────────────────────────
    
    let mut scores: BTreeMap<String, i32> = BTreeMap::new();
    scores.insert("Charlie".to_string(), 75);
    scores.insert("Alice".to_string(), 95);
    scores.insert("Bob".to_string(), 87);
    scores.insert("Diana".to_string(), 92);
    
    // Iteration is ALWAYS in key order
    println!("Scores (sorted by name):");
    for (name, score) in &scores {
        println!("  {}: {}", name, score);
    }
    
    // Entry API works the same as HashMap
    *scores.entry("Eve".to_string()).or_insert(0) += 80;

    // ── Range Queries (HashMap can't do this!) ─────────────────────────────
    
    // All keys from B to D (inclusive B, exclusive D)
    println!("\nScores from B to D:");
    for (name, score) in scores.range("B".to_string().."D".to_string()) {
        println!("  {}: {}", name, score);
    }
    
    // From the start up to a point
    println!("\nScores up to 'Charlie':");
    for (name, score) in scores.range(..="Charlie".to_string()) {
        println!("  {}: {}", name, score);
    }
    
    // With integer keys, ranges are even more useful
    let events: BTreeMap<u64, &str> = BTreeMap::from([
        (1000, "start"),
        (1500, "checkpoint"),
        (2000, "halfway"),
        (2500, "almost done"),
        (3000, "finish"),
    ]);
    
    println!("\nEvents between 1200 and 2600:");
    for (time, event) in events.range(1200..2600) {
        println!("  t={}: {}", time, event);
    }

    // ── First/Last Access (HashMap can't do this either!) ─────────────────
    
    println!("\nFirst entry: {:?}", scores.first_key_value());
    println!("Last entry: {:?}", scores.last_key_value());
    
    // Pop first/last (removes and returns)
    let mut nums: BTreeMap<i32, &str> = BTreeMap::from([
        (1, "one"), (2, "two"), (3, "three"),
    ]);
    let first = nums.pop_first();
    let last = nums.pop_last();
    println!("Popped first: {:?}, last: {:?}", first, last);
    println!("Remaining: {:?}", nums);

    // ── Use Case: Time Series Data ─────────────────────────────────────────
    
    #[derive(Debug)]
    struct Reading {
        temperature: f64,
        humidity: f64,
    }
    
    let mut sensor_data: BTreeMap<u64, Reading> = BTreeMap::new();
    sensor_data.insert(1000, Reading { temperature: 22.5, humidity: 45.0 });
    sensor_data.insert(2000, Reading { temperature: 23.1, humidity: 47.0 });
    sensor_data.insert(3000, Reading { temperature: 22.8, humidity: 46.5 });
    sensor_data.insert(4000, Reading { temperature: 24.0, humidity: 44.0 });
    
    // Get all readings after timestamp 1500
    println!("\nReadings after t=1500:");
    for (ts, reading) in sensor_data.range(1500..) {
        println!("  t={}: {:.1}°C, {:.1}%", ts, reading.temperature, reading.humidity);
    }
    
    // Get the most recent reading
    if let Some((ts, reading)) = sensor_data.last_key_value() {
        println!("Latest reading at t={}: {:?}", ts, reading);
    }

    // ── Keys Must Implement Ord ────────────────────────────────────────────
    
    // Works with floats via a wrapper (since f64 doesn't impl Ord due to NaN)
    #[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
    struct OrderedFloat(f64);
    
    impl Eq for OrderedFloat {}
    impl Ord for OrderedFloat {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.partial_cmp(other).unwrap()  // Panics on NaN, but that's rare
        }
    }
    
    let mut float_map: BTreeMap<OrderedFloat, &str> = BTreeMap::new();
    float_map.insert(OrderedFloat(1.5), "one point five");
    float_map.insert(OrderedFloat(0.5), "half");
    float_map.insert(OrderedFloat(2.5), "two point five");
    
    println!("\nFloat map (sorted):");
    for (key, value) in &float_map {
        println!("  {} = {}", key.0, value);
    }

    println!();
}

// ============================================================================
//  PART 6: BTreeSet<T> — SORTED UNIQUE VALUES
// ============================================================================
//
//  Like HashSet but sorted. BTreeMap<T, ()> under the hood.
//  All the set operations, but with sorted iteration and range queries.
// ============================================================================

fn part6_btreeset() {
    println!("═══ PART 6: BTreeSet<T> — SORTED UNIQUE VALUES ═══\n");

    let mut numbers: BTreeSet<i32> = BTreeSet::new();
    numbers.insert(5);
    numbers.insert(2);
    numbers.insert(8);
    numbers.insert(1);
    numbers.insert(9);
    numbers.insert(3);
    
    // Always iterates in sorted order
    println!("Numbers (sorted): {:?}", numbers);
    
    // Range queries
    let mid_range: Vec<_> = numbers.range(3..8).collect();
    println!("Numbers from 3 to 8: {:?}", mid_range);
    
    // First and last
    println!("Min: {:?}", numbers.first());
    println!("Max: {:?}", numbers.last());
    
    // Pop min/max
    let min = numbers.pop_first();
    let max = numbers.pop_last();
    println!("Popped min={:?}, max={:?}", min, max);
    println!("Remaining: {:?}", numbers);
    
    // Set operations work the same as HashSet
    let evens: BTreeSet<i32> = (0..10).filter(|n| n % 2 == 0).collect();
    let threes: BTreeSet<i32> = (0..10).filter(|n| n % 3 == 0).collect();
    
    let intersection: BTreeSet<_> = evens.intersection(&threes).cloned().collect();
    println!("\nEvens ∩ Multiples of 3: {:?}", intersection);

    // ── Use Case: Leaderboard ──────────────────────────────────────────────
    
    #[derive(Debug, Clone, PartialEq, Eq)]
    struct Player {
        score: i32,
        name: String,
    }
    
    // Sort by score descending, then name ascending
    impl Ord for Player {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            other.score.cmp(&self.score)  // Descending score
                .then_with(|| self.name.cmp(&other.name))  // Ascending name
        }
    }
    
    impl PartialOrd for Player {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    
    let mut leaderboard: BTreeSet<Player> = BTreeSet::new();
    leaderboard.insert(Player { score: 1000, name: "Alice".into() });
    leaderboard.insert(Player { score: 1500, name: "Bob".into() });
    leaderboard.insert(Player { score: 1000, name: "Charlie".into() });
    leaderboard.insert(Player { score: 2000, name: "Diana".into() });
    
    println!("\nLeaderboard:");
    for (rank, player) in leaderboard.iter().enumerate() {
        println!("  {}. {} - {} pts", rank + 1, player.name, player.score);
    }

    println!();
}

// ============================================================================
//  PART 7: VecDeque<T> — DOUBLE-ENDED QUEUE, GOES BOTH WAYS 😏
// ============================================================================
//
//  C equivalent: Circular buffer / ring buffer
//  
//  O(1) push/pop from BOTH ends (unlike Vec which is O(n) for front operations)
//  Use when you need a queue (FIFO) or need to add/remove from both ends.
//
//  Memory layout: Ring buffer, so indices wrap around.
// ============================================================================

fn part7_vecdeque() {
    println!("═══ PART 7: VecDeque<T> — DOUBLE-ENDED QUEUE ═══\n");

    // ── Basic Operations ───────────────────────────────────────────────────
    
    let mut deque: VecDeque<i32> = VecDeque::new();
    
    // Push to back (like Vec)
    deque.push_back(1);
    deque.push_back(2);
    deque.push_back(3);
    
    // Push to front (O(1)! Vec would be O(n))
    deque.push_front(0);
    deque.push_front(-1);
    
    println!("After pushes: {:?}", deque);
    
    // Pop from either end
    let front = deque.pop_front();  // Some(-1)
    let back = deque.pop_back();    // Some(3)
    println!("Popped front={:?}, back={:?}", front, back);
    println!("Remaining: {:?}", deque);
    
    // Peek without removing
    println!("Front: {:?}", deque.front());
    println!("Back: {:?}", deque.back());
    
    // Mutable peek
    if let Some(front) = deque.front_mut() {
        *front *= 10;
    }
    println!("After mutating front: {:?}", deque);

    // ── Queue Pattern (FIFO) ───────────────────────────────────────────────
    
    println!("\n── Queue (FIFO) Pattern ──");
    let mut queue: VecDeque<String> = VecDeque::new();
    
    // Enqueue at back
    queue.push_back("First".to_string());
    queue.push_back("Second".to_string());
    queue.push_back("Third".to_string());
    
    // Dequeue from front
    while let Some(item) = queue.pop_front() {
        println!("  Processing: {}", item);
    }

    // ── Sliding Window ─────────────────────────────────────────────────────
    
    println!("\n── Sliding Window Pattern ──");
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
    let window_size = 3;
    
    let mut window: VecDeque<i32> = VecDeque::with_capacity(window_size);
    
    for &val in &data {
        window.push_back(val);
        if window.len() > window_size {
            window.pop_front();
        }
        if window.len() == window_size {
            let sum: i32 = window.iter().sum();
            let avg = sum as f64 / window_size as f64;
            println!("  Window {:?} → avg = {:.2}", window, avg);
        }
    }

    // ── Rotation ───────────────────────────────────────────────────────────
    
    let mut deque: VecDeque<i32> = (1..=5).collect();
    println!("\n── Rotation ──");
    println!("Original: {:?}", deque);
    
    deque.rotate_left(2);  // [1,2,3,4,5] → [3,4,5,1,2]
    println!("Rotate left 2: {:?}", deque);
    
    deque.rotate_right(2); // Back to original
    println!("Rotate right 2: {:?}", deque);

    // ── Make Contiguous ────────────────────────────────────────────────────
    // VecDeque is a ring buffer, so elements might wrap around.
    // make_contiguous() rearranges them to be contiguous (returns a slice)
    
    let mut deque: VecDeque<i32> = VecDeque::with_capacity(5);
    deque.push_back(3);
    deque.push_back(4);
    deque.push_front(2);
    deque.push_front(1);
    
    // Now the internal buffer might be wrapped
    let slice = deque.make_contiguous();
    println!("\nContiguous slice: {:?}", slice);
    
    // After make_contiguous, you can get a single slice
    let (first, second) = deque.as_slices();
    assert!(second.is_empty());  // All in one slice now
    println!("Single slice: {:?}", first);

    // ── Converting ─────────────────────────────────────────────────────────
    
    // VecDeque ↔ Vec
    let vec = vec![1, 2, 3, 4, 5];
    let deque: VecDeque<_> = vec.into();
    let vec: Vec<_> = deque.into();
    println!("\nRound-tripped vec: {:?}", vec);

    println!();
}

// ============================================================================
//  PART 8: BinaryHeap<T> — PRIORITY QUEUE, MAX HEAP BY DEFAULT
// ============================================================================
//
//  C equivalent: heap_push/heap_pop with a manually maintained array
//  
//  Always maintains the heap property: parent ≥ children (max heap)
//  O(log n) push, O(log n) pop, O(1) peek at max
//
//  For min heap, use Reverse<T> wrapper.
// ============================================================================

fn part8_binaryheap() {
    println!("═══ PART 8: BinaryHeap<T> — PRIORITY QUEUE ═══\n");

    // ── Max Heap (default) ─────────────────────────────────────────────────
    
    let mut heap: BinaryHeap<i32> = BinaryHeap::new();
    
    heap.push(3);
    heap.push(1);
    heap.push(4);
    heap.push(1);
    heap.push(5);
    heap.push(9);
    heap.push(2);
    heap.push(6);
    
    // Peek at maximum (O(1))
    println!("Max element: {:?}", heap.peek());
    
    // Pop elements in descending order
    print!("Heap order: ");
    while let Some(val) = heap.pop() {
        print!("{} ", val);
    }
    println!();

    // ── Min Heap (using Reverse) ───────────────────────────────────────────
    
    use std::cmp::Reverse;
    
    let mut min_heap: BinaryHeap<Reverse<i32>> = BinaryHeap::new();
    min_heap.push(Reverse(3));
    min_heap.push(Reverse(1));
    min_heap.push(Reverse(4));
    min_heap.push(Reverse(1));
    min_heap.push(Reverse(5));
    
    print!("Min heap order: ");
    while let Some(Reverse(val)) = min_heap.pop() {
        print!("{} ", val);
    }
    println!();

    // ── Priority Queue with Custom Type ────────────────────────────────────
    
    #[derive(Debug, Eq, PartialEq)]
    struct Task {
        priority: u32,
        name: String,
    }
    
    // Ord determines heap ordering (higher priority = comes out first)
    impl Ord for Task {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.priority.cmp(&other.priority)
        }
    }
    
    impl PartialOrd for Task {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    
    let mut task_queue: BinaryHeap<Task> = BinaryHeap::new();
    task_queue.push(Task { priority: 1, name: "Low priority task".into() });
    task_queue.push(Task { priority: 10, name: "URGENT: Fix production".into() });
    task_queue.push(Task { priority: 5, name: "Medium priority task".into() });
    task_queue.push(Task { priority: 3, name: "Refactor that code".into() });
    
    println!("\nProcessing tasks by priority:");
    while let Some(task) = task_queue.pop() {
        println!("  [Priority {}] {}", task.priority, task.name);
    }

    // ── Dijkstra's Algorithm Example ───────────────────────────────────────
    
    println!("\n── Dijkstra's Algorithm (simplified) ──");
    
    // Graph: node -> [(neighbor, weight)]
    let graph: HashMap<char, Vec<(char, u32)>> = HashMap::from([
        ('A', vec![('B', 1), ('C', 4)]),
        ('B', vec![('C', 2), ('D', 5)]),
        ('C', vec![('D', 1)]),
        ('D', vec![]),
    ]);
    
    // (distance, node) — we want MINIMUM distance, so use Reverse
    let mut pq: BinaryHeap<Reverse<(u32, char)>> = BinaryHeap::new();
    let mut distances: HashMap<char, u32> = HashMap::new();
    
    let start = 'A';
    pq.push(Reverse((0, start)));
    
    while let Some(Reverse((dist, node))) = pq.pop() {
        // Skip if we already found a shorter path
        if distances.contains_key(&node) {
            continue;
        }
        
        distances.insert(node, dist);
        println!("  Visited {} with distance {}", node, dist);
        
        // Explore neighbors
        if let Some(neighbors) = graph.get(&node) {
            for &(neighbor, weight) in neighbors {
                if !distances.contains_key(&neighbor) {
                    pq.push(Reverse((dist + weight, neighbor)));
                }
            }
        }
    }
    
    println!("  Final distances from 'A': {:?}", distances);

    // ── Heap Operations ────────────────────────────────────────────────────
    
    // From iterator (heapify)
    let heap: BinaryHeap<i32> = vec![5, 3, 8, 1, 9, 2].into_iter().collect();
    
    // Into sorted vec
    let sorted: Vec<i32> = heap.into_sorted_vec();
    println!("\nSorted (ascending): {:?}", sorted);
    
    // Peek and modify (dangerous — might break heap property)
    let mut heap: BinaryHeap<i32> = vec![5, 3, 8].into_iter().collect();
    if let Some(mut max) = heap.peek_mut() {
        *max = 0;  // Now the heap property might be violated
    }
    // heap automatically repairs itself after peek_mut drops
    println!("After modifying top: {:?}", heap.pop());

    println!();
}

// ============================================================================
//  PART 9: LinkedList<T> — THE FORBIDDEN COLLECTION
// ============================================================================
//
//  C equivalent: Your classic doubly-linked list
//
//  ⚠️ ALMOST NEVER USE THIS IN RUST ⚠️
//
//  Why? Cache locality is TERRIBLE. Vec/VecDeque are almost always faster
//  in practice, even for insertions in the middle.
//
//  Use LinkedList only when:
//  - You REALLY need O(1) splicing/merging of lists
//  - You have a cursor pointing into the middle and need fast insert/remove
//  - (Honestly, probably never in your entire Rust career)
// ============================================================================

fn part9_linkedlist() {
    println!("═══ PART 9: LinkedList<T> — THE FORBIDDEN ONE ═══\n");
    println!("⚠️  Real talk: You probably don't need LinkedList.");
    println!("    Vec is faster for almost everything due to cache locality.");
    println!("    VecDeque is faster for queue operations.");
    println!("    But here's how it works anyway...\n");

    let mut list: LinkedList<i32> = LinkedList::new();
    
    // Push front/back (O(1))
    list.push_back(1);
    list.push_back(2);
    list.push_front(0);
    
    println!("List: {:?}", list);
    
    // Pop front/back (O(1))
    let front = list.pop_front();
    let back = list.pop_back();
    println!("Popped front={:?}, back={:?}", front, back);
    
    // Append another list (O(1) — the ONE thing LinkedList is good at)
    let mut list1: LinkedList<i32> = (0..3).collect();
    let mut list2: LinkedList<i32> = (3..6).collect();
    list1.append(&mut list2);
    println!("After append: {:?}", list1);
    println!("list2 is now empty: {:?}", list2);
    
    // Split at index (kinda slow — O(n) to find the position)
    let mut list: LinkedList<i32> = (0..10).collect();
    let second_half = list.split_off(5);
    println!("Split: {:?} | {:?}", list, second_half);
    
    // Iteration
    let list: LinkedList<i32> = (0..5).collect();
    let sum: i32 = list.iter().sum();
    println!("Sum: {}", sum);
    
    println!("\n🔥 PRO TIP: If you think you need LinkedList, benchmark first.");
    println!("   Vec with remove() is often faster due to CPU cache.");

    println!();
}

// ============================================================================
//  PART 10: PRO PATTERNS — GALAXY BRAIN COLLECTION USAGE
// ============================================================================

fn part10_pro_patterns() {
    println!("═══ PART 10: PRO PATTERNS — GALAXY BRAIN MOVES ═══\n");

    // ── Pattern 1: Custom Hasher for Speed ─────────────────────────────────
    // SipHash is secure but slow. For non-DoS-sensitive uses, use FxHash/AHash
    
    println!("── Custom Hasher ──");
    
    // Simple example: IdentityHasher (for integer keys — DON'T use in production)
    #[derive(Default)]
    struct IdentityHasher(u64);
    
    impl Hasher for IdentityHasher {
        fn finish(&self) -> u64 { self.0 }
        fn write(&mut self, _bytes: &[u8]) { /* lol */ }
        fn write_u64(&mut self, n: u64) { self.0 = n; }
        fn write_i32(&mut self, n: i32) { self.0 = n as u64; }
    }
    
    type FastMap<K, V> = HashMap<K, V, BuildHasherDefault<IdentityHasher>>;
    
    let mut map: FastMap<i32, &str> = FastMap::default();
    map.insert(1, "one");
    map.insert(2, "two");
    println!("  Custom hasher map: {:?}", map);
    
    println!("  IRL use `rustc-hash` crate (FxHashMap) — it's 2-5x faster for small keys");

    // ── Pattern 2: Collecting Into Different Types ─────────────────────────
    
    println!("\n── Versatile .collect() ──");
    
    let data = vec![("a", 1), ("b", 2), ("c", 3)];
    
    // Same iterator, different collect targets:
    let vec: Vec<_> = data.iter().cloned().collect();
    let map: HashMap<_, _> = data.iter().cloned().collect();
    let bmap: BTreeMap<_, _> = data.iter().cloned().collect();
    
    println!("  As Vec: {:?}", vec);
    println!("  As HashMap: {:?}", map);
    println!("  As BTreeMap: {:?}", bmap);
    
    // Collect with Result/Option handling
    let strings = vec!["1", "2", "3", "4"];
    let numbers: Result<Vec<i32>, _> = strings.iter()
        .map(|s| s.parse::<i32>())
        .collect();  // Fails fast on first error!
    println!("  Parsed numbers: {:?}", numbers);
    
    let strings = vec!["1", "two", "3"];
    let numbers: Result<Vec<i32>, _> = strings.iter()
        .map(|s| s.parse::<i32>())
        .collect();
    println!("  With invalid: {:?}", numbers);

    // ── Pattern 3: Extend vs Chain vs Concat ───────────────────────────────
    
    println!("\n── Extend vs Chain vs Concat ──");
    
    let a = vec![1, 2, 3];
    let b = vec![4, 5, 6];
    let c = vec![7, 8, 9];
    
    // extend: mutates in place (most efficient for appending)
    let mut result = a.clone();
    result.extend(&b);
    result.extend(&c);
    println!("  extend: {:?}", result);
    
    // chain: lazy iterator (no allocation until collected)
    let chained: Vec<_> = a.iter().chain(&b).chain(&c).cloned().collect();
    println!("  chain: {:?}", chained);
    
    // concat: for slices/arrays
    let slices: &[&[i32]] = &[&a, &b, &c];
    let concatenated: Vec<i32> = slices.concat();
    println!("  concat: {:?}", concatenated);

    // ── Pattern 4: Partition ───────────────────────────────────────────────
    
    println!("\n── Partition ──");
    
    let numbers: Vec<i32> = (1..=10).collect();
    let (evens, odds): (Vec<_>, Vec<_>) = numbers.iter().partition(|&n| n % 2 == 0);
    println!("  Evens: {:?}", evens);
    println!("  Odds: {:?}", odds);

    // ── Pattern 5: Fold/Reduce ─────────────────────────────────────────────
    
    println!("\n── Fold/Reduce ──");
    
    let numbers = vec![1, 2, 3, 4, 5];
    
    // fold: accumulate with initial value
    let sum = numbers.iter().fold(0, |acc, &x| acc + x);
    let product = numbers.iter().fold(1, |acc, &x| acc * x);
    println!("  sum (fold): {}", sum);
    println!("  product (fold): {}", product);
    
    // Building a string
    let s = numbers.iter().fold(String::new(), |mut acc, &x| {
        if !acc.is_empty() { acc.push_str(", "); }
        acc.push_str(&x.to_string());
        acc
    });
    println!("  as string: {}", s);
    
    // reduce: like fold but uses first element as initial
    let max = numbers.iter().cloned().reduce(|a, b| if a > b { a } else { b });
    println!("  max (reduce): {:?}", max);

    // ── Pattern 6: Group By ────────────────────────────────────────────────
    
    println!("\n── Group By ──");
    
    #[derive(Debug)]
    struct Person { name: String, city: String }
    
    let people = vec![
        Person { name: "Alice".into(), city: "NYC".into() },
        Person { name: "Bob".into(), city: "LA".into() },
        Person { name: "Charlie".into(), city: "NYC".into() },
        Person { name: "Diana".into(), city: "LA".into() },
        Person { name: "Eve".into(), city: "Chicago".into() },
    ];
    
    // Group by city
    let mut by_city: HashMap<&str, Vec<&str>> = HashMap::new();
    for person in &people {
        by_city.entry(&person.city).or_default().push(&person.name);
    }
    
    for (city, residents) in &by_city {
        println!("  {}: {:?}", city, residents);
    }

    // ── Pattern 7: LRU Cache with LinkedHashMap Pattern ────────────────────
    
    println!("\n── Simple LRU Cache ──");
    
    // For real LRU cache, use the `lru` crate. This is a simplified version.
    struct LruCache<K, V> {
        map: HashMap<K, V>,
        order: VecDeque<K>,
        capacity: usize,
    }
    
    impl<K: Eq + Hash + Clone, V> LruCache<K, V> {
        fn new(capacity: usize) -> Self {
            Self {
                map: HashMap::with_capacity(capacity),
                order: VecDeque::with_capacity(capacity),
                capacity,
            }
        }
        
        fn get(&mut self, key: &K) -> Option<&V> {
            if self.map.contains_key(key) {
                // Move to front (most recently used)
                self.order.retain(|k| k != key);
                self.order.push_front(key.clone());
                self.map.get(key)
            } else {
                None
            }
        }
        
        fn put(&mut self, key: K, value: V) {
            if self.map.contains_key(&key) {
                self.order.retain(|k| k != &key);
            } else if self.map.len() >= self.capacity {
                // Evict least recently used
                if let Some(lru_key) = self.order.pop_back() {
                    self.map.remove(&lru_key);
                }
            }
            self.order.push_front(key.clone());
            self.map.insert(key, value);
        }
    }
    
    let mut cache: LruCache<i32, String> = LruCache::new(3);
    cache.put(1, "one".into());
    cache.put(2, "two".into());
    cache.put(3, "three".into());
    println!("  After 3 inserts: keys = {:?}", cache.order);
    
    cache.get(&1);  // Access 1, moves it to front
    println!("  After accessing 1: keys = {:?}", cache.order);
    
    cache.put(4, "four".into());  // Evicts 2 (least recently used)
    println!("  After inserting 4: keys = {:?}", cache.order);
    println!("  Contains 2? {}", cache.map.contains_key(&2));

    // ── Pattern 8: Counting with HashMap ───────────────────────────────────
    
    println!("\n── Frequency Counter ──");
    
    fn frequency<T: Eq + Hash>(items: impl IntoIterator<Item = T>) -> HashMap<T, usize> {
        let mut counts = HashMap::new();
        for item in items {
            *counts.entry(item).or_insert(0) += 1;
        }
        counts
    }
    
    let text = "to be or not to be that is the question";
    let word_freq = frequency(text.split_whitespace());
    
    // Sort by frequency
    let mut freq_vec: Vec<_> = word_freq.iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(a.1));
    
    println!("  Word frequencies:");
    for (word, count) in freq_vec.iter().take(5) {
        println!("    '{}': {}", word, count);
    }

    // ── Pattern 9: Two-Way Map ─────────────────────────────────────────────
    
    println!("\n── Bidirectional Map ──");
    
    struct BiMap<K, V> {
        forward: HashMap<K, V>,
        backward: HashMap<V, K>,
    }
    
    impl<K: Clone + Eq + Hash, V: Clone + Eq + Hash> BiMap<K, V> {
        fn new() -> Self {
            Self { forward: HashMap::new(), backward: HashMap::new() }
        }
        
        fn insert(&mut self, k: K, v: V) {
            self.forward.insert(k.clone(), v.clone());
            self.backward.insert(v, k);
        }
        
        fn get_by_key(&self, k: &K) -> Option<&V> { self.forward.get(k) }
        fn get_by_value(&self, v: &V) -> Option<&K> { self.backward.get(v) }
    }
    
    let mut user_ids: BiMap<String, u64> = BiMap::new();
    user_ids.insert("ferris".into(), 1001);
    user_ids.insert("crab".into(), 1002);
    
    println!("  'ferris' → {:?}", user_ids.get_by_key(&"ferris".into()));
    println!("  1002 → {:?}", user_ids.get_by_value(&1002));

    // ── Pattern 10: Default Collections with #[derive(Default)] ────────────
    
    println!("\n── Default in Structs ──");
    
    #[derive(Debug, Default)]
    struct GameState {
        players: HashMap<String, i32>,  // All these implement Default
        active_items: HashSet<String>,   // so the struct can too
        event_queue: VecDeque<String>,
        scores: Vec<i32>,
    }
    
    let state = GameState::default();
    println!("  Empty game state: {:?}", state);

    // ── Pattern 11: Drain Patterns ─────────────────────────────────────────
    
    println!("\n── Drain Patterns ──");
    
    // Transfer elements while processing
    let mut source: Vec<i32> = (0..10).collect();
    let processed: Vec<i32> = source.drain(..)
        .filter(|&x| x % 2 == 0)
        .map(|x| x * 10)
        .collect();
    
    println!("  Source after drain: {:?}", source);
    println!("  Processed: {:?}", processed);
    
    // Conditional drain with drain_filter (nightly, or use retain for stable)
    let mut numbers: Vec<i32> = (0..10).collect();
    // On stable, use retain + collect pattern:
    let odds: Vec<i32> = numbers.iter().filter(|&&x| x % 2 == 1).cloned().collect();
    numbers.retain(|&x| x % 2 == 0);
    println!("  Evens (retained): {:?}", numbers);
    println!("  Odds (filtered): {:?}", odds);

    // ── Pattern 12: Struct of Arrays (SoA) ─────────────────────────────────
    
    println!("\n── Struct of Arrays (SoA) ──");
    
    // Instead of Vec<Entity>, use separate Vecs for cache efficiency
    struct Entities {
        positions: Vec<(f64, f64)>,
        velocities: Vec<(f64, f64)>,
        healths: Vec<i32>,
    }
    
    impl Entities {
        fn new() -> Self {
            Self {
                positions: Vec::new(),
                velocities: Vec::new(),
                healths: Vec::new(),
            }
        }
        
        fn spawn(&mut self, pos: (f64, f64), vel: (f64, f64), health: i32) -> usize {
            let id = self.positions.len();
            self.positions.push(pos);
            self.velocities.push(vel);
            self.healths.push(health);
            id
        }
        
        // Hot loop: only touches positions and velocities
        // No cache misses for health data!
        fn update_physics(&mut self, dt: f64) {
            for (pos, vel) in self.positions.iter_mut().zip(&self.velocities) {
                pos.0 += vel.0 * dt;
                pos.1 += vel.1 * dt;
            }
        }
    }
    
    let mut entities = Entities::new();
    for i in 0..5 {
        entities.spawn(
            (i as f64 * 10.0, 0.0),
            (1.0, 0.5),
            100,
        );
    }
    
    entities.update_physics(1.0);
    println!("  Positions after update: {:?}", entities.positions);

    println!();
}

// ============================================================================
//  COLLECTION CHEAT SHEET
// ============================================================================

fn print_cheat_sheet() {
    println!("╔══════════════════════════════════════════════════════════════════════╗");
    println!("║                    RUST COLLECTIONS CHEAT SHEET                      ║");
    println!("╠══════════════════════════════════════════════════════════════════════╣");
    println!("║                                                                      ║");
    println!("║  COLLECTION     │  C EQUIVALENT       │  WHEN TO USE                ║");
    println!("║  ───────────────┼─────────────────────┼─────────────────────────────║");
    println!("║  Vec<T>         │  realloc'd array    │  Default choice. Use this.  ║");
    println!("║  String         │  char* (owned)      │  Owned UTF-8 text           ║");
    println!("║  &str           │  char* (borrowed)   │  Borrowed UTF-8 slice       ║");
    println!("║  HashMap<K,V>   │  hash table         │  Fast key lookup            ║");
    println!("║  HashSet<T>     │  hash table (keys)  │  Unique items, membership   ║");
    println!("║  BTreeMap<K,V>  │  red-black tree     │  Sorted keys, ranges        ║");
    println!("║  BTreeSet<T>    │  red-black tree     │  Sorted unique items        ║");
    println!("║  VecDeque<T>    │  ring buffer        │  Queue, deque ops           ║");
    println!("║  BinaryHeap<T>  │  heap array         │  Priority queue             ║");
    println!("║  LinkedList<T>  │  doubly linked      │  Almost never. Don't.       ║");
    println!("║                                                                      ║");
    println!("╠══════════════════════════════════════════════════════════════════════╣");
    println!("║                         COMPLEXITY                                   ║");
    println!("╠══════════════════════════════════════════════════════════════════════╣");
    println!("║                │ Index │ Push  │ Pop   │ Insert │ Search │ Notes     ║");
    println!("║  Vec           │ O(1)  │ O(1)* │ O(1)  │ O(n)   │ O(n)   │ *amortized║");
    println!("║  VecDeque      │ O(1)  │ O(1)* │ O(1)  │ O(n)   │ O(n)   │ both ends ║");
    println!("║  HashMap       │ -     │ O(1)* │ O(1)  │ O(1)*  │ O(1)   │ unordered ║");
    println!("║  BTreeMap      │ -     │ O(lg) │ O(lg) │ O(lg)  │ O(lg)  │ sorted    ║");
    println!("║  BinaryHeap    │ -     │ O(lg) │ O(lg) │ -      │ O(n)   │ max first ║");
    println!("║  LinkedList    │ O(n)  │ O(1)  │ O(1)  │ O(1)†  │ O(n)   │ †w/cursor ║");
    println!("║                                                                      ║");
    println!("╠══════════════════════════════════════════════════════════════════════╣");
    println!("║                      QUICK CONVERSIONS                               ║");
    println!("╠══════════════════════════════════════════════════════════════════════╣");
    println!("║  &str → String:       s.to_string() or String::from(s)              ║");
    println!("║  String → &str:       &s or s.as_str()                              ║");
    println!("║  Vec<T> → &[T]:       &v or v.as_slice()                            ║");
    println!("║  &[T] → Vec<T>:       s.to_vec()                                    ║");
    println!("║  Iterator → Vec:      iter.collect()                                ║");
    println!("║  Iterator → HashMap:  iter.collect() (from tuples)                  ║");
    println!("║  Vec → VecDeque:      VecDeque::from(vec)                           ║");
    println!("║  VecDeque → Vec:      Vec::from(deque) or deque.into()              ║");
    println!("║                                                                      ║");
    println!("╠══════════════════════════════════════════════════════════════════════╣");
    println!("║                       PRO TIPS                                       ║");
    println!("╠══════════════════════════════════════════════════════════════════════╣");
    println!("║  • Use with_capacity() when you know the size                       ║");
    println!("║  • Take &[T] or &str in function params (not &Vec or &String)       ║");
    println!("║  • Use entry() API for get-or-insert patterns in maps               ║");
    println!("║  • retain() to filter in-place instead of filter().collect()        ║");
    println!("║  • Use collect::<Result<Vec<_>, _>>() for fallible operations       ║");
    println!("║  • Use rustc-hash (FxHashMap) for speed when DoS isn't a concern    ║");
    println!("║  • Prefer BTreeMap when you need sorted iteration or ranges         ║");
    println!("║                                                                      ║");
    println!("╚══════════════════════════════════════════════════════════════════════╝");
}

// ============================================================================
//  MAIN — RUN ALL THE THINGS
// ============================================================================

fn main() {
    part1_vec();
    part2_string();
    part3_hashmap();
    part4_hashset();
    part5_btreemap();
    part6_btreeset();
    part7_vecdeque();
    part8_binaryheap();
    part9_linkedlist();
    part10_pro_patterns();
    
    println!("\n");
    print_cheat_sheet();
    
    println!("\n🦀 no cap this is all you need to know about collections fr fr");
    println!("   go build something bussin bestie ✨\n");
}
```

## How to run this bad boy

```bash
# Just vibe check it
cargo new collections_masterclass
cd collections_masterclass
# Paste everything into src/main.rs
cargo run

# Or if you're a rustc purist
rustc main.rs -o main && ./main
```

## The TL;DR for my fellow attention-deficit devs

| Use This | When You Need |
|----------|---------------|
| `Vec<T>` | Literally anything. Start here. |
| `String` | Text you own. Modify it. Send it around. |
| `&str` | Text you're just looking at. Borrowing. |
| `HashMap<K,V>` | Fast lookup by key. O(1) vibes. |
| `HashSet<T>` | "Have I seen this before?" queries |
| `BTreeMap<K,V>` | Sorted keys. Range queries. |
| `BTreeSet<T>` | Sorted unique items. Math set stuff. |
| `VecDeque<T>` | Queue. Or when you need both ends. |
| `BinaryHeap<T>` | "Give me the biggest" repeatedly |
| `LinkedList<T>` | Never. Literally never. |

The code has all the patterns you'll ever need no cap. Run it, study it, become it. 🦀
