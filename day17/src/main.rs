use std::collections::HashSet;

fn rock_content(rock_id: i32, current_pos: (usize, usize)) -> Vec<(usize, usize)> {
    match rock_id {
        0 => vec![
            current_pos,
            (current_pos.0 + 1, current_pos.1),
            (current_pos.0 + 2, current_pos.1),
            (current_pos.0 + 3, current_pos.1),
        ],
        1 => vec![
            (current_pos.0 + 1, current_pos.1),
            (current_pos.0, current_pos.1 + 1),
            (current_pos.0 + 1, current_pos.1 + 1),
            (current_pos.0 + 2, current_pos.1 + 1),
            (current_pos.0 + 1, current_pos.1 + 2),
        ],
        2 => vec![
            (current_pos.0, current_pos.1),
            (current_pos.0 + 1, current_pos.1),
            (current_pos.0 + 2, current_pos.1),
            (current_pos.0 + 2, current_pos.1 + 1),
            (current_pos.0 + 2, current_pos.1 + 2),
        ],
        3 => vec![
            current_pos,
            (current_pos.0, current_pos.1 + 1),
            (current_pos.0, current_pos.1 + 2),
            (current_pos.0, current_pos.1 + 3),
        ],
        4 => vec![
            current_pos,
            (current_pos.0 + 1, current_pos.1),
            (current_pos.0, current_pos.1 + 1),
            (current_pos.0 + 1, current_pos.1 + 1),
        ],
        _ => unreachable!(),
    }
}

fn can_move_left(
    rocks: &HashSet<(usize, usize)>,
    rock_id: i32,
    mut current_pos: (usize, usize),
) -> bool {
    if current_pos.0 == 1 {
        return false;
    }
    current_pos = (current_pos.0 - 1, current_pos.1);
    rock_content(rock_id, current_pos)
        .iter()
        .all(|p| !rocks.contains(p))
}

fn can_move_right(
    rocks: &HashSet<(usize, usize)>,
    rock_id: i32,
    mut current_pos: (usize, usize),
) -> bool {
    current_pos = (current_pos.0 + 1, current_pos.1);
    rock_content(rock_id, current_pos)
        .iter()
        .all(|p| !rocks.contains(p) && p.0 <= 7)
}

fn can_move_down(
    rocks: &HashSet<(usize, usize)>,
    rock_id: i32,
    mut current_pos: (usize, usize),
) -> bool {
    if current_pos.1 == 1 {
        return false;
    }
    current_pos = (current_pos.0, current_pos.1 - 1);
    rock_content(rock_id, current_pos)
        .iter()
        .all(|p| !rocks.contains(p))
}

fn part1(input: &str) -> usize {
    let mut jet = input.lines().next().unwrap().bytes().cycle();
    let mut rocks: HashSet<(usize, usize)> = HashSet::new();
    let mut next_rock = (0..5).into_iter().cycle();
    let mut highest_rock = 0;

    for _ in 0..2022 {
        let mut bottom_left = (3, highest_rock + 4);
        let rock_id = next_rock.next().unwrap();
        loop {
            match jet.next().unwrap() {
                b'<' => {
                    if can_move_left(&rocks, rock_id, bottom_left) {
                        bottom_left = (bottom_left.0 - 1, bottom_left.1);
                    }
                }
                b'>' => {
                    if can_move_right(&rocks, rock_id, bottom_left) {
                        bottom_left = (bottom_left.0 + 1, bottom_left.1);
                    }
                }
                _ => unreachable!(),
            }

            if can_move_down(&rocks, rock_id, bottom_left) {
                bottom_left = (bottom_left.0, bottom_left.1 - 1);
            } else {
                let content = rock_content(rock_id, bottom_left);
                highest_rock = highest_rock.max(content.iter().map(|(_, y)| *y).max().unwrap());
                rocks.extend(content);

                break;
            }
        }
    }

    highest_rock
}

fn part2(input: &str) -> usize {
    let jet = input.lines().next().unwrap().as_bytes();
    let mut jet_idx = 0;
    let mut jet_has_cycled = false;

    let mut rock_shape_id = 0;

    let mut terrain: HashSet<(usize, usize)> = HashSet::new();
    let mut highest_rock = 0;

    let mut rocks_num: usize = 0;

    let mut prev_cycle: Option<(usize, usize, i32)> = None;

    let mut height_to_add: usize = 0;

    loop {
        let mut bottom_left = (3, highest_rock + 4);

        if jet_has_cycled && (height_to_add == 0) {
            if let Some(c) = prev_cycle {
                let delta_cycle = rocks_num - c.0;
                let delta_height = highest_rock - c.1;
                assert_eq!(c.2, rock_shape_id);

                let cycle_to_skip = (1000000000000 - rocks_num) / delta_cycle;
                rocks_num += delta_cycle * cycle_to_skip;
                height_to_add = delta_height * cycle_to_skip;
            } else {
                prev_cycle = Some((rocks_num, highest_rock, rock_shape_id));
            }
        }

        jet_has_cycled = false;

        loop {
            let next_jet = jet[jet_idx];
            if jet_idx + 1 == jet.len() {
                jet_has_cycled = true;
            }
            jet_idx = (jet_idx + 1) % jet.len();

            match next_jet {
                b'<' => {
                    if can_move_left(&terrain, rock_shape_id, bottom_left) {
                        bottom_left = (bottom_left.0 - 1, bottom_left.1);
                    }
                }
                b'>' => {
                    if can_move_right(&terrain, rock_shape_id, bottom_left) {
                        bottom_left = (bottom_left.0 + 1, bottom_left.1);
                    }
                }
                _ => unreachable!(),
            }

            if can_move_down(&terrain, rock_shape_id, bottom_left) {
                bottom_left = (bottom_left.0, bottom_left.1 - 1);
            } else {
                let content = rock_content(rock_shape_id, bottom_left);
                highest_rock = highest_rock.max(content.iter().map(|(_, y)| *y).max().unwrap());
                terrain.extend(content);

                if rocks_num == 1000000000000 - 1 {
                    return highest_rock + height_to_add;
                }

                rocks_num += 1;
                rock_shape_id = (rock_shape_id + 1) % 5;

                break;
            }
        }
    }
}

fn main() {
    let input = include_str!("../input");
    println!("Part 1 = {}", part1(input));
    println!("Part 2 = {}", part2(input));
}
