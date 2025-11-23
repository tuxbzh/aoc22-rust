fn parse_input(input: &str) -> Vec<Vec<u32>> {
    input.split("\n\n").map(|c| c.lines().map(|l| l.parse::<u32>().unwrap()).collect()).collect()
}

fn part1(input: &Vec<Vec<u32>>) -> u32 {
    input.iter().map(|e| e.iter().sum()).max().unwrap()
}

fn part2(input: &Vec<Vec<u32>>) -> u32 {
    let mut sums = input.iter().map(|e| e.iter().sum::<u32>()).collect::<Vec<_>>();
    sums.sort_unstable();
    sums[sums.len() - 1] + sums[sums.len() - 2] + sums[sums.len() - 3]
}

fn main() {
    let input = include_str!("../input");
    let input = parse_input(input);
    let part1 = part1(&input);
    println!("Part 1 = {part1}");
    let part2 = part2(&input);
    println!("Part 2 = {part2}");
}
