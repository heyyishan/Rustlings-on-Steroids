use std::panic;

fn main() {
    functions();
}

fn functions() {
    fn add(a: i32, b: i32) -> i32 {
        return a + b;
    }
    fn divide(a: i32, b: i32) -> Option<i32> {
        if b == 0 {
            return None;
        }
        return Some(a / b);
    }
    fn greet(name: &str) -> () {
        println!("Hello {name}");
    }
    fn crash() -> ! {
        loop {}
        panic!("Fuck");
    }
    let value = match Some(32) {
        Some(n) => n,
        None => panic!("fuck"),
    };
    fn len_good(str: &str) -> usize {
        str.len()
    }
    let x = "32".parse::<i32>();
    fn sum_slice(slice: &[i32]) -> i32 {
        slice.iter().sum()
    }
    fn first<T>(items: &[T]) -> Option<&T> {
        return items.first();
    }
    fn zipem<T, U>(x: T, y: U) -> (T, U) {
        return (x, y);
    }
    fn print_it<T: std::fmt::Display>(thing: T) {
        println!("{}", thing);
    }
    fn clone_and_print<T: Clone + std::fmt::Debug>(thing: &T) {
        let cloned = thing.clone();
        println!("{:?}", cloned);
    }
    // ❌ unreadable
    fn process<T: Clone + Default + std::fmt::Debug, U: AsRef<str> + Clone>(t: T, u: U) {}
    fn process_clean<T, U>(t: T, u: U)
    where
        T: Clone + Default + std::fmt::Debug,
        U: AsRef<str> + Clone,
    {
        // ...
    }
    fn ensure_same<T, U>(t: T, u: U)
    where
        T: Iterator,
        U: Iterator<Item = T::Item>,
    {
    }
    fn print_all(iter: impl Iterator<Item = i32>) {
        for x in iter {
            println!("{x}");
        }
    }
    fn print_all_verbose<T: Iterator<Item = i32>>(x: T) {
        for x in iter {
            println!("{x}");
        }
    }
    fn make_iter() -> impl Iterator<Item = i32> {
        vec![1, 2, 3, 4].into_iter()
    }
    fn evens_doubled() -> impl Iterator<Item = i32> {
        (0..=100).filter(|n| n % 2 == 0).map(|n| n * 2)
    }
    fn evens_doubled2() -> impl Iterator<Item = i32> {
        (0..100).filter_map(|n| {
            if n % 2 == 0 {
                Some(n * 2) // Keep and transform
            } else {
                None // Skip
            }
        })
    }
    let nums: Vec<i32> = vec![1, 2, 3];
    let parsed = "32".parse::<i32>().unwrap();
    let collected = (0..10).collect::<Vec<i32>>();
}

struct Query {
    table: String,
    limit: Option<usize>,
    offset: Option<usize>,
}

impl Query {
    fn new(table: impl Into<String>) -> Self {
        Self {
            table: table.into(),
            limit: None,
            offset: None,
        }
    }
    fn limit(mut self, n: usize)
}
