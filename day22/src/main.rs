use std::collections::BTreeMap;

use regex::Regex;

#[derive(Debug, Default)]
struct Puzzle {
    map: BTreeMap<(usize, usize), char>,
    instructions: String,
}

fn parse_input(input: &str) -> Puzzle {
    let mut puzzle: Puzzle = Default::default();

    let mut sp = input.split("\n\n");

    puzzle.map = sp
        .next()
        .unwrap()
        .lines()
        .enumerate()
        .flat_map(|(i, l)| {
            l.chars()
                .enumerate()
                .filter_map(|(j, c)| (c != ' ').then_some(((j + 1, i + 1), c)))
                .collect::<Vec<_>>()
        })
        .collect();

    puzzle.instructions = sp.next().unwrap().trim_end().to_owned();

    puzzle
}

fn find_starting_pos(puzzle: &Puzzle) -> (usize, usize) {
    puzzle
        .map
        .keys()
        .filter(|(_, j)| *j == 1)
        .min_by_key(|(i, _)| *i)
        .unwrap()
        .clone()
}

fn next_pos(puzzle: &Puzzle, pos: (usize, usize), orientation: char) -> Option<(usize, usize)> {
    let mut next_pos = pos;

    if orientation == '>' {
        next_pos = (pos.0 + 1, pos.1);
        if !puzzle.map.contains_key(&next_pos) {
            next_pos = puzzle
                .map
                .keys()
                .filter(|(_, j)| *j == pos.1)
                .min_by_key(|(i, _)| *i)
                .unwrap()
                .clone()
        }
    }

    if orientation == '<' {
        next_pos = (pos.0 - 1, pos.1);
        if !puzzle.map.contains_key(&next_pos) {
            next_pos = puzzle
                .map
                .keys()
                .filter(|(_, j)| *j == pos.1)
                .max_by_key(|(i, _)| *i)
                .unwrap()
                .clone()
        }
    }

    if orientation == 'v' {
        next_pos = (pos.0, pos.1 + 1);
        if !puzzle.map.contains_key(&next_pos) {
            next_pos = puzzle
                .map
                .keys()
                .filter(|(i, _)| *i == pos.0)
                .min_by_key(|(_, j)| *j)
                .unwrap()
                .clone()
        }
    }

    if orientation == '^' {
        next_pos = (pos.0, pos.1 - 1);
        if !puzzle.map.contains_key(&next_pos) {
            next_pos = puzzle
                .map
                .keys()
                .filter(|(i, _)| *i == pos.0)
                .max_by_key(|(_, j)| *j)
                .unwrap()
                .clone()
        }
    }

    let c = puzzle.map.get(&next_pos).unwrap();
    if *c == '.' {
        return Some(next_pos);
    }
    if *c == '#' {
        return None;
    }

    unreachable!()
}

fn part1(puzzle: &Puzzle) -> usize {
    let mut pos = find_starting_pos(puzzle);
    let mut orientation = '>';

    let re = Regex::new(r"(\d+)([LR]?)").unwrap();

    for cap in re.captures_iter(&puzzle.instructions) {
        let mvt = cap[1].parse::<usize>().unwrap();

        for _ in 0..mvt {
            if let Some(next_pos) = next_pos(puzzle, pos, orientation) {
                pos = next_pos;
            } else {
                break;
            }
        }

        let mut dir = cap[2].chars();
        if let Some(d) = dir.next() {
            orientation = match (orientation, d) {
                ('>', 'L') => '^',
                ('>', 'R') => 'v',
                ('^', 'L') => '<',
                ('^', 'R') => '>',
                ('<', 'L') => 'v',
                ('<', 'R') => '^',
                ('v', 'L') => '>',
                ('v', 'R') => '<',
                _ => unreachable!(),
            }
        }
    }

    pos.1 * 1000
        + pos.0 * 4
        + match orientation {
            '>' => 0,
            'v' => 1,
            '<' => 2,
            '^' => 3,
            _ => unreachable!(),
        }
}

fn next_pos2(
    puzzle: &Puzzle,
    pos: (usize, usize),
    orientation: char,
) -> Option<((usize, usize), char)> {
    let mut next_pos = pos;
    let mut next_orientation = orientation;

    if pos.0 >= 51 && pos.0 <= 100 && pos.1 >= 1 && pos.1 <= 50 {
        // 1
        if orientation == '>' {
            next_pos = (pos.0 + 1, pos.1);
        }
        if orientation == '<' {
            if pos.0 == 51 {
                // Go to 5
                next_pos = (1, 151 - pos.1);
                next_orientation = '>';
            } else {
                next_pos = (pos.0 - 1, pos.1);
            }
        }
        if orientation == '^' {
            if pos.1 == 1 {
                // Go to 6
                next_pos = (1, 150 + pos.0 - 50);
                next_orientation = '>';
            } else {
                next_pos = (pos.0, pos.1 - 1);
            }
        }
        if orientation == 'v' {
            next_pos = (pos.0, pos.1 + 1);
        }
    }

    if pos.0 >= 101 && pos.1 >= 1 && pos.1 <= 50 {
        // 2
        if orientation == '>' {
            if pos.0 == 150 {
                // Go to 4
                next_pos = (100, 151 - pos.1);
                next_orientation = '<';
            } else {
                next_pos = (pos.0 + 1, pos.1);
            }
        }
        if orientation == '<' {
            next_pos = (pos.0 - 1, pos.1);
        }
        if orientation == '^' {
            if pos.1 == 1 {
                // Go to 6
                next_pos = (pos.0 - 100, 200);
                next_orientation = '^';
            } else {
                next_pos = (pos.0, pos.1 - 1);
            }
        }
        if orientation == 'v' {
            if pos.1 == 50 {
                // Go to 3
                next_pos = (100, 50 + pos.0 - 100);
                next_orientation = '<';
            } else {
                next_pos = (pos.0, pos.1 + 1);
            }
        }
    }

    if pos.0 >= 51 && pos.0 <= 100 && pos.1 >= 51 && pos.1 <= 100 {
        // 3
        if orientation == '>' {
            if pos.0 == 100 {
                // Go to 2
                next_pos = (100 + pos.1 - 50, 50);
                next_orientation = '^';
            } else {
                next_pos = (pos.0 + 1, pos.1);
            }
        }
        if orientation == '<' {
            if pos.0 == 51 {
                // Go to 5
                next_pos = (pos.1 - 50, 101);
                next_orientation = 'v';
            } else {
                next_pos = (pos.0 - 1, pos.1);
            }
        }
        if orientation == '^' {
            next_pos = (pos.0, pos.1 - 1);
        }
        if orientation == 'v' {
            next_pos = (pos.0, pos.1 + 1);
        }
    }

    if pos.0 >= 51 && pos.0 <= 100 && pos.1 >= 101 && pos.1 <= 150 {
        // 4
        if orientation == '>' {
            if pos.0 == 100 {
                // Go to 2
                next_pos = (150, 51 - (pos.1 - 100));
                next_orientation = '<';
            } else {
                next_pos = (pos.0 + 1, pos.1);
            }
        }
        if orientation == '<' {
            next_pos = (pos.0 - 1, pos.1);
        }
        if orientation == '^' {
            next_pos = (pos.0, pos.1 - 1);
        }
        if orientation == 'v' {
            if pos.1 == 150 {
                // Go to 6
                next_pos = (50, 150 + pos.0 - 50);
                next_orientation = '<';
            } else {
                next_pos = (pos.0, pos.1 + 1);
            }
        }
    }

    if pos.0 <= 50 && pos.1 >= 101 && pos.1 <= 150 {
        // 5
        if orientation == '>' {
            next_pos = (pos.0 + 1, pos.1);
        }
        if orientation == '<' {
            if pos.0 == 1 {
                // 1
                next_pos = (51, 51 - (pos.1 - 100));
                next_orientation = '>';
            } else {
                next_pos = (pos.0 - 1, pos.1);
            }
        }
        if orientation == '^' {
            if pos.1 == 101 {
                // 3
                next_pos = (51, 50 + pos.0);
                next_orientation = '>';
            } else {
                next_pos = (pos.0, pos.1 - 1);
            }
        }
        if orientation == 'v' {
            next_pos = (pos.0, pos.1 + 1);
        }
    }

    if pos.0 <= 50 && pos.1 >= 151 && pos.1 <= 200 {
        // 6
        if orientation == '>' {
            if pos.0 == 50 {
                //4
                next_pos = (50 + pos.1 - 150, 150);
                next_orientation = '^';
            } else {
                next_pos = (pos.0 + 1, pos.1);
            }
        }
        if orientation == '<' {
            if pos.0 == 1 {
                // 1
                next_pos = (50 + pos.1 - 150, 1);
                next_orientation = 'v';
            } else {
                next_pos = (pos.0 - 1, pos.1);
            }
        }
        if orientation == '^' {
            next_pos = (pos.0, pos.1 - 1);
        }
        if orientation == 'v' {
            if pos.1 == 200 {
                // 2
                next_pos = (100 + pos.0, 1);
                next_orientation = 'v';
            } else {
                next_pos = (pos.0, pos.1 + 1);
            }
        }
    }

    let c = puzzle.map.get(&next_pos).unwrap();
    if *c == '.' {
        return Some((next_pos, next_orientation));
    }
    if *c == '#' {
        return None;
    }

    unreachable!()
}

fn part2(puzzle: &Puzzle) -> usize {
    let mut pos = find_starting_pos(puzzle);
    let mut orientation = '>';

    let re = Regex::new(r"(\d+)([LR]?)").unwrap();

    for cap in re.captures_iter(&puzzle.instructions) {
        let mvt = cap[1].parse::<usize>().unwrap();

        for _ in 0..mvt {
            if let Some((next_pos, or)) = next_pos2(puzzle, pos, orientation) {
                pos = next_pos;
                orientation = or;
            } else {
                break;
            }
        }

        let mut dir = cap[2].chars();
        if let Some(d) = dir.next() {
            orientation = match (orientation, d) {
                ('>', 'L') => '^',
                ('>', 'R') => 'v',
                ('^', 'L') => '<',
                ('^', 'R') => '>',
                ('<', 'L') => 'v',
                ('<', 'R') => '^',
                ('v', 'L') => '>',
                ('v', 'R') => '<',
                _ => unreachable!(),
            }
        }
    }

    pos.1 * 1000
        + pos.0 * 4
        + match orientation {
            '>' => 0,
            'v' => 1,
            '<' => 2,
            '^' => 3,
            _ => unreachable!(),
        }
}

#[test]
fn test() {
    let puzzle = parse_input(include_str!("../input_test"));
    assert_eq!(part1(&puzzle), 6032);
}

fn main() {
    let puzzle = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
