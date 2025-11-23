use std::{collections::BTreeSet, iter};

fn parse_input(input: &str) -> Vec<char> {
    input
        .lines()
        .flat_map(|l| {
            let (d, n) = l.split_once(' ').unwrap();
            iter::repeat(d.chars().next().unwrap()).take(n.parse().unwrap())
        })
        .collect()
}

fn next_tail_pos(hx: i32, hy: i32, tx: i32, ty: i32) -> (i32, i32) {
    let (dx, dy) = (hx - tx, hy - ty);
    if (dx.abs() < 2) && (dy.abs() < 2) {
        return (tx, ty);
    }

    (tx + dx.signum(), ty + dy.signum())
}

fn part1(input: &[char]) -> usize {
    let (_, _, _, _, visited) = input.iter().fold(
        (0, 0, 0, 0, BTreeSet::new()),
        |(mut hx, mut hy, mut tx, mut ty, mut visited), d| {
            match *d {
                'L' => hx -= 1,
                'R' => hx += 1,
                'U' => hy += 1,
                'D' => hy -= 1,
                _ => panic!(),
            }
            (tx, ty) = next_tail_pos(hx, hy, tx, ty);
            visited.insert((tx, ty));
            (hx, hy, tx, ty, visited)
        },
    );

    visited.len()
}

fn part2(input: &[char]) -> usize {
    let (_, visited) = input.iter().fold(
        ([(0, 0); 10], BTreeSet::new()),
        |(mut nodes, mut visited), d| {
            match *d {
                'L' => nodes[0].0 -= 1,
                'R' => nodes[0].0 += 1,
                'U' => nodes[0].1 += 1,
                'D' => nodes[0].1 -= 1,
                _ => panic!(),
            }
            for i in 1..10 {
                let (nx, ny) =
                    next_tail_pos(nodes[i - 1].0, nodes[i - 1].1, nodes[i].0, nodes[i].1);
                nodes[i].0 = nx;
                nodes[i].1 = ny;
            }
            visited.insert(nodes[9]);
            (nodes, visited)
        },
    );

    visited.len()
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
