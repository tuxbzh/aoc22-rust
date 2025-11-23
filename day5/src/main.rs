use std::{str::FromStr, convert::Infallible};

#[derive(Debug, Clone, Default)]
struct State {
    stack: [Vec<char>; 9],
    instructions: Vec<(usize, usize, usize)>,
}

impl FromStr for State {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut res: State = Default::default();
        let mut beginning = true;
        for l in s.lines() {
            if l.is_empty() {
                beginning = false;
                continue;
            }
            if beginning {
                let b = l.as_bytes();
                if b[1] == b'1' {
                    continue;
                }
                for i in 0..9 {
                    if b[i*4+1] != b' ' {
                        res.stack[i].insert(0, char::from(b[i*4+1]));
                    }
                }
            }
            else {
                let mut sp = l.split(' ');
                sp.next().unwrap();
                let n = sp.next().unwrap().parse::<usize>().unwrap();
                sp.next().unwrap();
                let f = sp.next().unwrap().parse::<usize>().unwrap();
                sp.next().unwrap();
                let t = sp.next().unwrap().parse::<usize>().unwrap();
                res.instructions.push((n, f, t));
            }
        }
        Ok(res)
    }
}

impl State {
    fn display_top_stacks(&self) {
        self.stack.iter().for_each(|s| print!("{}", s.last().unwrap()));
        println!();
    }
}

fn part1(input: &State) -> State {
    let mut state = input.clone();

    for (n, f, t) in state.instructions.iter() {
        for _ in 0..*n {
            let item = state.stack[*f - 1].pop().unwrap();
            state.stack[*t - 1].push(item);
        }
    }

    state
}

fn part2(input: &State) -> State {
    let mut state = input.clone();

    for (n, f, t) in state.instructions.iter() {
        let mut hold = Vec::new();
        for _ in 0..*n {
            hold.push(state.stack[*f - 1].pop().unwrap());
        }
        state.stack[*t - 1].extend(hold.into_iter().rev());
    }

    state
}

fn main() {
    let state = include_str!("../input").parse::<State>().unwrap();
    print!("Part 1 = ");
    part1(&state).display_top_stacks();
    print!("Part 2 = ");
    part2(&state).display_top_stacks();
}
