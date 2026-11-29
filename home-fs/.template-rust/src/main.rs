use std::cmp;

fn main() {
    let one = 1;
    let two = 2;

    println!("{:?} is greater than {:?}",
        cmp::max(one, two), cmp::min(one, two));
}
