fn biggest<T: PartialOrd>(a: T, b: T) -> T {
    if a > b { a } else {b}
}


#[derive(Debug)]
struct Pair<A, B> {
    first: A,
    second: B,
}

impl<A, B> Pair<A,B> {
    fn new (first: A, second: B) -> Self {
        Pair {first, second}
    }
    fn swap(self) -> Pair<B, A> {
        Pair {
            first: self.second,
            second: self.first,
        }
    }
}

impl Pair<String, String> {
    fn concatenate(&self) -> String {
        format!("{} {}", self.first, self.second)
    }
}
}

impl<T: std::fmt::Display> Pair<T, T> {
    fn print_matching(&self) {
        println!("({}, {})", self.first, self.second);
    }
}

fn main() {
    println!("{}", biggest(42, 69));           // 69  nice 😏
    println!("{}", biggest(3.14, 2.71));       // 3.14
    println!("{}", biggest("alpha", "beta"));  // beta
    // The compiler generates THREE separate functions. Zero overhead. bussin 🔥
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
    // the compiler said: ratio + L + type mismatch let p = Pair::new("hello", 42);
    println!("{:?}", p);

    let swapped = p.swap();
    println!("{:?}", swapped); // Pair { first: 42, second: "hello" }

    let names = Pair::new(String::from("John"), String::from("Doe"));
    println!("{}", names.concatenate()); // "John Doe"
    names.print_matching(); // works because both are String (impl Display)

    let mixed = Pair::new("text", 42);
    // mixed.concatenate();    // ❌ COMPILE ERROR — only for Pair<String, String>
    // mixed.print_matching(); // ❌ COMPILE ERROR — types don't match
    // the compiler said: ratio + L + type mismatch 


