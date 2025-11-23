use std::ops::RangeInclusive;

trait ContainsRange {
    fn contains_range(&self, other: &Self) -> bool;
}

impl ContainsRange for RangeInclusive<u32> {
    fn contains_range(&self, other: &Self) -> bool {
        (self.start() <= other.start()) && (self.end() >= other.end())
    }
}

trait Overlaps {
    fn overlaps(&self, other: &Self) -> bool;
}

impl Overlaps for RangeInclusive<u32> {
    fn overlaps(&self, other: &Self) -> bool {
        ((self.start() <= other.start()) && (self.end() >= other.start()))
            || ((self.start() >= other.start()) && (self.start() <= other.end()))
    }
}

fn parse_input(input: &str) -> Vec<(RangeInclusive<u32>, RangeInclusive<u32>)> {
    input
        .lines()
        .map(|l| {
            let mut s = l.split(|c| c == '-' || c == ',');
            (
                RangeInclusive::new(
                    s.next().unwrap().parse::<u32>().unwrap(),
                    s.next().unwrap().parse::<u32>().unwrap(),
                ),
                RangeInclusive::new(
                    s.next().unwrap().parse::<u32>().unwrap(),
                    s.next().unwrap().parse::<u32>().unwrap(),
                ),
            )
        })
        .collect()
}

fn part1(input: &Vec<(RangeInclusive<u32>, RangeInclusive<u32>)>) -> usize {
    input
        .iter()
        .filter(|(l, r)| l.contains_range(r) || r.contains_range(l))
        .count()
}

fn part2(input: &Vec<(RangeInclusive<u32>, RangeInclusive<u32>)>) -> usize {
    input
        .iter()
        .filter(|(l, r)| l.overlaps(r) || r.overlaps(l))
        .count()
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
