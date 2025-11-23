fn snafu_to_decimal(snafu: &str) -> isize {
    snafu.chars().fold(0, |acc, c| {
        acc * 5
            + match c {
                '2' => 2,
                '1' => 1,
                '0' => 0,
                '-' => -1,
                '=' => -2,
                _ => unreachable!(),
            }
    })
}

fn decimal_to_snafu(mut decimal: isize) -> String {
    let mut res = String::new();

    while decimal != 0 {
        let digit = decimal % 5;
        decimal = decimal / 5;

        match digit {
            0 => {
                res.insert(0, '0');
            }
            1 => {
                res.insert(0, '1');
            }
            2 => {
                res.insert(0, '2');
            }
            3 => {
                res.insert(0, '=');
                decimal += 1;
            }
            4 => {
                res.insert(0, '-');
                decimal += 1;
            }
            _ => unreachable!(),
        }
    }
    res
}

fn part1(input: &str) -> String {
    let s: isize = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| snafu_to_decimal(l))
        .sum();
    decimal_to_snafu(s)
}

fn main() {
    println!("Part 1 = {}", part1(include_str!("../input")));
}
