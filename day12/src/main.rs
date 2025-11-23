use pathfinding::prelude::dijkstra;

#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Pos(usize, usize);

impl Pos {
    fn successors(&self, puzzle: &Puzzle) -> Vec<(Pos, usize)> {
        let &Pos(x, y) = self;
        let current_h = puzzle.map[y][x];
        let mut neighbor = Vec::new();

        if x > 0 {
            neighbor.push(Pos(x - 1, y));
        }
        if y > 0 {
            neighbor.push(Pos(x, y - 1));
        }
        if y < puzzle.map.len() - 1 {
            neighbor.push(Pos(x, y + 1));
        }

        if x < puzzle.map[y].len() - 1 {
            neighbor.push(Pos(x + 1, y));
        }

        let res = neighbor.into_iter().filter(|p| puzzle.map[p.1][p.0] - 1 <= current_h).map(|p| (p, 1)).collect();
        res
    }

    fn successors2(&self, puzzle: &Puzzle) -> Vec<(Pos, usize)> {
        let &Pos(x, y) = self;
        let current_h = puzzle.map[y][x];
        let mut neighbor = Vec::new();

        if x > 0 {
            neighbor.push(Pos(x - 1, y));
        }
        if y > 0 {
            neighbor.push(Pos(x, y - 1));
        }
        if y < puzzle.map.len() - 1 {
            neighbor.push(Pos(x, y + 1));
        }

        if x < puzzle.map[y].len() - 1 {
            neighbor.push(Pos(x + 1, y));
        }

        let res = neighbor.into_iter().filter(|p| puzzle.map[p.1][p.0] + 1 >= current_h).map(|p| (p, 1)).collect();
        res
    }
}

struct Puzzle {
    map: Vec<Vec<u8>>,
    start: Pos,
    end: Pos,
}

fn parse_input(input: &str) -> Puzzle {
    let mut map: Vec<Vec<u8>> = input.lines().map(|l| l.bytes().collect()).collect();

    let mut start = None;
    let mut end = None;
    for y in 0..map.len() {
        for x in 0..map[y].len() {
            if map[y][x] == b'S' {
                start = Some(Pos(x, y));
                map[y][x] = b'a';
            }

            if map[y][x] == b'E' {
                end = Some(Pos(x, y));
                map[y][x] = b'z';
            }
        }
    }

    Puzzle { map, start: start.unwrap(), end: end.unwrap() }
}

fn part1(input: &Puzzle) -> usize {
    let result = dijkstra(&input.start, |p| p.successors(input), |p| *p == input.end);

    result.unwrap().1
}

fn part2(input: &Puzzle) -> usize {
    let result = dijkstra(&input.end, |p| p.successors2(input), |p| input.map[p.1][p.0] == b'a');

    result.unwrap().1
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input));
    println!("Part 2 = {}", part2(&input));
}
