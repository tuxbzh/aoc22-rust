use std::collections::BTreeSet;

use itertools::Itertools;

fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(|s| {
            let (l, r) = s.split_at(s.len() / 2);
            let l = l.bytes().collect::<BTreeSet<u8>>();
            let r = r.bytes().collect::<BTreeSet<u8>>();
            let c = l.intersection(&r).next().unwrap();
            if *c <= 90 {
                (*c - 38) as u32
            } else {
                (*c - 96) as u32
            }
        })
        .sum()
}

fn part2(input: &str) -> u32 {
    input
        .lines()
        .map(|s| s.bytes().collect::<BTreeSet<u8>>())
        .tuples::<(_, _, _)>()
        .into_iter()
        .map(|g| {
            let a = g.0.intersection(&g.1).copied().collect::<BTreeSet<u8>>();
            let b = a.intersection(&g.2).next().unwrap();
            if *b <= 90 {
                (*b - 38) as u32
            } else {
                (*b - 96) as u32
            }
        })
        .sum()
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", part1(input));
    println!("Part 2 = {}", part2(input));
}
