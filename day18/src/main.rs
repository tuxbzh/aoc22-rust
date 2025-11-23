use std::collections::HashSet;

fn parse_input(input: &str) -> HashSet<(i32, i32, i32)> {
    input
        .lines()
        .map(|l| {
            let mut i = l.split(',');
            (
                i.next().unwrap().parse::<i32>().unwrap(),
                i.next().unwrap().parse::<i32>().unwrap(),
                i.next().unwrap().parse::<i32>().unwrap(),
            )
        })
        .collect()
}

fn neighboors((x, y, z): (i32, i32, i32)) -> Vec<(i32, i32, i32)> {
    vec![
        (x - 1, y, z),
        (x + 1, y, z),
        (x, y - 1, z),
        (x, y + 1, z),
        (x, y, z - 1),
        (x, y, z + 1),
    ]
}

fn part1(input: &HashSet<(i32, i32, i32)>) -> usize {
    input
        .iter()
        .map(|c| {
            neighboors(*c)
                .iter()
                .filter(|n| !input.contains(*n))
                .count()
        })
        .sum()
}

fn part2(input: &HashSet<(i32, i32, i32)>) -> usize {
    let mut min_x = 0;
    let mut max_x = 0;
    let mut min_y = 0;
    let mut max_y = 0;
    let mut min_z = 0;
    let mut max_z = 0;

    input.iter().for_each(|(x, y, z)| {
        min_x = min_x.min(*x);
        max_x = max_x.max(*x);
        min_y = min_y.min(*y);
        max_y = max_y.max(*y);
        min_z = min_z.min(*z);
        max_z = max_z.max(*z);
    });

    min_x -= 1;
    min_y -= 1;
    min_z -= 1;
    max_x += 1;
    max_y += 1;
    max_z += 1;

    let mut outside: HashSet<(i32, i32, i32)> = HashSet::new();
    let mut to_explore: Vec<(i32, i32, i32)> = vec![(min_x, min_z, min_z)];

    while let Some((x, y, z)) = to_explore.pop() {
        if (x >= min_x)
            && (x <= max_x)
            && (y >= min_y)
            && (y <= max_y)
            && (z >= min_z)
            && (z <= max_z)
        {
            if outside.insert((x, y, z)) {
                to_explore.extend(neighboors((x, y, z)).iter().filter(|c| !input.contains(*c)));
            }
        }
    }

    input
        .iter()
        .map(|c| {
            neighboors(*c)
                .iter()
                .filter(|n| !input.contains(*n))
                .filter(|n| outside.contains(*n))
                .count()
        })
        .sum()
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
