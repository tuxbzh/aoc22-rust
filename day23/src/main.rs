use std::collections::{BTreeMap, BTreeSet};

#[derive(Copy, Clone)]
enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    fn next_pos(&self, (x, y): (isize, isize)) -> (isize, isize) {
        match self {
            Direction::North => (x, y - 1),
            Direction::South => (x, y + 1),
            Direction::East => (x + 1, y),
            Direction::West => (x - 1, y),
        }
    }
}

fn parse_input(input: &str) -> BTreeSet<(isize, isize)> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, l)| {
            l.chars()
                .enumerate()
                .filter_map(|(x, c)| (c == '#').then_some((x as isize, y as isize)))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn neighboors((x, y): (isize, isize), direction: Option<Direction>) -> Vec<(isize, isize)> {
    match direction {
        Some(Direction::North) => vec![(x - 1, y - 1), (x, y - 1), (x + 1, y - 1)],
        Some(Direction::South) => vec![(x - 1, y + 1), (x, y + 1), (x + 1, y + 1)],
        Some(Direction::East) => vec![(x + 1, y - 1), (x + 1, y), (x + 1, y + 1)],
        Some(Direction::West) => vec![(x - 1, y - 1), (x - 1, y), (x - 1, y + 1)],
        None => vec![
            (x - 1, y - 1),
            (x, y - 1),
            (x + 1, y - 1),
            (x - 1, y),
            (x + 1, y),
            (x - 1, y + 1),
            (x, y + 1),
            (x + 1, y + 1),
        ],
    }
}

fn move_elves(input: &BTreeSet<(isize, isize)>, cycle: usize) -> (BTreeSet<(isize, isize)>, bool) {
    let mut new_positions: BTreeMap<(isize, isize), (isize, isize)> = BTreeMap::new();
    let mut num_mvt = 0;

    let directions = match cycle % 4 {
        0 => vec![
            Direction::North,
            Direction::South,
            Direction::West,
            Direction::East,
        ],
        1 => vec![
            Direction::South,
            Direction::West,
            Direction::East,
            Direction::North,
        ],
        2 => vec![
            Direction::West,
            Direction::East,
            Direction::North,
            Direction::South,
        ],
        3 => vec![
            Direction::East,
            Direction::North,
            Direction::South,
            Direction::West,
        ],
        _ => unreachable!(),
    };

    // First half
    'elf: for elf_position in input {
        if neighboors(*elf_position, None)
            .iter()
            .all(|p| !input.contains(p))
        {
            // If no other Elves are in one of those eight positions, the Elf does not do anything during this round
            new_positions.insert(*elf_position, *elf_position);
            continue;
        }

        for dir in &directions {
            if neighboors(*elf_position, Some(*dir))
                .iter()
                .all(|p| !input.contains(p))
            {
                new_positions.insert(*elf_position, dir.next_pos(*elf_position));
                num_mvt += 1;
                continue 'elf;
            }
        }

        new_positions.insert(*elf_position, *elf_position);
    }

    // Second half
    let mut targets: BTreeSet<(isize, isize)> = BTreeSet::new();
    let mut occupied_targets: BTreeSet<(isize, isize)> = BTreeSet::new();

    for np in new_positions.values() {
        if !targets.insert(*np) {
            occupied_targets.insert(*np);
        }
    }

    for (pos, next_pos) in new_positions.iter_mut() {
        if occupied_targets.contains(next_pos) {
            *next_pos = *pos;
            num_mvt -= 1;
        }
    }

    (new_positions.values().copied().collect(), num_mvt != 0)
}

fn count_empty(input: &BTreeSet<(isize, isize)>) -> usize {
    let mut res = 0;

    let min_x = input.iter().map(|(x, _)| *x).min().unwrap();
    let max_x = input.iter().map(|(x, _)| *x).max().unwrap();
    let min_y = input.iter().map(|(_, y)| *y).min().unwrap();
    let max_y = input.iter().map(|(_, y)| *y).max().unwrap();

    for x in min_x..=max_x {
        for y in min_y..=max_y {
            if !input.contains(&(x, y)) {
                res += 1;
            }
        }
    }
    res
}

fn part1(input: &BTreeSet<(isize, isize)>) -> usize {
    let mut state = input.clone();
    for cycle in 0..10 {
        (state, _) = move_elves(&state, cycle);
    }

    count_empty(&state)
}

fn part2(input: &BTreeSet<(isize, isize)>) -> usize {
    let mut state = input.clone();
    let mut cycle = 0;
    loop {
        let (next_state, moved) = move_elves(&state, cycle);
        if !moved {
            return cycle + 1;
        }
        state = next_state;
        cycle += 1;
    }
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
