use std::collections::BTreeSet;

fn solve(input: &str, len: usize) -> usize {
    let w = input.as_bytes().windows(len);
    for (i, ww) in w.enumerate() {
        let set = BTreeSet::from_iter(ww.iter().copied());
        if set.len() == len {
            return len + i;
        }
    }

    panic!()
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", solve(input, 4));
    println!("Part 2 = {}", solve(input, 14));
}
