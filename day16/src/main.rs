use std::collections::{HashMap, HashSet, VecDeque};

use pathfinding::prelude::dijkstra;
use regex::Regex;

#[derive(Debug, Clone)]
struct Valve {
    flow: usize,
    tunnels: Vec<String>,
}

#[derive(Debug, Default)]
struct Puzzle {
    valves: HashMap<String, Valve>,
    non_null_valves: Vec<String>,
    distances_valves: HashMap<(String, String), usize>,
}

impl Puzzle {
    fn compute_distances(&mut self) {
        self.non_null_valves = self
            .valves
            .iter()
            .filter_map(|(valve_name, valve)| (valve.flow != 0).then_some(valve_name.to_owned()))
            .collect::<Vec<_>>();

        for idx1 in 0..self.non_null_valves.len() {
            for idx2 in (idx1 + 1)..self.non_null_valves.len() {
                let valve1_name = self.non_null_valves[idx1].clone();
                let valve2_name = self.non_null_valves[idx2].clone();
                let distance = dijkstra(
                    &valve1_name,
                    |v| {
                        self.valves
                            .get(v)
                            .unwrap()
                            .tunnels
                            .iter()
                            .map(|t| (t.clone(), 1))
                    },
                    |v| *v == valve2_name,
                )
                .unwrap()
                .1;

                self.distances_valves
                    .insert((valve1_name.clone(), valve2_name.clone()), distance);
                self.distances_valves
                    .insert((valve2_name.clone(), valve1_name.clone()), distance);
            }
        }

        for idx1 in 0..self.non_null_valves.len() {
            let valve1_name = self.non_null_valves[idx1].clone();
            let distance = dijkstra(
                &"AA".to_owned(),
                |v| {
                    self.valves
                        .get(v)
                        .unwrap()
                        .tunnels
                        .iter()
                        .map(|t| (t.clone(), 1))
                },
                |v| *v == valve1_name,
            )
            .unwrap()
            .1;

            self.distances_valves
                .insert(("AA".to_owned(), valve1_name.clone()), distance);
        }
    }
}

#[derive(Debug, Clone)]
struct State {
    time: usize,
    current_flow: usize,
    total_flow: usize,
    position: String,
    valves_opened: HashSet<String>,
}

impl State {
    fn next_states(&self, puzzle: &Puzzle) -> Vec<State> {
        let mut res = Vec::new();

        // Open a valve
        if !self.valves_opened.contains(&self.position)
            && puzzle.valves.get(&self.position).unwrap().flow != 0
        {
            let mut valves_opened = self.valves_opened.clone();
            valves_opened.insert(self.position.clone());

            res.push(State {
                time: self.time + 1,
                current_flow: self.current_flow + puzzle.valves.get(&self.position).unwrap().flow,
                total_flow: self.total_flow + self.current_flow,
                position: self.position.clone(),
                valves_opened,
            });
        } else {
            // Move
            res.extend(
                puzzle
                    .non_null_valves
                    .iter()
                    .filter(|v| !self.valves_opened.contains(*v))
                    .filter(|v| **v != self.position)
                    .map(|v| {
                        (
                            v.clone(),
                            *puzzle
                                .distances_valves
                                .get(&(self.position.clone(), v.clone()))
                                .unwrap(),
                        )
                    })
                    .map(|(dest, dist)| State {
                        time: (self.time + dist).min(30),
                        current_flow: self.current_flow,
                        total_flow: self.total_flow
                            + ((self.time + dist).min(30) - self.time) * self.current_flow,
                        position: dest,
                        valves_opened: self.valves_opened.clone(),
                    }),
            );
        }

        res
    }
}

#[derive(Debug, Clone)]
struct State2 {
    time: usize,
    current_flow: usize,
    total_flow: usize,
    position_h: String,
    arrival_time_h: usize,
    position_e: String,
    arrival_time_e: usize,
    valves_opened: HashSet<String>,
}

#[derive(Debug)]
enum Action {
    OpenValve(String),
    MoveTo(String),
    Traveling,
}

impl State2 {
    fn next_states(&self, puzzle: &Puzzle) -> Vec<State2> {
        let mut res = Vec::new();

        let mut actions_h = Vec::new();
        let mut actions_e = Vec::new();

        if self.time == self.arrival_time_h {
            // It is time for me to do something
            if !self.valves_opened.contains(&self.position_h)
                && puzzle.valves.get(&self.position_h).unwrap().flow != 0
            {
                // Open a valve
                actions_h.push(Action::OpenValve(self.position_h.clone()));
            } else {
                // Move
                actions_h.extend(
                    puzzle
                        .non_null_valves
                        .iter()
                        .filter(|v| !self.valves_opened.contains(*v))
                        .filter(|v| **v != self.position_h)
                        .map(|v| Action::MoveTo(v.clone())),
                );

                if actions_h.is_empty() {
                    return res;
                }
            }
        } else {
            actions_h.push(Action::Traveling);
        }

        if self.time == self.arrival_time_e {
            // It is time for the elephant to do something
            if !self.valves_opened.contains(&self.position_e)
                && puzzle.valves.get(&self.position_e).unwrap().flow != 0
                && (!matches!(actions_h.first(), Some(Action::OpenValve(x)) if *x == self.position_e))
            {
                // Open a valve
                actions_e.push(Action::OpenValve(self.position_e.clone()));
            } else {
                // Move
                actions_e.extend(
                    puzzle
                        .non_null_valves
                        .iter()
                        .filter(|v| !self.valves_opened.contains(*v))
                        .filter(|v| **v != self.position_e)
                        .map(|v| Action::MoveTo(v.clone())),
                );

                if actions_e.is_empty() {
                    return res;
                }
            }
        } else {
            actions_e.push(Action::Traveling);
        }

        for action_h in &actions_h {
            for action_e in &actions_e {
                let (position_h, arrival_time_h) = match action_h {
                    Action::OpenValve(v) => (v.clone(), self.time + 1),
                    Action::MoveTo(v) => (
                        v.clone(),
                        self.time
                            + puzzle
                                .distances_valves
                                .get(&(self.position_h.clone(), v.clone()))
                                .unwrap(),
                    ),
                    Action::Traveling => (self.position_h.clone(), self.arrival_time_h),
                };

                let (position_e, arrival_time_e) = match action_e {
                    Action::OpenValve(v) => (v.clone(), self.time + 1),
                    Action::MoveTo(v) => (
                        v.clone(),
                        self.time
                            + puzzle
                                .distances_valves
                                .get(&(self.position_e.clone(), v.clone()))
                                .unwrap(),
                    ),
                    Action::Traveling => (self.position_e.clone(), self.arrival_time_e),
                };

                let time = 26.min(arrival_time_e).min(arrival_time_h);
                let delta_time = time - self.time;
                let mut current_flow = self.current_flow;
                let mut valves_opened = self.valves_opened.clone();

                let total_flow = self.total_flow + current_flow * delta_time;

                match action_h {
                    Action::OpenValve(v) => {
                        if !(valves_opened.insert(v.clone())) {
                            panic!("Valve already opened!");
                        }
                        current_flow += puzzle.valves.get(v).unwrap().flow;
                    }
                    _ => {}
                }

                match action_e {
                    Action::OpenValve(v) => {
                        if !(valves_opened.insert(v.clone())) {
                            panic!("Valve already opened!");
                        }
                        current_flow += puzzle.valves.get(v).unwrap().flow;
                    }
                    _ => {}
                }

                res.push(State2 {
                    time,
                    current_flow,
                    total_flow,
                    position_h,
                    arrival_time_h,
                    position_e,
                    arrival_time_e,
                    valves_opened,
                });
            }
        }

        res
    }
}

fn part1(puzzle: &Puzzle) -> usize {
    let mut max_total_flow = 0;
    let mut states_to_explore = VecDeque::new();
    states_to_explore.push_back(State {
        time: 0,
        current_flow: 0,
        total_flow: 0,
        position: "AA".to_owned(),
        valves_opened: HashSet::new(),
    });

    while let Some(state) = states_to_explore.pop_front() {
        let next_states = state.next_states(puzzle);
        if next_states.is_empty() {
            let end_flow = state.total_flow + (30 - state.time) * state.current_flow;
            max_total_flow = max_total_flow.max(end_flow);
        } else {
            for nstate in next_states {
                if nstate.time == 30 {
                    max_total_flow = max_total_flow.max(nstate.total_flow);
                } else {
                    states_to_explore.push_back(nstate);
                }
            }
        }
    }

    max_total_flow
}

fn part2(puzzle: &Puzzle) -> usize {
    let mut max_total_flow = 0;
    let mut states_to_explore = VecDeque::new();
    states_to_explore.push_back(State2 {
        time: 0,
        current_flow: 0,
        total_flow: 0,
        position_h: "AA".to_owned(),
        arrival_time_h: 0,
        position_e: "AA".to_owned(),
        arrival_time_e: 0,
        valves_opened: HashSet::new(),
    });

    while let Some(state) = states_to_explore.pop_front() {
        let next_states = state.next_states(puzzle);
        if next_states.is_empty() {
            let end_flow = state.total_flow + (26 - state.time) * state.current_flow;
            max_total_flow = max_total_flow.max(end_flow);
        } else {
            for nstate in next_states {
                if nstate.time == 26 {
                    if nstate.total_flow > max_total_flow {
                        println!("{} {}", max_total_flow, states_to_explore.len());
                    }
                    max_total_flow = max_total_flow.max(nstate.total_flow);
                } else {
                    states_to_explore.push_front(nstate);
                }
            }
        }
    }

    max_total_flow
}

fn parse_input(input: &str) -> Puzzle {
    let re =
        Regex::new(r"^Valve (..) has flow rate=(\d+); tunnels? leads? to valves? (.*)$").unwrap();

    Puzzle {
        valves: input
            .lines()
            .filter_map(|l| {
                re.captures(l).map(|c| {
                    (
                        c[1].to_owned(),
                        Valve {
                            flow: c[2].parse().unwrap(),
                            tunnels: c[3].split(", ").map(|v| v.to_owned()).collect(),
                        },
                    )
                })
            })
            .collect(),
        ..Default::default()
    }
}

fn main() {
    let mut puzzle = parse_input(include_str!("../input"));
    puzzle.compute_distances();

    println!("Part 1 = {}", part1(&puzzle));
    println!("Part 2 = {}", part2(&puzzle));
}
