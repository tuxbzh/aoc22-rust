use std::collections::BTreeMap;

use pathfinding::prelude::bfs;

#[derive(Debug, Default)]
struct Puzzle {
    initial_blizzard: Vec<(usize, usize, char)>,
    blizzard: BTreeMap<usize, Vec<(usize, usize)>>,
    max_x: usize, // Main part is in 1..=max_x
    max_y: usize, // Main part is in 1..=max_y
    start_pos: (usize, usize),
    end_pos: (usize, usize),
}

fn parse_input(input: &str) -> Puzzle {
    let mut puzzle: Puzzle = Default::default();

    for (y, l) in input.lines().enumerate() {
        for (x, c) in l.chars().enumerate() {
            if y == 0 {
                // First line
                if c == '.' {
                    puzzle.start_pos = (x, y);
                }
            } else {
                if l.starts_with("##") {
                    // Last line
                    if c == '.' {
                        puzzle.max_y = y - 1;
                        puzzle.end_pos = (x, y);
                    }
                } else {
                    if c == '<' || c == '>' || c == '^' || c == 'v' {
                        puzzle.initial_blizzard.push((x, y, c));
                    }
                    if c == '#' && x > 0 {
                        puzzle.max_x = x - 1;
                    }
                }
            }
        }
    }
    puzzle
}

impl Puzzle {
    fn compute_blizzard_positions(&mut self) {
        for t in 0..(self.max_x * self.max_y) {
            let mut b = vec![];
            for (xi, yi, d) in &self.initial_blizzard {
                match *d {
                    '>' => {
                        b.push((((*xi - 1 + t) % self.max_x) + 1, *yi));
                    }
                    'v' => {
                        b.push((*xi, ((*yi - 1 + t) % self.max_y) + 1));
                    }
                    '<' => {
                        let x = (*xi as isize - 1 - t as isize).rem_euclid(self.max_x as isize) + 1;
                        b.push((x as usize, *yi));
                    }
                    '^' => {
                        let y = (*yi as isize - 1 - t as isize).rem_euclid(self.max_y as isize) + 1;
                        b.push((*xi, y as usize));
                    }
                    _ => unreachable!(),
                }
            }
            self.blizzard.insert(t, b);
        }
    }

    fn successors(&self, (x, y, t): (usize, usize, usize)) -> Vec<(usize, usize, usize)> {
        let mut next = vec![(x, y, t + 1)];

        let blizzard = self
            .blizzard
            .get(&((t + 1) % (self.max_x * self.max_y)))
            .unwrap();

        if (x, y) == self.start_pos {
            next.push((x, y + 1, t + 1));
        } else if (x, y) == self.end_pos {
            next.push((x, y - 1, t + 1));
        } else {
            if x > 1 {
                next.push((x - 1, y, t + 1));
            }
            if x < self.max_x {
                next.push((x + 1, y, t + 1));
            }
            if y < self.max_y || x == self.end_pos.0 {
                next.push((x, y + 1, t + 1));
            }
            if y > 1 || x == self.start_pos.0 {
                next.push((x, y - 1, t + 1));
            }
        }

        next.retain(|(xn, yn, _)| !blizzard.contains(&(*xn, *yn)));
        next
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    let result = bfs(
        &(puzzle.start_pos.0, puzzle.start_pos.1, 0),
        |p| puzzle.successors(*p),
        |p| p.0 == puzzle.end_pos.0 && p.1 == puzzle.end_pos.1,
    )
    .unwrap();

    result.last().unwrap().2
}

fn part2(puzzle: &Puzzle) -> usize {
    let result1 = bfs(
        &(puzzle.start_pos.0, puzzle.start_pos.1, 0),
        |p| puzzle.successors(*p),
        |p| p.0 == puzzle.end_pos.0 && p.1 == puzzle.end_pos.1,
    )
    .unwrap()
    .last()
    .unwrap()
    .2;

    let result2 = bfs(
        &(puzzle.end_pos.0, puzzle.end_pos.1, result1),
        |p| puzzle.successors(*p),
        |p| p.0 == puzzle.start_pos.0 && p.1 == puzzle.start_pos.1,
    )
    .unwrap()
    .last()
    .unwrap()
    .2;

    bfs(
        &(puzzle.start_pos.0, puzzle.start_pos.1, result2),
        |p| puzzle.successors(*p),
        |p| p.0 == puzzle.end_pos.0 && p.1 == puzzle.end_pos.1,
    )
    .unwrap()
    .last()
    .unwrap()
    .2
}

#[test]
fn test() {
    let mut puzzle = parse_input(include_str!("../input_test"));
    puzzle.compute_blizzard_positions();
    assert_eq!(part1(&puzzle), 18);
    assert_eq!(part2(&puzzle), 54);
}

fn main() {
    let mut puzzle = parse_input(include_str!("../input"));
    puzzle.compute_blizzard_positions();
    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
