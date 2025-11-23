use std::{convert::Infallible, str::FromStr};

#[derive(Debug)]
enum Instruction {
    Noop,
    Addx(i32),
}

impl FromStr for Instruction {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "noop" {
            return Ok(Instruction::Noop);
        }
        if let Some(v) = s.strip_prefix("addx ") {
            return Ok(Instruction::Addx(v.parse().unwrap()));
        }
        panic!()
    }
}

fn parse_input(input: &str) -> Vec<Instruction> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

fn part1(input: &[Instruction]) -> i32 {
    let mut x = 1;
    let mut next_x = 1;
    let mut next_event = 1;
    let mut res = 0;
    let mut cycle = 0;
    let mut instructions = input.iter();

    loop {
        cycle += 1;

        if cycle == next_event {
            x = next_x;
            match instructions.next() {
                Some(Instruction::Noop) => {
                    next_x = x;
                    next_event = cycle + 1;
                }
                Some(Instruction::Addx(v)) => {
                    next_x = x + v;
                    next_event = cycle + 2;
                }
                None => break,
            }
        }

        if (cycle - 20) % 40 == 0 {
            res += cycle * x;
        }

        let pos = (cycle - 1) % 40;
        if (x - pos).abs() <= 1 {
            print!("#");
        } else {
            print!(".");
        }
        if cycle % 40 == 0 {
            println!();
        }
    }

    res
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
}
