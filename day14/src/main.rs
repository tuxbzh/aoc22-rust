use std::collections::BTreeSet;

use itertools::Itertools;

fn parse_input(input: &str) -> BTreeSet<(usize, usize)> {
    input
        .lines()
        .flat_map(|l| {
            l.split(" -> ")
                .map(|c| c.split(',').next_tuple::<(_, _)>().unwrap())
                .map(|(x, y)| (x.parse::<usize>().unwrap(), y.parse::<usize>().unwrap()))
                .tuple_windows::<(_, _)>()
                .flat_map(|((x1, y1), (x2, y2))| {
                    if x1 == x2 {
                        ((y1.min(y2))..=(y1.max(y2)))
                            .map(|y| (x1, y))
                            .collect::<Vec<_>>()
                    } else {
                        ((x1.min(x2))..=(x1.max(x2)))
                            .map(|x| (x, y1))
                            .collect::<Vec<_>>()
                    }
                })
        })
        .collect()
}

fn fall(input: &mut BTreeSet<(usize, usize)>) -> usize {
    let bottom = input.iter().max_by_key(|(_, y)| *y).unwrap().1;
    let mut res = 0;
    loop {
        let mut sand = (500, 0);
        'f: while sand.1 <= bottom {
            for x in [sand.0, sand.0 - 1, sand.0 + 1] {
                if !input.contains(&(x, sand.1 + 1)) {
                    sand = (x, sand.1 + 1);
                    continue 'f;
                }
            }

            input.insert(sand);
            res += 1;
            break;
        }
        if (sand.1 > bottom) || (sand.1 == 0) {
            return res;
        }
    }
}

fn part1(input: &BTreeSet<(usize, usize)>) -> usize {
    let mut input = input.clone();
    fall(&mut input)
}

fn part2(input: &BTreeSet<(usize, usize)>) -> usize {
    let mut input = input.clone();
    let bottom = input.iter().max_by_key(|(_, y)| *y).unwrap().1;

    for x in 0..1000 {
        input.insert((x, bottom + 2));
    }

    fall(&mut input)
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
