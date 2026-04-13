# Rust Enums Masterclass — One File, Zero Hand-Waving

Here's the entire thing as a single, compilable `main.rs`:

```rust
// ============================================================================
//  RUST ENUMS MASTERCLASS — For C23 Developers Who Are Done With Tagged Unions
//  Save as main.rs → `rustc main.rs && ./main` or `cargo run`
// ============================================================================

#![allow(dead_code)] // We define some things just for teaching

use std::collections::HashMap;
use std::fmt;

// ============================================================================
//  PART 1: THE BASICS — "I know enums, show me the Rust version"
// ============================================================================

// ── 1a. C-style enums (unit variants) ──────────────────────────────────────
// C:  enum direction { NORTH, SOUTH, EAST, WEST };
// Rust:
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Direction {
    North,
    South,
    East,
    West,
}

// ── 1b. C-style enums with explicit discriminants ──────────────────────────
// C:  enum log_level { DEBUG = 0, INFO = 1, WARN = 2, ERROR = 3 };
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)] // Control the underlying integer type (like C)
enum LogLevel {
    Debug = 0,
    Info  = 1,
    Warn  = 2,
    Error = 3,
}

// ── 1c. HERE'S WHERE C DEVELOPERS' JAWS DROP ──────────────────────────────
// Rust enum variants can CARRY DATA. Each variant can hold different types.
// This is a tagged union — but the compiler enforces the tag for you.
//
// C equivalent (the painful way):
//   struct packet {
//       enum { PING, MESSAGE, FILE_TRANSFER, DISCONNECT } tag;
//       union {
//           struct { uint32_t seq; } ping;
//           struct { char *from; char *body; } message;
//           struct { char *name; uint8_t *data; size_t len; } file;
//       };
//   };
//
// Rust (the beautiful way):

#[derive(Debug)]
enum Packet {
    // Unit variant (no data — like C enum value)
    Ping,

    // Struct variant (named fields)
    Message {
        from: String,
        body: String,
        priority: u8,
    },

    // Struct variant with different fields
    FileTransfer {
        filename: String,
        data: Vec<u8>,
    },

    // Tuple variant (positional fields)
    Disconnect(String), // reason
}

fn part1_basics() {
    println!("═══ PART 1: BASICS ═══\n");

    // Using C-style enums
    let dir = Direction::North;
    println!("Heading: {:?}", dir);

    // Casting to integer (like C)
    let level = LogLevel::Warn;
    println!("Log level value: {}", level as u8); // prints 2

    // Comparison works because we derived Ord
    assert!(LogLevel::Error > LogLevel::Info);

    // Using data-carrying enums — each variant constructed differently
    let packets: Vec<Packet> = vec![
        Packet::Ping,
        Packet::Message {
            from: String::from("Ferris"),
            body: String::from("Hello from the ocean floor! 🦀"),
            priority: 1,
        },
        Packet::FileTransfer {
            filename: String::from("crab_photo.png"),
            data: vec![0x89, 0x50, 0x4E, 0x47], // PNG magic bytes
        },
        Packet::Disconnect(String::from("going to sleep")),
    ];

    for packet in &packets {
        println!("{:?}", packet);
    }
    println!();
}

// ============================================================================
//  PART 2: MATCH — "The switch statement that actually works"
// ============================================================================

fn handle_packet(packet: &Packet) -> String {
    // `match` is EXHAUSTIVE — you MUST handle every variant.
    // Forget one? COMPILE ERROR. No silent bugs.
    match packet {
        // Match a unit variant
        Packet::Ping => {
            String::from("PONG! 🏓")
        }

        // Destructure a struct variant — pull out the fields you need
        Packet::Message { from, body, priority } => {
            let urgency = if *priority > 5 { "🔴" } else { "🟢" };
            format!("{} [{}]: {}", urgency, from, body)
        }

        // Destructure and bind
        Packet::FileTransfer { filename, data } => {
            format!("📁 Receiving '{}' ({} bytes)", filename, data.len())
        }

        // Tuple variant — destructure positionally
        Packet::Disconnect(reason) => {
            format!("👋 Disconnected: {}", reason)
        }
    }
}

// Match with GUARDS and BINDINGS
fn classify_direction(dir: Direction) -> &'static str {
    match dir {
        Direction::North | Direction::South => "vertical",   // OR patterns
        Direction::East | Direction::West   => "horizontal",
    }
}

fn describe_number(n: i32) -> &'static str {
    match n {
        0           => "zero",
        1..=9       => "single digit",        // Range pattern
        10..=99     => "double digit",
        100..=999   => "triple digit",
        n if n < 0  => "negative",            // Match guard
        _           => "huge",                // Wildcard (like default:)
    }
}

fn part2_match() {
    println!("═══ PART 2: MATCH ═══\n");

    let packets = vec![
        Packet::Ping,
        Packet::Message {
            from: "Captain".into(),
            body: "All hands on deck!".into(),
            priority: 9,
        },
        Packet::Disconnect("timeout".into()),
    ];

    for p in &packets {
        println!("{}", handle_packet(p));
    }

    println!("\nNorth is {}", classify_direction(Direction::North));
    println!("East is {}", classify_direction(Direction::East));

    for n in [-5, 0, 7, 42, 123, 999999] {
        println!("{:>7} → {}", n, describe_number(n));
    }

    // ── Match is an EXPRESSION — it returns a value ──
    let dir = Direction::West;
    let emoji = match dir {
        Direction::North => "⬆️",
        Direction::South => "⬇️",
        Direction::East  => "➡️",
        Direction::West  => "⬅️",
    };
    println!("\n{:?} = {}", dir, emoji);

    // ── Destructuring tuples, nested enums, etc. ──
    let point = (3, -7);
    let quadrant = match point {
        (0, 0)                   => "origin",
        (x, y) if x > 0 && y > 0 => "Q1 (top-right)",
        (x, y) if x < 0 && y > 0 => "Q2 (top-left)",
        (x, y) if x < 0 && y < 0 => "Q3 (bottom-left)",
        (x, y) if x > 0 && y < 0 => "Q4 (bottom-right)",
        (0, _) | (_, 0)          => "on an axis",
        _                         => "unknown",
    };
    println!("({}, {}) is in {}", point.0, point.1, quadrant);

    println!();
}

// ============================================================================
//  PART 3: Option<T> — "Null pointers are a billion-dollar mistake.
//                        Here's the fix."
// ============================================================================

// Option<T> is just an enum defined in the standard library:
//
//   enum Option<T> {
//       Some(T),    // There IS a value
//       None,       // There is NO value
//   }
//
// It replaces:
//   - NULL pointers  (C: if (ptr == NULL))
//   - Sentinel values (C: return -1 on error)
//   - "valid" flags   (C: struct { bool has_value; int value; })
//
// You CANNOT forget to check for None — the compiler forces you.

/// Find the index of a target in a slice.
/// C equivalent would return -1 or use a bool* out-parameter.
fn find_index(haystack: &[i32], needle: i32) -> Option<usize> {
    for (i, &val) in haystack.iter().enumerate() {
        if val == needle {
            return Some(i);    // Found it — wrap in Some
        }
    }
    None                       // Not found — return None
}

/// Safely divide two numbers (no division by zero)
fn safe_divide(a: f64, b: f64) -> Option<f64> {
    if b == 0.0 {
        None
    } else {
        Some(a / b)
    }
}

/// Look up a user's score, demonstrating Option chaining
fn get_user_score(users: &HashMap<&str, HashMap<&str, i32>>, name: &str, game: &str) -> Option<i32> {
    users.get(name)?          //  ? operator: return None early if None
         .get(game)           //  try the next lookup
         .copied()            //  convert Option<&i32> to Option<i32>
}

fn part3_option() {
    println!("═══ PART 3: Option<T> ═══\n");

    let numbers = [10, 20, 30, 40, 50];

    // ── Matching on Option ──
    match find_index(&numbers, 30) {
        Some(idx) => println!("Found 30 at index {}", idx),
        None      => println!("30 not found"),
    }

    match find_index(&numbers, 99) {
        Some(idx) => println!("Found 99 at index {}", idx),
        None      => println!("99 not found"),
    }

    // ── Option methods (the idiomatic way) ──
    let result = safe_divide(10.0, 3.0);
    println!("\n10 / 3 = {}", result.unwrap());        // PANICS if None (use carefully!)

    let result = safe_divide(10.0, 0.0);
    println!("10 / 0 = {}", result.unwrap_or(f64::INFINITY)); // Safe fallback

    // unwrap_or_else: lazy evaluation for expensive defaults
    let result = safe_divide(10.0, 0.0);
    let value = result.unwrap_or_else(|| {
        println!("  (computing fallback...)");
        -1.0
    });
    println!("10 / 0 with lazy fallback = {}", value);

    // ── .map() — Transform the inner value if it exists ──
    let maybe_index = find_index(&numbers, 20);
    let doubled_index = maybe_index.map(|i| i * 2);
    println!("\nIndex of 20: {:?}", maybe_index);
    println!("Doubled:     {:?}", doubled_index);

    // map on None does nothing — no if-check needed!
    let nope: Option<usize> = None;
    println!("Map on None: {:?}", nope.map(|i| i * 2));  // None

    // ── .and_then() — Chain operations that themselves return Option ──
    // (This is like flatMap / monadic bind)
    let result = find_index(&numbers, 20)
        .and_then(|idx| numbers.get(idx + 1))  // get returns Option
        .map(|val| val * 10);
    println!("Element after 20, times 10: {:?}", result); // Some(300)

    // ── The ? operator for early return ──
    let mut users: HashMap<&str, HashMap<&str, i32>> = HashMap::new();
    let mut ferris_scores = HashMap::new();
    ferris_scores.insert("chess", 1500);
    ferris_scores.insert("go", 2100);
    users.insert("ferris", ferris_scores);

    println!("\nFerris's chess score: {:?}", get_user_score(&users, "ferris", "chess"));
    println!("Ferris's poker score: {:?}", get_user_score(&users, "ferris", "poker"));
    println!("Nobody's chess score: {:?}", get_user_score(&users, "nobody", "chess"));

    // ── .is_some() / .is_none() — when you just need a bool ──
    assert!(find_index(&numbers, 10).is_some());
    assert!(find_index(&numbers, 99).is_none());

    // ── .filter() — Keep the value only if predicate is true ──
    let big_index = find_index(&numbers, 40).filter(|&idx| idx > 2);
    println!("\nIndex of 40 (only if > 2): {:?}", big_index); // Some(3)
    let small_index = find_index(&numbers, 10).filter(|&idx| idx > 2);
    println!("Index of 10 (only if > 2): {:?}", small_index); // None

    println!();
}

// ============================================================================
//  PART 4: if let — "I only care about ONE variant"
// ============================================================================

fn part4_if_let() {
    println!("═══ PART 4: if let ═══\n");

    let maybe_name: Option<&str> = Some("Ferris");
    let no_name: Option<&str> = None;

    // ── The verbose way (match) ──
    match maybe_name {
        Some(name) => println!("[match] Hello, {}!", name),
        None => {} // do nothing — annoying boilerplate
    }

    // ── The idiomatic way (if let) ──
    // "If this pattern matches, run this block"
    if let Some(name) = maybe_name {
        println!("[if let] Hello, {}!", name);
    }

    // ── if let with else ──
    if let Some(name) = no_name {
        println!("Hello, {}!", name);
    } else {
        println!("[if let else] No name provided");
    }

    // ── if let with enums ──
    let packet = Packet::Message {
        from: "Admiral".into(),
        body: "Launch the crabs!".into(),
        priority: 10,
    };

    // Only handle Message, ignore everything else
    if let Packet::Message { from, body, priority } = &packet {
        println!("[if let enum] {}: {} (priority {})", from, body, priority);
    }

    // ── Chained if let (Rust 2021+) ──
    let config: Option<HashMap<&str, &str>> = Some(HashMap::from([
        ("host", "localhost"),
        ("port", "8080"),
    ]));

    if let Some(cfg) = &config {
        if let Some(&host) = cfg.get("host") {
            println!("[chained if let] Connecting to {}", host);
        }
    }

    // ── if let with pattern guards ──
    let value: Option<i32> = Some(42);
    if let Some(n) = value {
        if n > 10 {
            println!("[if let + guard] {} is greater than 10", n);
        }
    }

    // ── COMBINING if let with regular conditions ──
    let threshold = 5;
    let maybe_count: Option<usize> = Some(10);

    if let Some(count) = maybe_count {
        if count > threshold {
            println!("[combined] Count {} exceeds threshold {}", count, threshold);
        }
    }

    // ── Negation: checking for None idiomatically ──
    let empty: Option<i32> = None;
    if empty.is_none() {
        println!("[is_none] No value present");
    }

    // ── let-else (Rust 1.65+) — The INVERSE of if let ──
    // "Destructure or bail out"
    fn process_name(input: Option<&str>) {
        // If the pattern DOESN'T match, execute the else (which must diverge)
        let Some(name) = input else {
            println!("[let-else] No name, returning early");
            return;
        };

        // `name` is now available in the rest of the function — NOT in a nested block!
        println!("[let-else] Processing: {}", name);
        println!("[let-else] Name length: {}", name.len());
    }

    process_name(Some("Rustacean"));
    process_name(None);

    println!();
}

// ============================================================================
//  PART 5: while let — "Keep going while the pattern matches"
// ============================================================================

fn part5_while_let() {
    println!("═══ PART 5: while let ═══\n");

    // ── Classic use: draining an iterator ──
    let mut stack: Vec<i32> = vec![1, 2, 3, 4, 5];

    // .pop() returns Option<i32> — Some(val) or None when empty
    print!("Popping stack: ");
    while let Some(top) = stack.pop() {
        print!("{} ", top);
    }
    println!("(empty!)");

    // ── Peeling a linked-list style structure ──
    // (We'll build a simple one)
    #[derive(Debug)]
    enum List {
        Node(i32, Box<List>),
        End,
    }

    let list = List::Node(1,
        Box::new(List::Node(2,
            Box::new(List::Node(3,
                Box::new(List::End))))));

    // Walk it with while let
    let mut current = &list;
    print!("Linked list: ");
    while let List::Node(value, next) = current {
        print!("{} → ", value);
        current = next;
    }
    println!("END");

    // ── Parsing with while let ──
    let mut chars = "RUST🦀".chars(); // .chars() is an iterator

    print!("Characters: ");
    while let Some(c) = chars.next() {
        print!("[{}] ", c);
    }
    println!();

    // ── Channel-like pattern (simulated) ──
    let mut message_queue: Vec<String> = vec![
        "hello".into(),
        "world".into(),
        "goodbye".into(),
    ];
    message_queue.reverse(); // so pop() gives us the right order

    println!("\nProcessing message queue:");
    while let Some(msg) = message_queue.pop() {
        println!("  📨 Processing: {}", msg);
    }
    println!("  Queue empty!");

    println!();
}

// ============================================================================
//  PART 6: COMMON PATTERNS — "Things you'll write every day"
// ============================================================================

// ── Pattern: Result<T, E> — Option's big sibling ──
// enum Result<T, E> {
//     Ok(T),    // Success with value
//     Err(E),   // Error with error info
// }
//
// This replaces C's pattern of:
//   int result = do_thing();
//   if (result < 0) { /* check errno */ }

#[derive(Debug)]
enum ParseError {
    EmptyInput,
    InvalidChar(char, usize),    // (bad char, position)
    Overflow(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::EmptyInput => write!(f, "input is empty"),
            ParseError::InvalidChar(c, pos) => {
                write!(f, "invalid character '{}' at position {}", c, pos)
            }
            ParseError::Overflow(s) => write!(f, "number '{}' overflows u32", s),
        }
    }
}

fn parse_positive_u32(input: &str) -> Result<u32, ParseError> {
    if input.is_empty() {
        return Err(ParseError::EmptyInput);
    }

    for (i, c) in input.chars().enumerate() {
        if !c.is_ascii_digit() {
            return Err(ParseError::InvalidChar(c, i));
        }
    }

    input.parse::<u32>()
         .map_err(|_| ParseError::Overflow(input.to_string()))
}

// ── Pattern: Converting between Option and Result ──
fn lookup_and_parse(map: &HashMap<&str, &str>, key: &str) -> Result<u32, String> {
    let raw = map.get(key)
        .ok_or_else(|| format!("key '{}' not found", key))?;  // Option → Result

    parse_positive_u32(raw)
        .map_err(|e| format!("parse error for key '{}': {}", key, e))
}

// ── Pattern: Enum with methods — "smart" enums ──
#[derive(Debug, Clone, Copy, PartialEq)]
enum Suit {
    Hearts,
    Diamonds,
    Clubs,
    Spades,
}

impl Suit {
    fn color(&self) -> &'static str {
        match self {
            Suit::Hearts | Suit::Diamonds => "red",
            Suit::Clubs | Suit::Spades    => "black",
        }
    }

    fn symbol(&self) -> char {
        match self {
            Suit::Hearts   => '♥',
            Suit::Diamonds => '♦',
            Suit::Clubs    => '♣',
            Suit::Spades   => '♠',
        }
    }

    /// Iterate over all variants
    fn all() -> &'static [Suit] {
        &[Suit::Hearts, Suit::Diamonds, Suit::Clubs, Suit::Spades]
    }
}

impl fmt::Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.symbol())
    }
}

// ── Pattern: Enum as a command / action ──
#[derive(Debug)]
enum Command {
    Quit,
    Echo(String),
    Move { x: i32, y: i32 },
    Color(u8, u8, u8),
    Repeat { times: u32, action: Box<Command> },  // Recursive!
}

fn execute(cmd: &Command) {
    match cmd {
        Command::Quit => println!("  🛑 Quitting!"),
        Command::Echo(msg) => println!("  📢 {}", msg),
        Command::Move { x, y } => println!("  🚶 Moving to ({}, {})", x, y),
        Command::Color(r, g, b) => println!("  🎨 Color: rgb({}, {}, {})", r, g, b),
        Command::Repeat { times, action } => {
            println!("  🔁 Repeating {} times:", times);
            for _ in 0..*times {
                execute(action); // Recursive execution!
            }
        }
    }
}

fn part6_common_patterns() {
    println!("═══ PART 6: COMMON PATTERNS ═══\n");

    // ── Result handling ──
    println!("── Result<T, E> ──");
    let test_inputs = ["42", "", "12abc", "99999999999"];
    for input in test_inputs {
        match parse_positive_u32(input) {
            Ok(n)  => println!("  '{}' → ✅ {}", input, n),
            Err(e) => println!("  '{}' → ❌ {}", input, e),
        }
    }

    // ── The ? operator chains Results beautifully ──
    println!("\n── Option ↔ Result conversion ──");
    let config = HashMap::from([
        ("port", "8080"),
        ("timeout", "30"),
        ("bad_value", "not_a_number"),
    ]);

    for key in ["port", "timeout", "missing", "bad_value"] {
        match lookup_and_parse(&config, key) {
            Ok(v)  => println!("  {} = {}", key, v),
            Err(e) => println!("  {} → ❌ {}", key, e),
        }
    }

    // ── Enum methods ──
    println!("\n── Suit enum with methods ──");
    for suit in Suit::all() {
        println!("  {} is {} ({})", suit, suit.color(), format!("{:?}", suit));
    }

    // ── Command pattern ──
    println!("\n── Recursive command enum ──");
    let program = vec![
        Command::Echo("Starting...".into()),
        Command::Move { x: 10, y: 20 },
        Command::Repeat {
            times: 3,
            action: Box::new(Command::Color(255, 0, 128)),
        },
        Command::Quit,
    ];

    for cmd in &program {
        execute(cmd);
    }

    println!();
}

// ============================================================================
//  PART 7: PRO PATTERNS — "Now you're thinking in Rust"
// ============================================================================

// ── Pro Pattern 1: State Machine via Enum ──────────────────────────────────
// Model all states AND their data in one type. Impossible to be in an
// invalid state.

#[derive(Debug)]
enum ConnectionState {
    Disconnected,
    Connecting { attempt: u32, address: String },
    Connected { address: String, latency_ms: f64 },
    Transferring { address: String, bytes_sent: u64, total: u64 },
    Failed { reason: String, retries_left: u32 },
}

impl ConnectionState {
    fn describe(&self) -> String {
        match self {
            Self::Disconnected => "⚪ Idle".into(),
            Self::Connecting { attempt, address } => {
                format!("🟡 Connecting to {} (attempt #{})", address, attempt)
            }
            Self::Connected { address, latency_ms } => {
                format!("🟢 Connected to {} ({:.1}ms)", address, latency_ms)
            }
            Self::Transferring { bytes_sent, total, .. } => {
                let pct = (*bytes_sent as f64 / *total as f64) * 100.0;
                let bar_len = 20;
                let filled = (pct / 100.0 * bar_len as f64) as usize;
                let bar: String = "█".repeat(filled) + &"░".repeat(bar_len - filled);
                format!("🔵 [{}] {:.1}% ({}/{})", bar, pct, bytes_sent, total)
            }
            Self::Failed { reason, retries_left } => {
                format!("🔴 Failed: {} ({} retries left)", reason, retries_left)
            }
        }
    }

    // Transition function — enforces valid state transitions
    fn advance(self) -> Self {
        match self {
            Self::Disconnected => Self::Connecting {
                attempt: 1,
                address: "rust-server.io:443".into(),
            },

            Self::Connecting { attempt, address } if attempt < 3 => {
                Self::Connecting { attempt: attempt + 1, address }
            }

            Self::Connecting { attempt, address } if attempt >= 3 => {
                // Simulate: 3rd attempt succeeds
                Self::Connected { address, latency_ms: 12.5 }
            }

            Self::Connected { address, .. } => Self::Transferring {
                address,
                bytes_sent: 0,
                total: 1_000_000,
            },

            Self::Transferring { address, bytes_sent, total } => {
                let new_sent = bytes_sent + 350_000;
                if new_sent >= total {
                    Self::Disconnected // Transfer complete
                } else {
                    Self::Transferring { address, bytes_sent: new_sent, total }
                }
            }

            other => other, // Stay in current state
        }
    }
}

// ── Pro Pattern 2: Enum Dispatch (Trait Object Alternative) ────────────────
// Sometimes you have a CLOSED set of types. No need for dyn Trait.
// Enum dispatch is faster (no vtable indirection).

#[derive(Debug)]
enum Shape {
    Circle(f64),                    // radius
    Rect(f64, f64),                 // width, height
    Triangle(f64, f64, f64),        // three sides
    RoundedRect {
        width: f64,
        height: f64,
        corner_radius: f64,
    },
}

impl Shape {
    fn area(&self) -> f64 {
        match self {
            Shape::Circle(r) => std::f64::consts::PI * r * r,
            Shape::Rect(w, h) => w * h,
            Shape::Triangle(a, b, c) => {
                let s = (a + b + c) / 2.0;
                (s * (s - a) * (s - b) * (s - c)).sqrt()
            }
            Shape::RoundedRect { width, height, corner_radius: r } => {
                // Rectangle minus corners plus quarter circles
                (width - 2.0 * r) * height
                    + 2.0 * r * (height - 2.0 * r)
                    + std::f64::consts::PI * r * r
            }
        }
    }

    fn name(&self) -> &'static str {
        // This is idiomatic: a match that returns a value with no computation
        match self {
            Shape::Circle(_)       => "circle",
            Shape::Rect(_, _)      => "rectangle",
            Shape::Triangle(..)    => "triangle",      // .. = ignore all fields
            Shape::RoundedRect {..} => "rounded rect",  // .. in struct too
        }
    }
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (area: {:.2})", self.name(), self.area())
    }
}

// ── Pro Pattern 3: Error Enum with `From` for Automatic Conversion ─────────
// This is how real Rust libraries handle errors.

#[derive(Debug)]
enum AppError {
    Io(std::io::Error),
    Parse(std::num::ParseIntError),
    Custom(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e)     => write!(f, "IO error: {}", e),
            AppError::Parse(e)  => write!(f, "Parse error: {}", e),
            AppError::Custom(s) => write!(f, "Error: {}", s),
        }
    }
}

// These From impls let the ? operator auto-convert errors
impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self { AppError::Io(e) }
}

impl From<std::num::ParseIntError> for AppError {
    fn from(e: std::num::ParseIntError) -> Self { AppError::Parse(e) }
}

impl From<String> for AppError {
    fn from(s: String) -> Self { AppError::Custom(s) }
}

/// Now ? auto-converts any compatible error into AppError
fn load_config_value(filename: &str) -> Result<u32, AppError> {
    // If this were a real file read, the io::Error would auto-convert via From
    let content = if filename == "good.cfg" {
        Ok(String::from("42"))
    } else if filename == "bad.cfg" {
        Ok(String::from("not_a_number"))
    } else {
        Err(AppError::Custom(format!("file '{}' not found", filename)))
    }?;

    let value: u32 = content.trim().parse()?;  // ParseIntError auto-converts!
    Ok(value)
}

// ── Pro Pattern 4: Enum + Iterator combo ──────────────────────────────────
// Process heterogeneous data in a uniform pipeline

#[derive(Debug)]
enum DataPoint {
    Temperature(f64),
    Humidity(f64),
    Pressure(f64),
    Error(String),
}

impl DataPoint {
    fn is_valid(&self) -> bool {
        !matches!(self, DataPoint::Error(_))  // `matches!` macro — super useful!
    }

    fn value(&self) -> Option<f64> {
        match self {
            DataPoint::Temperature(v)
            | DataPoint::Humidity(v)        // | to bind same variable from multiple variants
            | DataPoint::Pressure(v) => Some(*v),
            DataPoint::Error(_) => None,
        }
    }

    fn sensor_name(&self) -> &str {
        match self {
            DataPoint::Temperature(_) => "temperature",
            DataPoint::Humidity(_)    => "humidity",
            DataPoint::Pressure(_)    => "pressure",
            DataPoint::Error(_)       => "error",
        }
    }
}

// ── Pro Pattern 5: Cow enum for zero-copy optimization ────────────────────

#[derive(Debug)]
enum Token<'src> {
    // Most tokens just borrow from the source string — zero copies
    Identifier(&'src str),
    Number(f64),
    // Keywords can be static references — also zero copies
    Keyword(&'static str),
    // Only string literals need allocation (to handle escape sequences)
    StringLit(String),
    Operator(&'src str),
    Eof,
}

fn tokenize(source: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();

    for word in source.split_whitespace() {
        let token = match word {
            "let" | "fn" | "if" | "else" | "return" => Token::Keyword(match word {
                "let" => "let", "fn" => "fn", "if" => "if",
                "else" => "else", "return" => "return",
                _ => unreachable!(),
            }),
            "+" | "-" | "*" | "/" | "=" => Token::Operator(word),
            s if s.starts_with('"') => {
                // Needs allocation to process escapes
                Token::StringLit(s.trim_matches('"').replace("\\n", "\n"))
            }
            s if s.parse::<f64>().is_ok() => {
                Token::Number(s.parse().unwrap())
            }
            s => Token::Identifier(s), // Just borrows from source — zero copy!
        };
        tokens.push(token);
    }

    tokens.push(Token::Eof);
    tokens
}

// ── Pro Pattern 6: matches! macro — Pattern matching as a boolean ─────────

fn demonstrate_matches_macro() {
    println!("── matches! macro ──");

    let log = LogLevel::Warn;

    // Instead of:
    //   match log { LogLevel::Warn | LogLevel::Error => true, _ => false }
    // Write:
    let is_important = matches!(log, LogLevel::Warn | LogLevel::Error);
    println!("  Is {:?} important? {}", log, is_important);

    // With guards:
    let value: Option<i32> = Some(42);
    let is_big = matches!(value, Some(x) if x > 10);
    println!("  Is {:?} big? {}", value, is_big);

    // Great in iterator chains:
    let data = vec![
        DataPoint::Temperature(22.5),
        DataPoint::Error("sensor offline".into()),
        DataPoint::Humidity(65.0),
        DataPoint::Temperature(23.1),
        DataPoint::Error("timeout".into()),
    ];

    let error_count = data.iter()
        .filter(|d| matches!(d, DataPoint::Error(_)))
        .count();
    println!("  Error count: {}", error_count);
}

fn part7_pro_patterns() {
    println!("═══ PART 7: PRO PATTERNS ═══\n");

    // ── State machine ──
    println!("── State Machine ──");
    let mut state = ConnectionState::Disconnected;
    for _ in 0..8 {
        println!("  {}", state.describe());
        state = state.advance();
    }
    println!("  {}", state.describe());

    // ── Enum dispatch ──
    println!("\n── Enum Dispatch ──");
    let shapes = vec![
        Shape::Circle(5.0),
        Shape::Rect(4.0, 6.0),
        Shape::Triangle(3.0, 4.0, 5.0),
        Shape::RoundedRect { width: 10.0, height: 6.0, corner_radius: 1.0 },
    ];

    let total_area: f64 = shapes.iter().map(|s| s.area()).sum();
    for s in &shapes {
        println!("  {}", s);
    }
    println!("  Total area: {:.2}", total_area);

    // ── Error handling ──
    println!("\n── Error Enum with From ──");
    for file in ["good.cfg", "bad.cfg", "missing.cfg"] {
        match load_config_value(file) {
            Ok(v)  => println!("  {} → {}", file, v),
            Err(e) => println!("  {} → ❌ {}", file, e),
        }
    }

    // ── Data pipeline with enums ──
    println!("\n── Enum + Iterator Pipeline ──");
    let readings = vec![
        DataPoint::Temperature(22.5),
        DataPoint::Humidity(65.0),
        DataPoint::Error("sensor 3 offline".into()),
        DataPoint::Temperature(23.1),
        DataPoint::Pressure(1013.25),
        DataPoint::Error("timeout".into()),
        DataPoint::Humidity(70.2),
    ];

    // Filter, transform, collect — all type-safe
    let valid_avg: f64 = {
        let valid: Vec<f64> = readings.iter()
            .filter_map(|d| d.value())  // filter_map = filter + map in one
            .collect();
        valid.iter().sum::<f64>() / valid.len() as f64
    };
    println!("  Average valid reading: {:.2}", valid_avg);

    // Group by sensor type
    let temp_readings: Vec<f64> = readings.iter()
        .filter(|d| matches!(d, DataPoint::Temperature(_)))
        .filter_map(|d| d.value())
        .collect();
    println!("  Temperatures: {:?}", temp_readings);

    // ── Tokenizer ──
    println!("\n── Zero-Copy Tokenizer ──");
    let source = r#"let x = 42 + y"#;
    let tokens = tokenize(source);
    for tok in &tokens {
        let cost = match tok {
            Token::StringLit(_) => "heap alloc",
            _ => "zero-copy ✨",
        };
        println!("  {:?}  ({})", tok, cost);
    }

    // ── matches! ──
    println!();
    demonstrate_matches_macro();

    println!();
}

// ============================================================================
//  PART 8: BONUS — Things That Trip Up C Developers
// ============================================================================

fn part8_gotchas() {
    println!("═══ PART 8: GOTCHAS FOR C DEVS ═══\n");

    // ── Gotcha 1: Enums are NOT integers by default ──
    let dir = Direction::North;
    // let n: i32 = dir;              // ❌ COMPILE ERROR
    // let n: i32 = dir as i32;       // ❌ COMPILE ERROR (unless #[repr(i32)])
    // Explicit casting only works with #[repr(integer)]
    let level = LogLevel::Error;
    let n = level as u8;              // ✅ Works because we used #[repr(u8)]
    println!("LogLevel::Error as u8 = {}", n);

    // ── Gotcha 2: No fall-through ──
    // C:    case 1: /* falls through to case 2 */
    // Rust: Each arm is independent. Use | for multiple patterns.
    let x = 3;
    let s = match x {
        1 | 2 | 3 => "small",        // OR, not fall-through
        4..=10    => "medium",
        _         => "large",
    };
    println!("match with |: {} → {}", x, s);

    // ── Gotcha 3: match moves values! ──
    let name = String::from("Ferris");
    // This MOVES name into the match arm:
    match name {
        n if n.starts_with('F') => println!("Starts with F: {}", n),
        n => println!("Other: {}", n),
    }
    // println!("{}", name); // ❌ COMPILE ERROR: name was moved!

    // Fix: match on a reference
    let name = String::from("Ferris");
    match &name {
        n if n.starts_with('F') => println!("Starts with F: {}", n),
        n => println!("Other: {}", n),
    }
    println!("Still have name: {}", name); // ✅

    // ── Gotcha 4: Option<T> has no null/zero value ──
    // There is NO way to have an uninitialized Option<T>.
    // let x: Option<i32>;  // declared but not initialized
    // println!("{:?}", x); // ❌ COMPILE ERROR: used before initialized

    // ── Gotcha 5: Nested Option unwrapping ──
    let nested: Option<Option<i32>> = Some(Some(42));
    // .flatten() removes one layer:
    let flat: Option<i32> = nested.flatten();
    println!("Flattened: {:?}", flat);

    // ── Gotcha 6: Size of enums ──
    // Rust enums are as big as their LARGEST variant + tag
    println!("\nEnum sizes:");
    println!("  Direction:       {} bytes", std::mem::size_of::<Direction>());
    println!("  Option<u8>:      {} bytes", std::mem::size_of::<Option<u8>>());
    println!("  Option<i32>:     {} bytes", std::mem::size_of::<Option<i32>>());
    // NICHE OPTIMIZATION: Option<&T> is the same size as &T!
    // The compiler uses the "can't be null" invariant of references
    // to store None as the null bit pattern. ZERO COST.
    println!("  &u8:             {} bytes", std::mem::size_of::<&u8>());
    println!("  Option<&u8>:     {} bytes", std::mem::size_of::<Option<&u8>>());
    println!("  Option<Box<u8>>: {} bytes", std::mem::size_of::<Option<Box<u8>>>());
    println!("  ^ Same size! Niche optimization = NULL pointer pattern for free!");

    println!();
}

// ============================================================================
//  MAIN — Run everything
// ============================================================================

fn main() {
    part1_basics();
    part2_match();
    part3_option();
    part4_if_let();
    part5_while_let();
    part6_common_patterns();
    part7_pro_patterns();
    part8_gotchas();

    println!("═══════════════════════════════════════════");
    println!("  Quick Reference: C → Rust Enum Mapping");
    println!("═══════════════════════════════════════════");
    println!();
    println!("  C enum color {{ R, G, B }};");
    println!("  → enum Color {{ Red, Green, Blue }}");
    println!();
    println!("  C enum + union (tagged union):");
    println!("  → enum Event {{ Click {{ x, y }}, Key(char) }}");
    println!();
    println!("  C: if (ptr == NULL)");
    println!("  → match opt {{ Some(v) => ..., None => ... }}");
    println!("  → if let Some(v) = opt {{ ... }}");
    println!();
    println!("  C: int err = do_thing(); if (err) ...");
    println!("  → let val = do_thing()?;   // auto-propagates Err");
    println!();
    println!("  C: switch (x) {{ case 1: ... break; }}");
    println!("  → match x {{ 1 => ..., _ => ... }}");
    println!();
    println!("  C: while ((item = next()) != NULL)");
    println!("  → while let Some(item) = iter.next()");
    println!();
    println!("  🦀 The compiler is your co-pilot. Trust the errors. 🦀");
}
```

## How to run it

```bash
# Option A: direct
rustc main.rs && ./main

# Option B: cargo
cargo init enum_masterclass
# paste into src/main.rs
cargo run
```

## The cheat sheet to tape to your monitor

```text
╔══════════════════════════════════════════════════════════════════╗
║  ENUM PATTERN MATCHING — DECISION TREE                          ║
╠══════════════════════════════════════════════════════════════════╣
║                                                                  ║
║  Need to handle ALL variants?                                    ║
║    → match expr { Variant => ..., }                              ║
║                                                                  ║
║  Only care about ONE variant?                                    ║
║    → if let Variant(x) = expr { ... }                            ║
║                                                                  ║
║  Unwrap one variant or bail out?                                 ║
║    → let Variant(x) = expr else { return/break/continue };       ║
║                                                                  ║
║  Loop until a pattern stops matching?                            ║
║    → while let Some(x) = iter.next() { ... }                    ║
║                                                                  ║
║  Just need a bool "does it match?"                               ║
║    → matches!(expr, Pattern)                                     ║
║                                                                  ║
║  Chain fallible operations?                                      ║
║    → expr.ok()?.method()?.other()?                               ║
║                                                                  ║
║  Transform inner value if present?                               ║
║    → option.map(|v| transform(v))                                ║
║                                                                  ║
║  Chain Option/Result returning functions?                        ║
║    → option.and_then(|v| might_fail(v))                          ║
║                                                                  ║
╚══════════════════════════════════════════════════════════════════╝
```
