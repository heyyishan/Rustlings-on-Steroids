enum MyOption<T> {
    Some(T),
    None,
}
// Result<T, E> is literally just:
enum MyResult<T, E> {
    Ok(T),
    Err(E),
}
enum Tree<T> {
    Leaf(T),
    Branch {
        left: Box<Tree<T>>,
        right: Box<Tree<T>>,
    },
}

impl<T> Tree<T> where T: std::fmt::Debug + Copy + std::iter::Sum {
    fn sum_leaves(&self) -> T {
        match self {
            Tree::Leaf(val) => *val,
            Tree::Branch {left, right} => {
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
