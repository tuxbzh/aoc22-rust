use std::{convert::Infallible, str::FromStr};

struct Round {
    o: char,
    p: char,
}

impl FromStr for Round {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut i = s.chars();
        let o = i.next().unwrap();
        i.next().unwrap();
        let p = i.next().unwrap();
        Ok(Round { o, p })
    }
}

impl Round {
    fn score(&self) -> u32 {
        let shape = match self.p {
            'X' => 1,
            'Y' => 2,
            'Z' => 3,
            _ => unreachable!(),
        };
        let res = match (self.o, self.p) {
            ('A', 'X') => 3,
            ('A', 'Y') => 6,
            ('A', 'Z') => 0,
            ('B', 'X') => 0,
            ('B', 'Y') => 3,
            ('B', 'Z') => 6,
            ('C', 'X') => 6,
            ('C', 'Y') => 0,
            ('C', 'Z') => 3,
            _ => unreachable!(),
        };
        shape + res
    }

    fn score2(&self) -> u32 {
        let res = match self.p {
            'X' => 0,
            'Y' => 3,
            'Z' => 6,
            _ => unreachable!(),
        };
        let shape = match (self.o, self.p) {
            ('A', 'X') => 3,
            ('A', 'Y') => 1,
            ('A', 'Z') => 2,
            ('B', 'X') => 1,
            ('B', 'Y') => 2,
            ('B', 'Z') => 3,
            ('C', 'X') => 2,
            ('C', 'Y') => 3,
            ('C', 'Z') => 1,
            _ => unreachable!(),
        };
        shape + res
    }
}

fn parse_input(input: &str) -> Vec<Round> {
    input.lines().map(|l| l.parse::<Round>().unwrap()).collect()
}

fn part1(rounds: &[Round]) -> u32 {
    rounds.iter().map(|r| r.score()).sum()
}

fn part2(rounds: &[Round]) -> u32 {
    rounds.iter().map(|r| r.score2()).sum()
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
