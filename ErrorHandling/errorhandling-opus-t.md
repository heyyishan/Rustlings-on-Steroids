# Rust Error Handling: From Zero to Hero

## The No-Panic Guide to Not Panicking 🦀

---

# PART 1: THE TWO KINDS OF ERRORS

## Unrecoverable Errors: `panic!`

```rust
// When something is SO wrong the program can't continue
fn main() {
    panic!("everything is on fire 🔥");
}
// Output: thread 'main' panicked at 'everything is on fire 🔥'

// Real situations that panic:
let v = vec![1, 2, 3];
let x = v[99];  // panic! index out of bounds

// Panic with formatting
panic!("expected {} but got {}", 42, 0);
```

### When to Panic

```rust
// 1. Unrecoverable bugs (should never happen)
fn get_config() -> Config {
    Config::load().expect("config file must exist")  // panic if missing
}

// 2. Prototype/example code
fn main() {
    let result = do_thing().unwrap();  // panic on error, we're just testing
}

// 3. When you KNOW it can't fail
let num: i32 = "42".parse().unwrap();  // we know "42" parses

// 4. Tests
#[test]
fn test_thing() {
    assert_eq!(add(2, 2), 4);  // assert! panics on failure
}
```

### Panic Behavior

```rust
// Default: unwind the stack (run destructors, clean up)
// Set in Cargo.toml for release builds:
// [profile.release]
// panic = "abort"  // just die immediately (smaller binary)

// Catch panics (rarely needed)
use std::panic;

let result = panic::catch_unwind(|| {
    panic!("oh no");
});
assert!(result.is_err());
println!("we survived the panic!");
```

---

## Recoverable Errors: `Result<T, E>`

```rust
// The Result enum:
enum Result<T, E> {
    Ok(T),   // success with value
    Err(E),  // error with error info
}

// Real example:
use std::fs::File;

fn main() {
    let file = File::open("hello.txt");  // Returns Result<File, io::Error>
    
    match file {
        Ok(f) => println!("opened file: {:?}", f),
        Err(e) => println!("failed to open: {}", e),
    }
}
```

### Basic Result Handling

```rust
// Pattern matching (verbose but explicit)
let result: Result<i32, &str> = Ok(42);

match result {
    Ok(value) => println!("got {}", value),
    Err(error) => println!("error: {}", error),
}

// if let (when you only care about one variant)
if let Ok(value) = result {
    println!("got {}", value);
}

if let Err(e) = result {
    println!("failed: {}", e);
}

// let-else (Rust 1.65+) — handle error and continue with value
let Ok(value) = result else {
    println!("error, using default");
    return;  // or continue, break, panic, etc.
};
// value is available here
```

---

# PART 2: UNWRAPPING (THE LAZY WAY)

## `unwrap` — YOLO Mode

```rust
// Panics on Err, returns T on Ok
let value = some_result.unwrap();

// Same for Option
let value = some_option.unwrap();  // panics on None

// ⚠️ DANGER: Use sparingly! Only when:
// - You're prototyping
// - You can PROVE it won't fail
// - You want to panic on failure
```

## `expect` — YOLO Mode with Context

```rust
// Like unwrap, but with a custom panic message
let file = File::open("config.toml")
    .expect("config.toml must exist in project root");

// Output on failure:
// thread 'main' panicked at 'config.toml must exist in project root: 
//     Os { code: 2, kind: NotFound, message: "No such file or directory" }'

// Always prefer expect over unwrap — future you will thank you
```

## Safe Unwrapping Alternatives

```rust
// unwrap_or — default value
let port: u16 = env::var("PORT")
    .ok()
    .and_then(|s| s.parse().ok())
    .unwrap_or(8080);

// unwrap_or_else — lazy default (closure only runs on Err)
let config = load_config()
    .unwrap_or_else(|_| Config::default());

// unwrap_or_default — use Default trait
let value: Vec<i32> = might_fail().unwrap_or_default();  // empty vec on error

// For Option:
let name = optional_name.unwrap_or("anonymous");
let name = optional_name.unwrap_or_else(|| generate_name());
let nums: Vec<i32> = optional_nums.unwrap_or_default();
```

---

# PART 3: THE `?` OPERATOR — THE GOAT

## Basic Usage

```rust
// The ? operator: early return on Err, unwrap on Ok
fn read_file(path: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;  // returns Err early if fails
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;  // same here
    Ok(contents)  // return success
}

// ? is syntactic sugar for:
fn read_file_verbose(path: &str) -> Result<String, std::io::Error> {
    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => return Err(e),
    };
    // ... etc
}
```

## Chaining with `?`

```rust
// Clean, readable error propagation
fn get_user_age(id: u64) -> Result<u32, Error> {
    let user = database.get_user(id)?;      // might fail
    let profile = user.get_profile()?;       // might fail
    let dob = profile.date_of_birth()?;      // might fail
    let age = calculate_age(dob)?;           // might fail
    Ok(age)
}

// One-liner chains
fn get_config_value(key: &str) -> Result<i32, Error> {
    Ok(load_config()?.get(key)?.parse()?)
}
```

## `?` with Option

```rust
// ? also works with Option — returns None early
fn get_first_word(s: &str) -> Option<&str> {
    let first_line = s.lines().next()?;      // None if no lines
    let first_word = first_line.split_whitespace().next()?;  // None if empty
    Some(first_word)
}

// Equivalent to:
fn get_first_word_verbose(s: &str) -> Option<&str> {
    let first_line = match s.lines().next() {
        Some(line) => line,
        None => return None,
    };
    // ...
}
```

## `?` in `main()`

```rust
// main can return Result!
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_config()?;
    let data = fetch_data(&config)?;
    process(data)?;
    Ok(())
}
// On error: prints error and exits with code 1

// Or use anyhow for better ergonomics
fn main() -> anyhow::Result<()> {
    // ...
    Ok(())
}
```

---

# PART 4: CONVERTING ERROR TYPES

## The Problem

```rust
fn do_stuff() -> Result<(), MyError> {
    let file = File::open("x")?;  // ❌ Returns io::Error, not MyError
    Ok(())
}
```

## Solution 1: `map_err`

```rust
fn do_stuff() -> Result<(), String> {
    let file = File::open("x")
        .map_err(|e| format!("failed to open file: {}", e))?;
    Ok(())
}

// Transform error type with a closure
let result: Result<i32, String> = "42"
    .parse::<i32>()
    .map_err(|e| e.to_string());
```

## Solution 2: The `From` Trait

```rust
// If your error type implements From<OtherError>, ? converts automatically

#[derive(Debug)]
enum AppError {
    Io(std::io::Error),
    Parse(std::num::ParseIntError),
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e)
    }
}

impl From<std::num::ParseIntError> for AppError {
    fn from(e: std::num::ParseIntError) -> Self {
        AppError::Parse(e)
    }
}

// Now ? auto-converts!
fn read_number(path: &str) -> Result<i32, AppError> {
    let contents = std::fs::read_to_string(path)?;  // io::Error → AppError
    let num = contents.trim().parse()?;              // ParseIntError → AppError
    Ok(num)
}
```

## Solution 3: `Box<dyn Error>` (quick and dirty)

```rust
use std::error::Error;

// Any error type works
fn do_many_things() -> Result<(), Box<dyn Error>> {
    let file = File::open("x")?;           // io::Error
    let num: i32 = "42".parse()?;          // ParseIntError
    let data = fetch_from_network()?;       // NetworkError
    Ok(())
}

// Downside: loses type info, harder to handle specific errors
```

---

# PART 5: THE `Error` TRAIT

## What Makes an Error Type

```rust
// The Error trait (simplified):
pub trait Error: Debug + Display {
    fn source(&self) -> Option<&(dyn Error + 'static)> { None }
}

// Your error must implement:
// 1. Debug — for {:?} formatting
// 2. Display — for {} formatting (user-friendly message)
// 3. Error — marks it as an error type
```

## Implementing Error Manually

```rust
use std::error::Error;
use std::fmt;

#[derive(Debug)]
struct ValidationError {
    field: String,
    message: String,
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "validation failed for '{}': {}", self.field, self.message)
    }
}

impl Error for ValidationError {}  // source() defaults to None

// Usage
fn validate_age(age: i32) -> Result<(), ValidationError> {
    if age < 0 {
        return Err(ValidationError {
            field: "age".into(),
            message: "must be non-negative".into(),
        });
    }
    Ok(())
}
```

## Error with Source (Wrapping)

```rust
#[derive(Debug)]
struct ConfigError {
    message: String,
    source: Option<Box<dyn Error + 'static>>,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "config error: {}", self.message)
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source.as_ref().map(|e| e.as_ref())
    }
}

// Now you can chain: "config error: failed to parse" 
//                    caused by: "invalid digit"
```

---

# PART 6: CUSTOM ERROR TYPES (THE PRO WAY)

## Enum-Based Errors

```rust
#[derive(Debug)]
pub enum DatabaseError {
    ConnectionFailed(String),
    QueryFailed { query: String, reason: String },
    NotFound(u64),  // id
    InvalidData(String),
    Io(std::io::Error),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ConnectionFailed(addr) => 
                write!(f, "failed to connect to {}", addr),
            Self::QueryFailed { query, reason } => 
                write!(f, "query '{}' failed: {}", query, reason),
            Self::NotFound(id) => 
                write!(f, "record {} not found", id),
            Self::InvalidData(msg) => 
                write!(f, "invalid data: {}", msg),
            Self::Io(e) => 
                write!(f, "I/O error: {}", e),
        }
    }
}

impl Error for DatabaseError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for DatabaseError {
    fn from(e: std::io::Error) -> Self {
        DatabaseError::Io(e)
    }
}
```

## Handling Specific Errors

```rust
fn handle_db_operation() {
    match do_database_stuff() {
        Ok(data) => process(data),
        Err(DatabaseError::NotFound(id)) => {
            println!("record {} doesn't exist, creating...", id);
            create_record(id);
        }
        Err(DatabaseError::ConnectionFailed(addr)) => {
            eprintln!("can't reach {}, retrying...", addr);
            retry_connection();
        }
        Err(e) => {
            eprintln!("fatal error: {}", e);
            std::process::exit(1);
        }
    }
}
```

---

# PART 7: `thiserror` CRATE — ERRORS MADE EASY

```toml
# Cargo.toml
[dependencies]
thiserror = "1"
```

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DataError {
    // Display message from string literal
    #[error("data not found")]
    NotFound,

    // Interpolate fields
    #[error("invalid value '{value}' for field '{field}'")]
    InvalidField { field: String, value: String },

    // Transparent: delegates Display and source to inner error
    #[error(transparent)]
    Io(#[from] std::io::Error),  // #[from] auto-implements From

    // Source without transparent
    #[error("failed to parse config")]
    ParseConfig(#[source] serde_json::Error),

    // With formatting
    #[error("value {0} is out of range [{1}, {2}]")]
    OutOfRange(i32, i32, i32),
}

// All the From, Display, Error impls are generated automatically!
```

### `thiserror` Patterns

```rust
#[derive(Error, Debug)]
pub enum ApiError {
    #[error("authentication failed")]
    AuthFailed,

    #[error("rate limited, retry after {retry_after} seconds")]
    RateLimited { retry_after: u64 },

    #[error("request to {url} failed")]
    RequestFailed {
        url: String,
        #[source]
        source: reqwest::Error,
    },

    // Wrap any error
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

// Construct errors easily
fn make_request(url: &str) -> Result<Response, ApiError> {
    client.get(url).send().map_err(|e| ApiError::RequestFailed {
        url: url.to_string(),
        source: e,
    })
}
```

---

# PART 8: `anyhow` CRATE — FOR APPLICATIONS

```toml
# Cargo.toml
[dependencies]
anyhow = "1"
```

```rust
use anyhow::{anyhow, bail, Context, Result};

// Result<T> is anyhow::Result<T> = Result<T, anyhow::Error>
fn main() -> Result<()> {
    let config = load_config()?;
    run_app(config)?;
    Ok(())
}

// bail! — return an error immediately
fn validate(x: i32) -> Result<()> {
    if x < 0 {
        bail!("x cannot be negative, got {}", x);
    }
    Ok(())
}

// anyhow! — create an error
fn check_value(x: i32) -> Result<i32> {
    if x == 0 {
        return Err(anyhow!("value cannot be zero"));
    }
    Ok(x)
}
```

### Context — The Killer Feature

```rust
use anyhow::Context;

fn read_config(path: &str) -> Result<Config> {
    let contents = std::fs::read_to_string(path)
        .context("failed to read config file")?;
    
    let config: Config = serde_json::from_str(&contents)
        .context("failed to parse config JSON")?;
    
    Ok(config)
}

// Error output:
// Error: failed to read config file
// 
// Caused by:
//     No such file or directory (os error 2)
```

### `with_context` — Lazy Context

```rust
// Only compute context string on error
fn process_file(path: &str) -> Result<()> {
    let data = std::fs::read(path)
        .with_context(|| format!("failed to read '{}'", path))?;
    
    process_data(&data)
        .with_context(|| format!("failed to process '{}' ({} bytes)", path, data.len()))?;
    
    Ok(())
}
```

### Downcasting `anyhow` Errors

```rust
fn handle_error(err: anyhow::Error) {
    // Check if it's a specific error type
    if let Some(io_err) = err.downcast_ref::<std::io::Error>() {
        match io_err.kind() {
            std::io::ErrorKind::NotFound => println!("file not found!"),
            std::io::ErrorKind::PermissionDenied => println!("permission denied!"),
            _ => println!("IO error: {}", io_err),
        }
        return;
    }

    // Check for custom error
    if let Some(db_err) = err.downcast_ref::<DatabaseError>() {
        // handle database error
        return;
    }

    // Generic handling
    eprintln!("error: {:#}", err);  // {:#} shows full chain
}
```

### When to Use What

```rust
// Library → use thiserror
// - Callers need to match on specific errors
// - You're defining a public API
// - You want typed errors

// Application → use anyhow
// - You just need to report errors to users
// - You don't need to programmatically handle specific errors
// - You want easy error context

// You can mix them:
// Library errors with thiserror, converted to anyhow at app level
```

---

# PART 9: OPTION AND RESULT INTEROP

## Option → Result

```rust
// ok_or: provide error value
let opt: Option<i32> = None;
let result: Result<i32, &str> = opt.ok_or("value was missing");

// ok_or_else: lazy error (closure)
let result = opt.ok_or_else(|| format!("missing value at {}", location));

// Real usage
fn get_env_port() -> Result<u16, String> {
    std::env::var("PORT")
        .ok()                                    // Result → Option (discard error)
        .ok_or("PORT not set")?                  // Option → Result
        .parse()
        .map_err(|_| "PORT is not a number")?   // Convert parse error
        .ok_or("PORT is not a valid u16")        // Actually this is wrong, let me fix:
}

// Better:
fn get_env_port() -> Result<u16, String> {
    let port_str = std::env::var("PORT")
        .map_err(|_| "PORT not set".to_string())?;
    
    port_str.parse()
        .map_err(|_| "PORT must be a valid number".to_string())
}
```

## Result → Option

```rust
let result: Result<i32, &str> = Ok(42);

// .ok() — discard error info
let opt: Option<i32> = result.ok();  // Some(42)

let result: Result<i32, &str> = Err("oops");
let opt: Option<i32> = result.ok();  // None

// .err() — get the error as Option
let error: Option<&str> = result.err();  // Some("oops")

// Useful pattern: try something, fall back if it fails
let value = risky_operation().ok().unwrap_or(default);
```

## Transpose

```rust
// Option<Result<T, E>> ↔ Result<Option<T>, E>

let opt_result: Option<Result<i32, &str>> = Some(Ok(42));
let result_opt: Result<Option<i32>, &str> = opt_result.transpose();
// Ok(Some(42))

let opt_result: Option<Result<i32, &str>> = Some(Err("nope"));
let result_opt: Result<Option<i32>, &str> = opt_result.transpose();
// Err("nope")

// Super useful for:
fn parse_optional(s: Option<&str>) -> Result<Option<i32>, ParseIntError> {
    s.map(|s| s.parse()).transpose()
}
```

---

# PART 10: ADVANCED PATTERNS

## Collecting Results

```rust
// Collect into Result<Collection, E>
// Fails fast on first error!

let strings = vec!["1", "2", "three", "4"];
let numbers: Result<Vec<i32>, _> = strings
    .iter()
    .map(|s| s.parse::<i32>())
    .collect();
// Err(ParseIntError { kind: InvalidDigit })

// All succeed:
let strings = vec!["1", "2", "3", "4"];
let numbers: Result<Vec<i32>, _> = strings
    .iter()
    .map(|s| s.parse::<i32>())
    .collect();
// Ok([1, 2, 3, 4])
```

## Partition Results

```rust
let strings = vec!["1", "two", "3", "four", "5"];

let (successes, failures): (Vec<_>, Vec<_>) = strings
    .iter()
    .map(|s| s.parse::<i32>())
    .partition(Result::is_ok);

let numbers: Vec<i32> = successes.into_iter().map(Result::unwrap).collect();
let errors: Vec<_> = failures.into_iter().map(Result::unwrap_err).collect();

println!("numbers: {:?}", numbers);  // [1, 3, 5]
println!("errors: {:?}", errors);    // [ParseIntError, ParseIntError]
```

## Filter Out Errors

```rust
// .filter_map() with .ok()
let strings = vec!["1", "two", "3", "four", "5"];
let numbers: Vec<i32> = strings
    .iter()
    .filter_map(|s| s.parse().ok())  // keep only Ok values
    .collect();
// [1, 3, 5]

// .flatten() on Result/Option iterators
let results: Vec<Result<i32, _>> = vec![Ok(1), Err("x"), Ok(3)];
let values: Vec<i32> = results.into_iter().flatten().collect();
// [1, 3]  — Err becomes empty iterator, Ok(x) becomes iter of x
```

## Combine Multiple Results

```rust
// Sequential — early return on first error
fn load_everything() -> Result<(A, B, C), Error> {
    let a = load_a()?;
    let b = load_b()?;
    let c = load_c()?;
    Ok((a, b, c))
}

// Parallel-ish — collect all results
fn load_all_or_fail(paths: &[&str]) -> Result<Vec<String>, std::io::Error> {
    paths.iter()
        .map(|p| std::fs::read_to_string(p))
        .collect()
}

// Combine with .and_then()
fn process() -> Result<Output, Error> {
    load_config()
        .and_then(|c| connect_db(&c))
        .and_then(|db| fetch_data(&db))
        .and_then(|data| process_data(data))
}
```

## The `or` and `and` Combinators

```rust
// .or() — return first Ok, or last Err
let result = primary_source()
    .or_else(|_| backup_source())
    .or_else(|_| fallback_source());

// .and() — return first Err, or last Ok
let result = validate_a()
    .and(validate_b())
    .and(validate_c());  // all must succeed

// Example: try multiple config locations
fn load_config() -> Result<Config, Error> {
    load_from("./config.toml")
        .or_else(|_| load_from("~/.config/app/config.toml"))
        .or_else(|_| load_from("/etc/app/config.toml"))
        .or_else(|_| Ok(Config::default()))
}
```

## Inspecting Without Consuming

```rust
// .inspect() and .inspect_err() — peek at value/error

fn fetch_data() -> Result<Data, Error> {
    client.get(url)
        .inspect(|data| log::info!("fetched {} bytes", data.len()))
        .inspect_err(|e| log::error!("fetch failed: {}", e))
}

// Useful for logging without changing the result
load_config()
    .inspect_err(|e| eprintln!("warning: {}", e))
    .ok()
    .unwrap_or_default()
```

---

# PART 11: ERROR HANDLING PHILOSOPHY

## When to Panic vs Return Result

```rust
// ✅ PANIC when:
// - Invariants are violated (bugs in YOUR code)
// - Unrecoverable state (memory corruption, etc.)
// - Test assertions
// - Setup code where failure is fatal

fn process(data: &[u8]) {
    assert!(!data.is_empty(), "data must not be empty");  // programmer error
    // ...
}

// ✅ RESULT when:
// - Failure is expected/normal (file not found, network down)
// - Caller can/should handle the error
// - It's a library API
// - Recovery is possible

fn read_file(path: &str) -> Result<String, io::Error> {
    std::fs::read_to_string(path)  // file might not exist — normal!
}
```

## Error Message Best Practices

```rust
// ❌ Bad: vague
return Err("operation failed".into());

// ❌ Bad: too technical for users
return Err(format!("ENOENT: syscall open() returned -1"));

// ✅ Good: specific and actionable
return Err(format!("config file '{}' not found", path));

// ✅ Good: include relevant context
return Err(format!(
    "failed to parse line {}: expected number, got '{}'", 
    line_num, 
    value
));

// ✅ Good: chain with context
std::fs::read_to_string(path)
    .with_context(|| format!("failed to read config from '{}'", path))?;
```

## Designing Error Types

```rust
// For libraries: specific, typed errors
#[derive(Error, Debug)]
pub enum ParseError {
    #[error("unexpected character '{char}' at position {pos}")]
    UnexpectedChar { char: char, pos: usize },
    
    #[error("unterminated string starting at position {0}")]
    UnterminatedString(usize),
    
    #[error("integer overflow: '{0}' is too large")]
    IntegerOverflow(String),
}

// For applications: anyhow with context
fn run() -> anyhow::Result<()> {
    let config = load_config()
        .context("failed to load configuration")?;
    
    let conn = connect(&config.database_url)
        .context("failed to connect to database")?;
    
    Ok(())
}
```

## Recoverable vs Non-Recoverable at API Boundaries

```rust
// Internal function: panic on programmer errors
fn internal_process(data: &Data) {
    debug_assert!(data.is_valid(), "data must be validated before processing");
    // ...
}

// Public API: return Result, document errors
/// Processes the data and returns the result.
/// 
/// # Errors
/// Returns an error if:
/// - The data is empty
/// - The data contains invalid UTF-8
/// - Processing exceeds the timeout
pub fn process(data: &[u8]) -> Result<Output, ProcessError> {
    if data.is_empty() {
        return Err(ProcessError::EmptyInput);
    }
    // ...
}
```

---

# PART 12: COMPLETE EXAMPLE

```rust
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::Path;
use thiserror::Error;

// ═══════════════════════════════════════════════════════════════════
// Library errors with thiserror
// ═══════════════════════════════════════════════════════════════════

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("config file not found at '{0}'")]
    NotFound(String),
    
    #[error("invalid config format")]
    InvalidFormat(#[source] toml::de::Error),
    
    #[error("missing required field '{0}'")]
    MissingField(String),
    
    #[error("invalid value for '{field}': {reason}")]
    InvalidValue { field: String, reason: String },
}

#[derive(Debug, serde::Deserialize)]
pub struct Config {
    pub port: u16,
    pub host: String,
    pub database_url: String,
}

impl Config {
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ConfigError> {
        let path = path.as_ref();
        
        let contents = fs::read_to_string(path)
            .map_err(|_| ConfigError::NotFound(path.display().to_string()))?;
        
        let config: Config = toml::from_str(&contents)
            .map_err(ConfigError::InvalidFormat)?;
        
        // Validate
        if config.port == 0 {
            return Err(ConfigError::InvalidValue {
                field: "port".into(),
                reason: "must be non-zero".into(),
            });
        }
        
        Ok(config)
    }
}

// ═══════════════════════════════════════════════════════════════════
// Application code with anyhow
// ═══════════════════════════════════════════════════════════════════

fn find_config_path() -> Result<String> {
    // Try multiple locations
    for path in ["./config.toml", "~/.config/myapp/config.toml"] {
        if Path::new(path).exists() {
            return Ok(path.to_string());
        }
    }
    bail!("no config file found in any standard location");
}

fn connect_database(url: &str) -> Result<Database> {
    Database::connect(url)
        .with_context(|| format!("failed to connect to database at {}", url))
}

fn run() -> Result<()> {
    // Load config with context
    let config_path = find_config_path()?;
    let config = Config::load(&config_path)
        .with_context(|| format!("failed to load config from '{}'", config_path))?;
    
    println!("Starting server on {}:{}", config.host, config.port);
    
    // Connect to database
    let db = connect_database(&config.database_url)?;
    
    // Run server
    start_server(&config, db)
        .context("server crashed")?;
    
    Ok(())
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {:#}", e);  // {:#} shows full error chain
        std::process::exit(1);
    }
}

// Output on error:
// Error: failed to load config from './config.toml'
// 
// Caused by:
//     0: invalid config format
//     1: expected `=`, found `}`
//           at line 5 column 1
```

---

# QUICK REFERENCE

```text
╔══════════════════════════════════════════════════════════════════════╗
║                    ERROR HANDLING CHEAT SHEET                        ║
╠══════════════════════════════════════════════════════════════════════╣
║                                                                      ║
║  TYPES                                                               ║
║  ─────                                                               ║
║  Result<T, E>     Ok(T) or Err(E)    recoverable errors             ║
║  Option<T>        Some(T) or None    optional values                ║
║  panic!           unwind/abort       unrecoverable errors           ║
║                                                                      ║
║  BASIC OPERATIONS                                                    ║
║  ────────────────                                                    ║
║  .unwrap()              panic on Err/None                           ║
║  .expect("msg")         panic with message                          ║
║  .unwrap_or(default)    use default on Err/None                     ║
║  .unwrap_or_else(f)     compute default lazily                      ║
║  .unwrap_or_default()   use Default trait                           ║
║                                                                      ║
║  THE ? OPERATOR                                                      ║
║  ──────────────                                                      ║
║  result?          early return Err, unwrap Ok                       ║
║  option?          early return None, unwrap Some                    ║
║                                                                      ║
║  TRANSFORMING                                                        ║
║  ────────────                                                        ║
║  .map(f)          transform Ok/Some value                           ║
║  .map_err(f)      transform Err value                               ║
║  .and_then(f)     chain fallible operations                         ║
║  .or_else(f)      try alternative on error                          ║
║                                                                      ║
║  CONVERTING                                                          ║
║  ──────────                                                          ║
║  .ok()            Result → Option (discard error)                   ║
║  .err()           Result → Option<E> (get error)                    ║
║  .ok_or(e)        Option → Result                                   ║
║  .ok_or_else(f)   Option → Result (lazy)                            ║
║  .transpose()     Option<Result> ↔ Result<Option>                   ║
║                                                                      ║
║  INSPECTION                                                          ║
║  ──────────                                                          ║
║  .is_ok()         bool                                              ║
║  .is_err()        bool                                              ║
║  .is_some()       bool                                              ║
║  .is_none()       bool                                              ║
║  .inspect(f)      peek at Ok/Some                                   ║
║  .inspect_err(f)  peek at Err                                       ║
║                                                                      ║
║  CRATES                                                              ║
║  ──────                                                              ║
║  thiserror        derive macro for custom errors (libraries)        ║
║  anyhow           easy error handling (applications)                ║
║                   - .context("msg") adds context                    ║
║                   - bail!("msg") early return error                 ║
║                   - {:#} format shows full chain                    ║
║                                                                      ║
║  WHEN TO USE WHAT                                                    ║
║  ────────────────                                                    ║
║  panic!           bugs, invariant violations, tests                 ║
║  Result           expected failures, recoverable errors             ║
║  Option           optional values, absence is normal                ║
║  thiserror        library APIs, typed errors                        ║
║  anyhow           applications, error reporting                     ║
║                                                                      ║
╚══════════════════════════════════════════════════════════════════════╝
```

```text
╔══════════════════════════════════════════════════════════════════════╗
║                    COMMON PATTERNS                                   ║
╠══════════════════════════════════════════════════════════════════════╣
║                                                                      ║
║  // Early return on error                                            ║
║  let value = fallible_op()?;                                        ║
║                                                                      ║
║  // Add context                                                      ║
║  let value = fallible_op().context("what we were doing")?;          ║
║                                                                      ║
║  // Try multiple alternatives                                        ║
║  let value = try_a().or_else(|_| try_b()).or_else(|_| try_c())?;   ║
║                                                                      ║
║  // Collect results (fail fast)                                      ║
║  let values: Result<Vec<_>, _> = iter.map(fallible).collect();      ║
║                                                                      ║
║  // Filter out errors                                                ║
║  let values: Vec<_> = iter.filter_map(|x| fallible(x).ok());        ║
║                                                                      ║
║  // Provide default on error                                         ║
║  let value = fallible_op().unwrap_or_else(|e| {                     ║
║      log::warn!("using default: {}", e);                            ║
║      default_value()                                                 ║
║  });                                                                 ║
║                                                                      ║
║  // Match specific errors                                            ║
║  match operation() {                                                 ║
║      Ok(v) => use_value(v),                                         ║
║      Err(MyError::NotFound) => create_new(),                        ║
║      Err(MyError::Permission) => request_access(),                  ║
║      Err(e) => return Err(e.into()),                                ║
║  }                                                                   ║
║                                                                      ║
╚══════════════════════════════════════════════════════════════════════╝
```

Now go handle some errors like a pro fr fr 🦀💪
