use std::{cmp::Ordering, iter::Peekable, str::Chars};

#[derive(Debug, Clone)]
enum Item {
    List(Vec<Item>),
    Integer(u32),
}

impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        self.partial_cmp(other).unwrap() == Ordering::Equal
    }
}

impl PartialOrd for Item {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Item::Integer(l), Item::Integer(r)) => l.partial_cmp(r),
            (Item::List(l), Item::List(r)) => l.partial_cmp(r),
            (Item::Integer(l), Item::List(r)) => vec![Item::Integer(*l)].partial_cmp(r),
            (Item::List(l), Item::Integer(r)) => l.partial_cmp(&vec![Item::Integer(*r)]),
        }
    }
}

impl Ord for Item {
    fn cmp(&self, other: &Self) -> Ordering {
        self.partial_cmp(other).unwrap()
    }
}

impl Eq for Item { }

fn parse_item(c: &mut Peekable<Chars>) -> Item {
    let f = c.next().unwrap();
    let mut num = vec![];

    if f == '[' {
        let mut items = vec![];

        loop {
            if matches!(c.peek(), Some(']')) {
                c.next();
                return Item::List(items);
            }
            items.push(parse_item(c));
            if matches!(c.peek(), Some(',')) {
                c.next();
            }
        }
    }
    if f.is_ascii_digit() {
        num.push(f);
        while matches!(c.peek(), Some(c) if c.is_ascii_digit()) {
            num.push(c.next().unwrap());
        }
        return Item::Integer(num.iter().collect::<String>().parse::<u32>().unwrap());
    }

    panic!()
}

fn parse_input(input: &str) -> Vec<Item> {
    input.lines().filter(|l| !l.is_empty()).map(|l| parse_item(&mut l.chars().peekable())).collect()
}

fn part1(input: &[Item]) -> usize {
    input.chunks(2).enumerate().filter_map(|(i, c)| (c[0] < c[1]).then_some(i + 1)).sum()
}

fn part2(input: &[Item]) -> usize {
    let mut packets = input.to_owned();
    let two = Item::List(vec![Item::List(vec![Item::Integer(2)])]);
    let six = Item::List(vec![Item::List(vec![Item::Integer(6)])]);
    packets.push(two.clone());
    packets.push(six.clone());
    packets.sort_unstable();
    packets.iter().enumerate().filter_map(|(i, p)| (p.eq(&two) || p.eq(&six)).then_some(i + 1)).product()
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
