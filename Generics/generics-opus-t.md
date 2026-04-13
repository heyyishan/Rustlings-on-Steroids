


# Rust Generics, Traits & Lifetimes: The Unholy Trinity 🔱

## no cap this is the most important guide i've ever read fr fr 💀

---

## Table of Contents
1. [Generics — Templates but they actually work](#1-generics)
2. [Traits — Interfaces on steroids](#2-traits)
3. [Lifetimes — The thing that makes C devs cry](#3-lifetimes)
4. [Common Patterns — The daily driver moves](#4-common-patterns)
5. [Pro Patterns — Gigachad Rustacean energy](#5-pro-patterns)

---

# 1. GENERICS 🧬

## aka "C templates without the 500-line error messages"

### 1.1 — Basic Generics: Your First W 🏆

In C you'd use `void*` or `_Generic` or macros. In Rust, generics are **monomorphized** at compile time — zero runtime cost, full type safety. It's literally just C++ templates but the error messages don't make you want to unalive yourself 💀

```rust
// C equivalent: you'd write this for every type or use void*
// int max_int(int a, int b) { return a > b ? a : b; }
// double max_double(double a, double b) { return a > b ? a : b; }

// Rust: write it ONCE, works for everything that can be compared
fn biggest<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else { b }
}

fn main() {
    println!("{}", biggest(42, 69));           // 69  nice 😏
    println!("{}", biggest(3.14, 2.71));       // 3.14
    println!("{}", biggest("alpha", "beta"));  // beta
    // The compiler generates THREE separate functions. Zero overhead. bussin 🔥
}
```

### 1.2 — Generic Structs: Building Lego Blocks 🧱

```rust
// Like a C struct but parametric over types
// C: struct Pair { void* first; void* second; };  // 🤮 no type safety
// Rust: full type safety, zero cost

#[derive(Debug)]
struct Pair<A, B> {
    first: A,
    second: B,
}

impl<A, B> Pair<A, B> {
    fn new(first: A, second: B) -> Self {
        Pair { first, second }
    }

    fn swap(self) -> Pair<B, A> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

// You can also impl for SPECIFIC types only
impl Pair<String, String> {
    fn concatenate(&self) -> String {
        format!("{} {}", self.first, self.second)
    }
}

impl<T: std::fmt::Display> Pair<T, T> {
    fn print_matching(&self) {
        println!("({}, {})", self.first, self.second);
    }
}

fn main() {
    let p = Pair::new("hello", 42);
    println!("{:?}", p);

    let swapped = p.swap();
    println!("{:?}", swapped); // Pair { first: 42, second: "hello" }

    let names = Pair::new(String::from("John"), String::from("Doe"));
    println!("{}", names.concatenate()); // "John Doe"
    names.print_matching(); // works because both are String (impl Display)

    let mixed = Pair::new("text", 42);
    // mixed.concatenate();    // ❌ COMPILE ERROR — only for Pair<String, String>
    // mixed.print_matching(); // ❌ COMPILE ERROR — types don't match
    // the compiler said: ratio + L + type mismatch 💀
}
```

### 1.3 — Generic Enums: `Option` and `Result` are just this 🤯

```rust
// Option<T> is literally just:
enum MyOption<T> {
    Some(T),
    None,
}

// Result<T, E> is literally just:
enum MyResult<T, E> {
    Ok(T),
    Err(E),
}

// You can make your own wild ones
#[derive(Debug)]
enum Tree<T> {
    Leaf(T),
    Branch {
        left: Box<Tree<T>>,
        right: Box<Tree<T>>,
    },
}

impl<T: std::fmt::Debug + Copy + std::iter::Sum> Tree<T> {
    fn sum_leaves(&self) -> T {
        match self {
            Tree::Leaf(val) => *val,
            Tree::Branch { left, right } => {
                let vals = [left.sum_leaves(), right.sum_leaves()];
                vals.into_iter().sum()
            }
        }
    }
}

fn main() {
    let tree: Tree<i32> = Tree::Branch {
        left: Box::new(Tree::Branch {
            left: Box::new(Tree::Leaf(1)),
            right: Box::new(Tree::Leaf(2)),
        }),
        right: Box::new(Tree::Leaf(3)),
    };

    println!("{:?}", tree);
    println!("Sum: {}", tree.sum_leaves()); // 6   math is mathing 🧮
}
```

### 1.4 — Const Generics: Compile-Time Values as Parameters 🧠

This is like C's `#define BUFFER_SIZE 1024` but type-safe and part of the type system:

```rust
// Array with compile-time known size — no heap allocation!
#[derive(Debug)]
struct FixedBuffer<T, const N: usize> {
    data: [T; N],
    len: usize,
}

impl<T: Default + Copy, const N: usize> FixedBuffer<T, N> {
    fn new() -> Self {
        FixedBuffer {
            data: [T::default(); N],
            len: 0,
        }
    }

    fn push(&mut self, item: T) -> Result<(), &'static str> {
        if self.len >= N {
            return Err("buffer full bestie 😭");
        }
        self.data[self.len] = item;
        self.len += 1;
        Ok(())
    }

    fn capacity(&self) -> usize {
        N // it's a COMPILE TIME constant!! no runtime cost 🚀
    }
}

// Const generics for matrix math — the type system prevents dimension mismatches!
fn dot_product<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    let mut sum = 0.0;
    for i in 0..N {
        sum += a[i] * b[i];
    }
    sum
}

// You can even do const generic expressions (nightly) or use typenum
fn flatten<T: Copy + Default, const R: usize, const C: usize>(
    matrix: &[[T; C]; R],
) -> Vec<T> {
    let mut result = Vec::with_capacity(R * C);
    for row in matrix {
        result.extend_from_slice(row);
    }
    result
}

fn main() {
    let mut smol: FixedBuffer<i32, 4> = FixedBuffer::new();
    let mut chonk: FixedBuffer<i32, 1024> = FixedBuffer::new();

    smol.push(1).unwrap();
    smol.push(2).unwrap();
    smol.push(3).unwrap();
    smol.push(4).unwrap();
    println!("{:?}", smol.push(5)); // Err("buffer full bestie 😭")

    println!("smol capacity: {}", smol.capacity());   // 4
    println!("chonk capacity: {}", chonk.capacity()); // 1024

    // smol = chonk;  // ❌ COMPILE ERROR! Different types!
    // FixedBuffer<i32, 4> ≠ FixedBuffer<i32, 1024>
    // the compiler really said "these aren't the same type, cope" 💀

    let a = [1.0, 2.0, 3.0];
    let b = [4.0, 5.0, 6.0];
    println!("dot product: {}", dot_product(&a, &b)); // 32.0

    // dot_product(&[1.0, 2.0], &[1.0, 2.0, 3.0]);
    // ❌ COMPILE ERROR — dimensions don't match. type safety is goated 🐐

    let matrix = [[1, 2, 3], [4, 5, 6]];
    println!("flattened: {:?}", flatten(&matrix)); // [1, 2, 3, 4, 5, 6]
}
```

### 1.5 — Monomorphization: Why Generics are ZERO COST 💸

```rust
// When you write:
fn add<T: std::ops::Add<Output = T>>(a: T, b: T) -> T {
    a + b
}

fn main() {
    add(1i32, 2i32);    // compiler generates: fn add_i32(a: i32, b: i32) -> i32
    add(1.0f64, 2.0);   // compiler generates: fn add_f64(a: f64, b: f64) -> f64
    add(1u8, 2u8);      // compiler generates: fn add_u8(a: u8, b: u8) -> u8

    // It's literally copy-pasting the function with concrete types
    // Same as if you wrote three separate functions by hand
    // Binary gets bigger but ZERO runtime dispatch 🏎️💨

    // vs dyn dispatch (covered later) which is like C vtables
    // and has a runtime cost. trade-offs bestie 🤷
}
```

---

# 2. TRAITS 🎭

## aka "interfaces but they actually slap"

### 2.1 — Basic Traits: The Foundation 🏗️

In C you'd use function pointers in structs (like vtables). In Rust, traits define shared behavior:

```rust
// C equivalent:
// typedef struct {
//     double (*area)(void* self);
//     double (*perimeter)(void* self);
// } ShapeVTable;
// typedef struct { ShapeVTable* vtable; } Shape;
// 🤮🤮🤮 look at that manual vtable management

// Rust: clean, type-safe, can be either static or dynamic dispatch
trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;

    // Default implementations! C can't do this 😤
    fn describe(&self) -> String {
        format!("Area: {:.2}, Perimeter: {:.2}", self.area(), self.perimeter())
    }
}

struct Circle {
    radius: f64,
}

struct Rectangle {
    width: f64,
    height: f64,
}

struct Triangle {
    a: f64,
    b: f64,
    c: f64,
}

impl Shape for Circle {
    fn area(&self) -> f64 {
        std::f64::consts::PI * self.radius * self.radius
    }
    fn perimeter(&self) -> f64 {
        2.0 * std::f64::consts::PI * self.radius
    }
}

impl Shape for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
    fn perimeter(&self) -> f64 {
        2.0 * (self.width + self.height)
    }
    // Override the default! 🔥
    fn describe(&self) -> String {
        format!("{}x{} rectangle (area={:.2})", self.width, self.height, self.area())
    }
}

impl Shape for Triangle {
    fn area(&self) -> f64 {
        let s = self.perimeter() / 2.0;
        (s * (s - self.a) * (s - self.b) * (s - self.c)).sqrt()
    }
    fn perimeter(&self) -> f64 {
        self.a + self.b + self.c
    }
}

fn main() {
    let shapes: Vec<Box<dyn Shape>> = vec![
        Box::new(Circle { radius: 5.0 }),
        Box::new(Rectangle { width: 4.0, height: 6.0 }),
        Box::new(Triangle { a: 3.0, b: 4.0, c: 5.0 }),
    ];

    for shape in &shapes {
        println!("{}", shape.describe());
    }
    // "Area: 78.54, Perimeter: 31.42"
    // "4x6 rectangle (area=24.00)"        ← used the override!
    // "Area: 6.00, Perimeter: 12.00"
}
```

### 2.2 — Trait Bounds: Constraining Generics 🔒

This is where generics and traits hold hands and become besties 🤝

```rust
use std::fmt::{Debug, Display};
use std::ops::Add;

// ── Multiple ways to write trait bounds ──

// Way 1: After the generic parameter (simple)
fn print_it<T: Display>(item: T) {
    println!("{}", item);
}

// Way 2: where clause (cleaner for complex bounds)
fn complex_function<T, U>(t: T, u: U) -> String
where
    T: Display + Clone + Debug,
    U: Into<String> + Debug,
{
    format!("{:?} and {:?}", t, u)
}

// Way 3: impl Trait (for simple cases, very clean)
fn print_nice(item: &impl Display) {
    println!("✨ {} ✨", item);
}

// ── Multiple trait bounds with + ──
fn debug_and_display(item: &(impl Debug + Display)) {
    println!("Display: {}", item);
    println!("Debug:   {:?}", item);
}

// ── Trait bounds on return types ──
fn make_greeting(name: &str) -> impl Display {
    format!("Hello, {}! 👋", name)
    // Returns "something that implements Display"
    // Caller doesn't know it's a String — abstraction! 🎭
}

// ── Numeric generics (the C dev's dream) ──
fn sum_and_double<T>(a: T, b: T) -> T
where
    T: Add<Output = T> + Copy + Add,
{
    let sum = a + b;
    sum + sum
}

fn main() {
    print_it(42);
    print_it("hello");
    print_nice(&3.14);

    let greeting = make_greeting("Rustacean");
    println!("{}", greeting);

    println!("{}", sum_and_double(10, 20));     // 60
    println!("{}", sum_and_double(1.5, 2.5));   // 8.0

    debug_and_display(&42);
    // debug_and_display(&vec![1,2,3]);  // ❌ Vec implements Debug but not Display
    // compiler said "L + ratio + missing trait impl" 💀
}
```

### 2.3 — Deriving Traits: Free Code Generation 🎁

```rust
// In C you'd write comparison functions, print functions, copy functions...
// all by hand. FOR EVERY STRUCT. 😱

// Rust: just slap #[derive] on it and the compiler writes it for you
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Player {
    name: String,
    score: u32,
    level: u8,
}

fn main() {
    let p1 = Player {
        name: "xX_RustLord_Xx".to_string(),
        score: 9001,
        level: 99,
    };

    // Debug — free println formatting
    println!("{:?}", p1);
    println!("{:#?}", p1); // pretty printed! 🎨

    // Clone — deep copy
    let p2 = p1.clone();

    // PartialEq — comparison
    assert_eq!(p1, p2);
    println!("Equal? {}", p1 == p2); // true

    // Ord — sorting
    let mut players = vec![
        Player { name: "Alice".into(), score: 500, level: 10 },
        Player { name: "Bob".into(), score: 1000, level: 20 },
        Player { name: "Alice".into(), score: 300, level: 5 },
    ];
    players.sort(); // sorts by name first, then score, then level (derived order)
    println!("{:#?}", players);

    // Hash — usable as HashMap keys
    use std::collections::HashMap;
    let mut scoreboard: HashMap<Player, String> = HashMap::new();
    scoreboard.insert(p1, "first place 🥇".to_string());

    // Default — zero/empty values
    let default_player = Player::default();
    println!("Default: {:?}", default_player);
    // Player { name: "", score: 0, level: 0 }

    // FIVE LINES OF DERIVE gave us ALL of this. we're so back 😤🔥
}
```

### 2.4 — Supertraits: Trait Inheritance 🧬

```rust
use std::fmt;

// A supertrait is like saying "to impl Animal, you MUST also impl Display"
trait Display2: fmt::Display {
    fn display_fancy(&self) {
        println!("🌟 {} 🌟", self); // can use Display methods!
    }
}

// More practical example:
trait Entity: fmt::Debug + Clone + Send {
    fn id(&self) -> u64;
    fn name(&self) -> &str;
}

// To implement Entity, the type MUST also implement Debug, Clone, and Send
#[derive(Debug, Clone)]
struct Monster {
    id: u64,
    name: String,
    hp: i32,
}

impl Entity for Monster {
    fn id(&self) -> u64 { self.id }
    fn name(&self) -> &str { &self.name }
}

// Now we get all the guarantees for free
fn process_entity(entity: &(impl Entity + fmt::Display)) {
    // We KNOW it's Debug (supertrait), Clone, Send, AND Display
    println!("Processing: {:?}", entity);
    let backup = entity.clone(); // Clone guaranteed by supertrait!
    println!("Backup: {:?}", backup);
}

impl fmt::Display for Monster {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "👾 {} (HP: {})", self.name, self.hp)
    }
}

fn main() {
    let m = Monster { id: 1, name: "Goblin".into(), hp: 30 };
    process_entity(&m);
    println!("{}", m); // Display works

    // Can also send to another thread because Entity requires Send
    std::thread::spawn(move || {
        println!("Monster in thread: {:?}", m);
    }).join().unwrap();
}
```

### 2.5 — Associated Types vs Generic Parameters 🤔

This confuses everyone. Let me make it crystal clear bestie:

```rust
// ═══ Generic Parameter: "the CALLER chooses the type" ═══
trait ConvertTo<T> {
    fn convert(&self) -> T;
}

// The same type can implement ConvertTo for MULTIPLE target types
impl ConvertTo<f64> for i32 {
    fn convert(&self) -> f64 { *self as f64 }
}
impl ConvertTo<String> for i32 {
    fn convert(&self) -> String { self.to_string() }
}

// ═══ Associated Type: "the IMPLEMENTOR chooses the type" ═══
// There's only ONE answer per implementation
trait Iterator2 {
    type Item;  // associated type — each iterator has exactly ONE item type
    fn next(&mut self) -> Option<Self::Item>;
}

struct Counter {
    count: u32,
}

impl Iterator2 for Counter {
    type Item = u32;  // Counter yields u32s. Period. Not negotiable. 🚫
    fn next(&mut self) -> Option<u32> {
        self.count += 1;
        if self.count <= 5 { Some(self.count) } else { None }
    }
}

// WHY associated types? Because with generics, you'd need this nightmare:
// fn use_iterator<T, I: Iterator<T>>(iter: I) { ... }
// With associated types:
// fn use_iterator<I: Iterator>(iter: I) { ... }
// The Item type is DETERMINED by I, not chosen separately. much cleaner fr 💅

// ═══ Rule of thumb ═══
// Use GENERIC PARAMS when: one type can implement the trait multiple ways
// Use ASSOCIATED TYPES when: there's exactly one logical implementation

trait Graph {
    type Node;      // A Graph has ONE node type
    type Edge;      // A Graph has ONE edge type

    fn edges(&self, node: &Self::Node) -> Vec<Self::Edge>;
}

struct SocialNetwork;
struct Person(String);
struct Friendship(Person, Person);

impl Graph for SocialNetwork {
    type Node = Person;        // obviously
    type Edge = Friendship;    // obviously
    fn edges(&self, _node: &Person) -> Vec<Friendship> { vec![] }
}

fn main() {
    // Generic params — caller decides
    let x: f64 = 42i32.convert();       // ConvertTo<f64>
    let s: String = 42i32.convert();    // ConvertTo<String>
    println!("{} {}", x, s);

    // Associated types — implementor decided
    let mut counter = Counter { count: 0 };
    while let Some(n) = <Counter as Iterator2>::next(&mut counter) {
        print!("{} ", n);
    }
    println!(); // 1 2 3 4 5
}
```

### 2.6 — Static vs Dynamic Dispatch: `impl Trait` vs `dyn Trait` ⚡

```rust
trait Drawable {
    fn draw(&self);
    fn name(&self) -> &str;
}

struct Rect;
struct Circ;

impl Drawable for Rect {
    fn draw(&self) { println!("📦 drawing rectangle"); }
    fn name(&self) -> &str { "Rectangle" }
}

impl Drawable for Circ {
    fn draw(&self) { println!("⭕ drawing circle"); }
    fn name(&self) -> &str { "Circle" }
}

// ═══ STATIC DISPATCH (monomorphized — like C++ templates) ═══
// Compiler generates separate functions for each concrete type
fn draw_static(shape: &impl Drawable) {
    shape.draw(); // direct function call, no vtable, FAST 🚀
}

// Equivalent long form:
fn draw_static2<T: Drawable>(shape: &T) {
    shape.draw();
}

// ═══ DYNAMIC DISPATCH (vtable — like C function pointers) ═══
// One function, looks up method at runtime via vtable
fn draw_dynamic(shape: &dyn Drawable) {
    shape.draw(); // indirect call through vtable, slight overhead 🐌
}

fn main() {
    let r = Rect;
    let c = Circ;

    // Static dispatch — compiler knows exact type
    draw_static(&r); // compiler generates draw_static_Rect
    draw_static(&c); // compiler generates draw_static_Circ

    // Dynamic dispatch — type erased behind vtable
    draw_dynamic(&r);
    draw_dynamic(&c);

    // The REAL difference: you can have heterogeneous collections with dyn
    let shapes: Vec<Box<dyn Drawable>> = vec![Box::new(Rect), Box::new(Circ)];
    for s in &shapes {
        s.draw(); // dynamic dispatch each iteration
    }

    // Can't do this with static dispatch:
    // let shapes: Vec<Box<impl Drawable>> = ...;  // ❌ impl Trait must be one type

    // ═══ Performance comparison ═══
    // Static: ~0ns overhead, but binary bloat (one copy per type)
    // Dynamic: ~1-3ns overhead per call (cache miss on vtable), smaller binary
    //
    // Rule: default to static. Use dyn when you need heterogeneous collections
    //        or want to reduce binary size. this is the way 🫡

    // Size check — trait objects are fat pointers (2 words)
    println!("&Rect size:         {}", std::mem::size_of::<&Rect>());         // 8
    println!("&dyn Drawable size: {}", std::mem::size_of::<&dyn Drawable>()); // 16
    // [pointer to data, pointer to vtable]
}
```

### 2.7 — Operator Overloading via Traits ➕

```rust
use std::ops::{Add, Mul, Neg, Index};
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec3 {
    x: f64,
    y: f64,
    z: f64,
}

impl Vec3 {
    fn new(x: f64, y: f64, z: f64) -> Self { Vec3 { x, y, z } }
    fn dot(self, other: Vec3) -> f64 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }
    fn length(self) -> f64 { self.dot(self).sqrt() }
}

// In C: vec3 vec3_add(vec3 a, vec3 b) { return (vec3){a.x+b.x, ...}; }
// In Rust: overload the + operator! ✨
impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, rhs: Vec3) -> Vec3 {
        Vec3::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

// Scalar multiplication: Vec3 * f64
impl Mul<f64> for Vec3 {
    type Output = Vec3;
    fn mul(self, scalar: f64) -> Vec3 {
        Vec3::new(self.x * scalar, self.y * scalar, self.z * scalar)
    }
}

// f64 * Vec3  (reverse order!)
impl Mul<Vec3> for f64 {
    type Output = Vec3;
    fn mul(self, vec: Vec3) -> Vec3 {
        vec * self
    }
}

// Negation: -Vec3
impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

// Index: vec[0], vec[1], vec[2]
impl Index<usize> for Vec3 {
    type Output = f64;
    fn index(&self, idx: usize) -> &f64 {
        match idx {
            0 => &self.x,
            1 => &self.y,
            2 => &self.z,
            _ => panic!("index out of bounds bestie 💀 (max is 2)"),
        }
    }
}

// Pretty printing
impl fmt::Display for Vec3 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({:.2}, {:.2}, {:.2})", self.x, self.y, self.z)
    }
}

fn main() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, 6.0);

    println!("a + b = {}", a + b);          // (5.00, 7.00, 9.00)
    println!("a * 2 = {}", a * 2.0);        // (2.00, 4.00, 6.00)
    println!("3 * b = {}", 3.0 * b);        // (12.00, 15.00, 18.00)
    println!("-a = {}", -a);                 // (-1.00, -2.00, -3.00)
    println!("a · b = {:.2}", a.dot(b));    // 32.00
    println!("|a| = {:.4}", a.length());    // 3.7417
    println!("a[1] = {}", a[1]);            // 2.00

    // This reads like MATH. C could never 😤
    let result = (a + b) * 0.5 + 2.0 * (-a);
    println!("complex expr = {}", result);
}
```

### 2.8 — Object Safety: When `dyn` Works and When It Doesn't 🚧

```rust
// NOT all traits can be used as `dyn Trait`. Here's the rules:

// ✅ Object-safe trait
trait Animal {
    fn speak(&self) -> String;
    fn name(&self) -> &str;
}

// ❌ NOT object-safe — has generic method
trait BadTrait1 {
    fn convert<T>(&self) -> T;  // generic methods can't go through vtable!
}

// ❌ NOT object-safe — returns Self
trait BadTrait2 {
    fn clone_self(&self) -> Self;  // vtable doesn't know the size of Self!
}

// ❌ NOT object-safe — has Self in non-receiver position
trait BadTrait3 {
    fn compare(&self, other: &Self) -> bool;  // what if self and other are different concrete types?
}

// ✅ Fix: use where Self: Sized to exclude from vtable
trait Fixable: Clone {
    fn normal_method(&self) -> String;

    // This method won't be available on dyn Fixable, but the trait IS object-safe
    fn clone_me(&self) -> Self where Self: Sized {
        self.clone()
    }
}

// ✅ Alternative fix for comparison: use trait objects
trait Comparable {
    fn compare(&self, other: &dyn Comparable) -> bool;
    fn as_any(&self) -> &dyn std::any::Any;  // for downcasting
}

fn main() {
    // let _: Box<dyn BadTrait1>;  // ❌ compile error
    // let _: Box<dyn BadTrait2>;  // ❌ compile error

    let _: Box<dyn Animal>;       // ✅ works!

    println!("Object safety rules:");
    println!("1. No generic methods 🚫");
    println!("2. No Self in return position (unless Self: Sized) 🚫");
    println!("3. No Self in non-receiver parameter position 🚫");
    println!("4. First parameter must be some form of self 🚫");
    // it's giving "rules are rules" energy 📏
}
```

---

# 3. LIFETIMES ⏰

## the thing that makes grown C devs cry 😭 (but actually saves your life)

### 3.1 — What Even ARE Lifetimes? 🤔

In C, lifetimes are implicit and YOU have to track them manually (use-after-free, dangling pointers, etc). In Rust, lifetimes are **explicit annotations** that tell the compiler how long references are valid:

```rust
// In C:
// char* dangerous() {
//     char buf[32] = "hello";
//     return buf;  // 💥 DANGLING POINTER! UB! Your program is now a horror movie!
// }

// In Rust: the compiler literally WILL NOT LET YOU do this
// fn dangerous() -> &str {
//     let s = String::from("hello");
//     &s  // ❌ COMPILE ERROR: `s` does not live long enough
//         // compiler said "nah fam, that's UB, I don't think so" 💀
// }

// The correct version:
fn safe() -> String {
    String::from("hello")  // ✅ return owned data — no dangling ref
}

// Or return a reference to something that outlives the function:
fn also_safe() -> &'static str {
    "hello"  // ✅ string literals live for the entire program ('static)
}

fn main() {
    // ── Lifetimes are scopes ──
    let outer;                    //  ─────────────────┐ 'outer
    {                             //                   │
        let inner = 42;           //  ──────┐ 'inner   │
        // outer = &inner;        //        │          │
        // ❌ ERROR: inner doesn't │        │          │
        //    live long enough     │        │          │
        outer = 42;               //  ──────┘          │
    }                             //                   │
    println!("{}", outer);        //  ─────────────────┘

    // The compiler checks that references never outlive their data.
    // This is the ENTIRE borrow checker in one sentence.
    // it's literally a bodyguard for your memory 🛡️
}
```

### 3.2 — Lifetime Annotations: The Syntax 📝

Lifetime annotations don't *change* how long things live. They *describe* relationships:

```rust
// ── The most common case: function that returns a reference ──

// "The returned reference lives as long as BOTH input references"
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

// Think of 'a as a Venn diagram intersection:
// x lives for ████████████████
// y lives for     ████████████████████
// 'a is the   overlap: ████████████
// returned ref is valid for ^^^^^ this long

// ── Different lifetimes for different relationships ──
fn first_word<'a>(s: &'a str) -> &'a str {
    let bytes = s.as_bytes();
    for (i, &byte) in bytes.iter().enumerate() {
        if byte == b' ' {
            return &s[0..i];
        }
    }
    s
}

// ── Two DIFFERENT lifetimes when they're independent ──
#[derive(Debug)]
struct Context<'a, 'b> {
    name: &'a str,     // can have different lifetime than...
    config: &'b str,   // ...this one
}

fn main() {
    // ── longest example ──
    let string1 = String::from("looooong");
    let result;
    {
        let string2 = String::from("smol");
        result = longest(&string1, &string2);
        println!("Longest: {}", result);
        // result is only valid inside this block because string2 lives here
    }
    // println!("{}", result);  // ❌ string2 is dead, result might point to it

    // ── first_word example ──
    let sentence = String::from("hello world bestie");
    let word = first_word(&sentence);
    println!("First word: {}", word); // "hello"

    // ── Context with two lifetimes ──
    let name = "Ferris";
    let ctx;
    {
        let config = String::from("debug=true");
        ctx = Context { name, config: &config };
        println!("{:?}", ctx);
    }
    // println!("{}", ctx.config);  // ❌ config is dead
    // println!("{}", ctx.name);    // ❌ ctx can't be used — config part is dead
}
```

### 3.3 — Lifetime Elision: The Compiler Isn't Stupid 🧠

90% of the time you DON'T need to write lifetime annotations. The compiler infers them:

```rust
// ══ THE THREE ELISION RULES ══

// Rule 1: Each input reference gets its own lifetime
// fn foo(x: &str, y: &str)
// becomes:
// fn foo<'a, 'b>(x: &'a str, y: &'b str)

// Rule 2: If there's exactly ONE input lifetime, it's used for all outputs
// fn foo(x: &str) -> &str
// becomes:
// fn foo<'a>(x: &'a str) -> &'a str
// Makes sense! The output can only come from the input!

// Rule 3: If one of the inputs is &self or &mut self, its lifetime is used for outputs
// fn foo(&self, x: &str) -> &str
// becomes:
// fn foo<'a, 'b>(&'a self, x: &'b str) -> &'a str
// Makes sense! Methods usually return parts of self!

// ═══ In practice: ═══

// You write:                       // Compiler sees:
fn first_char(s: &str) -> &str {   // fn first_char<'a>(s: &'a str) -> &'a str
    &s[..1]
}

struct MyString {
    data: String,
}

impl MyString {
    // You write this:
    fn as_str(&self) -> &str {      // compiler sees: fn as_str<'a>(&'a self) -> &'a str
        &self.data
    }

    fn get_or(&self, default: &str) -> &str {  // lifetime of &self is used for output
        if self.data.is_empty() {
            // Hmm wait... default has a DIFFERENT lifetime! 💀
            // This actually needs explicit annotation:
            &self.data // forced to return from self
        } else {
            &self.data
        }
    }
}

// When you DO need explicit lifetimes:
// - Multiple input references and the compiler can't figure out which one
//   the output borrows from
// - The relationship between lifetimes is non-obvious
// - Structs that hold references

fn main() {
    let s = MyString { data: "hello world".into() };
    println!("{}", first_char(s.as_str())); // "h"
    println!("{}", s.get_or("default"));    // "hello world"
    println!("elision is goated 🐐 — write less, compiler infers more");
}
```

### 3.4 — Lifetime Annotations in Structs 🏗️

If a struct holds a reference, it MUST have a lifetime annotation:

```rust
// "This struct borrows data — and the data MUST outlive the struct"
#[derive(Debug)]
struct Parser<'input> {
    source: &'input str,
    position: usize,
}

impl<'input> Parser<'input> {
    fn new(source: &'input str) -> Self {
        Parser { source, position: 0 }
    }

    // Return slice of the source — lifetime tied to input, not to Parser
    fn peek(&self, n: usize) -> &'input str {
        let end = (self.position + n).min(self.source.len());
        &self.source[self.position..end]
    }

    fn advance(&mut self, n: usize) {
        self.position = (self.position + n).min(self.source.len());
    }

    fn remaining(&self) -> &'input str {
        &self.source[self.position..]
    }
}

// ── Multiple lifetime parameters ──
#[derive(Debug)]
struct Highlighter<'src, 'pattern> {
    source: &'src str,
    pattern: &'pattern str,
}

impl<'src, 'pattern> Highlighter<'src, 'pattern> {
    fn new(source: &'src str, pattern: &'pattern str) -> Self {
        Highlighter { source, pattern }
    }

    fn highlight(&self) -> String {
        self.source.replace(self.pattern, &format!("✨{}✨", self.pattern))
    }
}

fn main() {
    let source = String::from("hello world hello rust");

    let mut parser = Parser::new(&source);
    println!("Peek 5: {:?}", parser.peek(5));   // "hello"
    parser.advance(6);
    println!("Remaining: {:?}", parser.remaining()); // "world hello rust"

    // The parser can't outlive source:
    // let parser;
    // {
    //     let source = String::from("temporary");
    //     parser = Parser::new(&source);  // ❌ source dropped too early
    // }
    // println!("{:?}", parser);

    let text = "the quick brown fox";
    let result;
    {
        let pattern = String::from("quick");
        let h = Highlighter::new(text, &pattern);
        result = h.highlight(); // returns owned String, so this is fine!
    }
    println!("{}", result); // "the ✨quick✨ brown fox"
}
```

### 3.5 — `'static` Lifetime: The Immortal One 👑

```rust
// 'static means "lives for the ENTIRE program execution"

fn main() {
    // ── String literals are always 'static ──
    let s: &'static str = "I live forever! 👻";

    // ── Owned types satisfy 'static (they don't borrow anything) ──
    fn needs_static<T: 'static>(val: T) {
        println!("Got a 'static value!");
        // T: 'static means "T contains no non-static references"
        // It does NOT mean T is a reference itself!
    }

    needs_static(42i32);                    // ✅ i32 is 'static (no refs)
    needs_static(String::from("hello"));    // ✅ String is 'static (owns its data)
    needs_static(vec![1, 2, 3]);            // ✅ Vec is 'static (owns its data)

    let local = String::from("local");
    // needs_static(&local);  // ❌ &local is NOT 'static — local can be dropped

    // ── Leaked memory is 'static (because it's never freed) ──
    let leaked: &'static str = Box::leak(String::from("leaked").into_boxed_str());
    println!("{}", leaked);
    // leaked will never be freed. lives until program exits.
    // sometimes useful for global config loaded at startup! 🌍

    // ── Thread::spawn requires 'static ──
    let data = String::from("thread data");
    std::thread::spawn(move || {
        // `data` is MOVED into the thread — it's now owned by the closure
        // Owned data satisfies 'static because it doesn't borrow from parent
        println!("Thread says: {}", data);
    }).join().unwrap();

    // ── Common confusion cleared up ──
    // 'static doesn't mean "lives forever in memory"
    // It means "CAN live forever" — contains no short-lived borrows
    // An owned String is 'static because it COULD live forever
    // It still gets dropped normally when it goes out of scope!

    // it's giving "immortal but can still die" vibes 🧛‍♂️
}
```

### 3.6 — Higher-Ranked Trait Bounds (HRTBs): `for<'a>` 🤯

This is the boss level of lifetimes. When you need "works for ANY lifetime":

```rust
// Scenario: you want a closure that can borrow data with ANY lifetime

fn apply_to_ref<F>(f: F)
where
    F: for<'a> Fn(&'a str) -> &'a str,
    // "F works for ALL possible lifetimes 'a"
    // This is what Fn(&str) -> &str desugars to!
{
    let owned = String::from("hello world");
    let result = f(&owned);
    println!("{}", result);

    let static_str = "static hello";
    let result2 = f(static_str);
    println!("{}", result2);
}

// Without HRTB, the closure would be locked to ONE specific lifetime
// With HRTB, it works for ANY reference it's given. galaxy brain 🧠✨

fn main() {
    // This closure works for any &str regardless of lifetime:
    apply_to_ref(|s| &s[..5]);

    // ── Where you see HRTBs in practice ──
    // 1. Fn trait bounds (always have implicit for<'a>)
    fn takes_closure(f: impl Fn(&str) -> usize) -> usize {
        // This is actually: impl for<'a> Fn(&'a str) -> usize
        f("hello")
    }
    println!("{}", takes_closure(|s| s.len())); // 5

    // 2. serde Deserialize (the famous one):
    // fn parse<'de, T: Deserialize<'de>>(input: &'de str) -> T { ... }
    // vs
    // fn parse<T: for<'de> Deserialize<'de>>(input: &str) -> T { ... }
    // The second one is DeserializeOwned — works without borrowing from input

    // 3. Custom comparators
    fn sort_by_ref<T, F>(slice: &mut [T], compare: F)
    where
        F: for<'a> Fn(&'a T, &'a T) -> std::cmp::Ordering,
    {
        slice.sort_by(|a, b| compare(a, b));
    }

    let mut nums = vec![3, 1, 4, 1, 5];
    sort_by_ref(&mut nums, |a, b| a.cmp(b));
    println!("{:?}", nums); // [1, 1, 3, 4, 5]
}
```

---

# 4. COMMON PATTERNS 🔧

### 4.1 — The Builder Pattern with Generics and Lifetimes 🏗️

```rust
#[derive(Debug)]
struct HttpRequest<'a> {
    method: &'a str,
    url: &'a str,
    headers: Vec<(&'a str, &'a str)>,
    body: Option<&'a str>,
    timeout_ms: u64,
}

struct RequestBuilder<'a> {
    method: &'a str,
    url: &'a str,
    headers: Vec<(&'a str, &'a str)>,
    body: Option<&'a str>,
    timeout_ms: u64,
}

impl<'a> RequestBuilder<'a> {
    fn new(method: &'a str, url: &'a str) -> Self {
        RequestBuilder {
            method,
            url,
            headers: Vec::new(),
            body: None,
            timeout_ms: 30_000,
        }
    }

    fn header(mut self, key: &'a str, value: &'a str) -> Self {
        self.headers.push((key, value));
        self
    }

    fn body(mut self, body: &'a str) -> Self {
        self.body = Some(body);
        self
    }

    fn timeout(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }

    fn build(self) -> HttpRequest<'a> {
        HttpRequest {
            method: self.method,
            url: self.url,
            headers: self.headers,
            body: self.body,
            timeout_ms: self.timeout_ms,
        }
    }
}

fn main() {
    // Look at this beautiful chaining ⛓️✨
    let request = RequestBuilder::new("POST", "https://api.example.com/users")
        .header("Content-Type", "application/json")
        .header("Authorization", "Bearer skibidi_token_420")
        .body(r#"{"name": "Ferris", "species": "crab"}"#)
        .timeout(5000)
        .build();

    println!("{:#?}", request);
    // this pattern is literally everywhere in Rust crates 📦
}
```

### 4.2 — The Newtype Pattern: Compile-Time Units 📐

```rust
// In C: typedef double meters;  typedef double seconds;
// meters m = 100; seconds s = 10; double speed = m + s;  // 🤡 no error!

// In Rust: newtypes prevent unit confusion at COMPILE TIME
#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Meters(f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct Seconds(f64);

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd)]
struct MetersPerSecond(f64);

impl std::ops::Div<Seconds> for Meters {
    type Output = MetersPerSecond;
    fn div(self, rhs: Seconds) -> MetersPerSecond {
        MetersPerSecond(self.0 / rhs.0)
    }
}

impl std::ops::Mul<Seconds> for MetersPerSecond {
    type Output = Meters;
    fn mul(self, rhs: Seconds) -> Meters {
        Meters(self.0 * rhs.0)
    }
}

impl std::fmt::Display for Meters {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.2}m", self.0)
    }
}

impl std::fmt::Display for MetersPerSecond {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:.2}m/s", self.0)
    }
}

fn main() {
    let distance = Meters(100.0);
    let time = Seconds(9.58);

    let speed: MetersPerSecond = distance / time;
    println!("Usain Bolt: {} in {} = {}", distance, time.0, speed);

    // let oops = distance + time;  // ❌ COMPILE ERROR
    // Can't add meters to seconds! the compiler is protecting you 🛡️

    let predicted_distance = speed * Seconds(10.0);
    println!("In 10s: {}", predicted_distance);

    // Zero runtime cost — it's all the same f64 in memory 🧠
    assert_eq!(std::mem::size_of::<Meters>(), std::mem::size_of::<f64>());
}
```

### 4.3 — Trait Objects in Collections: The `enum` vs `dyn` Decision 🤔

```rust
// ═══ APPROACH 1: Enum (closed set, known at compile time) ═══
// Like tagged unions in C. Best when you know ALL variants.

#[derive(Debug)]
enum Shape {
    Circle(f64),
    Rectangle(f64, f64),
    Triangle(f64, f64, f64),
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rectangle(w, h) => w * h,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
        }
    }
}

// ═══ APPROACH 2: Trait objects (open set, extensible) ═══
// Like vtable + void* in C. Best when users can add types.

trait Renderer {
    fn render(&self, target: &str);
    fn name(&self) -> &str;
}

struct OpenGLRenderer;
struct VulkanRenderer { version: u32 }
struct SoftwareRenderer;

impl Renderer for OpenGLRenderer {
    fn render(&self, target: &str) { println!("🟢 OpenGL rendering {}", target); }
    fn name(&self) -> &str { "OpenGL" }
}

impl Renderer for VulkanRenderer {
    fn render(&self, target: &str) { println!("🔴 Vulkan v{} rendering {}", self.version, target); }
    fn name(&self) -> &str { "Vulkan" }
}

impl Renderer for SoftwareRenderer {
    fn render(&self, target: &str) { println!("⬜ Software rendering {}", target); }
    fn name(&self) -> &str { "Software" }
}

fn main() {
    // Enum approach: fixed set, no allocation, pattern matching 🎯
    let shapes = vec![
        Shape::Circle(5.0),
        Shape::Rectangle(4.0, 6.0),
        Shape::Triangle(3.0, 4.0, 5.0),
    ];
    let total_area: f64 = shapes.iter().map(|s| s.area()).sum();
    println!("Total area: {:.2}", total_area);

    // Trait object approach: open set, heap allocation, dynamic dispatch 🎭
    let renderers: Vec<Box<dyn Renderer>> = vec![
        Box::new(OpenGLRenderer),
        Box::new(VulkanRenderer { version: 13 }),
        Box::new(SoftwareRenderer),
    ];
    for r in &renderers {
        r.render("scene.obj");
    }

    // ═══ WHEN TO USE WHICH? ═══
    // Enum:  ✅ Compiler can optimize (inline, no vtable)
    //        ✅ Pattern matching is exhaustive
    //        ✅ No heap allocation needed
    //        ❌ Can't add new variants without modifying the enum
    //
    // Trait: ✅ Open for extension (users can impl their own)
    //        ✅ Works across crate boundaries
    //        ❌ Heap allocation (usually Box)
    //        ❌ Dynamic dispatch overhead
    //
    // Rule of thumb: if you OWN all the variants, use enum.
    //                if users should be able to add variants, use traits.
    // this is the way 🫡
}
```

### 4.4 — Error Handling with Custom Error Types 🚨

```rust
use std::fmt;
use std::io;
use std::num::ParseIntError;

// ═══ The manual way (understand this first) ═══

#[derive(Debug)]
enum AppError {
    Io(io::Error),
    Parse(ParseIntError),
    Custom(String),
    NotFound { entity: String, id: u64 },
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "IO error: {}", e),
            AppError::Parse(e) => write!(f, "Parse error: {}", e),
            AppError::Custom(msg) => write!(f, "Error: {}", msg),
            AppError::NotFound { entity, id } => write!(f, "{} #{} not found 😭", entity, id),
        }
    }
}

// Implement std::error::Error for interop
impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AppError::Io(e) => Some(e),
            AppError::Parse(e) => Some(e),
            _ => None,
        }
    }
}

// From impls let you use the ? operator ✨
impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self { AppError::Io(e) }
}

impl From<ParseIntError> for AppError {
    fn from(e: ParseIntError) -> Self { AppError::Parse(e) }
}

fn read_config_value(filename: &str) -> Result<u64, AppError> {
    let content = std::fs::read_to_string(filename)?;  // io::Error → AppError automatically!
    let value: u64 = content.trim().parse()?;           // ParseIntError → AppError automatically!
    if value == 0 {
        return Err(AppError::Custom("value can't be zero bestie 💀".into()));
    }
    Ok(value)
}

fn find_user(id: u64) -> Result<String, AppError> {
    if id > 1000 {
        return Err(AppError::NotFound {
            entity: "User".into(),
            id,
        });
    }
    Ok(format!("User#{}", id))
}

fn main() {
    // The ? operator chains errors beautifully
    match read_config_value("config.txt") {
        Ok(val) => println!("Config value: {}", val),
        Err(e) => println!("Failed: {}", e),
    }

    match find_user(9999) {
        Ok(user) => println!("Found: {}", user),
        Err(e) => println!("Error: {}", e),  // "User #9999 not found 😭"
    }

    // In real code, use `thiserror` crate for derive macros:
    // #[derive(thiserror::Error, Debug)]
    // enum AppError {
    //     #[error("IO error: {0}")]
    //     Io(#[from] io::Error),
    //     #[error("{entity} #{id} not found")]
    //     NotFound { entity: String, id: u64 },
    // }
    // SO much less boilerplate 🙏
}
```

### 4.5 — Generic Closures and `Fn` Traits 🎪

```rust
// In C: function pointers. typedef int (*callback)(int, int);
// In Rust: three closure traits that form a hierarchy
//
//   FnOnce  ← can consume captured variables (called once)
//     ↑
//   FnMut   ← can mutate captured variables
//     ↑
//    Fn     ← can only read captured variables (most restrictive)
//
// Every Fn is also FnMut. Every FnMut is also FnOnce.
// it's giving hierarchy vibes 👑

fn apply_once<F, T>(f: F) -> T
where F: FnOnce() -> T {
    f() // can only call ONCE — f might consume its captures
}

fn apply_mut<F>(mut f: F, times: usize)
where F: FnMut() {
    for _ in 0..times {
        f(); // can call multiple times — f might mutate its captures
    }
}

fn apply_many<F: Fn(i32) -> i32>(f: &F, inputs: &[i32]) -> Vec<i32> {
    inputs.iter().map(|&x| f(x)).collect() // called many times, read-only
}

fn main() {
    // ── FnOnce: consumes captured data ──
    let name = String::from("Ferris");
    let greeting = apply_once(move || {
        format!("Hello, {}! 🦀", name)
        // `name` is CONSUMED here — can't use it again
    });
    println!("{}", greeting);

    // ── FnMut: mutates captured data ──
    let mut count = 0;
    apply_mut(|| {
        count += 1;
        println!("Count: {}", count);
    }, 3);
    // Output: Count: 1, Count: 2, Count: 3

    // ── Fn: read-only access to captures ──
    let multiplier = 3;
    let results = apply_many(&|x| x * multiplier, &[1, 2, 3, 4, 5]);
    println!("Results: {:?}", results); // [3, 6, 9, 12, 15]

    // ── Returning closures ──
    fn make_adder(n: i32) -> impl Fn(i32) -> i32 {
        move |x| x + n  // `n` is moved into the closure
    }

    let add5 = make_adder(5);
    let add10 = make_adder(10);
    println!("add5(3) = {}", add5(3));   // 8
    println!("add10(3) = {}", add10(3)); // 13

    // ── Storing closures with different captures using Box<dyn Fn> ──
    let callbacks: Vec<Box<dyn Fn(i32) -> i32>> = vec![
        Box::new(|x| x + 1),
        Box::new(|x| x * 2),
        Box::new(move |x| x + multiplier),
    ];

    for (i, cb) in callbacks.iter().enumerate() {
        println!("callback[{}](10) = {}", i, cb(10));
    }
    // callback[0](10) = 11
    // callback[1](10) = 20
    // callback[2](10) = 13
}
```

---

# 5. PRO PATTERNS 🏆

## gigachad rustacean energy only from here 🗿⚡

### 5.1 — Type-State Pattern: Compile-Time State Machines 🤖

Zero-cost abstraction that makes illegal states unrepresentable:

```rust
use std::marker::PhantomData;

// ─── States (zero-sized types) ───
struct Disconnected;
struct Connected;
struct Authenticated;

// ─── The Connection type parameterized by state ───
struct Connection<State> {
    address: String,
    token: Option<String>,
    _state: PhantomData<State>,
}

// Methods only available in Disconnected state
impl Connection<Disconnected> {
    fn new(address: &str) -> Self {
        println!("📡 Created connection to {}", address);
        Connection {
            address: address.to_string(),
            token: None,
            _state: PhantomData,
        }
    }

    // CONSUMES Disconnected, RETURNS Connected
    fn connect(self) -> Connection<Connected> {
        println!("🔌 Connected to {}", self.address);
        Connection {
            address: self.address,
            token: None,
            _state: PhantomData,
        }
    }
}

// Methods only available in Connected state
impl Connection<Connected> {
    fn authenticate(self, token: &str) -> Connection<Authenticated> {
        println!("🔐 Authenticated with token: {}***", &token[..4]);
        Connection {
            address: self.address,
            token: Some(token.to_string()),
            _state: PhantomData,
        }
    }

    fn disconnect(self) -> Connection<Disconnected> {
        println!("❌ Disconnected");
        Connection {
            address: self.address,
            token: None,
            _state: PhantomData,
        }
    }
}

// Methods only available in Authenticated state
impl Connection<Authenticated> {
    fn query(&self, sql: &str) -> String {
        println!("📊 Executing: {}", sql);
        format!("Results for: {}", sql)
    }

    fn disconnect(self) -> Connection<Disconnected> {
        println!("❌ Disconnected (was authenticated)");
        Connection {
            address: self.address,
            token: None,
            _state: PhantomData,
        }
    }
}

fn main() {
    let conn = Connection::<Disconnected>::new("db.example.com:5432");

    // conn.query("SELECT 1");        // ❌ COMPILE ERROR: not connected
    // conn.authenticate("token");     // ❌ COMPILE ERROR: not connected

    let conn = conn.connect();

    // conn.query("SELECT 1");        // ❌ COMPILE ERROR: not authenticated

    let conn = conn.authenticate("super_secret_token_69");

    let results = conn.query("SELECT * FROM users");
    println!("Got: {}", results);

    let _conn = conn.disconnect();

    // the state machine is enforced at COMPILE TIME
    // impossible to query without authenticating
    // impossible to authenticate without connecting
    // zero runtime cost — PhantomData is zero-sized
    // this pattern is absolutely goated 🐐🔥
}
```

### 5.2 — GATs (Generic Associated Types): The Final Form 🦸

Rust's most powerful type system feature. Associated types that are themselves generic:

```rust
// GATs let you have associated types with their own generic parameters
// This enables patterns that were literally IMPOSSIBLE before 2022 🤯

trait StreamProcessor {
    type Item<'a> where Self: 'a;  // ← THIS IS A GAT! Item is generic over 'a

    fn process<'a>(&'a self) -> Self::Item<'a>;
}

// Example: a processor that returns references to its internal data
struct Buffer {
    data: Vec<u8>,
}

impl StreamProcessor for Buffer {
    type Item<'a> = &'a [u8];  // borrowing from self

    fn process<'a>(&'a self) -> &'a [u8] {
        &self.data
    }
}

// Example: a processor that returns owned data (no borrowing)
struct Generator;

impl StreamProcessor for Generator {
    type Item<'a> = Vec<u8>;  // owned! doesn't borrow from self

    fn process<'a>(&'a self) -> Vec<u8> {
        vec![42, 69, 0xFF]
    }
}

// ── More practical: a lending iterator ──
// Regular Iterator can't yield references to its own internal state.
// GATs make this possible! 🎉

trait LendingIterator {
    type Item<'a> where Self: 'a;

    fn next<'a>(&'a mut self) -> Option<Self::Item<'a>>;
}

// Yields overlapping windows of a slice — borrows from self!
struct Windows<'data, T> {
    data: &'data [T],
    pos: usize,
    size: usize,
}

impl<'data, T> LendingIterator for Windows<'data, T> {
    type Item<'a> = &'a [T] where Self: 'a;

    fn next<'a>(&'a mut self) -> Option<&'a [T]> {
        if self.pos + self.size > self.data.len() {
            None
        } else {
            let window = &self.data[self.pos..self.pos + self.size];
            self.pos += 1;
            Some(window)
        }
    }
}

fn main() {
    let buf = Buffer { data: vec![1, 2, 3, 4, 5] };
    println!("Buffer: {:?}", buf.process());

    let gen = Generator;
    println!("Generated: {:?}", gen.process());

    let data = vec![10, 20, 30, 40, 50];
    let mut windows = Windows { data: &data, pos: 0, size: 3 };

    while let Some(window) = windows.next() {
        println!("Window: {:?}", window);
    }
    // Window: [10, 20, 30]
    // Window: [20, 30, 40]
    // Window: [30, 40, 50]

    // GATs are the final infinity stone of the Rust type system 💎
}
```

### 5.3 — Blanket Implementations: Implement Traits for ALL Types at Once 🌊

```rust
// You know how ToString is automatically implemented for everything
// that implements Display? That's a blanket impl!

// Let's build our own:

trait Inspect {
    fn inspect(&self, label: &str) -> &Self;
}

// Blanket impl: ANY type that is Debug gets Inspect for FREE
impl<T: std::fmt::Debug> Inspect for T {
    fn inspect(&self, label: &str) -> &Self {
        println!("[{}] {:?}", label, self);
        self
    }
}

// Another one: JSON-like serialization for anything Debug
trait QuickLog {
    fn log(&self) -> &Self;
    fn log_with(&self, prefix: &str) -> &Self;
}

impl<T: std::fmt::Debug> QuickLog for T {
    fn log(&self) -> &Self {
        println!("📋 {:?}", self);
        self
    }
    fn log_with(&self, prefix: &str) -> &Self {
        println!("{} {:?}", prefix, self);
        self
    }
}

// Extension trait pattern: add methods to types you don't own!
trait VecExt<T> {
    fn push_if(&mut self, condition: bool, value: T);
    fn tap(self, f: impl FnOnce(&Self)) -> Self;
}

impl<T> VecExt<T> for Vec<T> {
    fn push_if(&mut self, condition: bool, value: T) {
        if condition { self.push(value); }
    }

    fn tap(self, f: impl FnOnce(&Self)) -> Self {
        f(&self);
        self
    }
}

trait IteratorExt: Iterator + Sized {
    fn frequencies(self) -> std::collections::HashMap<Self::Item, usize>
    where
        Self::Item: Eq + std::hash::Hash,
    {
        let mut map = std::collections::HashMap::new();
        for item in self {
            *map.entry(item).or_insert(0) += 1;
        }
        map
    }
}

// Blanket impl for ALL iterators!
impl<I: Iterator> IteratorExt for I {}

fn main() {
    // Inspect works on EVERYTHING that's Debug 🔍
    let x = 42;
    x.inspect("number");

    vec![1, 2, 3]
        .inspect("before")
        .iter()
        .map(|x| x * 2)
        .collect::<Vec<_>>()
        .inspect("after");

    // QuickLog works everywhere too
    "hello".log();
    (1, 2, 3).log_with("🎯");

    // VecExt adds methods to Vec
    let mut v = vec![1, 2, 3];
    v.push_if(true, 4);
    v.push_if(false, 5);
    println!("{:?}", v); // [1, 2, 3, 4]

    // Chain everything! 🔗
    let data = vec![1, 2, 3]
        .tap(|v| println!("started with {:?}", v));
    println!("{:?}", data);

    // IteratorExt works on any iterator!
    let freqs = "hello world".chars().frequencies();
    println!("Char frequencies: {:?}", freqs);

    // blanket impls are how you add methods to THE ENTIRE UNIVERSE 🌌
}
```

### 5.4 — Zero-Sized Types (ZSTs) and Marker Traits 🏷️

```rust
use std::marker::PhantomData;

// Zero-sized types take up NO memory and are completely optimized away!
// They only exist at compile time. 🧠💨

struct ReadOnly;   // 0 bytes
struct ReadWrite;  // 0 bytes

struct Handle<Permission> {
    fd: i32,
    _perm: PhantomData<Permission>,
}

impl Handle<ReadOnly> {
    fn read(&self) -> Vec<u8> {
        println!("📖 Reading from fd {}", self.fd);
        vec![1, 2, 3]
    }
}

impl Handle<ReadWrite> {
    fn read(&self) -> Vec<u8> {
        println!("📖 Reading from fd {}", self.fd);
        vec![1, 2, 3]
    }

    fn write(&self, data: &[u8]) {
        println!("✍️ Writing {} bytes to fd {}", data.len(), self.fd);
    }
}

fn open_readonly(fd: i32) -> Handle<ReadOnly> {
    Handle { fd, _perm: PhantomData }
}

fn open_readwrite(fd: i32) -> Handle<ReadWrite> {
    Handle { fd, _perm: PhantomData }
}

// ── Marker traits for compile-time capabilities ──
trait CanEncrypt {}
trait CanDecrypt {}

struct AES;
struct ROT13;  // 😂

impl CanEncrypt for AES {}
impl CanDecrypt for AES {}
impl CanEncrypt for ROT13 {}
impl CanDecrypt for ROT13 {}

struct Cipher<Algorithm> {
    _alg: PhantomData<Algorithm>,
}

impl<A: CanEncrypt> Cipher<A> {
    fn encrypt(&self, data: &str) -> String {
        format!("🔒 encrypted({})", data)
    }
}

impl<A: CanDecrypt> Cipher<A> {
    fn decrypt(&self, data: &str) -> String {
        format!("🔓 decrypted({})", data)
    }
}

fn main() {
    let ro = open_readonly(42);
    ro.read();
    // ro.write(&[1, 2, 3]);  // ❌ COMPILE ERROR — ReadOnly can't write!

    let rw = open_readwrite(69);
    rw.read();
    rw.write(&[1, 2, 3]);  // ✅ ReadWrite can write!

    // ZSTs cost NOTHING at runtime
    println!("Handle<ReadOnly> size:  {}", std::mem::size_of::<Handle<ReadOnly>>());  // 4 (just the i32!)
    println!("Handle<ReadWrite> size: {}", std::mem::size_of::<Handle<ReadWrite>>()); // 4
    println!("ReadOnly size:          {}", std::mem::size_of::<ReadOnly>());           // 0 !!
    println!("PhantomData size:       {}", std::mem::size_of::<PhantomData<ReadWrite>>()); // 0 !!

    let cipher: Cipher<AES> = Cipher { _alg: PhantomData };
    println!("{}", cipher.encrypt("secret data"));
    println!("{}", cipher.decrypt("🔒 encrypted(secret data)"));

    // ALL the permission checking happens at compile time
    // ZERO runtime overhead
    // it's giving "free abstraction" energy 💸🚫
}
```

### 5.5 — The Strategy Pattern with Generics (Zero-Cost Abstraction) 🎯

```rust
// In C: you'd use function pointers. Runtime overhead.
// In Rust: generics + traits = same pattern, ZERO overhead 🚀

trait SortStrategy {
    fn sort<T: Ord>(data: &mut [T]);
}

struct BubbleSort;
struct InsertionSort;
struct MergeSort;

impl SortStrategy for BubbleSort {
    fn sort<T: Ord>(data: &mut [T]) {
        let n = data.len();
        for i in 0..n {
            for j in 0..n - i - 1 {
                if data[j] > data[j + 1] {
                    data.swap(j, j + 1);
                }
            }
        }
    }
}

impl SortStrategy for InsertionSort {
    fn sort<T: Ord>(data: &mut [T]) {
        for i in 1..data.len() {
            let mut j = i;
            while j > 0 && data[j - 1] > data[j] {
                data.swap(j - 1, j);
                j -= 1;
            }
        }
    }
}

impl SortStrategy for MergeSort {
    fn sort<T: Ord>(data: &mut [T]) {
        // just use the stdlib for this example lol
        data.sort();
    }
}

// The sorter is generic over the strategy — resolved at COMPILE TIME
struct DataProcessor<S: SortStrategy> {
    _strategy: std::marker::PhantomData<S>,
}

impl<S: SortStrategy> DataProcessor<S> {
    fn new() -> Self {
        DataProcessor { _strategy: std::marker::PhantomData }
    }

    fn process(&self, data: &mut Vec<i32>) {
        println!("📊 Processing {} elements...", data.len());
        S::sort(data);
        println!("✅ Sorted: {:?}", &data[..5.min(data.len())]);
    }
}

fn main() {
    let mut data = vec![5, 3, 8, 1, 9, 2, 7, 4, 6];

    // Choose strategy at compile time — no vtable, no function pointer, ZERO overhead
    let processor = DataProcessor::<BubbleSort>::new();
    let mut d1 = data.clone();
    processor.process(&mut d1);

    let processor = DataProcessor::<InsertionSort>::new();
    let mut d2 = data.clone();
    processor.process(&mut d2);

    let processor = DataProcessor::<MergeSort>::new();
    processor.process(&mut data);

    // Same pattern used by:
    // - std::collections::HashMap (generic over Hasher)
    // - std::alloc (generic over Allocator)
    // - rayon (generic over Join strategy)
    // literally the backbone of Rust's zero-cost abstractions 🦴
}
```

### 5.6 — Sealed Traits: Public but Un-implementable 🔐

```rust
// Sometimes you want users to USE your trait but not IMPLEMENT it.
// This lets you add methods later without breaking their code.

mod database {
    // The seal module is PRIVATE — users can't access it
    mod sealed {
        pub trait Sealed {}
    }

    // Public trait that requires the private Sealed supertrait
    pub trait DatabaseBackend: sealed::Sealed {
        fn connect(&self) -> String;
        fn query(&self, sql: &str) -> Vec<String>;
    }

    // Only WE can implement Sealed (it's in our private module)
    pub struct Postgres;
    pub struct SQLite;

    impl sealed::Sealed for Postgres {}
    impl sealed::Sealed for SQLite {}

    impl DatabaseBackend for Postgres {
        fn connect(&self) -> String { "🐘 Connected to Postgres".into() }
        fn query(&self, sql: &str) -> Vec<String> {
            vec![format!("Postgres result for: {}", sql)]
        }
    }

    impl DatabaseBackend for SQLite {
        fn connect(&self) -> String { "🪶 Connected to SQLite".into() }
        fn query(&self, sql: &str) -> Vec<String> {
            vec![format!("SQLite result for: {}", sql)]
        }
    }
}

// Users CAN use the trait:
fn run_query(db: &impl database::DatabaseBackend) {
    println!("{}", db.connect());
    for row in db.query("SELECT * FROM users") {
        println!("  Row: {}", row);
    }
}

// Users CANNOT implement it:
// struct MySQL;
// impl database::DatabaseBackend for MySQL { ... }
// ❌ ERROR: the trait bound `MySQL: database::sealed::Sealed` is not satisfied
// compiler said "you're not on the list, bestie" 🚫📋

fn main() {
    run_query(&database::Postgres);
    run_query(&database::SQLite);

    // This pattern is used in the standard library!
    // Examples: the `Sized` trait, `FusedIterator`, etc.
    // it's giving "controlled access" energy 🏰
}
```

### 5.7 — Recursive Trait Bounds and Type-Level Computation 🌀

```rust
use std::fmt;

// ── Type-level natural numbers! ──
struct Zero;
struct Succ<N>(std::marker::PhantomData<N>);

// Type aliases for convenience
type One = Succ<Zero>;
type Two = Succ<One>;
type Three = Succ<Two>;
type Four = Succ<Three>;
type Five = Succ<Four>;

// Trait to convert type-level number to runtime value
trait Nat {
    fn to_usize() -> usize;
}

impl Nat for Zero {
    fn to_usize() -> usize { 0 }
}

impl<N: Nat> Nat for Succ<N> {
    fn to_usize() -> usize { 1 + N::to_usize() }
}

// Type-level addition!
trait Add<Rhs> {
    type Result;
}

impl<N> Add<N> for Zero {
    type Result = N; // 0 + N = N
}

impl<N, M> Add<M> for Succ<N>
where
    N: Add<M>,
{
    type Result = Succ<N::Result>; // (1 + N) + M = 1 + (N + M)
}

// Fixed-size vector with compile-time length checking
struct FixVec<T, Len> {
    data: Vec<T>,
    _len: std::marker::PhantomData<Len>,
}

impl<T, N: Nat> FixVec<T, N> {
    fn len(&self) -> usize {
        N::to_usize()
    }
}

// Concatenation that ADDS the type-level lengths!
impl<T, N, M> FixVec<T, N>
where
    N: Nat + Add<M>,
    M: Nat,
    <N as Add<M>>::Result: Nat,
{
    fn concat(mut self, mut other: FixVec<T, M>) -> FixVec<T, <N as Add<M>>::Result> {
        self.data.append(&mut other.data);
        FixVec {
            data: self.data,
            _len: std::marker::PhantomData,
        }
    }
}

fn make_vec<T, N: Nat>(data: Vec<T>) -> FixVec<T, N> {
    assert_eq!(data.len(), N::to_usize());
    FixVec { data, _len: std::marker::PhantomData }
}

fn main() {
    println!("Zero = {}", Zero::to_usize());   // 0
    println!("Three = {}", Three::to_usize()); // 3
    println!("Five = {}", Five::to_usize());   // 5

    let v1: FixVec<i32, Two> = make_vec(vec![1, 2]);
    let v2: FixVec<i32, Three> = make_vec(vec![3, 4, 5]);

    println!("v1 len: {} (type says: {})", v1.data.len(), v1.len());
    println!("v2 len: {} (type says: {})", v2.data.len(), v2.len());

    // The return type is FixVec<i32, Five> — the compiler COMPUTED 2 + 3 = 5
    // at compile time using the type system!! 🤯
    let v3 = v1.concat(v2);
    println!("v3 len: {} (type says: {})", v3.data.len(), v3.len()); // 5

    // WE JUST DID MATH IN THE TYPE SYSTEM
    // no runtime cost, all checked at compile time
    // the compiler is literally a calculator now 🧮
    // absolutely unhinged energy 🤪
}
```

### 5.8 — The `impl Trait` in Let Bindings Pattern (Type Erasure) 🎭

```rust
use std::collections::HashMap;

// You can use impl Trait in many positions for clean code:

// ── 1. Return position: hide implementation details ──
fn make_counter() -> impl FnMut() -> i32 {
    let mut count = 0;
    move || {
        count += 1;
        count
    }
}

// ── 2. Complex iterator chains without naming the type ──
fn fancy_iterator(data: &[i32]) -> impl Iterator<Item = String> + '_ {
    data.iter()
        .filter(|&&x| x > 0)
        .map(|&x| x * 2)
        .enumerate()
        .map(|(i, x)| format!("[{}]: {}", i, x))
    // The actual type would be something like:
    // Map<Enumerate<Map<Filter<Iter<'_, i32>, [closure]>, [closure]>>, [closure]>
    // absolutely unreadable 💀 impl Trait saves us
}

// ── 3. Argument position: cleaner than generic bounds ──
fn print_all(items: &[impl std::fmt::Display]) {
    for item in items {
        println!("  → {}", item);
    }
}

// ── 4. Multiple return types with trait objects when impl Trait isn't enough ──
fn make_greeting(formal: bool) -> Box<dyn Fn(&str) -> String> {
    if formal {
        Box::new(|name| format!("Good evening, {}. 🎩", name))
    } else {
        Box::new(|name| format!("yo {} what's good 🤙", name))
    }
    // Note: impl Fn can't work here because the two closures are different types!
    // Box<dyn Fn> is needed for runtime polymorphism
}

fn main() {
    let mut counter = make_counter();
    println!("{} {} {}", counter(), counter(), counter()); // 1 2 3

    let data = vec![3, -1, 4, -1, 5, -9, 2, 6];
    for line in fancy_iterator(&data) {
        println!("{}", line);
    }

    print_all(&[1, 2, 3]);
    print_all(&["hello", "world"]);

    let greet = make_greeting(false);
    println!("{}", greet("bestie"));

    let greet = make_greeting(true);
    println!("{}", greet("Sir Reginald"));
}
```

### 5.9 — Conditional Trait Implementation (`cfg` + Specialization Workarounds) 🔀

```rust
// ── Implement different behavior based on feature flags ──
trait Serializer {
    fn serialize(&self) -> String;
}

#[derive(Debug)]
struct Config {
    name: String,
    value: i32,
}

// Always available
impl Serializer for Config {
    #[cfg(feature = "json")]
    fn serialize(&self) -> String {
        format!(r#"{{"name":"{}","value":{}}}"#, self.name, self.value)
    }

    #[cfg(not(feature = "json"))]
    fn serialize(&self) -> String {
        format!("{}={}", self.name, self.value)
    }
}

// ── Conditional impls based on trait bounds ──
trait Summary {
    fn summary(&self) -> String;
}

// For types that are Display: use their Display impl
impl<T: std::fmt::Display> Summary for Vec<T> {
    fn summary(&self) -> String {
        let items: Vec<String> = self.iter().map(|x| x.to_string()).collect();
        format!("[{}] ({} items)", items.join(", "), self.len())
    }
}

// ── Overlapping impls with newtypes (specialization workaround) ──
struct Wrapper<T>(T);

trait FastDebug {
    fn fast_debug(&self) -> String;
}

// Generic fallback
impl<T: std::fmt::Debug> FastDebug for Wrapper<T> {
    fn fast_debug(&self) -> String {
        format!("{:?}", self.0)
    }
}

// "Specialized" for integers — use a newtype wrapper
struct IntWrapper(i32);

impl FastDebug for IntWrapper {
    fn fast_debug(&self) -> String {
        // Faster path for integers 🚀
        format!("int({})", self.0)
    }
}

fn main() {
    let config = Config { name: "timeout".into(), value: 30 };
    println!("Serialized: {}", config.serialize());

    let nums = vec![1, 2, 3, 4, 5];
    println!("{}", nums.summary()); // [1, 2, 3, 4, 5] (5 items)

    let strings = vec!["hello", "world"];
    println!("{}", strings.summary()); // [hello, world] (2 items)

    println!("{}", Wrapper("hello").fast_debug());   // "hello"
    println!("{}", IntWrapper(42).fast_debug());     // int(42)

    // True specialization is still unstable in Rust (2024)
    // but these patterns give you 90% of what you need
    // we're making it work bestie 💪
}
```

### 5.10 — The Tower of Power: Combining Everything 🗼

The final boss. A mini async runtime demonstrating generics, traits, lifetimes, and zero-cost abstractions all working together:

```rust
use std::fmt;
use std::marker::PhantomData;
use std::time::{Duration, Instant};

// ═══ Trait hierarchy for a plugin system ═══

// Base trait with associated type and lifetime
trait Plugin: fmt::Debug + Send + Sync {
    type Config: fmt::Debug + Clone;
    type Output: fmt::Debug;

    fn name(&self) -> &str;
    fn execute(&self, config: &Self::Config) -> Result<Self::Output, PluginError>;
}

#[derive(Debug)]
enum PluginError {
    Failed(String),
    Timeout,
}

impl fmt::Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PluginError::Failed(msg) => write!(f, "💀 Plugin failed: {}", msg),
            PluginError::Timeout => write!(f, "⏰ Plugin timed out"),
        }
    }
}

// ── Middleware: wraps plugins with extra behavior ──
// Generic over ANY plugin!
#[derive(Debug)]
struct TimedPlugin<P: Plugin> {
    inner: P,
    max_duration: Duration,
}

impl<P: Plugin> TimedPlugin<P> {
    fn new(inner: P, max_duration: Duration) -> Self {
        TimedPlugin { inner, max_duration }
    }
}

impl<P: Plugin> Plugin for TimedPlugin<P> {
    type Config = P::Config;
    type Output = (P::Output, Duration);

    fn name(&self) -> &str {
        self.inner.name()
    }

    fn execute(&self, config: &Self::Config) -> Result<Self::Output, PluginError> {
        let start = Instant::now();
        let result = self.inner.execute(config)?;
        let elapsed = start.elapsed();

        if elapsed > self.max_duration {
            return Err(PluginError::Timeout);
        }

        println!("  ⏱️  {} took {:?}", self.name(), elapsed);
        Ok((result, elapsed))
    }
}

// ── Retry middleware ──
#[derive(Debug)]
struct RetryPlugin<P: Plugin> {
    inner: P,
    max_retries: usize,
}

impl<P: Plugin> RetryPlugin<P>
where
    P::Config: Clone,
{
    fn new(inner: P, max_retries: usize) -> Self {
        RetryPlugin { inner, max_retries }
    }
}

impl<P: Plugin> Plugin for RetryPlugin<P>
where
    P::Config: Clone,
{
    type Config = P::Config;
    type Output = P::Output;

    fn name(&self) -> &str {
        self.inner.name()
    }

    fn execute(&self, config: &Self::Config) -> Result<Self::Output, PluginError> {
        let mut last_err = PluginError::Failed("no attempts".into());

        for attempt in 0..=self.max_retries {
            match self.inner.execute(config) {
                Ok(output) => {
                    if attempt > 0 {
                        println!("  🔄 {} succeeded on attempt {}", self.name(), attempt + 1);
                    }
                    return Ok(output);
                }
                Err(e) => {
                    println!("  ⚠️  {} attempt {} failed: {}", self.name(), attempt + 1, e);
                    last_err = e;
                }
            }
        }
        Err(last_err)
    }
}

// ── Concrete plugins ──
#[derive(Debug)]
struct Greeter;

#[derive(Debug, Clone)]
struct GreeterConfig {
    name: String,
    enthusiasm: usize,
}

impl Plugin for Greeter {
    type Config = GreeterConfig;
    type Output = String;

    fn name(&self) -> &str { "Greeter" }

    fn execute(&self, config: &GreeterConfig) -> Result<String, PluginError> {
        let bangs = "!".repeat(config.enthusiasm);
        Ok(format!("Hello, {}{} 🎉", config.name, bangs))
    }
}

#[derive(Debug)]
struct Calculator;

#[derive(Debug, Clone)]
struct CalcConfig {
    a: f64,
    b: f64,
    op: char,
}

impl Plugin for Calculator {
    type Config = CalcConfig;
    type Output = f64;

    fn name(&self) -> &str { "Calculator" }

    fn execute(&self, config: &CalcConfig) -> Result<f64, PluginError> {
        match config.op {
            '+' => Ok(config.a + config.b),
            '-' => Ok(config.a - config.b),
            '*' => Ok(config.a * config.b),
            '/' if config.b != 0.0 => Ok(config.a / config.b),
            '/' => Err(PluginError::Failed("division by zero fam 💀".into())),
            _ => Err(PluginError::Failed(format!("unknown op: {}", config.op))),
        }
    }
}

// ── Pipeline: chain plugins together ──
fn run_plugin<P: Plugin>(plugin: &P, config: &P::Config) {
    println!("🔌 Running plugin: {}", plugin.name());
    match plugin.execute(config) {
        Ok(output) => println!("  ✅ Result: {:?}", output),
        Err(e) => println!("  ❌ Error: {}", e),
    }
    println!();
}

fn main() {
    // ── Basic plugins ──
    let greeter = Greeter;
    run_plugin(&greeter, &GreeterConfig {
        name: "Rustacean".into(),
        enthusiasm: 3,
    });

    let calc = Calculator;
    run_plugin(&calc, &CalcConfig { a: 42.0, b: 0.0, op: '/' });

    // ── Middleware composition ──
    // Wrap greeter with timing
    let timed_greeter = TimedPlugin::new(Greeter, Duration::from_secs(1));
    run_plugin(&timed_greeter, &GreeterConfig {
        name: "Speed Demon".into(),
        enthusiasm: 5,
    });

    // Wrap calculator with retry AND timing 🤯
    let robust_calc = TimedPlugin::new(
        RetryPlugin::new(Calculator, 3),
        Duration::from_secs(5),
    );

    run_plugin(&robust_calc, &CalcConfig { a: 100.0, b: 7.0, op: '*' });

    // THE TYPE OF robust_calc IS:
    // TimedPlugin<RetryPlugin<Calculator>>
    // All resolved at compile time. No dynamic dispatch.
    // No heap allocation. No vtables. ZERO overhead.
    //
    // The compiler generates specialized code for EACH combination.
    // Same performance as if you wrote it all by hand.
    //
    // This is the Tower pattern (used by the `tower` crate in async Rust)
    // and it GOES CRAZY HARD 🏗️🔥

    println!("╔══════════════════════════════════════╗");
    println!("║  EVERYTHING is resolved at compile   ║");
    println!("║  time. Zero cost. Maximum safety.    ║");
    println!("║  This is why Rust generics + traits  ║");
    println!("║  are the most powerful abstraction    ║");
    println!("║  in systems programming. no cap 🧢   ║");
    println!("╚══════════════════════════════════════╝");
}
```

---

## 🗺️ THE ULTIMATE CHEAT SHEET

```text
╔══════════════════════════════════════════════════════════════════════╗
║                    GENERICS / TRAITS / LIFETIMES                    ║
╠══════════════════════════════════════════════════════════════════════╣
║                                                                      ║
║  GENERICS                                                            ║
║  ├─ fn foo<T>(x: T)           — generic function                    ║
║  ├─ struct Foo<T>              — generic struct                      ║
║  ├─ enum Foo<T>                — generic enum                        ║
║  ├─ impl<T> Foo<T>             — generic impl                       ║
║  ├─ const N: usize             — const generic                      ║
║  └─ monomorphized = zero cost  — one copy per concrete type         ║
║                                                                      ║
║  TRAIT BOUNDS                                                        ║
║  ├─ T: Display                 — T must impl Display                ║
║  ├─ T: Display + Debug         — multiple bounds with +             ║
║  ├─ where T: Display           — where clause (cleaner)             ║
║  ├─ impl Display               — impl Trait syntax (sugar)          ║
║  └─ T: 'static                 — T contains no non-static refs     ║
║                                                                      ║
║  DISPATCH                                                            ║
║  ├─ impl Trait / <T: Trait>    — static (monomorphized) 🚀          ║
║  └─ dyn Trait                  — dynamic (vtable) 🐌               ║
║                                                                      ║
║  LIFETIMES                                                           ║
║  ├─ 'a                        — named lifetime                      ║
║  ├─ 'static                   — lives for entire program            ║
║  ├─ &'a T                     — reference valid for 'a              ║
║  ├─ T: 'a                     — T outlives 'a                       ║
║  ├─ for<'a>                   — higher-ranked (any lifetime)        ║
║  └─ elision                   — compiler infers most lifetimes      ║
║                                                                      ║
║  PRO PATTERNS                                                        ║
║  ├─ Type-state                 — state machine in the type system   ║
║  ├─ GATs                       — generic associated types           ║
║  ├─ Blanket impls              — impl for all matching types        ║
║  ├─ Sealed traits              — public but un-implementable        ║
║  ├─ Extension traits           — add methods to foreign types       ║
║  ├─ Newtype                    — type-safe wrappers                 ║
║  ├─ ZST markers               — zero-cost compile-time tags        ║
║  └─ Tower/middleware           — composable generic wrappers        ║
║                                                                      ║
╚══════════════════════════════════════════════════════════════════════╝
```

**TL;DR for C developers:**
- **Generics** = C++ templates but with actual error messages 💬
- **Traits** = interfaces + operator overloading + type classes 🎭
- **Lifetimes** = the compiler tracking your pointer validity FOR you 🛡️
- Together they give you **zero-cost abstractions** that C can only dream of 💭
- The type system is literally doing work FOR you at compile time 🧠
- no cap this is the most powerful type system in any systems language rn 🐐

**we're so back** 🔥🦀
