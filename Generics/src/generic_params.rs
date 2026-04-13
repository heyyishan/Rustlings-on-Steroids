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
