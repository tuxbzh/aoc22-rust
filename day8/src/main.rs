use std::{
    collections::{BTreeMap, BTreeSet},
    convert::Infallible,
    str::FromStr,
};

#[derive(Debug, Default)]
struct Puzzle {
    trees: BTreeMap<(usize, usize), u32>,
    x: usize,
    y: usize,
}

impl FromStr for Puzzle {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut res: Puzzle = Default::default();
        for (y, l) in s.lines().enumerate() {
            if l.is_empty() {
                break;
            }
            for (x, c) in l.chars().enumerate() {
                res.trees.insert((x, y), c.to_digit(10).unwrap());
                res.x = x;
            }
            res.y = y;
        }
        res.x += 1;
        res.y += 1;
        Ok(res)
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    let mut visible: BTreeSet<(usize, usize)> = BTreeSet::new();

    for x in 0..puzzle.x {
        let mut prev = 0;
        for y in 0..puzzle.y {
            if (y == 0) || (prev < *puzzle.trees.get(&(x, y)).unwrap()) {
                visible.insert((x, y));
                prev = *puzzle.trees.get(&(x, y)).unwrap();
            }
        }

        prev = 0;
        for y in (0..puzzle.y).rev() {
            if (y == puzzle.y - 1) || (prev < *puzzle.trees.get(&(x, y)).unwrap()) {
                visible.insert((x, y));
                prev = *puzzle.trees.get(&(x, y)).unwrap();
            }
        }
    }

    for y in 0..puzzle.y {
        let mut prev = 0;
        for x in 0..puzzle.x {
            if (x == 0) || (prev < *puzzle.trees.get(&(x, y)).unwrap()) {
                visible.insert((x, y));
                prev = *puzzle.trees.get(&(x, y)).unwrap();
            }
        }

        prev = 0;
        for x in (0..puzzle.x).rev() {
            if (x == puzzle.x - 1) || (prev < *puzzle.trees.get(&(x, y)).unwrap()) {
                visible.insert((x, y));
                prev = *puzzle.trees.get(&(x, y)).unwrap();
            }
        }
    }

    visible.len()
}

fn part2(puzzle: &Puzzle) -> usize {
    let mut max_score = 0;

    for x in 1..(puzzle.x - 1) {
        for y in 1..(puzzle.y - 1) {
            let h = *puzzle.trees.get(&(x, y)).unwrap();
            let mut top = 0;
            let mut down = 0;
            let mut left = 0;
            let mut right = 0;

            for yy in (0..y).rev() {
                let hh = *puzzle.trees.get(&(x, yy)).unwrap();
                top += 1;
                if hh >= h {
                    break;
                }
            }

            for yy in (y + 1)..puzzle.y {
                let hh = *puzzle.trees.get(&(x, yy)).unwrap();
                down += 1;
                if hh >= h {
                    break;
                }
            }

            for xx in (0..x).rev() {
                let hh = *puzzle.trees.get(&(xx, y)).unwrap();
                left += 1;
                if hh >= h {
                    break;
                }
            }

            for xx in (x + 1)..puzzle.x {
                let hh = *puzzle.trees.get(&(xx, y)).unwrap();
                right += 1;
                if hh >= h {
                    break;
                }
            }

            max_score = max_score.max(top * down * left * right);
        }
    }

    max_score
}

fn main() {
    let input = include_str!("../input").parse::<Puzzle>().unwrap();
    //let input = "30373\n25512\n65332\n33549\n35390\n"
    //    .parse::<Puzzle>()
    //    .unwrap();
    //dbg!(&input);
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
