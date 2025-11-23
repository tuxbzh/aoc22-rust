use std::collections::HashSet;

use regex::Regex;

#[derive(Debug)]
struct Sensor {
    pos: (i64, i64),
    closest_beacon: (i64, i64),
}

fn manhattan_distance(l: (i64, i64), r: (i64, i64)) -> i64 {
    (l.0 - r.0).abs() + (l.1 - r.1).abs()
}

fn union(l: (i64, i64), r: (i64, i64)) -> (i64, i64) {
    (l.0.min(r.0), l.1.max(r.1))
}

fn intersect(l: (i64, i64), r: (i64, i64)) -> bool {
    ((l.0 <= r.0) && (l.1 >= r.0))
        || ((l.0 <= r.1) && (l.1 >= r.1))
        || ((l.0 >= r.0) && (l.1 <= r.1))
}

fn merge_range(ranges: &mut Vec<(i64, i64)>, new_range: (i64, i64)) {
    let range_idx = ranges
        .iter()
        .enumerate()
        .find(|(_, r)| intersect(**r, new_range));

    if range_idx.is_none() {
        ranges.push(new_range);
        return;
    }

    let conflict_range = ranges.swap_remove(range_idx.unwrap().0);
    let new_range = union(new_range, conflict_range);

    merge_range(ranges, new_range);
}

fn parse_input(input: &str) -> Vec<Sensor> {
    let re =
        Regex::new(r"Sensor at x=(-?\d+), y=(-?\d+): closest beacon is at x=(-?\d+), y=(-?\d+)")
            .unwrap();
    re.captures_iter(input)
        .map(|c| Sensor {
            pos: (c[1].parse().unwrap(), c[2].parse().unwrap()),
            closest_beacon: (c[3].parse().unwrap(), c[4].parse().unwrap()),
        })
        .collect()
}

fn impossible_ranges(sensors: &[Sensor], row: i64) -> Vec<(i64, i64)> {
    let mut impossible_ranges = Vec::new();

    for s in sensors {
        let closest_beacon_distance = manhattan_distance(s.pos, s.closest_beacon);
        let proj = (s.pos.0, row);
        if manhattan_distance(proj, s.pos) >= closest_beacon_distance {
            continue;
        }
        let delta = closest_beacon_distance - manhattan_distance(proj, s.pos);
        merge_range(&mut impossible_ranges, (s.pos.0 - delta, s.pos.0 + delta));
    }

    impossible_ranges
}

fn part1(sensors: &[Sensor], row: i64) -> i64 {
    let impossible_ranges = impossible_ranges(sensors, row);

    impossible_ranges
        .iter()
        .map(|(x, y)| *y - *x + 1)
        .sum::<i64>()
        - sensors
            .iter()
            .map(|s| s.closest_beacon)
            .filter(|b| b.1 == row)
            .collect::<HashSet<_>>()
            .len() as i64
}

fn part2(sensors: &[Sensor], max_coord: i64) -> i64 {
    for y in 0..=max_coord {
        let impossible_ranges = impossible_ranges(sensors, y);

        let range = impossible_ranges
            .iter()
            .find(|r| intersect(**r, (0, max_coord)))
            .unwrap();

        if range.1 < max_coord {
            return (range.1 + 1) * 4000000 + y;
        }
    }
    panic!();
}

fn main() {
    let sensors = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&sensors, 2000000));
    println!("Part 2 = {}", part2(&sensors, 4000000));
}
