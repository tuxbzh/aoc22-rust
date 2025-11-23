use std::{collections::VecDeque, convert::Infallible, str::FromStr};

#[derive(Debug, Clone)]
enum Operation {
    Mul(u64),
    Add(u64),
    Square,
}

impl FromStr for Operation {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "old * old" {
            return Ok(Operation::Square);
        }
        if let Some(v) = s.strip_prefix("old * ") {
            return Ok(Operation::Mul(v.parse().unwrap()));
        }
        if let Some(v) = s.strip_prefix("old + ") {
            return Ok(Operation::Add(v.parse().unwrap()));
        }
        panic!()
    }
}

impl Operation {
    fn apply(&self, old: u64) -> u64 {
        match self {
            Operation::Mul(v) => old * v,
            Operation::Add(v) => old + v,
            Operation::Square => old * old,
        }
    }

    fn apply_mod(&self, old: u64, m: u64) -> u64 {
        match self {
            Operation::Mul(v) => (old * v) % m,
            Operation::Add(v) => (old + v) % m,
            Operation::Square => (old * old) % m,
        }
    }
}

#[derive(Debug, Clone)]
struct Monkey {
    items: VecDeque<u64>,
    operation: Operation,
    test: (u64, usize, usize),
    inspect: usize,
}

impl FromStr for Monkey {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut items = None;
        let mut operation = None;
        let mut test_cond = None;
        let mut test_true = None;
        let mut test_false = None;

        for l in s.lines() {
            if let Some(v) = l.strip_prefix("  Starting items: ") {
                items = Some(v.split(", ").map(|i| i.parse().unwrap()).collect());
            }
            if let Some(v) = l.strip_prefix("  Operation: new = ") {
                operation = Some(v.parse().unwrap());
            }
            if let Some(v) = l.strip_prefix("  Test: divisible by ") {
                test_cond = Some(v.parse().unwrap());
            }
            if let Some(v) = l.strip_prefix("    If true: throw to monkey ") {
                test_true = Some(v.parse().unwrap());
            }
            if let Some(v) = l.strip_prefix("    If false: throw to monkey ") {
                test_false = Some(v.parse().unwrap());
            }
        }
        Ok(Monkey {
            items: items.unwrap(),
            operation: operation.unwrap(),
            test: (test_cond.unwrap(), test_true.unwrap(), test_false.unwrap()),
            inspect: 0,
        })
    }
}

fn parse_input(s: &str) -> Vec<Monkey> {
    s.split("\n\n").map(|m| m.parse().unwrap()).collect()
}

fn part1(monkeys: &[Monkey]) -> usize {
    let mut monkeys = monkeys.to_owned();
    for _round in 0..20 {
        for monkey_idx in 0..monkeys.len() {
            while let Some(mut item) = monkeys[monkey_idx].items.pop_front() {
                item = monkeys[monkey_idx].operation.apply(item) / 3;
                let dest_monkey = if item % monkeys[monkey_idx].test.0 == 0 {
                    monkeys[monkey_idx].test.1
                } else {
                    monkeys[monkey_idx].test.2
                };
                monkeys[dest_monkey].items.push_back(item);
                monkeys[monkey_idx].inspect += 1;
            }
        }
    }
    monkeys.sort_unstable_by_key(|m| m.inspect);
    monkeys.reverse();
    monkeys[0].inspect * monkeys[1].inspect
}

fn part2(monkeys: &[Monkey]) -> usize {
    let mut monkeys = monkeys.to_owned();
    let modulo: u64 = monkeys.iter().map(|m| m.test.0).product();
    for _round in 0..10000 {
        for monkey_idx in 0..monkeys.len() {
            while let Some(mut item) = monkeys[monkey_idx].items.pop_front() {
                item = monkeys[monkey_idx].operation.apply_mod(item, modulo);
                let dest_monkey = if item % monkeys[monkey_idx].test.0 == 0 {
                    monkeys[monkey_idx].test.1
                } else {
                    monkeys[monkey_idx].test.2
                };
                monkeys[dest_monkey].items.push_back(item);
                monkeys[monkey_idx].inspect += 1;
            }
        }
    }
    monkeys.sort_unstable_by_key(|m| m.inspect);
    monkeys.reverse();
    monkeys[0].inspect * monkeys[1].inspect
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
