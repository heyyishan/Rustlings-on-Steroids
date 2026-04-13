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

fn main() {
    let arr = [1,2,3,4,5];
    let slice: &[i32] = &arr[1..3];
    
    let mut x = 100;
    let r1 = &x;
    let r2 = &x;
    println!("Both fine: {} {}", r1, r2);
    // r1 and r2 are no longer used after this point, so their borrows end.
    let m = &mut x;
    *m += 50;
    println!("Mutated: {}", m); // 150

    // This is the big difference from C — this is a COMPILE ERROR:
    // let oops = &score;  // can't borrow immutably while `m` is alive
    // println!("{} {}", m, oops);
}
