fn parse_input(input: &str) -> Vec<isize> {
    input.lines().map(|l| l.parse().unwrap()).collect()
}

fn part1(input: &[isize], mul: isize, times: usize) -> isize {
    let mut list = input
        .iter()
        .copied()
        .map(|i| i * mul)
        .enumerate()
        .collect::<Vec<_>>();

    for _ in 0..times {
        for val_idx in 0..list.len() {
            let mut val = 0;
            let mut pos = 0;

            for i in 0..list.len() {
                if list[i].0 == val_idx {
                    pos = i;
                    val = list[i].1;
                    break;
                }
            }

            list.remove(pos);

            let mut new_pos = ((pos as isize) + val).rem_euclid((list.len()) as isize);
            if new_pos == 0 {
                new_pos = list.len() as isize;
            }

            list.insert(new_pos as usize, (val_idx, val));
        }
    }

    let mut pos_zero = 0;
    for i in 0..list.len() {
        if list[i].1 == 0 {
            pos_zero = i;
            break;
        }
    }

    list[(pos_zero + 1000) % list.len()].1
        + list[(pos_zero + 2000) % list.len()].1
        + list[(pos_zero + 3000) % list.len()].1
}

#[test]
fn test() {
    let input = parse_input(include_str!("../input_test"));
    assert_eq!(part1(&input, 1, 1), 3);
    assert_eq!(part1(&input, 811589153, 10), 1623178306);
}

fn main() {
    let input = parse_input(include_str!("../input"));
    println!("Part 1 = {}", part1(&input, 1, 1));
    println!("Part 2 = {}", part1(&input, 811589153, 10));
}
